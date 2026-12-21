//! Two-phase local transfers. Publishing an unused name is separate from the
//! atomic index commit. The old copy remains authoritative until that commit.
use super::*;
use rusqlite::params;
use std::io::Write;

fn publish(from: &Path, to: &Path, replace: bool) -> Result<()> {
    let mut flags = MOVEFILE_WRITE_THROUGH;
    if replace {
        flags |= MOVEFILE_REPLACE_EXISTING;
    }
    unsafe {
        MoveFileExW(
            &HSTRING::from(from.as_os_str()),
            &HSTRING::from(to.as_os_str()),
            flags,
        )?;
    }
    Ok(())
}

fn write_new(path: &Path, data: &V) -> Result<()> {
    let mut file = File::create_new(path)?;
    file.write_all(&serde_json::to_vec(data)?)?;
    file.sync_all()?;
    Ok(())
}

// Exclude process-local state and external application identities. The original
// Codex project directory must remain available to its official thread(s).
type DirectorySet = std::collections::BTreeSet<PathBuf>;
fn inventory(home: &Path) -> Result<(BTreeMap<PathBuf, u64>, DirectorySet)> {
    let mut dirs = DirectorySet::new();
    let mut files = BTreeMap::new();
    let mut todo = vec![PathBuf::new()];
    while let Some(prefix) = todo.pop() {
        ensure!(prefix.components().count() < 96, "Project nesting too deep");
        for f in fs::read_dir(home.join(&prefix))? {
            let f = f?;
            let path = prefix.join(f.file_name());
            if prefix.as_os_str().is_empty()
                && ["sessions", "Codex", "owner.pid"]
                    .iter()
                    .any(|x| path.to_string_lossy().eq_ignore_ascii_case(x))
            {
                continue;
            }
            let meta = f.metadata()?;
            ensure!(
                meta.file_attributes() & 0x400 == 0,
                "Project contains linked files. Keep the original and resolve links first."
            );
            if meta.is_dir() {
                dirs.insert(path.clone());
                todo.push(path)
            } else {
                ensure!(meta.is_file(), "Unsupported project entry");
                files.insert(path, meta.len());
            }
        }
    }
    Ok((files, dirs))
}

fn copy_verified(src: &Path, dst: &Path) -> Result<String> {
    ensure!(regular(src)? && src.is_file(), "Unexpected project entry");
    let mut file = File::create_new(dst)?;
    let mut input = File::open(src)?;
    std::io::copy(&mut input, &mut file)?;
    file.sync_all()?;
    drop(file);
    let sha = hash_file(dst)?;
    ensure!(hash_file(src)? == sha, "File changed while copying");
    Ok(sha)
}

fn mapped(value: &V, from: &Path, to: &Path) -> Option<PathBuf> {
    let path = Path::new(value.as_str()?);
    let relative = path.strip_prefix(from).ok()?;
    if relative.starts_with("Codex")
        || relative.starts_with("sessions")
        || relative
            .components()
            .any(|part| !matches!(part, std::path::Component::Normal(_)))
    {
        return None;
    }
    Some(to.join(relative))
}

// Only typed document location fields change. The original message, agent IDs,
// thread markers, job settings digests and audit text must remain byte-identical.
fn relocate_doc(value: &mut V, from: &Path, to: &Path) {
    match value {
        V::Object(map) => {
            for (k, v) in map {
                if matches!(k.as_str(), "path" | "recovery" | "folder") && v.is_string() {
                    if let Some(new) = mapped(v, from, to) {
                        *v = json!(new)
                    }
                } else {
                    relocate_doc(v, from, to);
                }
            }
        }
        V::Array(a) => {
            for v in a {
                relocate_doc(v, from, to)
            }
        }
        _ => {}
    }
}
fn verify_database(c: &rusqlite::Connection) -> Result<()> {
    let check: String = c.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
    ensure!(check == "ok", "SQLite integrity check failed");
    Ok(())
}
fn validate_bindings(store: &Store, id: &str) -> Result<Vec<V>> {
    let mut bindings = vec![];
    for row in store.list(&format!("binding:{id}:"))? {
        let thread = s(&row, "thread");
        uuid::Uuid::parse_str(thread)?;
        let cwd = Path::new(s(&row, "cwd"));
        ensure!(
            row["project"] == id
                && cwd.join(thread).is_file()
                && store.get(&format!("thread:{thread}"))? == id
                && store.get(&format!("owner:{thread}"))? == json!([id, row["session"]]),
            "Cannot confirm original Codex folder or thread ownership. Keep the current location."
        );
        if row["legacy"] != true {
            ensure!(cwd == store.codex_dir(id)?, "Codex binding mismatch");
        }
        bindings.push(row);
    }
    Ok(bindings)
}

fn snapshot_index(store: &Store, stage: &Path) -> Result<()> {
    let index = stage.join("index.sqlite3");
    let file = index.to_str().context("Invalid destination path")?;
    let c = store.connect()?;
    verify_database(&c)?;
    // VACUUM INTO produces a consistent independent database, including WAL
    // transactions. Never copy an open SQLite file and its sidecars by hand.
    c.execute("VACUUM INTO ?1", [file])?;
    c.execute("ATTACH DATABASE ?1 AS staged", [file])?;
    for table in ["kv", "operations"] {
        for (from, to) in [("main", "staged"), ("staged", "main")] {
            let sql = format!(
                "SELECT EXISTS(SELECT * FROM {from}.{table} EXCEPT SELECT * FROM {to}.{table})"
            );
            let mismatch: i64 = c.query_row(&sql, [], |r| r.get(0))?;
            ensure!(mismatch == 0, "Library changed during backup");
        }
    }
    c.execute("DETACH DATABASE staged", [])?;
    File::options().write(true).open(&index)?.sync_all()?;
    Ok(())
}

struct Plan {
    public: V,
    identity: V,
    files: BTreeMap<PathBuf, u64>,
    dirs: DirectorySet,
    from: PathBuf,
    to: PathBuf,
    library: bool,
}
impl App {
    fn inspect_storage(&self, a: &V) -> Result<Plan> {
        ensure!(
            matches!(s(a, "kind"), "project" | "library"),
            "Invalid transfer type"
        );
        let id = s(a, "id");
        let library = s(a, "kind") == "library";
        let db = &self.db;
        let parent = Path::new(s(a, "parent"));
        let disk = writable(parent)?;
        let mut dirs = DirectorySet::new();
        let files;
        let mut retained = vec![];
        let mut threads = 0usize;
        let (from, to, bytes) = if library {
            for project in db.projects()? {
                retained.push(project);
            }
            let mut seen = std::collections::HashSet::new();
            for row in db.list("binding:")? {
                let key = s(&row, "project");
                if seen.insert(key.to_owned()) {
                    threads += validate_bindings(db, key)?.len();
                }
                retained.push(PathBuf::from(s(&row, "cwd")));
            }
            files = crate::references::scratch_files(db)?;
            (
                db.root.clone(),
                parent.join("Enargeia Library"),
                db.history_size().saturating_add(files.values().sum()),
            )
        } else {
            let root = db.verify_dir(id)?;
            (files, dirs) = inventory(&root)?;
            let count = files.values().sum();
            threads = validate_bindings(db, id)?.len();
            let codex = db.codex_dir(id)?;
            if codex.exists() {
                retained.push(codex);
            }
            for j in db.list("job:")?.iter().filter(|j| j["project"] == id) {
                for path in [s(j, "root"), s(j, "path")] {
                    if !Path::new(path).starts_with(&root) {
                        retained.push(PathBuf::from(path));
                    }
                }
            }
            (root, parent.join(id), count)
        };
        working_root(&to)?;
        let free = disk.free;
        let destination_volume = disk.id.clone();
        let mut budget = BTreeMap::new();
        reserve(&mut budget, disk, bytes)?;
        if !library {
            reserve(&mut budget, volume(&db.root)?, db.history_size())?;
        }
        ensure!(
            !to.try_exists()?,
            "目标已存在，未覆盖。Choose another parent folder."
        );
        ensure!(
            !parent.canonicalize()?.starts_with(from.canonicalize()?),
            "Do not nest the new folder inside the original"
        );
        for project in db.projects()? {
            if project.is_dir() {
                ensure!(
                    !parent.canonicalize()?.starts_with(project.canonicalize()?),
                    "Select a folder outside any project"
                );
            }
        }
        retained.sort();
        retained.dedup();
        let public = json!({"from":from,"to":to,"bytes":bytes,"files":if library{1+files.len()}else{files.len()},"free":free,"threads":threads,"retained":retained});
        let identity = json!([from, to, library, threads, retained, destination_volume]);
        Ok(Plan {
            public,
            identity,
            files,
            dirs,
            from,
            to,
            library,
        })
    }
    pub fn plan_storage(&self, a: &V) -> Result<V> {
        let mut plan = self.inspect_storage(a)?;
        let token = new_id();
        plan.public["token"] = json!(token);
        *self.storage.pending.lock().unwrap() = Some((token, plan.identity));
        Ok(plan.public)
    }
    pub fn move_storage(&self, a: &V) -> Result<V> {
        ensure!(
            self.link.lock().unwrap().is_none()
                && !self.queue.busy()
                && self
                    .awaiting
                    .lock()
                    .unwrap()
                    .as_ref()
                    .is_none_or(|t| t["running"] != true),
            "请先关闭工程并暂停任务。Close the project and stop background tasks first."
        );
        let plan = self.inspect_storage(a)?;
        let mut gate = self.storage.pending.lock().unwrap();
        ensure!(
            gate.as_ref().is_some_and(
                |(token, identity)| token == s(a, "token") && identity == &plan.identity
            ),
            "位置已变化，请重新预检。Review the transfer again."
        );
        *gate = None;
        drop(gate);
        let stage = plan.to.with_file_name(format!(".wb-stage-{}", new_id()));
        fs::create_dir(&stage)?;
        if plan.library {
            self.publish_library(&plan.to, &stage, &plan.files)?;
        } else {
            self.publish_project(s(a, "id"), &plan, &stage)?;
        }
        Ok(
            json!({"path":plan.to,"restart":plan.library,"verified":plan.public["files"],"bytes":plan.public["bytes"]}),
        )
    }

    fn publish_library(
        &self,
        to: &Path,
        stage: &Path,
        files: &BTreeMap<PathBuf, u64>,
    ) -> Result<()> {
        let id = new_id();
        snapshot_index(&self.db, stage)?;
        for rel in files.keys() {
            let target = stage.join(rel);
            fs::create_dir_all(target.parent().context("Missing reference folder")?)?;
            let digest = copy_verified(&self.db.root.join(rel), &target)?;
            ensure!(
                rel.file_stem().and_then(|s| s.to_str()) == Some(digest.as_str()),
                "Scratch attachment changed during migration"
            );
        }
        {
            let copy = Store::existing(stage.to_owned())?;
            copy.set("library-id", &json!(id))?;
            if let Some(scratch) = self.db.get("scratch")?.as_str() {
                copy.set("scratchCodex", &json!(self.db.codex_dir(scratch)?))?;
            }
            let c = copy.connect()?;
            c.execute_batch(
                "PRAGMA journal_mode=WAL;PRAGMA synchronous=FULL;PRAGMA wal_checkpoint(TRUNCATE);",
            )?;
            verify_database(&c)?;
            ensure!(
                copy.get("recent")? == self.db.get("recent")?
                    && copy.list("job:")? == self.db.list("job:")?,
                "Library readback failed"
            );
        }
        publish(stage, to, false)?;
        let guard = Store::existing(to.to_owned())?;
        ensure!(guard.get("library-id")? == id, "Wrong target library");
        verify_database(&guard.connect()?)?;
        let route = self.storage.profile.join(PROFILE_FILE);
        let pending = route.with_file_name(format!(".route-{id}"));
        write_new(
            &pending,
            &json!({"id":id,"path":to,"previous":self.db.root}),
        )?;
        if route.try_exists()? {
            copy_verified(
                &route,
                &route.with_file_name(format!("library-prior-{id}.json")),
            )?;
        }
        #[cfg(test)]
        interrupt_for_test("library-before-switch");
        publish(&pending, &route, true)?;
        self.storage.detached.store(true, Ordering::Release);
        Ok(())
    }

    fn publish_project(&self, id: &str, plan: &Plan, stage: &Path) -> Result<()> {
        let (from, to) = (&plan.from, &plan.to);
        if let Some(pid) = fs::read_to_string(from.join("owner.pid"))
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
        {
            ensure!(
                native::executable(pid).is_none_or(|p| !p.ends_with("blender.exe")),
                "The original Blender process still owns this project"
            );
        }
        // Retain a consistent pre-switch restore point in the library's
        // original location. Do not expose unrelated chats in a project copy.
        let backup = self.db.root.join(format!("index-before-{}", new_id()));
        fs::create_dir(&backup)?;
        snapshot_index(&self.db, &backup)?;
        // An empty output directory is a live reservation for a paused
        // render. Preserve all approved empty directories, including nested ones.
        for dir in &plan.dirs {
            fs::create_dir(stage.join(dir))?;
        }
        let mut checked = BTreeMap::new();
        for rel in plan.files.keys() {
            let target = stage.join(rel);
            fs::create_dir_all(target.parent().context("Missing folder")?)?;
            let hash = copy_verified(&from.join(rel), &target)?;
            if rel.parent() == Some(Path::new("assets")) {
                if let Some(stem) = rel
                    .file_stem()
                    .and_then(|v| v.to_str())
                    .filter(|v| v.len() == 64 && v.bytes().all(|b| b.is_ascii_hexdigit()))
                {
                    ensure!(hash.eq_ignore_ascii_case(stem), "Asset hash mismatch");
                }
            }
            checked.insert(rel, hash);
        }
        let (files, dirs) = inventory(from)?;
        ensure!(
            files == plan.files && dirs == plan.dirs && inventory(stage)? == (files, dirs),
            "Project changed during migration"
        );
        for (rel, sha) in &checked {
            ensure!(
                hash_file(&from.join(rel))? == *sha,
                "Project changed during verification"
            );
        }
        let input = stage.join("main.blend");
        let key = format!("project:{id}");
        let mut item = self.db.get(&key)?;
        let sha = hash_file(&input)?;
        ensure!(
            item["sha256"] == sha,
            "工程摘要改变。请重新打开并保存后迁移。Project changed. Reopen and save first."
        );
        project_marker(stage, id)?;
        fs::create_dir_all(stage.join("assets"))?;
        let codex = self.db.codex_dir(id)?;
        if codex.exists() {
            item["pinnedCodex"] = json!(codex);
        }
        item["path"] = json!(to.join("main.blend"));
        item["storageVersion"] = json!(1);
        item["previous"] = json!(from);
        item["previousIndex"] = json!(backup);
        let doc_key = format!("doc:{id}");
        let mut doc = self.db.get(&doc_key)?;
        relocate_doc(&mut doc, from, to);
        let mut updates = vec![(key, item)];
        if !doc.is_null() {
            updates.push((doc_key, doc));
        }
        for mut archived in self
            .db
            .list("retainedJob:")?
            .into_iter()
            .filter(|j| j["project"] == id)
        {
            for field in ["path", "root"] {
                if let Some(out) = mapped(&archived[field], from, to) {
                    archived[field] = json!(out);
                }
            }
            updates.push((format!("retainedJob:{}", s(&archived, "id")), archived));
        }
        for mut job in self
            .db
            .list("job:")?
            .into_iter()
            .filter(|j| j["project"] == id)
        {
            let jobid = s(&job, "id").to_owned();
            uuid::Uuid::parse_str(&jobid)?;
            let root = PathBuf::from(s(&job, "root"));
            let check = match root.strip_prefix(from) {
                Ok(rel) => {
                    ensure!(
                        rel == Path::new("jobs").join(&jobid),
                        "Invalid project job path"
                    );
                    job["root"] = json!(to.join(rel));
                    stage.join(rel)
                }
                Err(_) => root,
            };
            ensure!(
                hash_file(&check.join("input.blend"))? == job["sha256"],
                "Snapshot changed or missing"
            );
            if let Some(out) = mapped(&job["path"], from, to) {
                if job["publication"].is_object() {
                    ensure!(
                        job["publication"]["path"] == job["path"],
                        "Output receipt mismatch"
                    );
                    job["publication"]["path"] = json!(out);
                }
                job["path"] = json!(out);
            }
            updates.push((format!("job:{jobid}"), job));
        }
        let mut c = self.db.connect()?;
        let tx = c.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        for (key, value) in &updates {
            let changed = tx.execute(
                "UPDATE kv SET v=?1 WHERE k=?2",
                params![value.to_string(), key],
            )?;
            ensure!(changed == 1, "Project record changed");
            let read: String = tx.query_row("SELECT v FROM kv WHERE k=?1", [key], |r| r.get(0))?;
            ensure!(
                serde_json::from_str::<V>(&read)? == *value,
                "Database readback mismatch"
            );
        }
        publish(stage, to, false)?;
        ensure!(
            hash_file(&to.join("main.blend"))? == sha,
            "Final file changed"
        );
        #[cfg(test)]
        interrupt_for_test("project-before-switch");
        tx.commit()?;
        Ok(())
    }
}

#[cfg(test)]
fn interrupt_for_test(point: &str) {
    if std::thread::current()
        .name()
        .is_some_and(|n| n.ends_with("storage::tests::migration_interrupt_child"))
        && std::env::var("WB_TEST_TRANSFER_INTERRUPT").as_deref() == Ok(point)
    {
        std::process::exit(75);
    }
}
