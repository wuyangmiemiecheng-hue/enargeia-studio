//! Streaming local import. User names are display data only. Temporary files
//! are random names outside the flat asset directory and never executable.
use super::*;
use std::{
    os::windows::io::AsRawHandle,
    path::{Component, Prefix},
};
use windows::{
    core::HSTRING,
    Win32::{
        Foundation::HANDLE,
        Storage::FileSystem::{
            GetDiskFreeSpaceExW, GetDriveTypeW, GetFinalPathNameByHandleW,
            FILE_FLAG_OPEN_REPARSE_POINT, FILE_NAME_NORMALIZED,
        },
    },
};

const LOCAL: &str =
    "请选择本地普通文件或文件夹，不能包含链接。Select a local file or folder without links.";
const SPACE: &str = "空间不足，请释放空间后重试。Insufficient storage. Free space and retry.";
const ACCESS:&str="文件被占用或无法读取，请关闭占用它的程序后重试。Cannot read file. Close any program using it and retry.";

fn check_local(path: &Path) -> Result<()> {
    let mut components = path.components();
    ensure!(
        path.is_absolute()
            && matches!(components.next(),Some(Component::Prefix(p)) if matches!(p.kind(),Prefix::Disk(_)|Prefix::VerbatimDisk(_)))
            && matches!(components.next(), Some(Component::RootDir))
            && components.all(
                |c| matches!(c,Component::Normal(n) if n.to_str().is_some_and(storage::legal_name))
            ),
        "{LOCAL}"
    );
    let root = path.ancestors().last().context(LOCAL)?;
    let drive = unsafe { GetDriveTypeW(&HSTRING::from(root.as_os_str())) };
    ensure!(matches!(drive, 2 | 3 | 5 | 6), "{LOCAL}");
    for p in path.ancestors() {
        match fs::symlink_metadata(p) {
            Ok(m) => ensure!(m.file_attributes() & 0x400 == 0, "{LOCAL}"),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => (),
            Err(_) => bail!("{ACCESS}"),
        }
    }
    Ok(())
}

fn open_source(path: &Path) -> Result<File> {
    check_local(path)?;
    let file = File::options()
        .read(true)
        .share_mode(1)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT.0)
        .open(path)
        .context(ACCESS)?;
    let m = file.metadata()?;
    ensure!(m.file_attributes() & 0x400 == 0 && m.is_file(), "{LOCAL}");
    // Recheck the opened handle, not just the name inspected during traversal.
    let mut dest = vec![0_u16; 32768];
    let n = unsafe {
        GetFinalPathNameByHandleW(
            HANDLE(file.as_raw_handle()),
            &mut dest,
            FILE_NAME_NORMALIZED,
        )
    } as usize;
    ensure!(n > 0 && n < dest.len(), "{LOCAL}");
    let final_name = PathBuf::from(String::from_utf16(&dest[..n])?);
    check_local(path)?;
    ensure!(final_name == path.canonicalize()?, "{LOCAL}");
    Ok(file)
}

pub(super) fn asset_dir(db: &Store, project: &str) -> Result<PathBuf> {
    let home = db.project_dir(project)?;
    if db.get("scratch")? != project {
        db.verify_dir(project)?;
    }
    let dir = home.join("assets");
    check_local(&dir)?;
    Ok(dir)
}
pub(super) fn blob(dir: &Path, hash: &str) -> Result<PathBuf> {
    ensure!(
        hash.len() == 64 && hash.bytes().all(|c| c.is_ascii_hexdigit()),
        "{DENIED}"
    );
    Ok(dir.join(format!("{hash}.refdata")))
}
pub(super) fn load_blob(db: &Store, project: &str, item: &Member) -> Result<(PathBuf, File)> {
    let path = blob(&asset_dir(db, project)?, &item.hash)?;
    let file = open_source(&path).context(CHANGED)?;
    ensure!(file.metadata()?.len() == item.size, "{CHANGED}");
    Ok((path, file))
}

fn space(dir: &Path, size: u64) -> Result<()> {
    let mut free = 0;
    unsafe {
        GetDiskFreeSpaceExW(
            &HSTRING::from(dir.canonicalize()?.as_os_str()),
            Some(&mut free),
            None,
            None,
        )?;
    }
    ensure!(free > size.saturating_add(20_000_000), "{SPACE}");
    Ok(())
}

fn input_allowed(path: &Path) -> Result<()> {
    // Canonicalize before testing, including DOS short paths. These rules
    // describe the managed layout, not an extension allow-list for files.
    let path = path.canonicalize().context(ACCESS)?;
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .context(LOCAL)?
        .to_lowercase();
    let managed = name
        .strip_suffix(".refdata")
        .is_some_and(|hash| hash.len() == 64 && hash.bytes().all(|c| c.is_ascii_hexdigit()));
    let db = matches!(
        name.as_str(),
        "index.sqlite3"
            | "index.sqlite3-shm"
            | "index.sqlite3-wal"
            | "workbench.lock"
            | "profile.lock"
    ) && path
        .parent()
        .is_some_and(|p| p.join("workbench.lock").is_file() || p.join("profile.lock").is_file());
    ensure!(
        !managed
            && !db
            && !path.iter().any(|p| p
                .to_string_lossy()
                .to_ascii_lowercase()
                .starts_with(".import-")),
        "内部资料库文件不可引用。Select original files outside the managed library."
    );
    Ok(())
}
fn sensitive(name: &str, head: &[u8]) -> bool {
    if name.to_lowercase().split('/').any(|part| {
        matches!(
            part,
            ".env"
                | ".aws"
                | ".azure"
                | ".ssh"
                | ".gnupg"
                | ".git"
                | ".npmrc"
                | ".netrc"
                | ".codex"
                | "id_rsa"
                | "id_ed25519"
                | "id_dsa"
                | "id_ecdsa"
                | "auth.json"
                | "login data"
                | "cookies"
                | "wallet.dat"
        ) || part.starts_with(".env.")
            || part.ends_with(".env")
            || [
                ".sqlite",
                ".sqlite3",
                ".db",
                ".p12",
                ".pfx",
                ".key",
                ".pem",
                ".kdbx",
                ".rdp",
                ".keystore",
                ".ovpn",
                ".lnk",
                ".url",
            ]
            .iter()
            .any(|s| part.ends_with(s))
            || [
                "password",
                "secret",
                "credential",
                "token",
                "passwd",
                "api_key",
                "apikey",
                "私钥",
                "密码",
                "密钥",
            ]
            .iter()
            .any(|key| part.contains(key))
    }) {
        return true;
    }
    let data = String::from_utf8_lossy(head).to_ascii_lowercase();
    [
        "private key-----",
        "github_pat_",
        "ghp_",
        "sk-proj-",
        "authorization: bearer ",
        "password=",
        "api_key=",
        "access_token",
        "refresh_token",
        "\"password\":",
        "\"api_key\":",
    ]
    .iter()
    .any(|k| data.contains(k))
}

fn detect(name: &str, data: &[u8]) -> String {
    let signatures: &[(&[u8], &str)] = &[
        (b"\x89PNG\r\n\x1a\n", "png"),
        (b"\xff\xd8\xff", "jpg"),
        (b"GIF87a", "gif"),
        (b"GIF89a", "gif"),
        (b"BLENDER", "blend"),
        (b"glTF", "glb"),
        (b"%PDF-", "pdf"),
        (b"7z\xbc\xaf\x27\x1c", "7z"),
        (b"Rar!\x1a\x07", "rar"),
        (b"PK\x03\x04", "zip"),
        (b"PK\x05\x06", "zip"),
        (b"Kaydara FBX Binary", "fbx"),
        (b"8BPS", "psd"),
        (b"OggS", "ogg"),
        (b"fLaC", "flac"),
        (b"ID3", "mp3"),
    ];
    if let Some((_, format)) = signatures
        .iter()
        .find(|(header, _)| data.starts_with(header))
    {
        return (*format).into();
    }
    if data.is_empty() {
        return "empty".into();
    }
    if data.starts_with(b"RIFF") {
        if data.get(8..12) == Some(b"WEBP") {
            return "webp".into();
        }
        if data.get(8..12) == Some(b"WAVE") {
            return "wav".into();
        }
    }
    if data.get(4..8) == Some(b"ftyp") {
        return "mp4".into();
    }
    if data.get(257..262) == Some(b"ustar") {
        return "tar".into();
    }
    let lower = name.to_lowercase();
    if lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
        return "tgz".into();
    }
    let ext = Path::new(&lower)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    if matches!(
        ext,
        "docx"
            | "xlsx"
            | "pptx"
            | "xls"
            | "doc"
            | "ppt"
            | "pdf"
            | "zip"
            | "7z"
            | "rar"
            | "tar"
            | "blend"
            | "glb"
            | "gltf"
            | "fbx"
            | "obj"
            | "stl"
            | "dxf"
            | "dwg"
            | "mp3"
            | "mp4"
            | "avi"
            | "webm"
            | "mov"
            | "mkv"
            | "m4a"
            | "wav"
            | "flac"
            | "csv"
            | "tsv"
            | "json"
            | "xml"
            | "svg"
            | "md"
            | "png"
            | "jpg"
            | "jpeg"
            | "webp"
            | "tiff"
            | "raw"
            | "dng"
            | "cr2"
            | "nef"
            | "psd"
    ) {
        return ext.into();
    }
    if !data.contains(&0) && std::str::from_utf8(data).is_ok() {
        "text"
    } else {
        "binary"
    }
    .into()
}

pub(super) struct Import {
    pub(super) dir: PathBuf,
    pub(super) stage: PathBuf,
    pub(super) progress: Arc<Progress>,
    pub(super) items: Vec<Member>,
    pub(super) started: Instant,
    pending: BTreeMap<String, PathBuf>,
    total: u64,
    object_count: usize,
    project: String,
    session: String,
    id: String,
}
impl Drop for Import {
    fn drop(&mut self) {
        // This directory is app-created and has no subdirectories. Never walk
        // or recursively remove a path supplied by the user.
        if check_local(&self.stage).is_ok() {
            for file in self.pending.values() {
                let _ = fs::remove_file(file);
            }
            let _ = fs::remove_dir(&self.stage);
        }
    }
}
struct Incomplete(PathBuf);
impl Drop for Incomplete {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

impl Import {
    pub(super) fn new(db: &Store, a: &V, progress: Arc<Progress>) -> Result<Self> {
        let project = uuid(a, "project")?;
        let session = uuid(a, "session")?;
        let id = uuid(a, "refId")?;
        let dir = asset_dir(db, &project)?;
        fs::create_dir_all(&dir)?;
        check_local(&dir)?;
        space(&dir, 0)?;
        let stage = dir
            .parent()
            .context(LOCAL)?
            .join(format!(".import-{}", new_id()));
        fs::create_dir(&stage)?;
        Ok(Self {
            dir,
            stage,
            progress,
            items: vec![],
            started: Instant::now(),
            pending: BTreeMap::new(),
            total: 0,
            object_count: 0,
            project,
            session,
            id,
        })
    }
    pub(super) fn check(&self) -> Result<()> {
        self.progress.check()?;
        ensure!(
            self.started.elapsed() < Duration::from_secs(300),
            "导入超时，请分批重试。Import timed out. Retry in smaller groups."
        );
        Ok(())
    }

    pub(super) fn ingest(
        &mut self,
        name: String,
        mut input: impl Read,
        size: u64,
        max: u64,
    ) -> Result<Member> {
        self.check()?;
        ensure!(
            name.len() <= MAX_PATH_BYTES && self.total.saturating_add(size) <= max,
            "{LIMIT}"
        );
        space(&self.stage, size)?;
        let guard = Incomplete(self.stage.join(new_id()));
        let mut output = File::create_new(&guard.0)?;
        let mut hash = Sha256::new();
        let mut blocks = vec![];
        let mut buffer = vec![0; BLOCK.min(size as usize)];
        let mut bytes = 0u64;
        let mut head = Vec::new();
        while bytes < size {
            self.check()?;
            let n = (size - bytes).min(BLOCK as u64) as usize;
            let part = &mut buffer[..n];
            input.read_exact(part).context(CHANGED)?;
            if bytes == 0 {
                head.extend_from_slice(&part[..part.len().min(8192)]);
            }
            hash.update(&*part);
            if size > BLOCK as u64 {
                blocks.push(format!("{:x}", Sha256::digest(&*part)));
            }
            output.write_all(part).context(SPACE)?;
            bytes += n as u64;
            self.progress.bytes.fetch_add(n as u64, Ordering::Relaxed);
        }
        ensure!(input.read(&mut [0u8; 1])? == 0, "{CHANGED}");
        drop(output);
        let digest = format!("{:x}", hash.finalize());
        if !self.pending.contains_key(&digest) {
            let final_path = self.stage.join(&digest);
            fs::rename(&guard.0, &final_path)?;
            self.pending.insert(digest.clone(), final_path);
        }
        self.total += size;
        Ok(Member {
            id: (self.items.len() + 1).to_string(),
            format: detect(&name, &head),
            sensitive: sensitive(&name, &head),
            name,
            size,
            hash: digest,
            blocks,
        })
    }
    pub(super) fn add(&mut self, item: Member) {
        self.items.push(item);
        self.progress
            .count
            .store(self.items.len(), Ordering::Relaxed);
    }
    fn folder(&mut self, src: &Path, prefix: &str, depth: usize) -> Result<()> {
        self.check()?;
        ensure!(depth <= 48, "{LIMIT}");
        let mut paths = Vec::new();
        for entry in fs::read_dir(src).context(ACCESS)? {
            self.check()?;
            self.object_count += 1;
            ensure!(self.object_count <= MAX_ENTRIES, "{LIMIT}");
            let f = entry?;
            let name = f
                .file_name()
                .into_string()
                .map_err(|_| anyhow::anyhow!(LOCAL))?;
            ensure!(storage::legal_name(&name), "{LOCAL}");
            paths.push((name, f.path()));
        }
        paths.sort();
        for (name, path) in paths {
            let label = format!("{prefix}{name}");
            ensure!(label.len() <= MAX_PATH_BYTES, "{LIMIT}");
            check_local(&path)?;
            if path.is_dir() {
                ensure!(
                    !self.dir.canonicalize()?.starts_with(path.canonicalize()?),
                    "请选择不包含当前工程的子目录。Choose a folder outside the active library."
                );
                self.folder(&path, &format!("{label}/"), depth + 1)?;
            } else {
                input_allowed(&path)?;
                let file = open_source(&path)?;
                let size = file.metadata()?.len();
                let m = self.ingest(label, file, size, MAX_INPUT)?;
                self.add(m);
            }
        }
        Ok(())
    }

    pub(super) fn collect(&mut self, a: &V) -> Result<Grant> {
        let path = Path::new(s(a, "path"));
        let data = s(a, "dataUrl");
        let mut g = Grant {
            version: 1,
            project: self.project.clone(),
            session: self.session.clone(),
            ref_id: self.id.clone(),
            name: String::new(),
            kind: "file".into(),
            format: String::new(),
            size: 0,
            original: None,
            warning: None,
            items: vec![],
            excluded: vec![],
        };
        let mut single = None;
        if !data.is_empty() {
            let name = s(a, "name");
            g.name = if name.is_empty() {
                "Clipboard.png"
            } else {
                name
            }
            .to_owned();
            ensure!(storage::legal_name(&g.name), "{LOCAL}");
            let (head, body) = data.split_once(',').context("Invalid pasted file")?;
            ensure!(
                head.starts_with("data:")
                    && head.ends_with(";base64")
                    && body.len() <= MAX_PASTE.div_ceil(3) * 4,
                "{LIMIT}"
            );
            let bytes = STANDARD.decode(body).context("Invalid pasted file")?;
            ensure!(bytes.len() <= MAX_PASTE, "{LIMIT}");
            let size = bytes.len() as u64;
            single = Some(self.ingest(g.name.clone(), Cursor::new(bytes), size, MAX_INPUT)?);
        } else {
            check_local(path)?;
            g.name = path
                .file_name()
                .and_then(|s| s.to_str())
                .context(LOCAL)?
                .to_owned();
            let real = path.canonicalize().context(ACCESS)?;
            let owned = self.dir.canonicalize()?;
            ensure!(
                !real.starts_with(&owned) && !owned.starts_with(&real),
                "请选择原始文件或独立文件夹。Choose an original file or separate folder."
            );
            if path.is_dir() {
                g.kind = "folder".into();
                g.format = "folder".into();
                self.folder(path, "", 0)?;
                g.size = self.total;
            } else {
                input_allowed(path)?;
                let file = open_source(path)?;
                let size = file.metadata()?.len();
                single = Some(self.ingest(g.name.clone(), file, size, MAX_INPUT)?);
            }
        }
        if let Some(mut container) = single {
            g.size = container.size;
            g.format = container.format.clone();
            if matches!(g.format.as_str(), "zip" | "7z" | "rar" | "tar" | "tgz") {
                let src = self.pending[&container.hash].clone();
                self.total = 0;
                match self.expand(&src, &g.format) {
                    Ok(Some(kind)) => {
                        container.format = kind.clone();
                        g.format = kind;
                        self.add(container);
                    }
                    Ok(None) => {
                        g.kind = "archive".into();
                        g.original = Some(container.hash);
                    }
                    Err(err) => {
                        self.check()?;
                        // A malformed archive remains a single, explicitly
                        // excluded source. Never publish a partial extraction.
                        self.items.clear();
                        container.sensitive = true;
                        g.warning=Some(format!("归档未展开，可重新选择或仅引用原件。Archive not expanded. Retry or use the original only. {err}"));
                        self.add(container);
                    }
                }
            } else {
                self.add(container);
            }
        }
        if sensitive(&g.name, &[]) {
            for m in &mut self.items {
                m.sensitive = true;
            }
        }
        g.items = std::mem::take(&mut self.items);
        g.excluded = g
            .items
            .iter()
            .filter(|f| f.sensitive)
            .map(|m| m.id.clone())
            .collect();
        Ok(g)
    }

    pub(super) fn publish(&mut self, db: &Store, g: &Grant) -> Result<V> {
        let _publish = PUBLISH.lock().unwrap();
        self.check()?;
        ensure!(asset_dir(db, &self.project)? == self.dir, "{CHANGED}");
        // MoveFileExW needs verbatim paths for asset roots near MAX_PATH.
        let dest = self.dir.canonicalize()?;
        let mut created = vec![];
        let result = (|| {
            let mut seen = HashSet::new();
            for hash in g.items.iter().map(|m| &m.hash).chain(g.original.iter()) {
                self.check()?;
                if !seen.insert(hash) {
                    continue;
                }
                let target = blob(&self.dir, hash)?;
                if target.try_exists()? {
                    let mut f = open_source(&target)?;
                    let mut dig = Sha256::new();
                    let mut buf = vec![0; BLOCK];
                    loop {
                        self.check()?;
                        let n = f.read(&mut buf)?;
                        if n == 0 {
                            break;
                        }
                        dig.update(&buf[..n]);
                    }
                    ensure!(format!("{:x}", dig.finalize()) == *hash, "{CHANGED}");
                } else {
                    let temp = &self.pending[hash];
                    // CREATE_NEW semantics. A competing external writer can
                    // never cause replacement of an existing user file.
                    unsafe {
                        windows::Win32::Storage::FileSystem::MoveFileExW(
                            &HSTRING::from(temp.canonicalize()?.as_os_str()),
                            &HSTRING::from(blob(&dest, hash)?.as_os_str()),
                            windows::Win32::Storage::FileSystem::MOVEFILE_WRITE_THROUGH,
                        )?;
                    }
                    created.push(target);
                }
            }
            self.check()?;
            g.save(db, true)
        })();
        if result.is_err() {
            for file in created {
                let _ = fs::remove_file(file);
            }
        }
        result
    }
}

pub(super) fn discard_unused(db: &Store, g: &Grant) {
    // Only remove digitally named, still-matching app blobs without another
    // surviving reference. An I/O failure must never undo revocation.
    let Ok(all) = db.list(&format!("ref:{}:", g.project)) else {
        return;
    };
    let Ok(dir) = asset_dir(db, &g.project) else {
        return;
    };
    let mut keep = HashSet::new();
    for other in &all {
        if let Some(hash) = other["original"].as_str() {
            keep.insert(hash);
        }
        for item in other["items"].as_array().into_iter().flatten() {
            keep.insert(s(item, "hash"));
        }
    }
    for hash in g.items.iter().map(|m| &m.hash).chain(g.original.iter()) {
        if !keep.contains(hash.as_str()) {
            if let Ok(path) = blob(&dir, hash) {
                if open_source(&path).is_ok() && hash_file(&path).as_ref().ok() == Some(hash) {
                    let _ = fs::remove_file(path);
                }
            }
        }
    }
}
