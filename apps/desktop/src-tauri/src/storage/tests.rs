//! Filesystem and database probes. These do not stand in for installed GUI tests.
use super::*;
use std::os::windows::fs::OpenOptionsExt;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .unwrap()
        .to_owned()
}

fn test_root(id: &str) -> Result<PathBuf> {
    uuid::Uuid::parse_str(id)?;
    Ok(repo().join("tmp").join(format!("storage-{id}")))
}

fn fixture(profile: &Path) -> Result<(App, String)> {
    let app = App::new(profile.to_owned(), PathBuf::new())?;
    let id = new_id();
    let dir = profile.join("projects").join(&id);
    for sub in ["assets", "recovery", "Codex", "output"] {
        fs::create_dir_all(dir.join(sub))?;
    }
    let model = dir.join("main.blend");
    fs::copy(repo().join("examples/kitchen/Kitchen-A.blend"), &model)?;
    fs::copy(&model, dir.join("recovery/checkpoint.blend"))?;
    fs::create_dir_all(dir.join("版本预留/暂存"))?;
    let sha = hash_file(&model)?;
    // Exercise content-addressed image migration without a private capture.
    let image = dir.join("assets/fixture.png");
    image::RgbImage::from_pixel(2, 2, image::Rgb([72, 136, 224])).save(&image)?;
    let asset = dir
        .join("assets")
        .join(format!("{}.png", hash_file(&image)?));
    fs::rename(&image, &asset)?;
    let local = new_id();
    let thread = new_id();
    fs::write(dir.join("Codex").join(&thread), [])?;
    app.db.set("recent", &json!(id))?;
    app.db.set(
        &format!("project:{id}"),
        &json!({"id":id,"name":"111","path":model,"sha256":sha}),
    )?;
    app.db.set(&format!("doc:{id}"),&json!({"sessions":[{"id":local,"agent":"codex","text":asset,"assets":[{"path":asset}]}],"active":local}))?;
    app.db.bind_thread(
        &id,
        &local,
        json!({"thread":thread,"cwd":dir.join("Codex"),"account":"0".repeat(64)}),
    )?;
    let job = new_id();
    let root = dir.join("jobs").join(&job);
    fs::create_dir_all(root.join("frames"))?;
    fs::copy(&model, root.join("input.blend"))?;
    let settings = json!({"folder":dir.join("output"),"format":"png","width":960,"height":540,"start":1,"end":120});
    let task = json!({"id":job,"project":id,"settings":settings,"root":root,"state":"paused","path":dir.join("output/first"),"sha256":sha});
    app.db.set(&format!("job:{job}"), &task)?;
    Ok((app, id))
}

fn transfer(app: &App, a: V) -> Result<V> {
    let mut request = a;
    let plan = app.call("storage_plan", request.clone())?;
    request["token"] = plan["token"].clone();
    app.call("storage_move", request)
}

#[test]
fn storage_guards() -> Result<()> {
    let root = test_root(&new_id())?;
    let (profile, target) = (root.join("origin"), root.join("destination"));
    fs::create_dir_all(&target)?;
    let (app, id) = fixture(&profile)?;
    let home = app.db.project_dir(&id)?;
    let a = json!({"kind":"project","parent":target,"id":id});
    assert!(app.call("storage_move", a.clone()).is_err());
    for name in [
        "CON",
        "LPT1",
        "com9.txt",
        "AUX.blend",
        "..",
        "bad.",
        " x",
        "x ",
        "a:b",
        "x?y",
        "b\\a",
    ] {
        assert!(
            app.call("project_preview", json!({"name":name})).is_err(),
            "{name}"
        );
    }
    assert!(app
        .call("project_preview", json!({"projectId":id}))
        .is_err());
    assert!(app
        .call("project_preview", json!({"parent":target.join("missing")}))
        .is_err());
    let p1 = app.call("project_preview", json!({"name":"111","parent":target}))?;
    let p2 = app.call("project_preview", json!({"name":"111","parent":target}))?;
    assert_eq!(p1["duplicate"], true);
    assert_ne!(p1["id"], p2["id"]);
    app.call(
        "storage_defaults",
        json!({"projects":target,"render":target,"output":target}),
    )?;
    let info = app.call("storage_info", json!({"id":id}))?;
    assert_eq!(info["defaults"]["output"], json!(target));
    let (work, out) = app.db.output_paths(&id, "")?;
    assert_eq!(work, target.join(&id).join("jobs"));
    assert_eq!(out, target.join(&id).join("output"));
    assert!(info["library"]["free"].as_u64().unwrap() > 0);
    let mut b = BTreeMap::new();
    let vol = volume(&target)?;
    let available = vol.free - MARGIN;
    reserve(&mut b, vol, available * 3 / 4)?;
    assert!(reserve(&mut b, volume(&home)?, available / 2).is_err());
    let settings = json!({"width":16384,"height":4096,"format":"png"});
    assert!(check_budget(&app.db, &home, &target, &settings, 1048574, "", 0).is_err());
    assert!(app
        .call(
            "storage_plan",
            json!({"kind":"project","id":id,"parent":home})
        )
        .is_err());
    let exclusive = File::options()
        .read(true)
        .share_mode(0)
        .open(home.join("main.blend"))?;
    assert!(transfer(&app, a.clone()).is_err());
    drop(exclusive);
    assert_eq!(app.db.project_dir(&id)?, home);
    fs::create_dir(target.join(&id))?;
    assert!(app.call("storage_plan", a).is_err());
    assert_eq!(app.db.project_dir(&id)?, home);
    assert!(home.join("main.blend").is_file());
    Ok(())
}

fn round_trip(root: &Path, first: &Path, second: &Path) -> Result<V> {
    let profile = root.join("profile");
    let (app, id) = fixture(&profile)?;
    let origin = app.db.verify_dir(&id)?;
    let expected = hash_file(&origin.join("main.blend"))?;
    let before = app.db.list("job:")?.remove(0);
    let first_request = json!({"id":id,"kind":"project","parent":first});
    let plan = app.call("storage_plan", first_request.clone())?;
    assert_eq!(plan["threads"], 1);
    let x = transfer(&app, first_request)?;
    assert_eq!(x["restart"], false);
    drop(app);
    let app = App::new(profile.clone(), PathBuf::new())?;
    assert_eq!(app.db.verify_dir(&id)?, first.join(&id));
    let moved = transfer(&app, json!({"kind":"library","parent":first}))?;
    assert_eq!(moved["restart"], true);
    assert!(app.call("prefs", json!({"prefs":{}})).is_err());
    drop(app);
    let app = App::new(profile.clone(), PathBuf::new())?;
    assert_eq!(app.db.root, first.join("Enargeia Library"));
    assert_eq!(app.db.verify_dir(&id)?, first.join(&id));
    let next = transfer(&app, json!({"kind":"project","parent":second,"id":id}))?;
    let library = transfer(&app, json!({"kind":"library","parent":second}))?;
    drop(app);
    let app = App::new(profile.clone(), PathBuf::new())?;
    assert_eq!(app.db.root, second.join("Enargeia Library"));
    let dest = app.db.verify_dir(&id)?;
    assert_eq!(dest, second.join(&id));
    for dir in [&origin, &first.join(&id), &dest] {
        assert_eq!(hash_file(&dir.join("main.blend"))?, expected);
        assert!(dir.join("版本预留/暂存").is_dir());
        assert!(dir.join("output").is_dir());
        check_budget(
            &app.db,
            &dir.join("jobs"),
            &dir.join("output"),
            &before["settings"],
            120,
            s(&before, "id"),
            0,
        )?;
        assert_eq!(hash_file(&dir.join("recovery/checkpoint.blend"))?, expected);
    }
    let job = app.db.list("job:")?.remove(0);
    assert_eq!(job["state"], "paused");
    assert_eq!(job["settings"], before["settings"]);
    assert_eq!(job["id"], before["id"]);
    assert_eq!(
        hash_file(&Path::new(s(&job, "root")).join("input.blend"))?,
        expected
    );
    let p = app.db.project(&id)?;
    let chat = &p["doc"]["sessions"][0];
    let copied = Path::new(s(&chat["assets"][0], "path"));
    assert!(copied.starts_with(&dest));
    assert_eq!(hash_file(copied)?, hash_file(Path::new(s(chat, "text")))?);
    let mut req = json!({"accountKey":"0".repeat(64),"session":chat["id"]});
    let old = app.conversation(&id, &mut req)?;
    assert_eq!(old.cwd, origin.join("Codex"));
    assert_eq!(old.binding["thread"], chat["thread"]);
    drop(old);
    drop(app);
    // Loss of the selected library must not initialize a blank database.
    let selected = second.join("Enargeia Library");
    let unavailable = second.join(new_id());
    fs::rename(&selected, &unavailable)?;
    assert!(App::new(profile.clone(), PathBuf::new()).is_err());
    assert!(!selected.exists());
    fs::rename(unavailable, &selected)?;
    let restored = App::new(profile.clone(), PathBuf::new())?;
    assert_eq!(restored.db.verify_dir(&id)?, dest);
    let route: V = serde_json::from_slice(&fs::read(profile.join(PROFILE_FILE))?)?;
    assert_eq!(route["path"], library["path"]);
    assert_eq!(route["previous"], moved["path"]);

    Ok(
        json!({"project":id,"sha256":expected,"firstFiles":x["verified"],"secondFiles":next["verified"],"oldCopiesReadBack":true,
      "libraryIntegrityCheck":true,"workingCopyHash":true,"pngShaVerified":true,"checkpointReadBack":true,
      "pausedSnapshotVerified":true,"draftTextUnchanged":true,"testThreadIdAndOriginalCwdPreserved":true,
      "missingLibraryRejected":true,"folderReturned":true,"restarts":4}),
    )
}

#[test]
fn project_and_index_restart() -> Result<()> {
    let root = test_root(&new_id())?;
    let a = root.join("目标 甲");
    let b = root.join("目标 乙");
    fs::create_dir_all(&a)?;
    fs::create_dir_all(&b)?;
    round_trip(&root, &a, &b)?;
    Ok(())
}

#[test]
#[ignore = "Explicit cross-volume test, requires new empty QA parent directories on D and E"]
fn cross_volume() -> Result<()> {
    let id = new_id();
    let root = test_root(&id)?;
    let mut targets = vec![];
    for k in ["WB_R11_D", "WB_R11_E"] {
        let parent = PathBuf::from(std::env::var_os(k).context("Missing QA drive")?);
        ensure!(
            parent.is_dir()
                && parent
                    .file_name()
                    .and_then(|x| x.to_str())
                    .is_some_and(
                        |v| v.starts_with("WB-R11-QA-") && uuid::Uuid::parse_str(&v[10..]).is_ok()
                    )
                && fs::read_dir(&parent)?.next().is_none(),
            "Use an empty isolated QA folder"
        );
        let dir = parent.join("只限测试 目录");
        fs::create_dir(&dir)?;
        targets.push(dir);
    }
    ensure!(
        volume(&targets[0])?.id != volume(&targets[1])?.id
            && volume(&targets[0])?.id != volume(&repo())?.id,
        "Expected distinct volumes"
    );
    let proof = round_trip(&root, &targets[0], &targets[1])?;
    println!("Actual filesystem test {proof}");
    std::fs::write(root.join("proof.json"), serde_json::to_vec_pretty(&proof)?)?;
    println!("Run {id}");
    Ok(())
}

#[test]
#[ignore = "Spawned by process_interruption. Never point at a user library."]
fn migration_interrupt_child() -> Result<()> {
    let root = test_root(&std::env::var("WB_TEST_TRANSFER_ID")?)?;
    let profile = root.join("isolated");
    ensure!(
        root.join("test.marker").is_file() && !profile.exists(),
        "Only run in a new test profile"
    );
    let (app, id) = fixture(&profile)?;
    let kind = std::env::var("WB_TEST_TRANSFER_KIND")?;
    transfer(
        &app,
        json!({"kind":kind,"id":id,"parent":root.join("target")}),
    )?;
    bail!("Fault did not trigger")
}

#[test]
fn process_interruption() -> Result<()> {
    for kind in ["project", "library"] {
        let run = new_id();
        let root = test_root(&run)?;
        let target = root.join("target");
        fs::create_dir_all(&target)?;
        File::create_new(root.join("test.marker"))?;
        let result = native::command(std::env::current_exe()?)
            .args([
                "storage::tests::migration_interrupt_child",
                "--exact",
                "--ignored",
            ])
            .env("WB_TEST_TRANSFER_ID", &run)
            .env("WB_TEST_TRANSFER_KIND", kind)
            .env(
                "WB_TEST_TRANSFER_INTERRUPT",
                format!("{kind}-before-switch"),
            )
            .output()?;
        if result.status.code() != Some(75) {
            bail!(
                "Fault did not trigger in {}: {}",
                kind,
                String::from_utf8_lossy(&result.stdout)
            );
        }
        let profile = root.join("isolated");
        let reopened = App::new(profile.clone(), PathBuf::new())?;
        let id = reopened.db.get("recent")?;
        let id = id.as_str().context("Missing project")?;
        assert_eq!(
            reopened.db.verify_dir(id)?,
            profile.join("projects").join(id)
        );
        assert_eq!(reopened.db.root, profile);
        assert!(!profile.join(PROFILE_FILE).exists());
        let published = if kind == "library" {
            target.join("Enargeia Library/index.sqlite3")
        } else {
            target.join(id).join("main.blend")
        };
        assert!(published.is_file());
        assert_eq!(reopened.db.list("job:")?[0]["state"], "paused");
        println!("{kind}: stopped with code 75 after staged copy. Original selected on restart.");
    }
    Ok(())
}

#[test]
#[ignore = "Requires a fresh write-denied test directory created by the harness"]
fn write_denied() -> Result<()> {
    let run = std::env::var("WB_TEST_DENIED")?;
    let root = test_root(&run)?;
    let target = root.join("read-only");
    let app = App::new(root.join("profile"), PathBuf::new())?;
    assert!(target.is_dir());
    assert_eq!(
        File::create_new(target.join("probe"))
            .expect_err("Folder must be write-denied")
            .kind(),
        std::io::ErrorKind::PermissionDenied
    );
    assert!(app
        .call("storage_defaults", json!({"projects":target}))
        .is_err());
    assert!(app
        .call("project_preview", json!({"name":"111","parent":target}))
        .is_err());
    assert!(app
        .call("storage_plan", json!({"kind":"library","parent":target}))
        .is_err());
    assert!(fs::read_dir(target)?.next().is_none());
    Ok(())
}
