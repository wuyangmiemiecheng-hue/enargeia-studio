//! Native storage boundary. The durable project identity is the UUID, not a title
//! or a drive letter. Only the native host resolves project and output locations.
use super::*;
use std::collections::BTreeMap;
use std::os::windows::fs::MetadataExt;
use std::sync::atomic::{AtomicBool, Ordering};
use windows::{
    core::{HSTRING, PCWSTR},
    Win32::Storage::FileSystem::*,
};
mod migration;
#[cfg(test)]
mod tests;

const PROFILE_FILE: &str = "library-v1.json";
const MARKER: &str = ".workbench-project.json";
const MARGIN: u64 = 20_000_000;

pub(super) struct Gate {
    pub profile: PathBuf,
    pub detached: AtomicBool,
    _profile_lock: File,
    pending: Mutex<Option<(String, V)>>,
}

impl Gate {
    pub fn open(profile: PathBuf) -> Result<(Self, Store)> {
        fs::create_dir_all(&profile)?;
        let lock = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(profile.join("profile.lock"))?;
        lock.try_lock()
            .context("Another Enargeia instance is using this profile")?;
        let route = profile.join(PROFILE_FILE);
        let db = if route.try_exists()? {
            let info: V = serde_json::from_slice(&fs::read(&route)?)?;
            let path = PathBuf::from(s(&info, "path"));
            ensure!(
                path.join("index.sqlite3").is_file() && regular(&path)?,
                "资料库离线。请接回原磁盘并重试。Library offline. Reconnect the original drive. {}",
                path.display()
            );
            let db = Store::existing(path)?;
            ensure!(
                db.get("library-id")? == info["id"] && info["id"].is_string(),
                "Library identity mismatch"
            );
            db
        } else {
            Store::new(profile.clone())?
        };
        Ok((
            Self {
                profile,
                pending: Mutex::new(None),
                detached: AtomicBool::new(false),
                _profile_lock: lock,
            },
            db,
        ))
    }
    pub fn test_run(&self) -> Option<&str> {
        self.profile
            .parent()
            .filter(|p| p.ends_with("TestRuns"))
            .and_then(|_| self.profile.file_name())
            .and_then(|v| v.to_str())
    }
    pub fn writable(&self) -> Result<()> {
        ensure!(
            !self.detached.load(Ordering::Acquire),
            "资料库已迁移，请重启。Library moved. Restart before editing."
        );
        Ok(())
    }
}

fn regular(path: &Path) -> Result<bool> {
    Ok(fs::symlink_metadata(path)?.file_attributes() & 0x400 == 0)
}

pub(crate) fn legal_name(name: &str) -> bool {
    let base = name
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end()
        .to_uppercase();
    !name.is_empty()
        && name == name.trim()
        && !name.ends_with('.')
        && name.encode_utf16().count() <= 255
        && !name
            .chars()
            .any(|c| c.is_control() || r#"<>:"/\|?*"#.contains(c))
        && !matches!(
            base.as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
        )
        && !["COM", "LPT"].iter().any(|prefix| {
            base.strip_prefix(prefix)
                .is_some_and(|v| v.chars().count() == 1 && "123456789¹²³".contains(v))
        })
}

fn local(path: &Path) -> Result<()> {
    use std::path::{Component, Prefix};
    ensure!(
        path.is_absolute()
            && matches!(path.components().next(),Some(Component::Prefix(p)) if matches!(p.kind(),Prefix::Disk(_))),
        "请选择本地磁盘的完整路径。Choose an absolute local drive path"
    );
    let raw = path.to_str().context("Invalid Windows path")?;
    ensure!(
        raw.split(['\\', '/'])
            .skip(1)
            .all(|v| v.is_empty() || legal_name(v)),
        "路径包含无效或保留名称。Invalid or reserved directory name"
    );
    Ok(())
}

// Leave headroom for non-long-path-aware Blender snapshot writers,
// temporary files and the SQLite WAL. UTF-16 length matches Windows.
fn working_root(dir: &Path) -> Result<()> {
    ensure!(dir.to_string_lossy().encode_utf16().count()<=190,
        "目录太长。请选择较短的父目录（含盘符不超过 153 个 UTF-16 单元）。Choose a shorter parent folder (max 153 UTF-16 units).");
    Ok(())
}

struct Volume {
    id: Vec<u16>,
    free: u64,
    total: u64,
}
fn volume(dir: &Path) -> Result<Volume> {
    local(dir)?;
    let path = HSTRING::from(dir.as_os_str());
    let mut mount = vec![0u16; 32768];
    let mut id = vec![0u16; 64];
    let (mut free, mut total) = (0, 0);
    // Resolve the actual volume rather than assuming two separate folder
    // choices reserve space on two different disks.
    unsafe {
        GetVolumePathNameW(&path, &mut mount)?;
        ensure!(
            matches!(GetDriveTypeW(PCWSTR(mount.as_ptr())), 2 | 3 | 6),
            "Use a local writable drive"
        );
        GetVolumeNameForVolumeMountPointW(PCWSTR(mount.as_ptr()), &mut id)?;
        GetDiskFreeSpaceExW(&path, Some(&mut free), Some(&mut total), None)?;
    }
    Ok(Volume { id, free, total })
}

fn writable(dir: &Path) -> Result<Volume> {
    local(dir)?;
    ensure!(
        dir.is_dir() && regular(dir)?,
        "文件夹离线、不存在或为链接。Select an existing local directory without links"
    );
    let v = volume(dir)?;
    let probe = dir.join(format!(".wb-write-{}", new_id()));
    File::create_new(&probe).context("目录不可写。Cannot write to folder")?;
    fs::remove_file(probe)?;
    Ok(v)
}
fn reserve(budget: &mut BTreeMap<Vec<u16>, u64>, vol: Volume, bytes: u64) -> Result<()> {
    let need = budget.entry(vol.id).or_default();
    *need = need.checked_add(bytes).context("Size overflow")?;
    ensure!(
        vol.free > need.saturating_add(MARGIN),
        "Insufficient space on the selected volume. 同卷预计需要 {} MiB，剩余 {} MiB",
        need.saturating_add(MARGIN) >> 20,
        vol.free >> 20
    );
    Ok(())
}

fn estimate(settings: &V, count: u64) -> Result<(u64, u64)> {
    let raw = settings["width"]
        .as_u64()
        .and_then(|w| w.checked_mul(settings["height"].as_u64()?))
        .and_then(|x| x.checked_mul(4))
        .and_then(|x| x.checked_mul(count))
        .context("Invalid render size")?;
    Ok((
        raw,
        if settings["format"] == "png" {
            raw
        } else {
            raw / 12
        },
    ))
}

pub(crate) fn check_budget(
    db: &Store,
    root: &Path,
    output: &Path,
    p: &V,
    count: u64,
    exclude: &str,
    snapshot: u64,
) -> Result<()> {
    let (raw, delivery) = estimate(p, count)?;
    let mut budget = BTreeMap::new();
    reserve(&mut budget, volume(root)?, raw.saturating_add(snapshot))?;
    reserve(&mut budget, volume(output)?, delivery)?;
    // Queued and currently active work shares the same storage budget.
    for job in db.list("job:")? {
        if s(&job, "id") == exclude
            || !matches!(
                s(&job, "state"),
                "queued" | "rendering" | "encoding" | "pausing"
            )
        {
            continue;
        }
        let remaining = job["total"].as_u64().unwrap_or_default();
        let (raw, out) = estimate(&job["settings"], remaining)?;
        for (path, amount) in [
            (Path::new(s(&job, "root")), raw),
            (
                Path::new(s(&job, "path"))
                    .parent()
                    .context("Missing output folder")?,
                out,
            ),
        ] {
            if let Ok(v) = volume(path) {
                if budget.contains_key(&v.id) {
                    reserve(&mut budget, v, amount)?;
                }
            }
        }
    }
    Ok(())
}

fn bytes(dir: &Path) -> u64 {
    if !dir.is_dir() || !regular(dir).unwrap_or(false) {
        return 0;
    }
    let mut total = 0u64;
    let mut walk = vec![dir.to_owned()];
    while let Some(next) = walk.pop() {
        let Ok(list) = fs::read_dir(next) else {
            continue;
        };
        for entry in list.flatten() {
            let Ok(meta) = entry.metadata() else { continue };
            if meta.file_attributes() & 0x400 != 0 {
                continue;
            }
            if meta.is_dir() {
                walk.push(entry.path())
            } else {
                total = total.saturating_add(meta.len())
            }
        }
    }
    total
}

fn describe(path: &Path, used: u64, custom: bool) -> V {
    let disk = path
        .ancestors()
        .find(|p| p.is_dir())
        .and_then(|p| volume(p).ok());
    json!({"path":path,"free":disk.as_ref().map_or(0,|v|v.free),"total":disk.as_ref().map_or(0,|v|v.total),
         "online":disk.is_some() && (!custom || path.is_dir()),"bytes":used,"custom":custom})
}

pub(crate) fn project_marker(dir: &Path, id: &str) -> Result<()> {
    let file = dir.join(MARKER);
    if file.try_exists()? {
        ensure!(
            regular(&file)?
                && serde_json::from_slice::<V>(&fs::read(&file)?)? == json!({"version":1,"id":id}),
            "Project identity mismatch"
        );
    } else {
        use std::io::Write;
        let mut f = File::create_new(file)?;
        f.write_all(&serde_json::to_vec(&json!({"version":1,"id":id}))?)?;
        f.sync_all()?;
    }
    Ok(())
}

fn from_item(row: &V) -> Result<PathBuf> {
    let id = s(row, "id");
    uuid::Uuid::parse_str(id)?;
    let path = Path::new(s(row, "path"));
    let dir = path.parent().context("Missing project path")?;
    local(dir)?;
    ensure!(
        dir.file_name().and_then(|x| x.to_str()) == Some(id) && dir.join("main.blend") == path,
        "Project path mismatch"
    );
    Ok(dir.to_owned())
}

impl Store {
    pub fn project_dir(&self, id: &str) -> Result<PathBuf> {
        uuid::Uuid::parse_str(id)?;
        let item = self.get(&format!("project:{id}"))?;
        if item["path"].is_null() && (self.get("scratch")? == id || item["id"] == id) {
            return Ok(self.root.join("projects").join(id));
        }
        ensure!(item["id"] == id, "Unknown project");
        from_item(&item)
    }
    pub fn verify_dir(&self, id: &str) -> Result<PathBuf> {
        let dir = self.project_dir(id)?;
        let main = dir.join("main.blend");
        ensure!(
            main.is_file() && regular(&dir)? && regular(&main)?,
            "Project missing or offline. Reconnect the disk or locate the project."
        );
        let row = self.get(&format!("project:{id}"))?;
        if row["storageVersion"] == 1 {
            ensure!(
                dir.join(MARKER).is_file(),
                "Project marker missing. Restore the original folder."
            );
            project_marker(&dir, id)?;
        }
        Ok(dir)
    }
    fn defaults(&self) -> Result<V> {
        let v = self.get("storage-defaults")?;
        Ok(json!({"projects":s(&v,"projects"),"render":s(&v,"render"),"output":s(&v,"output")}))
    }
    pub fn set_defaults(&self, a: &V) -> Result<V> {
        let mut current = self.defaults()?;
        for key in ["projects", "render", "output"] {
            if let Some(path) = a.get(key) {
                let p = path.as_str().context("Invalid folder")?;
                if !p.is_empty() {
                    writable(Path::new(p))?;
                    working_root(&Path::new(p).join(new_id()))?;
                }
                current[key] = json!(p);
            }
        }
        self.set("storage-defaults", &current)?;
        Ok(current)
    }
    fn default_projects(&self, defaults: &V) -> PathBuf {
        if s(defaults, "projects").is_empty() {
            self.root.join("projects")
        } else {
            PathBuf::from(s(defaults, "projects"))
        }
    }
    pub fn output_paths(&self, id: &str, requested: &str) -> Result<(PathBuf, PathBuf)> {
        let dirs = self.defaults()?;
        let home = self.verify_dir(id)?;
        let render = if s(&dirs, "render").is_empty() {
            home.join("jobs")
        } else {
            let root = Path::new(s(&dirs, "render"));
            writable(root)?;
            root.join(id).join("jobs")
        };
        let output = if !requested.is_empty() {
            PathBuf::from(requested)
        } else if !s(&dirs, "output").is_empty() {
            let root = Path::new(s(&dirs, "output"));
            writable(root)?;
            root.join(id).join("output")
        } else {
            home.join("output")
        };
        local(&output)?;
        Ok((render, output))
    }
    pub fn new_location(&self, a: &V) -> Result<(String, PathBuf, u64)> {
        let id = if let Some(raw) = a.get("projectId").and_then(V::as_str) {
            let parsed = uuid::Uuid::parse_str(raw)?;
            ensure!(parsed.to_string() == raw, "Invalid ID");
            raw.to_owned()
        } else {
            new_id()
        };
        ensure!(
            self.get(&format!("project:{id}"))?.is_null()
                && self.get(&format!("unlisted:{id}"))?.is_null()
                && self.get("scratch")? != id,
            "Project ID is in use"
        );
        if !s(a, "name").is_empty() {
            ensure!(
                legal_name(s(a, "name")),
                "项目名包含无效或保留名称。Invalid or reserved project name"
            );
        }
        let defaults = self.defaults()?;
        let parent = if s(a, "parent").is_empty() {
            self.default_projects(&defaults)
        } else {
            PathBuf::from(s(a, "parent"))
        };
        if parent == self.root.join("projects") {
            fs::create_dir_all(&parent)?;
        }
        let vol = writable(&parent)?;
        let dir = parent.join(&id);
        working_root(&dir)?;
        ensure!(!dir.try_exists()?, "Destination exists. No files replaced.");
        let input = fs::metadata(s(a, "path")).map_or(0, |m| m.len());
        reserve(
            &mut BTreeMap::new(),
            Volume {
                id: vol.id.clone(),
                free: vol.free,
                total: vol.total,
            },
            input.saturating_mul(2),
        )?;
        Ok((id, dir, vol.free))
    }
    pub fn project_preview(&self, a: &V) -> Result<V> {
        let (id, dir, free) = self.new_location(a)?;
        let duplicate = self
            .list("project:")?
            .iter()
            .any(|p| s(p, "name").eq_ignore_ascii_case(s(a, "name")));
        Ok(
            json!({"id":id,"path":dir.join("main.blend"),"parent":dir.parent(),"free":free,"duplicate":duplicate}),
        )
    }
    fn history_size(&self) -> u64 {
        ["index.sqlite3", "index.sqlite3-wal", "index.sqlite3-shm"]
            .into_iter()
            .map(|name| fs::metadata(self.root.join(name)).map_or(0, |v| v.len()))
            .sum()
    }
    pub fn projects(&self) -> Result<Vec<PathBuf>> {
        let mut list = vec![];
        for key in ["project:", "unlisted:"] {
            for p in self.list(key)? {
                if let Ok(dir) = from_item(&p) {
                    list.push(dir);
                }
            }
        }
        Ok(list)
    }
    pub fn storage_info(&self, id: &str) -> Result<V> {
        let defs = self.defaults()?;
        let parent = self.default_projects(&defs);
        let project = if id.is_empty() {
            PathBuf::new()
        } else {
            self.project_dir(id)?
        };
        let choose = |key: &str, suffix: &str| {
            let root = s(&defs, key);
            if id.is_empty() {
                return if root.is_empty() {
                    parent.clone()
                } else {
                    PathBuf::from(root)
                };
            }
            if root.is_empty() {
                project.join(suffix)
            } else {
                Path::new(root).join(id).join(suffix)
            }
        };
        let render = choose("render", "jobs");
        let output = choose("output", "output");
        let codex = if id.is_empty() {
            PathBuf::new()
        } else {
            self.codex_dir(id)?
        };
        let all = self
            .projects()?
            .into_iter()
            .filter(|p| p.parent() == Some(&parent))
            .map(|d| bytes(&d))
            .sum();
        let info = |key: &str, path: &Path| {
            let mut data = describe(path, if id.is_empty() { 0 } else { bytes(path) }, false);
            data["custom"] = json!(!s(&defs, key).is_empty());
            if data["custom"] == true && !Path::new(s(&defs, key)).is_dir() {
                data["online"] = json!(false);
            }
            data
        };
        Ok(json!({
            "defaults":defs,"projects":describe(&parent,all,!s(&defs,"projects").is_empty()),
            "project":describe(&project,bytes(&project),!id.is_empty()&&project.parent()!=Some(self.root.join("projects").as_path())),
            "library":describe(&self.root,self.history_size(),self.get("library-id")?.is_string()),
            "render":info("render",&render),"output":info("output",&output),"codex":describe(&codex,bytes(&codex),false)
        }))
    }
    pub fn codex_dir(&self, id: &str) -> Result<PathBuf> {
        let mut item = self.get(&format!("project:{id}"))?;
        let current = if item.is_null() && self.get("scratch")? != id {
            // Hidden projects still own bindings. Library verification must
            // resolve their pinned cwd without making the projects active.
            item = self.get(&format!("unlisted:{id}"))?;
            ensure!(item["id"] == id, "Missing project binding");
            from_item(&item)?
        } else {
            self.project_dir(id)?
        }
        .join("Codex");
        if let Some(path) = item["pinnedCodex"].as_str() {
            let pinned = Path::new(path);
            ensure!(
                pinned.ends_with(Path::new(id).join("Codex")),
                "Wrong Codex directory"
            );
            local(pinned)?;
            return Ok(pinned.to_owned());
        }
        if self.get("scratch")? == id {
            if let Some(dir) = self.get("scratchCodex")?.as_str() {
                return Ok(dir.into());
            }
        }
        Ok(current)
    }
    pub fn storage_totals(&self, info: &mut V) -> Result<()> {
        let mut project = 0u64;
        let mut work = 0u64;
        let mut output = 0u64;
        let mut recoverable = 0u64;
        let mut roots = std::collections::HashSet::new();
        let mut exports_in_projects = Vec::new();
        for dir in self.projects()? {
            exports_in_projects.push(dir.join("output"));
            let jobs = dir.join("jobs");
            let rendered = bytes(&jobs);
            let exports = bytes(&dir.join("output"));
            work += rendered;
            output += exports;
            project += bytes(&dir).saturating_sub(rendered + exports);
            roots.insert(jobs);
        }
        let mut counted = std::collections::HashSet::new();
        for j in self
            .list("job:")?
            .into_iter()
            .chain(self.list("retainedJob:")?)
        {
            let path = Path::new(s(&j, "root"));
            let count = bytes(path);
            if !matches!(s(&j, "state"), "done" | "cancelled" | "removed") {
                recoverable += count;
            }
            if !roots.contains(path.parent().unwrap_or(Path::new(""))) {
                work += count;
            }
            let rendered = Path::new(s(&j, "path"));
            if !rendered.as_os_str().is_empty()
                && !exports_in_projects
                    .iter()
                    .any(|dir| rendered.starts_with(dir))
                && counted.insert(rendered.to_owned())
                && regular(rendered).unwrap_or(false)
            {
                output += if rendered.is_dir() {
                    bytes(rendered)
                } else {
                    fs::metadata(rendered).map_or(0, |m| m.len())
                };
            }
        }
        info["projects"] = json!(project);
        info["recoverable"] = json!(recoverable);
        info["render"] = json!(work);
        info["output"] = json!(output);
        info["history"] = json!(self.history_size());
        Ok(())
    }
}
