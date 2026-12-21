#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod assets;
mod decode;
mod reference_bridge;
mod references;
mod conversation;
mod db;
mod focus;
mod framebus;
mod library;
mod storage;
mod native;
mod playback;
mod tools;
mod render;
#[cfg(test)]
mod tests;
use anyhow::{bail, ensure, Context, Result};
use db::Store;
use native::Link;
use serde_json::{json, Value as V};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex, RwLock},
    time::{Duration, Instant},
};
use tauri::Manager;
fn s<'a>(v: &'a V, k: &str) -> &'a str {
    v[k].as_str().unwrap_or_default()
}
// The renderer can request this one build-time link, never supply its own URL.
fn checked_repository(url: &str) -> Option<&str> {
    let (owner, project) = url.strip_prefix("https://github.com/")?.split_once('/')?;
    if !(1..=39).contains(&owner.len())
        || owner.starts_with('-')
        || owner.ends_with('-')
        || owner.contains("--")
        || !owner.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
        || !(1..=100).contains(&project.len())
        || matches!(project, "." | "..")
        || !project.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.'))
    {
        return None;
    }
    Some(url)
}

fn repository() -> Option<&'static str> {
    option_env!("VITE_ENARGEIA_REPOSITORY").and_then(checked_repository)
}

#[test]
fn github_repository_link_is_restricted() {
    let good = "https://github.com/test-owner/enargeia-studio";
    assert_eq!(checked_repository(good), Some(good));
    for bad in [
        "", "file:///somewhere", "https://github.com.evil.invalid/o/r",
        "https://github.com/o/..", "https://github.com/o/r/path",
        "https://github.com/o/r?q=v", "https://github.com/o/r#hash",
        "https://github.com//r", "https://github.com/o/",
    ] {
        assert_eq!(checked_repository(bad), None);
    }
}

fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}
fn unverified_write(error: &anyhow::Error) -> bool {
    // MCP tracks the dispatch boundary even if the transport or addon changes
    // its wording. Native file RPC can also lose a reply during I/O or parsing.
    if let Some(mcp) = error.downcast_ref::<wb_agents::McpWriteError>() {
        return matches!(mcp, wb_agents::McpWriteError::Uncertain(_));
    }
    let message = error.to_string().to_lowercase();
    error.is::<std::io::Error>()
        || error.is::<serde_json::Error>()
        || message.contains("timeout")
        || message.contains("disconnected")
        || message.contains("check result. recovery")
}
#[test]
fn write_gate_follows_dispatch_boundary() {
    use wb_agents::McpWriteError;
    assert!(!unverified_write(
        &McpWriteError::NotSent("timeout".into()).into()
    ));
    for reason in [
        "Missing receipt",
        "Malformed receipt",
        "MCP receipt mismatch",
        "partial execution",
        "",
    ] {
        assert!(unverified_write(
            &McpWriteError::Uncertain(reason.into()).into()
        ));
    }
    assert!(unverified_write(&std::io::Error::other("read").into()));
    assert!(unverified_write(
        &serde_json::from_slice::<V>(b"{").unwrap_err().into()
    ));
}
fn hash_file(p: &Path) -> Result<String> {
    let mut hasher = Sha256::new();
    std::io::copy(&mut File::open(p)?, &mut hasher)?;
    Ok(format!("{:x}", hasher.finalize()))
}
fn unique_target(state: &V, id: &V) -> bool {
    id.as_str().is_some_and(|s| !s.is_empty())
        && state["objects"]
            .as_array()
            .is_some_and(|objects| objects.iter().filter(|o| o["id"] == *id).count() == 1)
}
fn frozen_targets(scene: &V, state: &V) -> Result<Vec<V>> {
    ensure!(
        scene["version"] == state["version"]
            && (scene["instance"].is_null() || scene["instance"] == state["instance"])
            && (scene["camera"].is_null() || scene["camera"] == state["camera"])
            && (scene["cameraId"].is_null() || scene["cameraId"] == state["cameraId"]),
        "Scene changed. Attach again."
    );
    let mut targets = vec![];
    if !scene["refs"].is_null() {
        for r in scene["refs"].as_array().context("Invalid references")? {
            // Imported images and text have no Blender identity.
            if r["frame"].is_null() && r["version"].is_null() && r["selected"].is_null() {
                continue;
            }
            ensure!(
                r["version"] == state["version"]
                    && r["instance"] == state["instance"]
                    && (r["camera"].is_null() || r["camera"] == state["camera"])
                    && (r["cameraId"].is_null() || r["cameraId"] == state["cameraId"]),
                "Stale reference. Attach again."
            );
            if !r["selected"].is_null() {
                let id = &r["selected"]["id"];
                ensure!(unique_target(state, id), "Target changed. Attach again.");
                if !targets.contains(id) {
                    targets.push(id.clone());
                }
            }
        }
    }
    // A bare selection is frozen at confirmation. A subsequent click on a
    // different object must never redirect a pending command.
    if targets.is_empty() && !scene["selected"].is_null() {
        let id = &scene["selected"]["id"];
        ensure!(unique_target(state, id), "Selection missing or ambiguous. Select again.");
        if scene["expandSelection"] != true {
            targets.push(id.clone());
        }
    } else {
        ensure!(scene["expandSelection"] != true, "Cannot expand attached references");
    }
    Ok(targets)
}

fn holds_writer(task: &V) -> bool {
    task["running"] == true || task["operations"].as_array().is_some_and(|ops| !ops.is_empty())
}

fn check_proposal(task: &V, project: &str, state: &V, request: &V) -> Result<()> {
    ensure!(
        request["approved"] == true
            && task["running"] == false
            && task["stopping"] != true
            && task["id"] == project
            && task["instance"] == state["instance"]
            && task["camera"] == state["camera"]
            && (task["cameraId"].is_null() || task["cameraId"] == state["cameraId"])
            && (task["expanded"] == true) == (request["expanded"] == true)
            && task["chatOnly"] != true
            && task["version"] == state["version"]
            && task["version"] == request["version"]
            && task["opId"] == request["opId"]
            && task["operations"] == request["operations"],
        "Proposal expired or changed"
    );
    let targets = task["targets"]
        .as_array()
        .context("Missing proposal scope")?;
    let ops = request["operations"]
        .as_array()
        .context("Invalid operations")?;
    ensure!(!ops.is_empty(), "Empty proposal");
    ensure!(
        targets.iter().all(|id| unique_target(state, id))
            && (targets.is_empty()
                || ops
                    .iter()
                    .all(|op| matches!(op["op"].as_str(), Some("material" | "move" | "delete"))
                         && targets.contains(&op["id"]))),
        "Proposal target changed or outside attached references"
    );
    Ok(())
}

#[test]
fn approval_is_bound_to_frozen_targets_and_task() -> Result<()> {
    let current = json!({"version":3,"instance":"here","camera":"Shot","objects":[{"id":"a"},{"id":"b"}],"selected":{"id":"b"}});
    let scene = json!({"version":3,"instance":"here","camera":"Shot","refs":[
        {"frame":60,"version":3,"instance":"here","selected":{"id":"a"}}, {"name":"sketch.png"}
    ]});
    let targets = frozen_targets(&scene, &current)?;
    assert_eq!(targets, vec![json!("a")]);
    let ops = json!([{"op":"material","id":"a","color":[0.2,0.3,0.2]}]);
    let mut task = json!({"id":"project","instance":"here","camera":"Shot","version":3,"running":false,
        "targets":targets,"operations":ops,"opId":new_id()});
    let mut request = json!({"opId":task["opId"],"version":3,"operations":ops,"approved":true});
    check_proposal(&task, "project", &current, &request)?;
    assert!(check_proposal(&task, "other", &current, &request).is_err());
    let mut changed_camera = current.clone();
    changed_camera["camera"] = json!("Other shot");
    assert!(check_proposal(&task, "project", &changed_camera, &request).is_err());
    for (key, value) in [
        ("approved", json!(false)),
        ("version", json!(2)),
        ("opId", json!(new_id())),
        ("operations", json!([])),
    ] {
        let mut invalid = request.clone();
        invalid[key] = value;
        assert!(check_proposal(&task, "project", &current, &invalid).is_err());
    }
    let mut duplicate = current.clone();
    duplicate["objects"][1]["id"] = json!("a");
    assert!(frozen_targets(&scene, &duplicate).is_err());
    assert!(check_proposal(&task, "project", &duplicate, &request).is_err());
    task["operations"][0]["id"] = json!("b");
    request["operations"][0]["id"] = json!("b");
    assert!(check_proposal(&task, "project", &current, &request).is_err());

    // The internal single-turn callers submit both sides without an opId.
    let camera = json!([{"op":"camera","create":"New shot"}]);
    let unbound = json!({"id":"project","instance":"here","camera":"Shot","version":3,"running":false,
        "targets":frozen_targets(&json!({"version":3,"objects":[]}),&current)?,"operations":camera});
    check_proposal(
        &unbound,
        "project",
        &current,
        &json!({"approved":true,"version":3,"operations":camera}),
    )
}

#[test]
fn r11_selection_survives_reselection_and_requires_a_bounded_approval() -> Result<()> {
    let state = json!({"version":5,"instance":"s","camera":"M","cameraId":"c","objects":[{"id":"A"},{"id":"B"}],"selected":{"id":"B"}});
    let mut scene = json!({"version":5,"instance":"s","camera":"M","cameraId":"c","selected":{"id":"A"},"refs":[{"name":"ref.jpg"}]});
    let ids = frozen_targets(&scene, &state)?;
    assert_eq!(ids, vec![json!("A")]);
    let mut task = json!({"version":5,"instance":"s","camera":"M","cameraId":"c","targets":ids,
        "id":"p","opId":"123","running":false,"operations":[{"op":"material","id":"A"}]});
    let mut request = json!({"version":5,"opId":"123","approved":true,"operations":task["operations"]});
    assert!(holds_writer(&task));
    check_proposal(&task, "p", &state, &request)?;
    let mut stale = state.clone();
    stale["cameraId"] = json!("other");
    assert!(frozen_targets(&scene, &stale).is_err());
    assert!(check_proposal(&task, "p", &stale, &request).is_err());
    for bad in [json!({"op":"delete","id":"B"}), json!({"op":"camera","id":"A"}), json!({"op":"create"}), json!({"op":"material"})] {
        task["operations"] = json!([bad]);
        request["operations"] = task["operations"].clone();
        assert!(check_proposal(&task, "p", &state, &request).is_err());
    }
    scene["expandSelection"] = json!(true);
    task["expanded"] = json!(true);
    task["targets"] = json!(frozen_targets(&scene, &state)?);
    task["operations"] = json!([{"op":"move","id":"B","delta":[1,0,0]}]);
    request["operations"] = task["operations"].clone();
    assert!(check_proposal(&task, "p", &state, &request).is_err());
    request["expanded"] = json!(true);
    check_proposal(&task, "p", &state, &request)?;
    task["chatOnly"] = json!(true);
    assert!(check_proposal(&task, "p", &state, &request).is_err());
    scene["refs"] = json!([{"version":5,"instance":"s","frame":60,"selected":{"id":"A"}}]);
    assert!(frozen_targets(&scene, &state).is_err());
    scene["expandSelection"] = json!(false);
    stale["objects"] = json!([{"id":"A"},{"id":"A"}]);
    assert!(frozen_targets(&scene, &stale).is_err());
    Ok(())
}

#[test]
fn decline_and_changed_permissions_invalidate_completed_proposal() -> Result<()> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../tmp")
        .join(new_id());
    let app = App::new(dir, PathBuf::new())?;
    let op = new_id();
    let pending = json!({"opId":op,"running":false,"operations":[{"op":"delete","id":"a"}]});
    *app.awaiting.lock().unwrap() = Some(pending.clone());
    assert!(app.call("agent_stop", json!({"opId":new_id()})).is_err());
    assert!(app.awaiting.lock().unwrap().is_some());
    app.call("agent_stop", json!({"opId":op}))?;
    assert!(app.awaiting.lock().unwrap().is_none());
    assert_eq!(app.call("agent_poll", json!({"opId":op}))?["state"], "idle");
    app.call("prefs", json!({"prefs":{"permission":"ask"}}))?;
    *app.awaiting.lock().unwrap() = Some(pending);
    app.call(
        "prefs",
        json!({"prefs":{"permission":"ask","language":"en"}}),
    )?;
    assert!(app.awaiting.lock().unwrap().is_some());
    app.call("prefs", json!({"prefs":{"permission":"auto"}}))?;
    assert!(app.awaiting.lock().unwrap().is_none());
    Ok(())
}

struct App {
    lifecycle: RwLock<()>,
    storage: storage::Gate,
    db: Arc<Store>,
    resources: PathBuf,
    link: Mutex<Option<Link>>,
    frames: RwLock<Option<PathBuf>>,
    queue: Arc<render::Queue>,
    agent: wb_agents::Agent,
    awaiting: Mutex<Option<V>>,
}
impl App {
    fn new(data: PathBuf, resources: PathBuf) -> Result<Self> {
        let (storage,store)=storage::Gate::open(data)?;
        let db=Arc::new(store);
        render::restore(&db)?;
        let queue = Arc::new(render::Queue::new(db.clone(), resources.join("worker.py")));
        Ok(Self {
            lifecycle: RwLock::new(()),
            storage,
            db,
            resources,
            link: Mutex::new(None),
            frames: RwLock::new(None),
            queue,
            agent: wb_agents::Agent::new(),
            awaiting: Mutex::new(None),
        })
    }
    fn open(&self, a: &V) -> Result<V> {
        let mut link = self.link.lock().unwrap();
        ensure!(link.is_none(), "Please close the active project first");
        let mut exe = PathBuf::from(s(a, "blender"));
        if exe.as_os_str().is_empty() {
            exe = native::choices()
                .into_iter()
                .next()
                .context("Blender missing")?;
        }
        let fresh = s(a, "id").is_empty();
        let (id,dir)=if fresh{
            let (id,dir,_)=self.db.new_location(a)?;
            (id,dir)
        } else {
            let id=s(a,"id");
            (id.to_owned(),self.db.verify_dir(id)?)
        };
        let file = dir.join("main.blend");
        let key = format!("project:{id}");
        let mut source = String::new();
        if fresh {
            fs::create_dir(&dir)?;
            storage::project_marker(&dir,&id)?;
            fs::create_dir(dir.join("assets"))?;
            source = if a["sample"] == true {
                self.resources
                    .join("Kitchen-A.blend")
                    .to_string_lossy()
                    .into_owned()
            } else {
                s(a, "path").into()
            };
            let src = Path::new(&source);
            if !source.is_empty() {
                ensure!(
                    src.is_absolute()
                        && src
                            .extension()
                            .is_some_and(|e| e.eq_ignore_ascii_case("blend"))
                        && src.is_file(),
                    "Choose a .blend file"
                );
                std::io::copy(&mut File::open(src)?, &mut File::create_new(&file)?)?;
            }
            let name = if s(a, "name").trim().is_empty() {
                src.file_stem()
                    .and_then(|x| x.to_str())
                    .unwrap_or("Untitled")
            } else {
                s(a, "name")
            };
            self.db
                .set(&key, &json!({"id":id,"path":file,"name":name,"storageVersion":1}))?;
        } else {
            ensure!(
                file.exists() && self.db.get(&key)?["path"] == json!(file),
                "Project file moved. Reopen its .blend file as a new working copy."
            );
        }
        let mut live = Link::launch(
            &dir,
            &id,
            &exe,
            &self.resources.join("addon/bridge.py"),
            &source,
        )?;
        if fresh {
            live.rpc("save", json!({}))?;
        }
        let mut item = self.db.get(&key)?;
        item["sha256"] = json!(hash_file(&file)?);
        self.db.set(&key, &item)?;
        if fresh && a["makeDefault"]==true {
            self.db.set_defaults(&json!({"projects":dir.parent()}))?;
        }
        let p = self.db.project(&id)?;
        self.db.set("recent", &json!(id))?;
        self.db.set("unclean", &json!(true))?;
        *self.frames.write().unwrap() = Some(live.dir.clone());
        *link = Some(live);
        Ok(p)
    }
    fn agent_call(&self, act: &str, mut a: V) -> Result<V> {
        if act == "agent_status" {
            a = json!({});
            if let Some(link) = self.link.lock().unwrap().as_ref() {
                a = json!({"sessionDir":link.dir,"instance":link.instance});
            }
        }
        if matches!(act,"agent_start"|"agent_inspect") {
            let mut guard = self.link.lock().unwrap();
            let project = match guard.as_ref() {
                Some(l) => l.id.clone(),
                None => self.db.get("scratch")?.as_str().context("No active workspace")?.to_owned(),
            };
            ensure!(a["project"].is_null() || a["project"]==project,"Project changed");
            if act=="agent_inspect" {
                let session=self.conversation(&project,&mut a)?;
                drop(guard);
                return wb_agents::inspect_session(session).map_err(anyhow::Error::msg);
            }
            let chat_only = a["chatOnly"]==true;
            let discussion = a["discussion"]==true;
            let expanded = !chat_only && a["scene"]["expandSelection"]==true;
            ensure!(!discussion || (matches!(a["agent"].as_str(),Some("codex"|"claude")) && !expanded), "Invalid discussion scope");
            let (st, targets) = if chat_only {
                ensure!(a["scene"]["refs"].as_array().is_none_or(|refs|refs.iter().all(|r|
                    r["frame"].is_null() && r["selected"].is_null())), "Remove stale scene references first");
                (V::Null, Vec::new())
            } else {
                let link = guard.as_mut().context("No project")?;
                let st = link.rpc("state", json!({}))?;
                ensure!(st["lensBusy"] != true, "Finish lens editing first");
                let targets = frozen_targets(&a["scene"], &st)?;
                (st, targets)
            };
            let op = a["opId"].clone();
            if !op.is_null() {
                uuid::Uuid::parse_str(op.as_str().context("Invalid task ID")?)?;
            }
            let dir = self.db.project_dir(&project)?.join("assets");
            if let Some(images) = a["images"].as_array() {
                for path in images {
                    let f = assets::owned(&dir, path.as_str().context("Expected image")?)?;
                    ensure!(
                        matches!(
                            f.extension().and_then(|v| v.to_str()),
                            Some("png" | "jpg" | "jpeg" | "webp")
                        ) && f.file_stem().unwrap() == hash_file(&f)?.as_str(),
                        "Image changed"
                    );
                }
            }
            let thread = s(&a, "thread");
            if !thread.is_empty() {
                ensure!(
                    self.db.get(&format!("thread:{thread}"))? == project,
                    "Session unavailable. Start another chat."
                );
            }
            let mut slot = self.awaiting.lock().unwrap();
            ensure!(
                slot.as_ref().is_none_or(|t| !holds_writer(t)),
                "Agent busy"
            );
            let session = if a["agent"]=="codex" && a["session"].is_string() {
                Some(self.conversation(&project,&mut a)?)
            } else {None};
            let bound=session.is_some();
            let scope=reference_bridge::bind(self.db.clone(),&a)?;
            let result = self.agent.start_scoped(act, a,session,scope).map_err(anyhow::Error::msg)?;
            *slot = Some(
                json!({"id":project,"instance":st["instance"],"version":st["version"],"running":true,
                    "chatOnly":chat_only || discussion,"bound":bound,"expanded":expanded,"cameraId":st["cameraId"],
                    "camera":st["camera"],"targets":targets,"opId":op}),
            );
            return Ok(result);
        }
        if matches!(act,"agent_status"|"agent_identity") {
            return self.agent.call(act, a).map_err(anyhow::Error::msg);
        }
        let mut guard = self.awaiting.lock().unwrap();
        let Some(current) = guard.as_ref() else {
            // The adapter retains its last reply. Never expose that reply after
            // a rejection, permission change, successful apply or project close.
            return Ok(json!({"state":"idle","operations":[],"text":"","events":[]}));
        };
        ensure!(current["opId"] == a["opId"], "Agent task changed");
        if act == "agent_stop" && current["running"] != true {
            *guard = None;
            return Ok(json!({"state":"stopped","operations":[],"text":"","events":[]}));
        }
        let op = current["opId"].clone();
        let mut reply = self.agent.call(act, a).map_err(anyhow::Error::msg)?;
        if act == "agent_stop" {
            if let Some(task) = guard.as_mut() {
                task["stopping"] = json!(true);
                task["operations"] = V::Null;
            }
            drop(guard);
            for _ in 0..160 {
                let status = self.agent_call("agent_poll", json!({"opId":op}))?;
                if status["state"] != "running" {
                    return Ok(status);
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            bail!("Stop pending. Check status before editing.");
        }
        if act == "agent_poll" {
            if let Some(task) = guard.as_mut() {
                if task["running"] == true && reply["state"] != "running" {
                    if task["bound"] != true && !s(&reply, "thread").is_empty() {
                        self.db
                            .set(&format!("thread:{}", s(&reply, "thread")), &task["id"])?;
                    }
                    task["running"] = json!(false);
                    if reply["state"] == "done" && task["stopping"] != true && task["chatOnly"]!=true {
                        task["operations"] = reply["operations"].clone();
                    }
                }
                if task["stopping"] == true && reply["state"] != "running" {
                    reply["state"] = json!("stopped");
                    reply["operations"] = json!([]);
                    reply["text"] = json!("");
                }
            }
        }
        Ok(reply)
    }
    fn call(&self, act: &str, a: V) -> Result<V> {
        if act=="storage_move" {
            let _freeze=self.lifecycle.write().unwrap();
            self.storage.writable()?;
            return self.move_storage(&a);
        }
        let _allow = self.lifecycle.read().unwrap();
        if self.storage.writable().is_err() {
            if act=="close" {return Ok(json!({}));}
            if !matches!(act,"jobs"|"bootstrap"|"storage_info"|"launch_prefs"|"agent_identity"|"agent_status"|"codecs") {
                self.storage.writable()?;
            }
        }
        let db = &self.db;
        let id = s(&a, "id");
        match act {
            "ref_clipboard" => return reference_bridge::clipboard(),
            "ref_import"|"ref_status"|"ref_cancel"|"ref_select"|"ref_revoke"|"ref_list"|"ref_read"|"ref_clone" => return self.reference_call(act,&a),
            "launch_prefs" => return Ok(json!({"prefs":db.get("prefs")?,"testRun":self.storage.test_run()})),
            "storage_info" => return db.storage_info(id),
            "project_preview" => return db.project_preview(&a),
            "storage_defaults" => return db.set_defaults(&a),
            "storage_plan" => return self.plan_storage(&a),
            "repository" => return Ok(json!(repository())),
            "open_repository" => {
                let url = repository().context("No GitHub repository configured")?;
                native::command("explorer.exe").arg(url).spawn()?;
            }
            "open_release" => {
                let url = wb_updater::release_page(s(&a, "version")).context("Invalid release version")?;
                native::command("explorer.exe").arg(url).spawn()?;
            }
            "open_contact" => {
                native::command("explorer.exe").arg("https://orcid.org/0009-0007-7914-0207").spawn()?;
            }
            "codecs" => return Ok(tools::codecs()),
            "bootstrap" => {
                let blenders = native::choices();
                let prefs = db.get("prefs")?;
                // A manually chosen portable installation may be outside our search roots.
                let selected = s(&prefs, "blender");
                let blender_missing = !selected.is_empty() && !Path::new(selected).is_file();
                let recent = db.get("recent")?;
                let mut all = db.list("project:")?;
                for project in &mut all {
                    project["missing"] = json!(!Path::new(s(project, "path")).is_file());
                }
                let project = recent.as_str().and_then(|id| db.project(id).ok());
                return Ok(
                    json!({"testRun":self.storage.test_run(),"blenders":blenders,"blender":blenders.first().cloned().unwrap_or_default(),"ffmpeg":native::find("ffmpeg.exe").is_some()&&native::find("ffprobe.exe").is_some(),"projects":all,"unlisted":db.list("unlisted:")?,"project":project,"prefs":prefs,"blenderMissing":blender_missing,"visible":self.link.lock().unwrap().as_ref().is_some_and(|l|l.visible),"unclean":db.get("unclean")?==true}),
                );
            }
            "prefs" => {
                ensure!(a["prefs"].is_object(), "Invalid settings");
                // Serialize permission changes with dispatch and task completion.
                let mut link = self.link.lock().unwrap();
                let mut proposal = self.awaiting.lock().unwrap();
                let changed = db.get("prefs")?["permission"].as_str().unwrap_or("ask")
                    != a["prefs"]["permission"].as_str().unwrap_or("ask");
                db.set("prefs", &a["prefs"])?;
                if changed {
                    if let Some(l) = link.as_mut() {
                        let _ = l.rpc("lens_clear", json!({}));
                    }
                }
                if changed && proposal.as_ref().is_some_and(|t| t["running"] != true) {
                    *proposal = None;
                }
            }
            "chat_space" => return self.scratch(),
            "persist" => {
                ensure!(
                    a["doc"].is_object() && (db.get(&format!("project:{id}"))?["id"] == id
                        || db.get("scratch")?==id),
                    "Invalid project"
                );
                db.set(&format!("doc:{id}"), &a["doc"])?;
            }
            "diagnostics" => return self.diag(),
            "export_diagnostics" => return self.export_diag(&a),
            "cache" => return self.cache(None),
            "clear_cache" => return self.cache(Some(&a)),
            "relocate" => return self.relocate(id, Path::new(s(&a, "folder"))),
            "forget" | "relist" => {
                let guard = self.link.lock().unwrap();
                ensure!(
                    guard.as_ref().is_none_or(|link| link.id != id),
                    "Close this project first"
                );
                db.set_listed(id, act == "relist")?;
            }
            "open" => return self.open(&a),
            "jobs" => return self.queue.list(),
            "job" => return self.queue.control(a),
            "preview" => {
                let j = db.get(&format!("job:{id}"))?;
                ensure!(j["state"] == "done", "Job not completed");
                let n = a["frame"].as_i64().context("Frame missing")?;
                return Ok(json!({"dataUrl":render::preview(&j,n)?}));
            }
            "agent_start" | "agent_poll" | "agent_status" | "agent_stop" | "agent_inspect" | "agent_identity" => {
                return self.agent_call(act, a)
            }
            "close" => {
                let mut g = self.link.lock().unwrap();
                ensure!(
                    self.awaiting
                        .lock()
                        .unwrap()
                        .as_ref()
                        .is_none_or(|b| b["running"] != true),
                    "Stop running Agent before closing"
                );
                if let Some(l) = g.as_mut() {
                    l.close(a["discard"] == true)?;
                    let key = format!("project:{}", l.id);
                    let mut item = db.get(&key)?;
                    if item.is_object() {
                        if let Ok(hash) = hash_file(Path::new(s(&item, "path"))) {
                            item["sha256"] = json!(hash);
                            db.set(&key, &item)?;
                        }
                    }
                }
                *g = None;
                *self.frames.write().unwrap() = None;
                *self.awaiting.lock().unwrap() = None;
                db.set("unclean", &json!(false))?;
            }
            _ => {
                let mut g = self.link.lock().unwrap();
                let l = g.as_mut().context("Blender disconnected")?;
                if a["instance"].is_string() {
                    ensure!(a["instance"] == l.instance, "Stale Blender instance");
                }
                let home=l.dir.parent().and_then(Path::parent).context("Missing project root")?;
                let dir = home.join("assets");
                match act {
                    "recoveries" => {
                        let root = home.join("recovery");
                        let mut items = vec![];
                        if root.is_dir() {
                            for entry in fs::read_dir(root)?.flatten() {
                                let file = entry.path();
                                if file.extension().is_some_and(|x| x == "blend") && file.is_file()
                                {
                                    items.push(json!({"path":file,"name":entry.file_name().to_string_lossy(),"time":entry.metadata()?.modified()?.duration_since(std::time::UNIX_EPOCH)?.as_millis()}));
                                }
                            }
                        }
                        items.sort_by_key(|x| std::cmp::Reverse(x["time"].as_u64()));
                        return Ok(json!(items));
                    }
                    "asset" => {
                        let f = assets::owned(&dir, s(&a, "path"))?;
                        return Ok(json!({"dataUrl":assets::preview(&f,1800)?}));
                    }
                    "import" => return assets::import(&dir, &a),
                    "visible" => {
                        if a["show"] == true {
                            l.rpc("lens_clear", json!({}))?;
                        }
                        l.show(a["show"] == true)?;
                    }
                    "save_as" => {
                        let path = Path::new(s(&a, "path"));
                        ensure!(
                            path.is_absolute()
                                && path
                                    .extension()
                                    .is_some_and(|x| x.eq_ignore_ascii_case("blend"))
                                && !path.exists(),
                            "Choose a new .blend file"
                        );
                        return l.rpc("snapshot", json!({"path":path}));
                    }
                    "enqueue" => return self.queue.enqueue(l, a),
                    "state" | "views" | "seek" | "path" | "pose" | "navigate" | "select"
                    | "shade" => return l.rpc(act, a),
                    "capture" => {
                        let mut cap = l.rpc(act, a)?;
                        let p = assets::owned(&l.dir, s(&cap, "path"))?;
                        let asset = assets::import(&dir, &json!({"path":p}))?;
                        cap.as_object_mut()
                            .context("Invalid capture")?
                            .extend(asset.as_object().unwrap().clone());
                        return Ok(cap);
                    }
                    "lens_begin" | "lens_preview" | "lens_cancel" => {
                        focus::validate(act, &a, &l.id, &l.instance)?;
                        if act != "lens_cancel" {
                            ensure!(
                                db.get("prefs")?["permission"] != "read"
                                    && !l.visible
                                    && !l.uncertain
                                    && self.awaiting.lock().unwrap().as_ref()
                                        .is_none_or(|b| !holds_writer(b)),
                                "Lens is read-only or busy"
                            );
                        }
                        return l.rpc(act, a);
                    }
                    "move" | "delete" | "undo" | "camera" | "apply" | "save" | "lens_commit" => {
                        if act == "lens_commit" {
                            focus::validate(act, &a, &l.id, &l.instance)?;
                        }
                        let prefs = db.get("prefs")?;
                        ensure!(
                            prefs["permission"] != "read"
                                && (act == "lens_commit"
                                    || a["approved"] == true
                                    || (prefs["permission"] == "auto"
                                        && !matches!(act, "apply" | "delete"))
                                    || act == "save"),
                            "Write permission required"
                        );
                        ensure!(
                            !l.uncertain,
                            "Unverified write. Review the scene in Blender before reconnecting."
                        );
                        let op = if let Some(raw) = a["opId"].as_str() {
                            uuid::Uuid::parse_str(raw)?.to_string()
                        } else {
                            new_id()
                        };
                        let ver = a["version"].as_i64().unwrap_or(-1);
                        ensure!(!l.visible, "Hide Blender before editing here");
                        if act != "save" {
                            ensure!(
                                self.awaiting
                                    .lock()
                                    .unwrap()
                                    .as_ref()
                                    .is_none_or(|b| if act == "apply" { b["running"] != true } else { !holds_writer(b) }),
                                "Agent busy"
                            );
                            let cur = l.rpc("state", json!({}))?;
                            ensure!(cur["version"] == ver, "Stale project version");
                            if act == "apply" {
                                let mut proposal = self.awaiting.lock().unwrap();
                                let task = proposal.as_ref().context("No proposal")?;
                                check_proposal(task, &l.id, &cur, &a)?;
                                *proposal = None;
                            }
                        }
                        db.begin(&op, &l.id, act, ver)?;
                        let result = if act == "apply" {
                            wb_agents::mcp_apply_checked(&l.dir, &l.instance, &op, a)
                                .map_err(anyhow::Error::new)
                        } else {
                            l.rpc_with(&op, act, a, 60)
                        };
                        if let Err(e) = &result {
                            l.uncertain = unverified_write(e);
                        }
                        if let Err(e) = db.finish(
                            &op,
                            if result.is_ok() {
                                "ack"
                            } else if l.uncertain {
                                "unknown"
                            } else {
                                "error"
                            },
                        ) {
                            l.uncertain = true;
                            return Err(e.context(
                                "Write log unavailable. Inspect Blender before reconnecting.",
                            ));
                        }
                        return result;
                    }
                    _ => bail!("Unsupported action"),
                }
            }
        }
        Ok(json!({}))
    }
}
#[tauri::command]
async fn workbench(
    state: tauri::State<'_, Arc<App>>,
    action: String,
    args: V,
) -> Result<V, String> {
    if action=="agent_start" && args["agent"]=="codex"
        && (!args["opId"].is_string() || !args["session"].is_string() || !args["project"].is_string()) {
        return Err("Missing local Codex session".into());
    }
    let app = state.inner().clone();
    tokio::task::spawn_blocking(move || app.call(&action, args).map_err(|e| format!("{e:#}")))
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn viewport(
    state: tauri::State<'_, Arc<App>>,
    view: String,
    generation: u32,
) -> Result<tauri::ipc::Response, String> {
    let dir = state.frames.read().unwrap().clone().ok_or("No viewport")?;
    native::frame(&dir, &view, generation)
        .map(tauri::ipc::Response::new)
        .map_err(|e| e.to_string())
}
#[tauri::command]
async fn check_update(app: tauri::AppHandle) -> Result<V, String> {
    wb_updater::check(&app).await
}
#[tauri::command]
async fn install_update(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<App>>,
    version: String,
) -> Result<(), String> {
    let busy = || {
        state.link.lock().unwrap().is_some()
            || state.queue.busy()
            || state
                .awaiting
                .lock()
                .unwrap()
                .as_ref()
                .is_some_and(|x| x["running"] == true)
    };
    if busy() {
        return Err("Close the project and stop background jobs first".into());
    }
    let update = wb_updater::download(&app, &version).await?;
    let _block = state
        .lifecycle
        .write()
        .map_err(|_| "Application is closing")?;
    if busy() {
        return Err("Background operations started. Update deferred".into());
    }
    update.install()
}
fn main() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(wb_updater::plugin())
        .setup(|app| {
            let mut root = app.path().app_local_data_dir()?;
            // Test and QA profiles are isolated. Never accept an arbitrary data path.
            let args: Vec<_> = std::env::args().collect();
            // EdgeDriver sorts switches and may turn a positional UUID into --UUID.
            if let Some(spec) = args.iter().find(|x| x.starts_with("--test-library")) {
                let run = if let Some(id) = spec.strip_prefix("--test-library=") {
                    uuid::Uuid::parse_str(id)?
                } else {
                    let mut ids = args.iter().skip(1).filter_map(|x| uuid::Uuid::parse_str(x.trim_start_matches('-')).ok());
                    let id = ids.next().context("Test library UUID required")?;
                    if ids.next().is_some() { return Err("Ambiguous test profile".into()); }
                    id
                };
                root = root.join("TestRuns").join(run.to_string());
            }
            let host = match App::new(root, app.path().resource_dir()?) {
                Ok(host)=>host,
                Err(err)=>{
                    use windows::{core::HSTRING,Win32::UI::WindowsAndMessaging::{MessageBoxW,MB_ICONERROR}};
                    let body=format!("工作台资料库不可用。请接回原磁盘或关闭其他工作台。\nReconnect the library disk or close other instances.\n{err:#}");
                    unsafe { let _=MessageBoxW(None,&HSTRING::from(body),&HSTRING::from("Enargeia"),MB_ICONERROR); }
                    return Err(err.into());
                }
            };
            tools::restore(&host.db)?;
            app.manage(Arc::new(host));
            if let Some(window)=app.get_webview_window("main"){
                std::thread::spawn(move||{
                    std::thread::sleep(Duration::from_secs(6));
                    if matches!(window.is_visible(),Ok(false)){let _=window.show();}
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            workbench,
            viewport,
            playback::present,
            tools::choose_tool,
            check_update,
            install_update
        ])
        .run(tauri::generate_context!());
    if let Err(e) = result {
        eprintln!("{e}");
    }
}
