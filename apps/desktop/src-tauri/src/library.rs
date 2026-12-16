//! Local library maintenance. Limit cleanup to replaceable viewport data.
use super::*;
use std::io::Write;
fn safe_directory(dir: &Path) -> Result<bool> {
    use std::os::windows::fs::MetadataExt;
    let meta = fs::symlink_metadata(dir)?;
    Ok(meta.is_dir() && meta.file_attributes() & 0x400 == 0)
}
fn folders(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut items = Vec::new();
    if dir.exists() && safe_directory(dir)? {
        for e in fs::read_dir(dir)? {
            let p = e?.path();
            if safe_directory(&p)?
                && p.file_name()
                    .is_some_and(|f| uuid::Uuid::parse_str(&f.to_string_lossy()).is_ok())
            {
                items.push(p)
            }
        }
    }
    Ok(items)
}
impl App {
    pub fn diag(&self) -> Result<V> {
        let db = &self.db;
        let link = self.link.lock().unwrap();
        let mut stats = std::collections::BTreeMap::new();
        for j in db.list("job:")? {
            let state = s(&j, "state");
            if matches!(
                state,
                "queued"
                    | "paused"
                    | "cancelled"
                    | "done"
                    | "rendering"
                    | "encoding"
                    | "error"
                    | "pausing"
            ) {
                *stats.entry(state.to_string()).or_insert(0usize) += 1;
            }
        }
        Ok(
            json!({"app":env!("CARGO_PKG_VERSION"),"os":std::env::consts::OS,"arch":std::env::consts::ARCH,
 "blenderConnected":link.is_some(),"unverifiedWrite":link.as_ref().is_some_and(|l|l.uncertain),
 "ffmpeg":native::find("ffmpeg.exe").is_some(),"ffprobe":native::find("ffprobe.exe").is_some(),
 "projects":db.list("project:")?.len(),"jobs":stats}),
        )
    }
    pub fn export_diag(&self, a: &V) -> Result<V> {
        let path = Path::new(s(a, "path"));
        ensure!(
            path.is_absolute()
                && path
                    .extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case("json"))
                && !s(a, "path").starts_with(r"\\"),
            "Use a new local JSON file"
        );
        let data = self.diag()?;
        let mut out = File::create_new(path)?;
        out.write_all(&serde_json::to_vec_pretty(&data)?)?;
        out.sync_all()?;
        Ok(data)
    }
    pub fn cache(&self, approval: Option<&V>) -> Result<V> {
        let sessions = self.frames.read().unwrap();
        let mut targets = vec![];
        let mut bytes = 0;
        for project in self.db.projects()? {
            if !safe_directory(&project).unwrap_or(false){continue;}
            for dir in folders(&project.join("sessions"))? {
                if sessions.as_ref() == Some(&dir) {
                    continue;
                }
                for name in ["camera.rgba", "scene.rgba"] {
                    let file = dir.join(name);
                    if let Ok(meta) = fs::symlink_metadata(&file) {
                        if meta.is_file() && !meta.is_symlink() {
                            bytes += meta.len();
                            targets.push(file);
                        }
                    }
                }
            }
        }
        let mut info = json!({"files":targets.len(),"bytes":bytes});
        self.db.storage_totals(&mut info)?;
        if let Some(a) = approval {
            ensure!(
                info["files"] == a["files"] && info["bytes"] == a["bytes"],
                "Cache changed. Review again."
            );
            for file in targets {
                fs::remove_file(file)?;
            }
        }
        Ok(info)
    }
    pub fn relocate(&self, id: &str, folder: &Path) -> Result<V> {
        uuid::Uuid::parse_str(id)?;
        let g = self.link.lock().unwrap();
        ensure!(
            g.as_ref().is_none_or(|l| l.id != id) && !self.queue.busy(),
            "Close this project and finish rendering before relocation"
        );
        let db = &self.db;
        let p = db.project(id)?;
        let home = db.project_dir(id)?;
        ensure!(
            !home.exists() && folder.is_absolute() && safe_directory(folder)?,
            "Choose the moved project directory. Never replace an existing library folder."
        );
        let src = folder.join("main.blend");
        ensure!(
            p["sha256"].is_string() && hash_file(&src)? == p["sha256"],
            "Project fingerprint mismatch. Import the .blend as a separate copy."
        );
        let tmp = home.with_file_name(format!("restore-{}", new_id()));
        fs::create_dir(&tmp)?;
        // Rebuild paths only in an isolated staging tree. Never execute or follow links.
        fn copy_dir(root: &Path, to: &Path, depth: u8) -> Result<()> {
            ensure!(
                depth < 16 && safe_directory(root)?,
                "Cannot relocate linked directory"
            );
            fs::create_dir_all(to)?;
            for item in fs::read_dir(root)? {
                let item = item?;
                let path = item.path();
                let target = to.join(item.file_name());
                if depth == 0
                    && !matches!(
                        item.file_name().to_str(),
                        Some("assets" | "main.blend" | "recovery" | "output" | "jobs" | "Codex" | ".workbench-project.json")
                    )
                {
                    continue;
                }
                let ty = item.file_type()?;
                ensure!(!ty.is_symlink(), "Unexpected linked resource");
                if ty.is_dir() {
                    copy_dir(&path, &target, depth + 1)?;
                } else if ty.is_file() {
                    std::io::copy(&mut File::open(path)?, &mut File::create_new(&target)?)?;
                }
            }
            Ok(())
        }
        copy_dir(folder, &tmp, 0)?;
        ensure!(
            hash_file(&tmp.join("main.blend"))? == p["sha256"],
            "Input changed while copying"
        );
        let assets = tmp.join("assets");
        if assets.is_dir() {
            for entry in fs::read_dir(assets)? {
                let file = entry?.path();
                ensure!(
                    file.file_stem()
                        .is_some_and(|s| s.to_str() == hash_file(&file).ok().as_deref()),
                    "Invalid asset fingerprint"
                );
            }
        }
        for j in db.list("job:")?.iter().filter(|v| v["project"] == id) {
            let root=Path::new(s(j,"root"));
            let dir = match root.strip_prefix(&home) {
                Ok(relative)=>tmp.join(relative),
                Err(_)=>root.to_path_buf(),
            };
            ensure!(
                hash_file(&dir.join("input.blend"))? == j["sha256"],
                "A queued snapshot is missing or changed"
            );
        }
        if p["storageVersion"]==1 {storage::project_marker(&tmp,id)?;}
        fs::rename(tmp, home)?;
        Ok(json!({}))
    }
}
