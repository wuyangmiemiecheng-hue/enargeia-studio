//! Three distinct proofs: frame sidecars, the validated staged output digest, and a
//! durable publication intent. None is inferred from a filename or dimensions alone.
use super::*;
use windows::Win32::Storage::FileSystem::{MoveFileExW, MOVEFILE_WRITE_THROUGH};

fn binding(job: &V) -> Result<V> {
    Ok(json!({
        "schema":1,"job":job["id"],"snapshot":job["sha256"],
        "settingsSha256":format!("{:x}", Sha256::digest(serde_json::to_vec(&job["settings"])?))
    }))
}

fn publish(src: &Path, dst: &Path) -> Result<()> {
    // Same volume, never MOVEFILE_REPLACE_EXISTING or COPY_ALLOWED. A conflicting
    // user file at the destination (even if created mid-render) wins the race.
    unsafe {
        MoveFileExW(
            &HSTRING::from(src.as_os_str()),
            &HSTRING::from(dst.as_os_str()),
            MOVEFILE_WRITE_THROUGH,
        )?;
    }
    Ok(())
}

pub(super) struct Frames {
    dir: PathBuf,
    proof: V,
    size: (u32, u32),
}
impl Frames {
    pub(super) fn new(job: &V) -> Result<Self> {
        let p = &job["settings"];
        Ok(Self {
            dir: Path::new(s(job, "root")).join("frames"),
            proof: binding(job)?,
            size: (
                p["width"].as_u64().context("No width")?.try_into()?,
                p["height"].as_u64().context("No height")?.try_into()?,
            ),
        })
    }
    pub(super) fn png(&self, frame: i64) -> PathBuf {
        self.dir.join(format!("{frame:06}.png"))
    }
    fn marker(&self, file: &Path, frame: i64, decode: bool) -> Result<V> {
        ensure!(file.symlink_metadata()?.is_file(), "Expected a local image");
        if decode {
            let image = image::open(file)?;
            ensure!(
                self.size == (image.width(), image.height()),
                "Frame dimensions changed"
            );
        }
        Ok(json!({"binding":self.proof,"frame":frame,"complete":true,"sha256":hash_file(file)?}))
    }
    pub(super) fn check(&self, frame: i64, decode: bool) -> Result<String> {
        let path = self.png(frame);
        let saved: V = serde_json::from_slice(&fs::read(path.with_extension("json"))?)?;
        let current = self.marker(&path, frame, decode)?;
        ensure!(
            saved == current,
            "Frame {frame} does not match its completion record"
        );
        Ok(s(&current, "sha256").to_string())
    }
    pub(super) fn complete(&self, stage: &Path, frame: i64) -> Result<()> {
        let path = self.png(frame);
        let src = stage.join(format!("{frame:06}.png"));
        let marker = self.marker(&src, frame, true)?;
        let temp = src.with_extension("json");
        fs::write(&temp, serde_json::to_vec(&marker)?)?;
        // Legacy R09 data without a sidecar and damaged frames are kept intact.
        let old = self.dir.join(format!("{frame:06}.unverified-{}", new_id()));
        for ext in ["json", "png"] {
            let prev = path.with_extension(ext);
            if prev.try_exists()? {
                publish(
                    &prev,
                    &old.with_file_name(format!(
                        "{}.{ext}",
                        old.file_name().unwrap().to_string_lossy()
                    )),
                )?;
            }
        }
        publish(&src, &path)?;
        publish(&temp, &path.with_extension("json"))
    }
}

fn output_hash(path: &Path, job: &V, frames: &[i64], compare_frames: bool) -> Result<String> {
    if job["settings"]["format"] != "png" {
        ensure!(path.symlink_metadata()?.is_file(), "Expected a local video");
        verify_file(path, &job["settings"])?;
        return hash_file(path);
    }
    ensure!(
        path.symlink_metadata()?.is_dir() && fs::read_dir(path)?.count() == frames.len(),
        "Output sequence changed"
    );
    let mut hash = Sha256::new();
    let files = Frames::new(job)?;
    for &f in frames {
        let png = path.join(format!("{f:06}.png"));
        ensure!(png.symlink_metadata()?.is_file(), "Expected a local PNG");
        let sha = hash_file(&png)?;
        if compare_frames {
            ensure!(
                files.check(f, false)? == sha,
                "Copied PNG differs from the verified frame"
            );
        }
        hash.update(f.to_be_bytes());
        hash.update(sha.as_bytes());
    }
    Ok(format!("{:x}", hash.finalize()))
}

pub(super) fn finish(job: &mut V) {
    job["state"] = json!("done");
    job["completed"] = job["total"].clone();
    job["error"] = V::Null;
    job["cancel"] = V::Null;
    job["outputSha256"] = job["publication"]["sha256"].clone();
}

pub(super) fn commit(
    db: &Store,
    k: &str,
    staged: &Path,
    frames: &[i64],
    started: std::time::Instant,
) -> Result<()> {
    let mut job = db.get(k)?;
    ensure!(job["state"] == "encoding", "Job no longer encoding");
    let dst = PathBuf::from(s(&job, "path"));
    let digest = output_hash(staged, &job, frames, true)?;
    job["publication"] = json!({"binding":binding(&job)?,"path":dst,"sha256":digest});
    job["elapsedMs"] = json!(started.elapsed().as_millis() as u64);
    // The receipt must commit before moving bytes into the final namespace. WAL
    // recovery can then independently verify a crash between the two writes.
    db.set(k, &job)?;
    publish(staged, &dst).context(
        "Could not publish output. Existing files are preserved. Retry with a new name.",
    )?;
    #[cfg(test)]
    if std::env::var("WB_TEST_INTERRUPT_PUBLICATION")
        .ok()
        .as_deref()
        == Some(s(&job, "id"))
    {
        std::process::exit(73);
    }
    finish(&mut job);
    db.set(k, &job)
}

pub(super) fn adopt(job: &mut V) -> Result<()> {
    let dst = Path::new(s(job, "path"));
    let receipt = &job["publication"];
    ensure!(
        receipt["path"] == job["path"] && receipt["binding"] == binding(job)?,
        "No matching publication receipt"
    );
    let frames = check_settings(&job["settings"])?;
    ensure!(
        frames.len() as u64 == job["total"]
            && receipt["sha256"] == output_hash(dst, job, &frames, false)?,
        "Output digest differs"
    );
    finish(job);
    Ok(())
}
