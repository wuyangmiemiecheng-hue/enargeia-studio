//! Session-local capabilities for user-selected files. Paths never enter a
//! grant. Only a verified digest can name a blob in the current asset store.
use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    io::{Cursor, Read, Seek, SeekFrom, Write},
    os::windows::fs::{MetadataExt, OpenOptionsExt},
    sync::{
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
        LazyLock,
    },
};
mod archive;
mod copy;
pub(crate) use archive::check_zip;
use copy::{asset_dir, load_blob, Import};

const MAX_ENTRIES: usize = 2048;
const MAX_INPUT: u64 = 8 << 30;
const MAX_EXPANDED: u64 = 1 << 30;
const MAX_PASTE: usize = 32 << 20;
const MAX_PATH_BYTES: usize = 4096;
const BLOCK: usize = 1 << 20;
const LIMIT: &str =
    "超过引用限制，请拆分后重试。Reference limit exceeded. Split the selection and retry.";
const DENIED: &str = "引用不可用或未授权。Reference missing, excluded or not authorized.";
const CHANGED: &str =
    "文件已变化或不可用，请重新引用。File changed or unavailable. Attach it again.";
const STOP: &str = "导入已取消。Import cancelled.";

#[derive(Clone, Serialize, Deserialize)]
struct Member {
    id: String,
    name: String,
    hash: String,
    format: String,
    size: u64,
    sensitive: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    blocks: Vec<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Grant {
    version: u8,
    project: String,
    session: String,
    ref_id: String,
    name: String,
    kind: String,
    format: String,
    size: u64,
    original: Option<String>,
    warning: Option<String>,
    items: Vec<Member>,
    excluded: Vec<String>,
}

fn uuid(v: &V, key: &str) -> Result<String> {
    let val = s(v, key);
    ensure!(
        uuid::Uuid::parse_str(val).is_ok_and(|x| !x.is_nil() && x.to_string() == val),
        "{DENIED}"
    );
    Ok(val.into())
}
fn key(a: &V) -> Result<String> {
    Ok(format!(
        "ref:{}:{}:{}",
        uuid(a, "project")?,
        uuid(a, "session")?,
        uuid(a, "refId")?
    ))
}
impl Grant {
    fn load(db: &Store, a: &V) -> Result<Self> {
        let g: Self = serde_json::from_value(db.get(&key(a)?)?).context(DENIED)?;
        ensure!(
            g.version == 1
                && g.project == a["project"]
                && g.session == a["session"]
                && g.ref_id == a["refId"],
            "{DENIED}"
        );
        Ok(g)
    }

    fn summary(&self) -> V {
        let mut v = json!({"refId":self.ref_id,"name":self.name,"size":self.size,
            "kind":self.kind,"format":self.format,"count":self.items.len(),
            "sensitive":self.items.iter().any(|m|m.sensitive),"excluded":self.excluded});
        if let Some(msg) = &self.warning {
            v["warning"] = json!(msg)
        }
        v
    }

    fn save(&self, db: &Store, create: bool) -> Result<V> {
        let key = format!("ref:{}:{}:{}", self.project, self.session, self.ref_id);
        let sql = if create {
            "INSERT INTO kv (k,v,updated) VALUES (?1,?2,unixepoch('subsec')*1000)"
        } else {
            "UPDATE kv SET v=?2,updated=unixepoch('subsec')*1000 WHERE k=?1"
        };
        let rows = db
            .connect()?
            .execute(sql, rusqlite::params![key, serde_json::to_string(self)?])?;
        ensure!(rows == 1, "{DENIED}");
        Ok(self.summary())
    }

    fn member(&self, a: &V) -> Result<&Member> {
        let id = match a.get("member").and_then(V::as_str) {
            Some(id) if !id.is_empty() => id,
            _ if self.kind == "file" && (a["member"].is_null() || a["member"] == "") => "1",
            _ => bail!("{DENIED}"),
        };
        ensure!(!self.excluded.iter().any(|x| x == id), "{DENIED}");
        self.items.iter().find(|m| m.id == id).context(DENIED)
    }
}

pub(crate) fn list_db(db: &Store, a: &V) -> Result<V> {
    let g = Grant::load(db, a)?;
    let query = s(a, "query").to_lowercase();
    ensure!(query.len() <= MAX_PATH_BYTES, "{LIMIT}");
    let start = a["offset"].as_u64().unwrap_or(0).min(MAX_ENTRIES as u64) as usize;
    let limit = a["limit"].as_u64().unwrap_or(100).min(MAX_ENTRIES as u64) as usize;
    let filtered = g
        .items
        .iter()
        .filter(|m| query.is_empty() || m.name.to_lowercase().contains(&query))
        .collect::<Vec<_>>();
    let mut result = g.summary();
    let excluded: HashSet<_> = g.excluded.iter().collect();
    let items=filtered.iter().skip(start).take(limit).map(|m| json!({
        "id":m.id,"name":m.name,"size":m.size,"format":m.format,"sensitive":m.sensitive,"excluded":excluded.contains(&m.id)
    })).collect::<Vec<_>>();
    result["items"] = json!(items);
    result["total"] = json!(filtered.len());
    Ok(result)
}

#[cfg(test)]
fn resolve_db(db: &Store, a: &V) -> Result<(PathBuf, String)> {
    decoded(db, a, |p, name| Ok((p.to_owned(), name.to_owned())))
}

// Keep the read-only, share-read handle open until decoding finishes. A
// decoder may reopen this path but another process cannot replace the blob
// between digest verification and the last read.
pub(crate) fn decoded<T>(
    db: &Store,
    a: &V,
    read: impl FnOnce(&Path, &str) -> Result<T>,
) -> Result<T> {
    let g = Grant::load(db, a)?;
    let item = g.member(a)?;
    let (path, mut file) = load_blob(db, &g.project, item)?;
    let mut hash = Sha256::new();
    std::io::copy(&mut file, &mut hash)?;
    ensure!(format!("{:x}", hash.finalize()) == item.hash, "{CHANGED}");
    // Revocation during a long verification takes precedence.
    confirm(db, a, item)?;
    let result = read(&path, &item.name)?;
    confirm(db, a, item)?;
    drop(file);
    Ok(result)
}

fn confirm(db: &Store, a: &V, m: &Member) -> Result<()> {
    let g = Grant::load(db, a)?;
    ensure!(g.member(a)?.hash == m.hash, "{DENIED}");
    Ok(())
}

pub(crate) fn read_db(db: &Store, a: &V) -> Result<V> {
    let g = Grant::load(db, a)?;
    let item = g.member(a)?;
    let (_, mut file) = load_blob(db, &g.project, item)?;
    let offset = a
        .get("offset")
        .map_or(Some(0), V::as_u64)
        .context("Invalid byte offset")?;
    let length = a
        .get("length")
        .or(a.get("limit"))
        .map_or(Some(4096), V::as_u64)
        .context("Invalid byte count")?;
    ensure!(
        offset <= item.size && length <= 65536,
        "字节范围无效。Invalid byte range (max 65536)."
    );
    let end = item.size.min(offset + length);
    let mut range = Vec::new();
    let mut pos = offset / BLOCK as u64 * BLOCK as u64;
    file.seek(SeekFrom::Start(pos))?;
    // Authenticate only touched blocks on large, paged reads.
    while pos < end {
        let size = (item.size - pos).min(BLOCK as u64);
        let mut block = vec![0; size as usize];
        file.read_exact(&mut block)?;
        let expected = if item.size <= BLOCK as u64 {
            &item.hash
        } else {
            item.blocks.get(pos as usize / BLOCK).context(CHANGED)?
        };
        ensure!(
            &format!("{:x}", Sha256::digest(&block)) == expected,
            "{CHANGED}"
        );
        range.extend_from_slice(
            &block[offset.saturating_sub(pos) as usize..size.min(end - pos) as usize],
        );
        pos += size;
    }
    confirm(db, a, item)?;
    use std::fmt::Write as _;
    let mut hex = String::with_capacity(range.len() * 2);
    for b in range {
        write!(hex, "{b:02x}")?;
    }
    Ok(json!({"hex":hex,"total":item.size,"offset":offset}))
}

// Readers use immutable content-addressed files. Serialize only publication,
// selection, cloning and removal, never streaming the user's input.
static PUBLISH: Mutex<()> = Mutex::new(());
static ACTIVE: LazyLock<Mutex<HashMap<String, Arc<Progress>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static WORKERS: AtomicUsize = AtomicUsize::new(0);

#[derive(Default)]
struct Progress {
    cancelled: AtomicBool,
    bytes: AtomicU64,
    count: AtomicUsize,
}
impl Progress {
    fn check(&self) -> Result<()> {
        ensure!(!self.cancelled.load(Ordering::Acquire), "{STOP}");
        Ok(())
    }
}
struct Running {
    key: String,
    worker: bool,
}
impl Drop for Running {
    fn drop(&mut self) {
        ACTIVE.lock().unwrap().remove(&self.key);
        if self.worker {
            WORKERS.fetch_sub(1, Ordering::Release);
        }
    }
}

fn register(key: String) -> Result<(Running, Arc<Progress>)> {
    let progress = Arc::new(Progress::default());
    {
        let mut map = ACTIVE.lock().unwrap();
        ensure!(!map.contains_key(&key), "导入正在进行。Import in progress.");
        ensure!(map.len() < 256, "{LIMIT}");
        map.insert(key.clone(), progress.clone());
    }
    let mut guard = Running { key, worker: false };
    loop {
        progress.check()?;
        if WORKERS
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, |n| {
                (n < 2).then_some(n + 1)
            })
            .is_ok()
        {
            guard.worker = true;
            return Ok((guard, progress));
        }
        std::thread::sleep(Duration::from_millis(32));
    }
}

pub(crate) fn dispatch(app: &App, action: &str, a: &V) -> Result<V> {
    let db = &app.db;
    let key = key(a)?;
    match action {
        "ref_import" => {
            ensure!(
                db.get(&key)?.is_null(),
                "引用 ID 已使用。Use a new reference ID."
            );
            let (_running, progress) = register(key)?;
            let mut job = Import::new(db, a, progress)?;
            let grant = job.collect(a)?;
            job.publish(db, &grant)
        }
        "ref_status" => {
            let active = ACTIVE.lock().unwrap();
            Ok(match active.get(&key) {
                Some(progress) => {
                    json!({"bytes":progress.bytes.load(Ordering::Relaxed),"count":progress.count.load(Ordering::Relaxed)})
                }
                None => json!({"bytes":0,"count":0}),
            })
        }
        "ref_cancel" | "ref_revoke" => {
            let active = ACTIVE.lock().unwrap().get(&key).cloned();
            if let Some(p) = &active {
                p.cancelled.store(true, Ordering::Release);
            }
            let _publish = PUBLISH.lock().unwrap();
            let current = db.get(&key)?;
            if !current.is_null()
                && current["revoked"] != true
                && (action == "ref_revoke" || active.is_some())
            {
                let g = Grant::load(db, a)?;
                // Tombstones make stale IDs permanently unusable, including
                // after undo, a delayed UI event or an application restart.
                db.set(&key, &json!({"revoked":true,"project":g.project}))?;
                copy::discard_unused(db, &g);
            }
            Ok(json!({"cancelled":active.is_some()}))
        }
        "ref_list" => list_db(db, a),
        "ref_select" | "ref_clone" => {
            let _publish = PUBLISH.lock().unwrap();
            let mut g = Grant::load(db, a)?;
            let clone = action == "ref_clone";
            if clone {
                g.ref_id = uuid(a, "newId")?;
            }
            if !clone || a.get("excluded").is_some() {
                let excluded: Vec<String> =
                    serde_json::from_value(a["excluded"].clone()).context(DENIED)?;
                let keys = g.items.iter().map(|m| &m.id).collect::<HashSet<_>>();
                ensure!(
                    excluded.len() <= keys.len() && excluded.iter().all(|id| keys.contains(id)),
                    "{DENIED}"
                );
                g.excluded = excluded;
            }
            g.save(db, clone)
        }
        "ref_read" if a["mode"] == "bytes" => read_db(db, a),
        _ => bail!("Unknown reference operation"),
    }
}

// The scratch notebook lives under the library, unlike project assets,
// which use their own project storage route. Copy only live managed blobs.
pub(crate) fn scratch_files(db: &Store) -> Result<BTreeMap<PathBuf, u64>> {
    let mut files = BTreeMap::new();
    let Some(id) = db.get("scratch")?.as_str().map(String::from) else {
        return Ok(files);
    };
    for grant in db.list(&format!("ref:{id}:"))? {
        if grant["revoked"] == true {
            continue;
        }
        let g: Grant = serde_json::from_value(grant)?;
        ensure!(g.project == id, "{DENIED}");
        let dir = asset_dir(db, &id)?;
        for hash in g.items.iter().map(|m| &m.hash).chain(g.original.iter()) {
            let src = copy::blob(&dir, hash)?;
            let rel = src.strip_prefix(&db.root)?.to_owned();
            let meta = fs::symlink_metadata(&src).context(CHANGED)?;
            ensure!(
                meta.is_file() && meta.file_attributes() & 0x400 == 0,
                "{CHANGED}"
            );
            files.insert(rel, meta.len());
        }
    }
    Ok(files)
}

#[cfg(test)]
mod tests;
