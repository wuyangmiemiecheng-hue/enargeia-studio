use super::*;
use rusqlite::{params, Connection, OptionalExtension};
pub struct Store {
    pub root: PathBuf,
    _lock: File,
}
impl Store {
    pub fn new(root: PathBuf) -> Result<Self> {
        fs::create_dir_all(&root)?;
        Self::open(root,true)
    }
    pub fn existing(root:PathBuf)->Result<Self>{
        Self::open(root,false)
    }
    fn open(root:PathBuf,create:bool)->Result<Self>{
        let lock = File::options()
            .write(true)
            .create(true)
            .truncate(false)
            .open(root.join("workbench.lock"))?;
        lock.try_lock()
            .context("Another workbench is using this library")?;
        let db = Self { root, _lock: lock };
        if !create { return Ok(db); }
        let con = Connection::open(db.root.join("index.sqlite3"))?;
        con.execute_batch("PRAGMA journal_mode=WAL; BEGIN IMMEDIATE;
    CREATE TABLE IF NOT EXISTS kv (k TEXT PRIMARY KEY,v TEXT NOT NULL, updated INTEGER);
    CREATE TABLE IF NOT EXISTS operations (id TEXT PRIMARY KEY,project TEXT, action TEXT, version INTEGER, status TEXT, updated INTEGER);
    PRAGMA user_version=1; COMMIT;")?;
        Ok(db)
    }
    pub(super) fn connect(&self) -> Result<Connection> {
        let c = Connection::open_with_flags(self.root.join("index.sqlite3"), rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        c.busy_timeout(Duration::from_secs(4))?;
        Ok(c)
    }
    pub fn get(&self, key: &str) -> Result<V> {
        let x: Option<String> = self
            .connect()?
            .query_row("SELECT v FROM kv WHERE k=?1", [key], |r| r.get(0))
            .optional()?;
        Ok(serde_json::from_str(x.as_deref().unwrap_or("null"))?)
    }
    pub fn set(&self, key: &str, v: &V) -> Result<()> {
        self.connect()?.execute(
            "INSERT OR REPLACE INTO kv VALUES (?1,?2,unixepoch('subsec')*1000)",
            params![key, v.to_string()],
        )?;
        Ok(())
    }
    // Retain only locations of removed jobs. Cache review can account for
    // inactive external render roots without scanning entire user folders.
    pub fn remove_job(&self, key:&str, job:&V)->Result<()> {
        let record=json!({"state":"removed","id":job["id"],"project":job["project"],
            "root":job["root"],"path":if job["state"]=="done" {job["path"].clone()} else {V::Null}});
        let n=self.connect()?.execute("UPDATE kv SET k=?2,v=?3 WHERE k=?1",
            params![key,format!("retainedJob:{}",s(job,"id")),record.to_string()])?;
        ensure!(n==1,"Job disappeared");
        Ok(())
    }
    // Moving the index key, removing the recent pointer, and committing are one transaction.
    // Project documents, jobs, original files and references stay at their existing IDs.
    pub fn set_listed(&self, id: &str, listed: bool) -> Result<()> {
        uuid::Uuid::parse_str(id)?;
        let mut con = self.connect()?;
        let tx = con.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let (from, to) = if listed {
            ("unlisted", "project")
        } else {
            ("project", "unlisted")
        };
        let n = tx.execute(
            "UPDATE kv SET k=?2,updated=unixepoch('subsec')*1000 WHERE k=?1",
            params![format!("{from}:{id}"), format!("{to}:{id}")],
        )?;
        ensure!(n == 1, "Project no longer present in the selected list");
        if !listed {
            tx.execute(
                "DELETE FROM kv WHERE k='recent' AND v=?1",
                [json!(id).to_string()],
            )?;
        }
        tx.commit()?;
        Ok(())
    }
    pub fn list(&self, prefix: &str) -> Result<Vec<V>> {
        let c = self.connect()?;
        let mut q =
            c.prepare("SELECT v FROM kv WHERE k LIKE ?1 ORDER BY updated DESC,rowid DESC")?;
        let results = q.query_map([format!("{prefix}%")], |r| r.get::<_, String>(0))?;
        results.map(|x| Ok(serde_json::from_str(&x?)?)).collect()
    }
    pub fn begin(&self, id: &str, p: &str, a: &str, v: i64) -> Result<()> {
        self.connect()?
            .execute(
                "INSERT INTO operations VALUES (?1,?2,?3,?4,'pending',unixepoch())",
                params![id, p, a, v],
            )
            .context("Duplicate operation. Verify scene before retrying.")?;
        Ok(())
    }
    pub fn finish(&self, id: &str, status: &str) -> Result<()> {
        self.connect()?.execute(
            "UPDATE operations SET status=?2,updated=unixepoch() WHERE id=?1",
            params![id, status],
        )?;
        Ok(())
    }
    pub fn project(&self, id: &str) -> Result<V> {
        let mut p = self.get(&format!("project:{id}"))?;
        ensure!(!p.is_null(), "Unknown project");
        p["doc"] = self.chat_doc(id)?;
        Ok(p)
    }
    pub fn chat_doc(&self, project: &str) -> Result<V> {
        let mut doc = self.get(&format!("doc:{project}"))?;
        if doc.is_null() { return Ok(json!({})); }
        if let Some(sessions) = doc["sessions"].as_array_mut() {
            for chat in sessions {
                let key = format!("binding:{project}:{}", s(chat, "id"));
                let row = self.get(&key)?;
                if row.is_object() && row["agent"] == chat["agent"] {
                    // A delayed UI autosave may have omitted the server ID.
                    chat["thread"] = row["thread"].clone();
                    chat["directory"] = row["cwd"].clone();
                }
            }
        }
        Ok(doc)
    }

    /// Additive R10 migration. Keep the R09 thread key and unmodified doc
    /// readable by older installations. Never transfer an occupied binding.
    pub fn bind_thread(&self, project:&str, local:&str, mut binding:V) -> Result<()> {
        uuid::Uuid::parse_str(project)?;
        uuid::Uuid::parse_str(local)?;
        let thread = s(&binding,"thread").to_owned();
        uuid::Uuid::parse_str(&thread)?;
        ensure!(binding["cwd"].is_string() && binding["account"].as_str().is_some_and(|k|k.len()==64),
            "Missing thread ownership");
        binding["project"]=json!(project);
        binding["session"]=json!(local);
        binding["agent"]=json!("codex");
        let mut conn=self.connect()?;
        let tx=conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        for (key,value) in [
            (format!("thread:{thread}"),json!(project)),
            (format!("owner:{thread}"),json!([project,local])),
            (format!("binding:{project}:{local}"),binding),
        ] {
            tx.execute("INSERT OR IGNORE INTO kv VALUES (?1,?2,unixepoch('subsec')*1000)",params![key,value.to_string()])?;
            let existing:String=tx.query_row("SELECT v FROM kv WHERE k=?1",[key],|r|r.get(0))?;
            ensure!(serde_json::from_str::<V>(&existing)?==value,"Session binding conflict");
        }
        tx.commit()?;
        Ok(())
    }
}

#[cfg(test)]
impl Store {
    pub(crate) fn connect_for_test(&self) -> Result<String> {
        let thread: String = self.connect()?.query_row(
            "SELECT k FROM kv WHERE k LIKE 'thread:%' LIMIT 1",
            [],
            |r| r.get(0),
        )?;
        Ok(thread.trim_start_matches("thread:").into())
    }
}
