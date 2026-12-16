use super::*;
use native::{command, find};
use std::io::{BufRead, BufReader};
use std::sync::atomic::{AtomicBool, Ordering};
use windows::core::HSTRING;
mod integrity;
use integrity::Frames;

/// Only a freshly and exclusively created UUID directory is eligible for rollback.
/// Never recurse: preserve unknown files and every snapshot whose registration is uncertain.
struct Draft<'a> {
    root: &'a Path,
    db: &'a Store,
    id: &'a str,
    registered: bool,
}
impl Drop for Draft<'_> {
    fn drop(&mut self) {
        if self.registered
            || !self
                .db
                .get(&key(self.id))
                .is_ok_and(|value| value.is_null())
        {
            return;
        }
        for name in ["input.blend", "manifest.json"] {
            let _ = fs::remove_file(self.root.join(name));
        }
        let _ = fs::remove_dir(self.root.join("frames"));
        let _ = fs::remove_dir(self.root);
    }
}
pub fn restore(db: &Store) -> Result<()> {
    for mut job in db.list("job:")? {
        if matches!(s(&job, "state"), "rendering" | "pausing" | "encoding") {
            recover(&mut job);
            db.set(&key(s(&job, "id")), &job)?;
        }
    }
    Ok(())
}
fn recover(job: &mut V) {
    let path = Path::new(s(job, "path"));
    if !path.as_os_str().is_empty() && path.exists() {
        if let Err(e) = integrity::adopt(job) {
            job["state"] = json!("error");
            job["error"] = json!(format!(
                "Existing output preserved. Retry with a new name. {e}"
            ));
        }
        return;
    }
    let cancelled = job["state"] == "pausing" && job["cancel"] == true;
    job["state"] = json!(if cancelled { "cancelled" } else { "paused" });
    job["cancel"] = V::Null;
    job["error"] = json!("Interrupted. Resuming will verify all frame records.");
}
pub fn preview(j: &V, n: i64) -> Result<String> {
    let frames = Frames::new(j)?;
    let settings = &j["settings"];
    ensure!(
        if let Some(list) = settings["frames"].as_array() {
            list.iter().any(|f| *f == n)
        } else {
            settings["start"].as_i64().is_some_and(|f| f <= n)
                && settings["end"].as_i64().is_some_and(|f| f >= n)
        },
        "Frame outside job range"
    );
    if j["integrity"] == 1 || j["publication"].is_object() {
        frames.check(n, false)?;
    }
    assets::preview(&frames.png(n), 1920)
}
pub struct Queue {
    pub db: Arc<Store>,
    pub script: PathBuf,
    running: AtomicBool,
    changes: Mutex<()>,
}
fn key(id: &str) -> String {
    format!("job:{id}")
}
fn safe_name(x: &str) -> bool {
    !x.is_empty()
        && x.len() < 160
        && !x.trim().ends_with('.')
        && x == x.trim()
        && !x
            .chars()
            .any(|c| c.is_control() || r#"\/:"*?<>|"#.contains(c))
}
fn check_settings(p: &V) -> Result<Vec<i64>> {
    let (w, h) = (
        p["width"].as_u64().unwrap_or_default(),
        p["height"].as_u64().unwrap_or_default(),
    );
    ensure!(
        (4..=16384).contains(&w) && (4..=16384).contains(&h) && w * h <= 100_000_000,
        "Invalid dimensions"
    );
    ensure!(
        matches!(
            s(p, "engine"),
            "CYCLES" | "BLENDER_EEVEE" | "BLENDER_WORKBENCH"
        ),
        "Unknown engine"
    );
    ensure!(
        (1..=4096).contains(&p["samples"].as_u64().unwrap_or_default()),
        "Invalid samples"
    );
    ensure!(
        matches!(s(p, "format"), "mp4" | "mov" | "png"),
        "Unsupported container"
    );
    if p["format"] != "png" {
        ensure!(
            w % 2 == 0 && h % 2 == 0 && p["transparent"] != true,
            "H.264 requires even dimensions and opaque output"
        );
        let codecs = command(find("ffmpeg.exe").context("Install FFmpeg")?)
            .args(["-hide_banner", "-encoders"])
            .output()?;
        ensure!(
            String::from_utf8_lossy(&codecs.stdout).contains(" libx264 ")
                && find("ffprobe.exe").is_some(),
            "libx264 or ffprobe missing"
        );
    }
    ensure!(safe_name(s(p, "name")) && storage::legal_name(s(p,"name")), "Invalid output filename");
    let start = p["start"].as_i64().context("Start frame")?;
    let end = p["end"].as_i64().context("End frame")?;
    ensure!(
        (0..=1048574).contains(&start) && end >= start && end <= 1048574,
        "Invalid frame range"
    );
    ensure!(
        (1.0..=240.0).contains(&p["fps"].as_f64().unwrap_or_default()),
        "Invalid rate"
    );
    if let Some(list) = p["frames"].as_array() {
        ensure!(p["format"] == "png", "Test frames require PNG");
        let mut frames: Vec<i64> = serde_json::from_value(json!(list))?;
        frames.sort();
        frames.dedup();
        ensure!(
            !frames.is_empty() && frames.iter().all(|f| *f >= start && *f <= end),
            "Invalid preview frames"
        );
        return Ok(frames);
    }
    Ok((start..=end).collect())
}
fn verify_file(file: &Path, settings: &V) -> Result<()> {
    let ffprobe = find("ffprobe.exe").context("Missing ffprobe")?;
    let result = command(ffprobe)
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-count_frames",
            "-show_entries",
            "stream=width,height,avg_frame_rate,nb_read_frames,duration",
            "-of",
            "json",
        ])
        .arg(file)
        .output()?;
    ensure!(
        result.status.success() && result.stderr.is_empty(),
        "ffprobe rejected the file"
    );
    let probe: V = serde_json::from_slice(&result.stdout)?;
    let stream = &probe["streams"][0];
    let count = settings["end"].as_i64().unwrap() - settings["start"].as_i64().unwrap() + 1;
    let (a, b) = s(stream, "avg_frame_rate")
        .split_once('/')
        .context("No fps")?;
    let rate = a.parse::<f64>()? / b.parse::<f64>()?;
    ensure!(
        stream["width"] == settings["width"]
            && stream["height"] == settings["height"]
            && s(stream, "nb_read_frames") == count.to_string()
            && (rate - settings["fps"].as_f64().unwrap()).abs() < 0.001
            && (s(stream, "duration").parse::<f64>()? - count as f64 / rate).abs() < 0.01,
        "Encoded stream metadata mismatch"
    );
    let result = command(find("ffmpeg.exe").context("Missing ffmpeg")?)
        .args(["-xerror", "-v", "error", "-i"])
        .arg(file)
        .args(["-map", "0:v:0", "-f", "null", "-"])
        .output()?;
    ensure!(
        result.status.success() && result.stderr.is_empty(),
        "Video decode failed"
    );
    Ok(())
}
impl Queue {
    pub fn busy(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }
    pub fn new(db: Arc<Store>, script: PathBuf) -> Self {
        Self {
            db,
            script,
            running: AtomicBool::new(false),
            changes: Mutex::new(()),
        }
    }
    pub fn list(&self) -> Result<V> {
        let mut jobs = self.db.list("job:")?;
        for j in &mut jobs {
            // UI requests a frame on demand. Don't send every old base64 image every poll.
            if let Some(record) = j.as_object_mut() {
                record.remove("preview");
            }
        }
        Ok(json!(jobs))
    }
    pub fn enqueue(&self, link: &mut Link, mut p: V) -> Result<V> {
        let frames = check_settings(&p)?;
        let id = new_id();
        let (jobs,folder)=self.db.output_paths(&link.id,s(&p,"folder"))?;
        let root=jobs.join(&id);
        ensure!(folder.is_absolute(), "Choose an absolute folder");
        fs::create_dir_all(&folder).context("Choose a writable output directory")?;
        let path = folder.join(if p["format"] == "png" {
            s(&p, "name").into()
        } else {
            format!("{}.{}", s(&p, "name"), s(&p, "format"))
        });
        ensure!(
            !path.exists()
                && !self
                    .db
                    .list("job:")?
                    .iter()
                    .any(|j| s(j, "path").eq_ignore_ascii_case(&path.to_string_lossy())),
            "Output already exists or is reserved. Use a new version name."
        );
        let probe = folder.join(format!(".probe-{id}"));
        File::create_new(&probe)
            .context("Output directory is not writable. Choose a different folder.")?;
        fs::remove_file(probe)?;
        fs::create_dir_all(root.parent().unwrap())?;
        fs::create_dir(&root)?;
        let mut draft = Draft {
            root: &root,
            db: &self.db,
            id: &id,
            registered: false,
        };
        fs::create_dir(root.join("frames"))?;
        let snapshot=fs::metadata(self.db.project_dir(&link.id)?.join("main.blend"))?.len();
        storage::check_budget(&self.db,&root,&folder,&p,frames.len() as u64,"",snapshot)?;
        let state = link.rpc("state", json!({}))?;
        if p["version"].is_number() {
            ensure!(p["version"] == state["version"], "Stale render settings");
        }
        ensure!(
            !s(&state, "camera").is_empty()
                && p["camera"] == state["camera"]
                && !s(&state, "cameraId").is_empty()
                && (p["cameraId"].is_null() || p["cameraId"] == state["cameraId"]),
            "Select a unique active camera and review the live preview."
        );
        p["cameraId"] = state["cameraId"].clone();
        let risks = state["renderRisks"]
            .as_array()
            .context("Refresh Blender connection before rendering")?;
        ensure!(risks.is_empty() || p["acceptedRisks"]==state["renderRisks"],
            "This scene needs confirmation of single-camera 8-bit output. Review the warnings or use Blender.");
        p["acceptedRisks"] = state["renderRisks"].clone();
        let file = root.join("input.blend");
        let dep = link.rpc("snapshot", json!({"path":file,"camera":p["camera"],"cameraId":p["cameraId"],"version":state["version"]}))?;
        ensure!(
            dep["cameraId"] == p["cameraId"] && dep["renderRisks"] == p["acceptedRisks"],
            "Scene changed before snapshot. Review again."
        );
        let external = dep["dependencies"]
            .as_array()
            .context("Unknown dependencies")?;
        ensure!(
            external.is_empty(),
            "External dependencies cannot be frozen. Resolve missing files and pack resources in Blender before queueing."
        );
        let job = json!({"id":id,"project":link.id,"name":p["name"],"state":"queued","completed":0,"total":frames.len(),"path":path,"settings":p,"root":root,"blender":link.exe,"sha256":hash_file(&file)?,"version":state["version"],"dependencies":external,"integrity":1});
        fs::write(root.join("manifest.json"), serde_json::to_vec_pretty(&job)?)?;
        self.db.set(&key(&id), &job)?;
        draft.registered = true;
        Ok(job)
    }
    pub fn control(self: &Arc<Self>, args: V) -> Result<V> {
        let _guard = self.changes.lock().unwrap();
        let k = key(s(&args, "id"));
        let mut j = self.db.get(&k)?;
        ensure!(!j.is_null(), "Unknown job");
        let root = PathBuf::from(s(&j, "root"));
        let path = PathBuf::from(s(&j, "path"));
        let active = matches!(s(&j, "state"), "rendering" | "encoding" | "pausing");
        match s(&args, "command") {
            "start" | "retryAs" => {
                ensure!(!active && j["state"] != "done", "Job cannot start");
                if args["command"] == "retryAs" {
                    let suffix = if j["settings"]["format"] == "png" {
                        String::new()
                    } else {
                        format!(".{}", s(&j["settings"], "format"))
                    };
                    let name = format!("Render-{}", new_id());
                    let new_path = path.with_file_name(format!("{name}{suffix}"));
                    ensure!(!new_path.try_exists()?, "Choose a new name");
                    j["path"] = json!(new_path);
                    j["name"] = json!(name);
                } else if path.try_exists()? {
                    integrity::adopt(&mut j)
                        .context("Existing output preserved. Retry with a new name.")?;
                    self.db.set(&k, &j)?;
                    return Ok(json!({}));
                }
                let output=path.parent().context("Missing output directory")?;
                if !output.try_exists()? {
                    // RC2 omitted empty directories. Only restore the default
                    // reservation of the verified UUID working copy.
                    let home=self.db.verify_dir(s(&j,"project"))?;
                    ensure!(home.join("output")==output,"Reconnect the output directory");
                    fs::create_dir(output)?;
                }
                storage::check_budget(&self.db,&root,output,
                    &j["settings"],j["total"].as_u64().context("Missing frame count")?,s(&j,"id"),0)?;
                ensure!(
                    !self.running.swap(true, Ordering::SeqCst),
                    "Another job is running"
                );
                let _ = fs::remove_file(root.join("stop"));
                j["state"] = json!("rendering");
                j["publication"] = V::Null;
                j["cancel"] = V::Null;
                j["error"] = V::Null;
                j["elapsedMs"] = V::Null;
                if let Err(e) = self.db.set(&k, &j) {
                    self.running.store(false, Ordering::SeqCst);
                    return Err(e);
                }
                let q = self.clone();
                std::thread::spawn(move || {
                    let started = std::time::Instant::now();
                    let result = q.run(&k, &j);
                    let _guard = q.changes.lock().unwrap();
                    if let Ok(mut cur) = q.db.get(&k) {
                        // A completed job may already have been removed from the queue.
                        if cur.is_null() {
                            q.running.store(false, Ordering::SeqCst);
                            return;
                        }
                        if let Err(e) = result {
                            cur["error"] = json!(format!("{e:#}"));
                            cur["state"] = json!("error");
                        } else if cur["state"] == "pausing" {
                            cur["state"] = json!(if cur["cancel"] == true {
                                "cancelled"
                            } else {
                                "paused"
                            });
                        }
                        if cur["state"] != "done" {
                            cur["elapsedMs"] = json!(started.elapsed().as_millis() as u64);
                            cur["cancel"] = V::Null;
                            let _ = q.db.set(&k, &cur);
                        }
                    }
                    q.running.store(false, Ordering::SeqCst);
                });
            }
            cmd @ ("pause" | "cancel") => {
                ensure!(
                    j["state"] != "encoding" && j["state"] != "done",
                    "Encoding or finished"
                );
                j["cancel"] = json!(cmd == "cancel");
                j["state"] = json!(if active {
                    "pausing"
                } else if cmd == "pause" {
                    "paused"
                } else {
                    "cancelled"
                });
                self.db.set(&k, &j)?;
                if active {
                    fs::write(root.join("stop"), [])?;
                }
            }
            "remove" => {
                ensure!(!active, "Stop the job first");
                self.db.remove_job(&k,&j)?;
            }
            "play" | "folder" => {
                let dir = path.parent().context("Invalid folder")?;
                if args["command"] == "play" && path.is_file() && j["state"] == "done" {
                    ensure!(
                        matches!(
                            path.extension().and_then(|v| v.to_str()),
                            Some("mp4" | "mov")
                        ),
                        "Not playable"
                    );
                    command("explorer.exe").arg(path).spawn()?;
                } else {
                    command("explorer.exe")
                        .arg(if path.is_dir() { &path } else { dir })
                        .spawn()?;
                }
            }
            _ => bail!("Unknown job command"),
        }
        Ok(json!({}))
    }
    fn update(&self, k: &str, count: usize, state: &str) -> Result<bool> {
        let _guard = self.changes.lock().unwrap();
        let mut j = self.db.get(k)?;
        let stopped = j["state"] == "pausing";
        j["completed"] = json!(count);
        if !stopped {
            j["state"] = json!(state);
        }
        self.db.set(k, &j)?;
        Ok(stopped)
    }
    fn run(&self, k: &str, j: &V) -> Result<()> {
        let started = std::time::Instant::now();
        let root = PathBuf::from(s(j, "root"));
        let path = PathBuf::from(s(j, "path"));
        let input = root.join("input.blend");
        let settings = &j["settings"];
        let frames = check_settings(settings)?;
        ensure!(hash_file(&input)? == j["sha256"], "Snapshot changed");
        let files = Frames::new(j)?;
        let mut pending: std::collections::BTreeSet<_> = frames
            .iter()
            .filter(|&&f| files.check(f, true).is_err())
            .copied()
            .collect();
        let mut count = frames.len() - pending.len();
        if self.update(k, count, "rendering")? {
            return Ok(());
        }
        let plan = serde_json::to_vec(&json!({"settings":settings,"pending":pending}))?;
        fs::write(root.join("plan.json"), &plan)?;
        if !pending.is_empty() {
            // A worker left alive by an interrupted parent cannot write into a later attempt.
            let stage = root.join(new_id());
            fs::create_dir(&stage)?;
            fs::write(stage.join("plan.json"), &plan)?;
            let mut cmd = command(s(j, "blender"));
            let log = File::options()
                .append(true)
                .create(true)
                .open(root.join("render.log"))?;
            let mut child = cmd
                .args(["-b", "--factory-startup", "--disable-autoexec"])
                .arg(&input)
                .args(["--python-exit-code", "8", "--python"])
                .arg(&self.script)
                .arg("--")
                .arg(&stage)
                .current_dir(&root)
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()?;
            let mut log = log;
            for line in BufReader::new(child.stdout.take().unwrap())
                .lines()
                .map_while(Result::ok)
            {
                use std::io::Write;
                if let Some(n) = line
                    .strip_prefix("WB_FRAME ")
                    .and_then(|x| x.parse::<i64>().ok())
                {
                    if pending.remove(&n) {
                        if let Err(e) = files
                            .complete(&stage, n)
                            .and_then(|_| self.update(k, count + 1, "rendering"))
                        {
                            // Only our own isolated child. Don't leave it consuming resources if
                            // the frame commit or SQLite write failed partway through a job.
                            let _ = child.kill();
                            let _ = child.wait();
                            return Err(e);
                        }
                        let _ = writeln!(log, "WB_FRAME {n}");
                        count += 1;
                    }
                }
            }
            ensure!(
                child.wait()?.success(),
                "Blender failed to render. Check the engine, device and memory. For a legacy scene with compositing, sequencer, camera markers or high bit depth, review and requeue in the new version."
            );
            let _ = fs::remove_file(stage.join("plan.json"));
            let _ = fs::remove_dir(stage);
        }
        if self.update(k, count, "encoding")? {
            return Ok(());
        }
        ensure!(
            count == frames.len(),
            "Missing or invalid frames: {count}/{}",
            frames.len()
        );
        ensure!(
            hash_file(&input)? == j["sha256"],
            "Snapshot changed while rendering"
        );
        let tmp = path.with_file_name(format!("{}.part.{}", new_id(), s(settings, "format")));
        if settings["format"] == "png" {
            fs::create_dir(&tmp)?;
            for &f in &frames {
                let src = files.png(f);
                fs::copy(&src, tmp.join(src.file_name().unwrap()))?;
            }
        } else {
            for &frame in &frames {
                files.check(frame, false)?;
            }
            let rate = settings["fps"].to_string();
            let ff = command(find("ffmpeg.exe").context("FFmpeg missing")?)
                .args([
                    "-nostdin",
                    "-n",
                    "-v",
                    "error",
                    "-framerate",
                    &rate,
                    "-start_number",
                    &frames[0].to_string(),
                    "-i",
                ])
                .arg(root.join("frames").join("%06d.png"))
                .args([
                    "-frames:v",
                    &frames.len().to_string(),
                    "-c:v",
                    "libx264",
                    "-crf",
                    "17",
                    "-pix_fmt",
                    "yuv420p",
                    "-movflags",
                    "+faststart",
                ])
                .arg(&tmp)
                .output()?;
            ensure!(
                ff.status.success(),
                "FFmpeg H.264 encoding failed ({}). Check available space and libx264. Valid frames are retained.",
                ff.status
            );
        }
        integrity::commit(&self.db, k, &tmp, &frames, started)
    }
}

#[cfg(test)]
mod r10;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Requires the original Workbench sample delivery test"]
    fn repair_exactly_three() -> Result<()> {
        let base = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../tmp")
            .canonicalize()?;
        let source = PathBuf::from(fs::read_to_string(base.join("last-render.txt"))?);
        let target = std::env::current_exe()?
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .to_path_buf();
        let app = App::new(source.parent().unwrap().join(new_id()), target)?;
        let mut summary = vec![];
        let project = fs::read_dir(source.join("projects"))?
            .next()
            .unwrap()?
            .path();
        let mut repaired = false;
        for entry in fs::read_dir(project.join("jobs"))? {
            let from = entry?.path();
            let mut job: V = serde_json::from_slice(&fs::read(from.join("manifest.json"))?)?;
            if job["settings"]["format"] != "mp4" {
                continue;
            }
            let file = PathBuf::from(s(&job, "path"));
            verify_file(&file, &job["settings"])?;
            let out = app.db.root.join(new_id());
            fs::create_dir_all(out.join("frames"))?;
            let truncated = out.join("truncated.mp4");
            let bytes = fs::read(&file)?;
            fs::write(&truncated, &bytes[..bytes.len() / 2])?;
            ensure!(
                verify_file(&truncated, &job["settings"]).is_err(),
                "Truncated file passed"
            );
            summary.push(json!({"settings":job["settings"],"videoSha256":hash_file(&file)?,"snapshot":job["sha256"],"truncatedRejected":true}));
            if job["settings"]["width"] != 1920 {
                continue;
            }
            let src = from.join("frames");
            let dest = out.join("frames");
            fs::copy(from.join("input.blend"), out.join("input.blend"))?;
            let mut hashes = vec![];
            for i in 1..=120 {
                let f = format!("{i:06}.png");
                fs::copy(src.join(&f), dest.join(&f))?;
                let sidecar = format!("{i:06}.json");
                fs::copy(src.join(&sidecar), dest.join(&sidecar))?;
                hashes.push(hash_file(&src.join(f))?);
            }
            fs::remove_file(dest.join("000033.png"))?;
            fs::write(dest.join("000060.png"), b"broken")?;
            image::RgbImage::new(80, 45).save(dest.join("000090.png"))?;
            job["root"] = json!(out);
            job["path"] = json!(out.join("rebuilt.mp4"));
            job["state"] = json!("rendering");
            let k = key(s(&job, "id"));
            app.db.set(&k, &job)?;
            app.queue.run(&k, &job)?;
            let plan: V = serde_json::from_slice(&fs::read(out.join("plan.json"))?)?;
            ensure!(
                plan["pending"] == json!([33, 60, 90]),
                "Unexpected repair plan"
            );
            let mut unchanged = 0;
            for i in 1..=120 {
                if ![33, 60, 90].contains(&i) {
                    ensure!(
                        hashes[i - 1] == hash_file(&dest.join(format!("{i:06}.png")))?,
                        "Valid frame replaced"
                    );
                    unchanged += 1;
                }
            }
            let retry = out.join("retry.mp4");
            job["path"] = json!(retry);
            app.db.set(&k, &job)?;
            app.queue.run(&k, &job)?;
            let again: V = serde_json::from_slice(&fs::read(out.join("plan.json"))?)?;
            ensure!(
                again["pending"] == json!([]),
                "Encode retry rendered frames"
            );
            summary.push(json!({"repaired":plan["pending"],"otherHashesUnchanged":unchanged,"encodeOnlyRetry":again["pending"]}));
            repaired = true;
        }
        ensure!(repaired && summary.len() == 3, "Missing delivery evidence");
        fs::write(
            base.parent()
                .unwrap()
                .join("docs/dev/evidence/R10-repair.json"),
            serde_json::to_vec_pretty(&summary)?,
        )?;
        Ok(())
    }
}
