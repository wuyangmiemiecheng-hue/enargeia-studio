//! Windows filesystem probes with isolated, disposable profiles. These cover
//! the storage boundary, not UI state or a model's comprehension.
use super::*;
fn repo() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .unwrap()
}
fn fixture() -> Result<(App, PathBuf, V)> {
    let root = repo().join("tmp").join(format!("references-{}", new_id()));
    fs::create_dir_all(&root)?;
    let app = App::new(root.join("library"), PathBuf::new())?;
    let a = json!({"project":app.scratch()?["id"],"session":new_id(),"refId":new_id()});
    Ok((app, root, a))
}
fn zip_bytes(files: &[(&str, &[u8])]) -> Result<Vec<u8>> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in files {
        zip.start_file(*name, zip::write::SimpleFileOptions::default())?;
        zip.write_all(data)?;
    }
    Ok(zip.finish()?.into_inner())
}
#[test]
fn zip_contents_are_scoped_selectable_and_revocable() -> Result<()> {
    let (app, root, mut a) = fixture()?;
    let f = root.join("材料.zip");
    fs::write(
        &f,
        zip_bytes(&[
            ("甲/notes.txt", b"first"),
            ("乙/notes.txt", b"second"),
            (".env", b"hidden"),
        ])?,
    )?;
    a["path"] = json!(f);
    let result = dispatch(&app, "ref_import", &a)?;
    assert_eq!(result["kind"], "archive", "{result}");
    assert_eq!(result["count"], 3);
    assert_eq!(result["excluded"], json!(["3"]));
    fs::rename(f, root.join("moved"))?;
    assert!(read_db(&app.db, &a).is_err());
    a["offset"] = json!(1);
    a["query"] = json!("NoTeS");
    a["limit"] = json!(1);
    let page = list_db(&app.db, &a)?;
    assert_eq!(page["total"], 2);
    assert_eq!(page["items"][0]["name"], "乙/notes.txt");
    a["offset"] = json!(0);
    a["limit"] = json!(16);
    a["member"] = json!("2");
    assert_eq!(read_db(&app.db, &a)?["hex"], "7365636f6e64");
    for key in ["project", "session", "refId"] {
        let mut invalid = a.clone();
        invalid[key] = json!(new_id());
        assert!(resolve_db(&app.db, &invalid).is_err());
        assert!(list_db(&app.db, &invalid).is_err());
    }
    a["member"] = json!("3");
    assert!(read_db(&app.db, &a).is_err());
    a["excluded"] = json!(["2"]);
    a["newId"] = json!(new_id());
    dispatch(&app, "ref_clone", &a)?;
    let mut clone = a.clone();
    clone["refId"] = a["newId"].clone();
    assert!(read_db(&app.db, &a).is_err());
    assert_eq!(read_db(&app.db, &clone)?["hex"], "68696464656e");
    clone["member"] = json!("2");
    assert!(resolve_db(&app.db, &clone).is_err());
    clone["excluded"] = json!([]);
    dispatch(&app, "ref_select", &clone)?;
    let (path, _) = resolve_db(&app.db, &clone)?;
    dispatch(&app, "ref_revoke", &a)?;
    assert!(resolve_db(&app.db, &a).is_err());
    assert!(dispatch(&app, "ref_import", &a).is_err());
    assert_eq!(fs::read(&path)?, b"second");
    dispatch(&app, "ref_revoke", &clone)?;
    assert!(!path.exists());
    assert!(root.join("moved").is_file());
    Ok(())
}

#[test]
fn large_opaque_file_is_verified_at_offsets_after_source_removed() -> Result<()> {
    let (app, root, mut a) = fixture()?;
    let f = root.join("raw.custom");
    let mut data = vec![0; BLOCK + 32];
    data[BLOCK - 2..BLOCK + 2].copy_from_slice(&[0x01, 0x23, 0xaf, 0xff]);
    fs::write(&f, &data)?;
    a["path"] = json!(f);
    assert_eq!(dispatch(&app, "ref_import", &a)?["format"], "binary");
    fs::remove_file(&f)?;
    a["offset"] = json!(BLOCK - 2);
    a["length"] = json!(4);
    let range = read_db(&app.db, &a)?;
    assert_eq!(range["hex"], "0123afff");
    assert_eq!(range["total"], data.len());
    a["length"] = json!(65537);
    assert!(read_db(&app.db, &a).is_err());
    a["length"] = json!(4);
    let (path, _) = resolve_db(&app.db, &a)?;
    data[BLOCK] += 1;
    fs::write(path, &data)?;
    assert!(read_db(&app.db, &a).is_err());
    assert!(resolve_db(&app.db, &a).is_err());
    Ok(())
}

#[test]
fn folders_clipboard_and_confidential_material() -> Result<()> {
    let (app, root, mut a) = fixture()?;
    let folder = root.join("files");
    for (dir, bytes) in [("甲", b"1"), ("乙", b"2")] {
        let leaf = folder.join(dir);
        fs::create_dir_all(&leaf)?;
        fs::write(leaf.join("no_suffix"), bytes)?;
    }
    fs::write(folder.join("empty"), [])?;
    fs::write(folder.join("config"), b"password=example")?;
    a["path"] = json!(folder);
    let g = dispatch(&app, "ref_import", &a)?;
    assert_eq!(g["count"], 4);
    assert_eq!(g["excluded"], json!(["1"]));
    a["member"] = json!("2");
    assert_eq!(read_db(&app.db, &a)?["total"], 0);
    for (id, expected) in [("3", "32"), ("4", "31")] {
        a["member"] = json!(id);
        assert_eq!(read_db(&app.db, &a)?["hex"], expected);
    }
    a["refId"] = json!(new_id());
    a["member"] = V::Null;
    a["path"] = V::Null;
    a["dataUrl"] = json!("data:application/octet-stream;base64,AP8=");
    a["name"] = json!("clipboard.weird");
    dispatch(&app, "ref_import", &a)?;
    assert_eq!(read_db(&app.db, &a)?["hex"], "00ff");
    Ok(())
}

#[test]
fn truncated_encrypted_unsafe_and_over_budget_zips_never_publish_members() -> Result<()> {
    let (app, root, mut a) = fixture()?;
    let base = zip_bytes(&[("before", b"ok"), ("name.txt", b"no")])?;
    let central = base.windows(4).rposition(|w| w == b"PK\x01\x02").unwrap();
    let mut cases = vec![base[..base.len() - 1].to_vec()];
    for (offset, value) in [(8, 1), (27, 0x50), (39, 4)] {
        let mut altered = base.clone();
        altered[central + offset] = value;
        cases.push(altered);
    }
    let mut link = base.clone();
    link[central + 5] = 3;
    link[central + 38..central + 42].copy_from_slice(&(0o120777u32 << 16).to_le_bytes());
    cases.push(link);
    for label in [
        "../x", "C:/x", "/root", "aux.txt", "bad:ads", "bad/ /x", "beFore", "x\\..\\y",
    ] {
        cases.push(zip_bytes(&[("before", b"ok"), (label, b"no")])?);
    }
    let path = root.join("opaque.zip");
    for (i, bytes) in cases.into_iter().enumerate() {
        fs::write(&path, &bytes)?;
        a["refId"] = json!(new_id());
        a["path"] = json!(path);
        let g = dispatch(&app, "ref_import", &a)?;
        assert!(g["warning"].is_string(), "case {i}: {g}");
        assert_eq!(g["kind"], "file");
        assert_eq!(g["excluded"], json!(["1"]));
        assert!(read_db(&app.db, &a).is_err());
        a["excluded"] = json!([]);
        dispatch(&app, "ref_select", &a)?;
        let (copy, _) = resolve_db(&app.db, &a)?;
        assert_eq!(fs::read(copy)?, bytes);
    }
    Ok(())
}

#[test]
fn nested_archives_stay_opaque_and_ooxml_stays_one_document() -> Result<()> {
    let (app, root, mut a) = fixture()?;
    let nested = zip_bytes(&[("other", b"inner")])?;
    let archive = root.join("package");
    fs::write(&archive, zip_bytes(&[("nested.zip", &nested)])?)?;
    a["path"] = json!(archive);
    assert_eq!(dispatch(&app, "ref_import", &a)?["kind"], "archive");
    a["member"] = json!("1");
    assert_eq!(read_db(&app.db, &a)?["total"], nested.len());
    fs::write(
        &archive,
        zip_bytes(&[("[Content_Types].xml", b""), ("word/document.xml", b"<w/>")])?,
    )?;
    a["refId"] = json!(new_id());
    let g = dispatch(&app, "ref_import", &a)?;
    assert_eq!(g["kind"], "file");
    assert_eq!(g["format"], "docx");
    Ok(())
}

fn transfer(app: &App, mut request: V) -> Result<()> {
    let plan = app.call("storage_plan", request.clone())?;
    request["token"] = plan["token"].clone();
    app.call("storage_move", request)?;
    Ok(())
}
#[test]
fn library_and_project_moves_preserve_relative_grants() -> Result<()> {
    let (app, root, mut scratch) = fixture()?;
    let dest = root.join("destination");
    fs::create_dir(&dest)?;
    let f = root.join("example");
    fs::write(&f, b"known")?;
    scratch["path"] = json!(f);
    dispatch(&app, "ref_import", &scratch)?;
    let mut project = scratch.clone();
    let id = new_id();
    let dir = app.db.root.join("projects").join(&id);
    fs::create_dir(&dir)?;
    let model = dir.join("main.blend");
    fs::copy(repo().join("examples/kitchen/Kitchen-A.blend"), &model)?;
    app.db.set(
        &format!("project:{id}"),
        &json!({"id":id,"name":"example","path":model,"sha256":hash_file(&model)?}),
    )?;
    project["project"] = json!(id);
    project["refId"] = json!(new_id());
    dispatch(&app, "ref_import", &project)?;
    fs::remove_file(&f)?;
    let mut cross = scratch.clone();
    cross["refId"] = json!(new_id());
    cross["path"] = json!(resolve_db(&app.db, &project)?.0);
    assert!(dispatch(&app, "ref_import", &cross).is_err());
    transfer(&app, json!({"kind":"project","parent":dest,"id":id}))?;
    transfer(&app, json!({"kind":"library","parent":dest}))?;
    drop(app);
    let app = App::new(root.join("library"), PathBuf::new())?;
    for a in [&scratch, &project] {
        let (path, name) = resolve_db(&app.db, a)?;
        assert!(path.starts_with(&dest));
        assert_eq!(name, "example");
        assert_eq!(fs::read(&path)?, b"known");
    }
    Ok(())
}

#[test]
fn source_locks_and_long_paths_can_be_retried() -> Result<()> {
    let (app, root, mut a) = fixture()?;
    let deep = root.join("非ASCII名称".repeat(17)).join("a".repeat(99));
    fs::create_dir_all(&deep)?;
    let source = deep.join("locked");
    fs::write(&source, b"available after retry")?;
    let lock = File::options().read(true).share_mode(0).open(&source)?;
    a["path"] = json!(source);
    assert!(dispatch(&app, "ref_import", &a).is_err());
    drop(lock);
    let g = dispatch(&app, "ref_import", &a)?;
    assert_eq!(g["size"], 21);
    Ok(())
}

#[test]
fn cancellation_removes_staging_and_preserves_input() -> Result<()> {
    let (app, root, mut a) = fixture()?;
    let source = root.join("large.bin");
    let f = File::create(&source)?;
    f.set_len(64 << 20)?;
    drop(f);
    a["path"] = json!(source);
    std::thread::scope(|scope| -> Result<()> {
        let work = scope.spawn(|| dispatch(&app, "ref_import", &a));
        let start = Instant::now();
        loop {
            if dispatch(&app, "ref_status", &a)?["bytes"].as_u64().unwrap() > 0 {
                break;
            }
            ensure!(
                !work.is_finished() && start.elapsed() < Duration::from_secs(30),
                "No progress"
            );
            std::thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(dispatch(&app, "ref_cancel", &a)?["cancelled"], true);
        assert!(work
            .join()
            .unwrap()
            .unwrap_err()
            .to_string()
            .contains("cancelled"));
        Ok(())
    })?;
    assert!(list_db(&app.db, &a).is_err());
    let home = app.db.project_dir(s(&a, "project"))?;
    assert_eq!(fs::read_dir(&home)?.count(), 1);
    assert_eq!(fs::read_dir(home.join("assets"))?.count(), 0);
    assert_eq!(source.metadata()?.len(), 64 << 20);
    fs::remove_file(source)?;
    Ok(())
}

#[test]
fn tar_and_tar_gzip_member_bytes() -> Result<()> {
    let (app, root, mut a) = fixture()?;
    let mut tar = tar::Builder::new(Vec::new());
    let mut header = tar::Header::new_ustar();
    header.set_size(3);
    header.set_cksum();
    tar.append_data(&mut header, "f/item", &b"123"[..])?;
    let bytes = tar.into_inner()?;
    let mut gzip = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    gzip.write_all(&bytes)?;
    for (filename, data) in [("safe.tar", bytes), ("safe.tar.gz", gzip.finish()?)] {
        let path = root.join(filename);
        fs::write(&path, &data)?;
        a["refId"] = json!(new_id());
        a["path"] = json!(path);
        let result = dispatch(&app, "ref_import", &a)?;
        assert_eq!(result["kind"], "archive", "{result}");
        a["member"] = json!("1");
        assert_eq!(read_db(&app.db, &a)?["hex"], "313233");
    }
    Ok(())
}

#[test]
fn seven_zip_decodes_when_installed_or_reports_missing_decoder() -> Result<()> {
    let (app, root, mut a) = fixture()?;
    let path = root.join("test.7z");
    let bin = Path::new(r"C:\Program Files\7-Zip\7z.exe");
    a["path"] = json!(path);
    if !bin.is_file() {
        fs::write(path, b"7z\xbc\xaf\x27\x1c")?;
        let g = dispatch(&app, "ref_import", &a)?;
        assert!(s(&g, "warning").contains("7-Zip"));
        assert_eq!(g["excluded"], json!(["1"]));
        return Ok(());
    }
    fs::create_dir(root.join("files"))?;
    fs::write(root.join("files/a.txt"), b"AB")?;
    fs::write(root.join("files/另一个.txt"), b"CD")?;
    let status = native::command(bin)
        .current_dir(&root)
        .args(["a", "-t7z", "test.7z", "files"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;
    assert!(status.success());
    let g = dispatch(&app, "ref_import", &a)?;
    assert_eq!(g["kind"], "archive", "{g}");
    assert_eq!(g["count"], 2);
    a["query"] = json!("另一个");
    a["member"] = list_db(&app.db, &a)?["items"][0]["id"].clone();
    assert_eq!(read_db(&app.db, &a)?["hex"], "4344");
    Ok(())
}

#[test]
fn rar_handlers_preserve_ordinary_files() -> Result<()> {
    let (app, root, mut a) = fixture()?;
    // Minimal, independently generated RAR4 and RAR5 records, each storing
    // the three bytes "abc" as notes.txt without compression or links.
    let samples: [&[u8];2]=[b"Rar!\x1a\x07\x00\xcf\x90s\x00\x00\x0d\x00\x00\x00\x00\x00\x00\x00$\xe8t\x00\x80)\x00\x03\x00\x00\x00\x03\x00\x00\x00\x02\xc2A$5\x00\x00!P\x140\x09\x00 \x00\x00\x00notes.txtabc\xc4={\x00@\x07\x00",b"Rar!\x1a\x07\x01\x00\xc5\x1a32\x03\x01\x00\x00G\xed]\xa2\x16\x02\x02\x03\x04\x03 \xc2A$5\x00\x00\x09notes.txtabc\x19\xb2:5\x03\x05\x00\x00"];
    for data in samples {
        let path = root.join("plain.rar");
        fs::write(&path, data)?;
        a["refId"] = json!(new_id());
        a["path"] = json!(path);
        let g = dispatch(&app, "ref_import", &a)?;
        if !Path::new(r"C:\Program Files\7-Zip\7z.exe").is_file() {
            assert!(s(&g, "warning").contains("7-Zip"));
            assert_eq!(g["excluded"], json!(["1"]));
            continue;
        }
        assert_eq!(g["kind"], "archive", "{g}");
        assert_eq!(g["count"], 1);
        assert_eq!(list_db(&app.db, &a)?["items"][0]["name"], "notes.txt");
        a["member"] = json!("1");
        assert_eq!(read_db(&app.db, &a)?["hex"], "616263");
    }
    Ok(())
}
