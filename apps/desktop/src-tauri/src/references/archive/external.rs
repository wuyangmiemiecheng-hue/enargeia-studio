//! Optional read-only 7-Zip bridge. Use only installed 7-Zip, never an
//! executable from PATH, the project, the archive, or a user's search result.
use super::*;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::process::ChildStdout;
use windows::{
    core::PCWSTR,
    Win32::{Foundation::HANDLE, System::JobObjects::*},
};

fn limit_child(child: &Child) -> Result<OwnedHandle> {
    // SAFETY: create one owned handle, close it on every exit path. The
    // process handle stays borrowed only until assignment returns.
    unsafe {
        let job = CreateJobObjectW(None, PCWSTR::null())?;
        let owner = OwnedHandle::from_raw_handle(job.0);
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_PROCESS_MEMORY
            | JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
            | JOB_OBJECT_LIMIT_ACTIVE_PROCESS;
        limits.BasicLimitInformation.ActiveProcessLimit = 1;
        limits.ProcessMemoryLimit = 512 << 20;
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            std::mem::size_of_val(&limits) as u32,
        )?;
        AssignProcessToJobObject(job, HANDLE(child.as_raw_handle()))?;
        Ok(owner)
    }
}

fn pipe<T: Send>(
    mut cmd: Command,
    cancel: Arc<Progress>,
    started: Instant,
    read: impl FnOnce(ChildStdout) -> Result<T> + Send,
) -> Result<T> {
    let mut child = cmd
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .context(BAD)?;
    let _guard = match limit_child(&child) {
        Ok(guard) => guard,
        Err(e) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(e);
        }
    };
    let output = child.stdout.take().context(BAD)?;
    std::thread::scope(|scope| {
        let reader = scope.spawn(move || read(output));
        loop {
            if cancel.check().is_err() || started.elapsed() > Duration::from_secs(90) {
                let _ = child.kill();
                let _ = child.wait();
                bail!("解码超时或取消。Decoding timed out or cancelled.");
            }
            if let Some(status) = child.try_wait()? {
                let result = reader.join().map_err(|_| anyhow::anyhow!(BAD))??;
                ensure!(status.success(), "{BAD}");
                return Ok(result);
            }
            std::thread::sleep(Duration::from_millis(12));
        }
    })
}

pub(super) fn expand(
    import: &mut Import,
    path: &Path,
    format: &str,
    names: &mut Names,
) -> Result<()> {
    let bin = Path::new(r"C:\Program Files\7-Zip\7z.exe");
    ensure!(
        bin.is_file(),
        "需要本机 7-Zip。A local 7-Zip installation is required."
    );
    let command = |op: &str| {
        let mut cmd = native::command(bin);
        cmd.current_dir(&import.stage)
            .args([op, "-ba", "-sccUTF-8", "-bd", "-mmt1", "-spd"])
            .arg(format!("-t{format}"));
        cmd
    };
    let mut cmd = command("l");
    cmd.args(["-slt", "--"]).arg(path);
    let listing = pipe(cmd, import.progress.clone(), import.started, |out| {
        let mut text = String::new();
        out.take((4 << 20) + 1).read_to_string(&mut text)?;
        ensure!(text.len() <= 4 << 20, "{LIMIT}");
        Ok(text.replace('\r', ""))
    })?;
    let selected = parse_listing(&listing, names, format)?;
    for (raw, name, size) in selected {
        import.check()?;
        let mut cmd = native::command(bin);
        cmd.current_dir(&import.stage)
            .args(["x", "-ba", "-bd", "-mmt1", "-spd", "-so"])
            .arg(format!("-t{format}"))
            .arg(format!("-i!{raw}"))
            .arg("--")
            .arg(path);
        let member = pipe(cmd, import.progress.clone(), import.started, |stream| {
            import.ingest(name, stream, size, MAX_EXPANDED)
        })?;
        import.add(member);
    }
    Ok(())
}

fn parse_listing<'a>(
    listing: &'a str,
    names: &mut Names,
    format: &str,
) -> Result<Vec<(&'a str, String, u64)>> {
    let mut selected = vec![];
    // An empty final value (e.g. RAR's "Volume Index = ") still has a
    // mandatory space after '='. Strip record separators only.
    for entry in listing.trim_end_matches('\n').split("\n\n") {
        let mut fields = BTreeMap::new();
        for line in entry.lines() {
            let (k, v) = line.split_once(" = ").context(BAD)?;
            ensure!(fields.insert(k, v).is_none(), "{BAD}");
        }
        ensure!(fields.get("Encrypted") != Some(&"+"), "{ENCRYPTED}");
        // The RAR5 handler includes these four negative properties even
        // for regular files. Never accept targets or stream indicators.
        for (&key, &value) in &fields {
            if matches!(
                (format, key, value),
                ("rar5", "Alternate Stream", "-")
                    | ("rar5", "Symbolic Link" | "Hard Link" | "Copy Link", "")
            ) {
                continue;
            }
            ensure!(
                !key.contains("Link") && !key.contains("Stream") && !key.contains("Reparse"),
                "{UNSAFE}"
            );
        }
        let attributes = fields.get("Attributes").copied().unwrap_or_default();
        ensure!(
            !attributes.contains('L') && !attributes.contains(" l"),
            "{UNSAFE}"
        );
        let directory = attributes.starts_with('D') || fields.get("Folder") == Some(&"+");
        let raw = fields.get("Path").context(BAD)?;
        let size = fields.get("Size").context(BAD)?.parse::<u64>()?;
        let name = names.add(raw, directory, size)?;
        if !directory {
            selected.push((*raw, name, size));
        }
    }
    ensure!(selected.len() <= 256, "{LIMIT}");
    Ok(selected)
}

#[test]
fn rar_empty_final_property_keeps_the_field_separator() -> Result<()> {
    let listing = "Path = notes.txt\nSize = 25\nEncrypted = -\nVolume Index = \n\n";
    let files = parse_listing(listing, &mut Names::default(), "rar")?;
    assert_eq!(files, vec![("notes.txt", "notes.txt".into(), 25)]);
    for invalid in [
        listing.replace(" = -", " = +"),
        listing.replace("notes.txt", "../notes.txt"),
        listing.replace("Volume Index", "Symbolic Link"),
        listing.replace("Index = ", "Index ="),
    ] {
        assert!(parse_listing(&invalid, &mut Names::default(), "rar").is_err());
    }
    let normal="Path = notes.txt\nSize = 3\nAlternate Stream = -\nSymbolic Link = \nHard Link = \nCopy Link = \nNT Security = \n\n";
    assert_eq!(
        parse_listing(normal, &mut Names::default(), "rar5")?.len(),
        1
    );
    for invalid in [
        normal.replace("Stream = -", "Stream = +"),
        normal.replace("Link = ", "Link = target"),
        normal.replace("Copy Link", "Reparse"),
    ] {
        assert!(parse_listing(&invalid, &mut Names::default(), "rar5").is_err());
    }
    Ok(())
}
