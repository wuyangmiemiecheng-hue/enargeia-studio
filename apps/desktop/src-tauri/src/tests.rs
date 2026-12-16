// Embedded Blender Python snippets only: GPL-3.0-or-later. Host code: MIT.
use super::*;

fn test_blender() -> PathBuf {
    std::env::var_os("WB_BLENDER").map(PathBuf::from)
        .or_else(|| crate::native::choices().into_iter().next())
        .expect("Choose a trusted Blender executable with WB_BLENDER")
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}
fn prepare() -> Result<App> {
    let data = root().join("tmp").join(new_id());
    fs::create_dir_all(&data)?;
    let res = std::env::current_exe()?
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    App::new(data, res)
}
#[test]
fn storage_and_boundaries() -> Result<()> {
    let app = prepare()?;
    assert!(Store::new(app.db.root.clone()).is_err());
    app.db.begin("abc", "project", "move", 1)?;
    assert!(app.db.begin("abc", "project", "move", 1).is_err());
    assert!(native::frame(&app.db.root, "../bogus", 1).is_err());
    assert!(app.call("run_python", json!({})).is_err());
    assert!(assets::owned(&app.db.root, root().join("README.md").to_str().unwrap()).is_err());
    Ok(())
}
#[test]
fn recovery() -> Result<()> {
    let a = prepare()?;
    let p = a.db.root.clone();
    a.db.set(
        "job:test",
        &json!({"id":"test","state":"encoding","completed":37}),
    )?;
    drop(a);
    let reopened = App::new(p, PathBuf::new())?;
    let j = reopened.db.get("job:test")?;
    assert_eq!(j["state"], "paused");
    assert_eq!(j["completed"], 37);
    Ok(())
}
fn launch(app: &App) -> Result<V> {
    let p = app.call(
        "open",
        json!({"sample":true,"blender":test_blender()}),
    )?;
    println!("Project {}", p["path"]);
    Ok(p)
}
fn sleep(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}
#[test]
#[ignore = "launches local graphical Blender"]
fn windows() -> Result<()> {
    let a = prepare()?;
    if let Some(path) = std::env::var_os("WB_PORTABLE") {
        let options = native::choices();
        ensure!(
            options.iter().any(|x| x == Path::new(&path)) && options.len() >= 2,
            "Two installations were not detected"
        );
        println!(
            "{} Blender executables discovered. Selecting 5.2.4.",
            options.len()
        );
    }
    let p = launch(&a)?;
    let op = |act: &str, input: V| a.call(act, input);
    op("views", json!({"mode":"camera"}))?;
    op("seek", json!({"frame":60}))?;
    sleep(600);
    let dir = a.frames.read().unwrap().clone().unwrap();
    let bytes = native::frame(&dir, "camera", 0)?;
    ensure!(bytes.len() > 16, "No camera frame");
    op("select", json!({"view":"camera","x":0.31,"y":0.45}))?;
    let before = op("state", json!({}))?;
    println!(
        "F{} {}, {} bytes",
        before["frame"],
        before["selected"],
        bytes.len()
    );
    let cap = op("capture", json!({"view":"camera","frame":60}))?;
    ensure!(cap["selected"]["name"] == "Tall_03", "Unexpected target");
    let mut mv = json!({"id":cap["selected"]["id"],"delta":[0.02,0,0],"version":before["version"],"opId":new_id()});
    assert!(op("move", mv.clone()).is_err());
    mv["approved"] = json!(true);
    let change = op("move", mv.clone())?;
    assert!(op("move", mv).is_err());
    ensure!(
        Path::new(s(&change, "recovery")).exists(),
        "Missing recovery"
    );
    for show in [true, false, true, false] {
        op("visible", json!({"show":show}))?;
        sleep(300);
        let st = op("state", json!({}))?;
        println!(
            "show={show} instance={} F{} dirty={}",
            st["instance"], st["frame"], st["dirty"]
        );
        assert_eq!(st["selected"]["id"], cap["selected"]["id"]);
        ensure!(
            st["instance"] == before["instance"]
                && st["frame"] == 60
                && st["version"] == change["version"]
                && st["dirty"] == true,
            "Wrong binding"
        );
    }
    op("undo", json!({"approved":true,"version":change["version"]}))?;
    op("persist", json!({"id":p["id"],"doc":{"draft":"工作稿"}}))?;
    op("save", json!({}))?;
    op("close", json!({}))?;
    ensure!(
        a.db.project(s(&p, "id"))?["doc"]["draft"] == "工作稿",
        "Lost draft"
    );
    Ok(())
}
fn wait(a: &App, j: &V, goal: &str) -> Result<V> {
    let t = Instant::now();
    let mut progress = String::new();
    loop {
        let state = a.db.get(&format!("job:{}", j["id"].as_str().unwrap()))?;
        if state["completed"].to_string() != progress {
            progress = state["completed"].to_string();
            println!(
                "{} {} {} elapsed {:?}",
                state["name"],
                state["state"],
                progress,
                t.elapsed()
            );
        }
        if state["state"] == goal {
            return Ok(state);
        }
        ensure!(
            state["state"] != "error" && t.elapsed().as_secs() < 1800,
            "Job failed: {}",
            state["error"]
        );
        sleep(350);
    }
}
#[test]
#[ignore = "full 1080p, 4K and selective repair"]
fn delivery() -> Result<()> {
    let a = prepare()?;
    let p = launch(&a)?;
    fs::write(
        root().join("tmp/r10-last-render.txt"),
        a.db.root.to_string_lossy().as_bytes(),
    )?;
    let state = a.call("state", json!({}))?;
    let config = |w: i64, h: i64, name: &str| json!({"width":w,"height":h,"camera":state["camera"],"fps":24,"start":1,"end":120,"name":name,"engine":"BLENDER_WORKBENCH","samples":1,"denoise":false,"format":"mp4"});
    let hd = a.call("enqueue", config(1920, 1080, "HD"))?;
    let uhd = a.call("enqueue", config(3840, 2160, "UHD"))?;
    assert!(a.call("enqueue", config(1920, 1080, "HD")).is_err());
    assert!(a.call("enqueue", config(33, 33, "invalid")).is_err());
    let mut preview = config(640, 360, "test");
    preview["frames"] = json!([1, 33, 60, 120]);
    preview["format"] = json!("png");
    let test = a.call("enqueue", preview)?;
    a.call(
        "camera",
        json!({"width":800,"height":450,"approved":true,"version":state["version"]}),
    )?;
    a.call("close", json!({"discard":true}))?;
    let cmd = |j: &V, command: &str| a.call("job", json!({"id":j["id"],"command":command}));
    cmd(&test, "start")?;
    wait(&a, &test, "done")?;
    for j in [&hd, &uhd] {
        cmd(j, "start")?;
        if j["name"] == "HD" {
            sleep(3300);
            cmd(j, "pause")?;
            wait(&a, j, "paused")?;
            let d = Path::new(s(j, "root")).join("frames");
            cmd(j, "start")?;
            for _ in 0..1200 {
                if d.join("000095.png").exists() {
                    break;
                }
                sleep(120);
            }
            cmd(j, "pause")?;
            wait(&a, j, "paused")?;
            let mut kept = Vec::new();
            for frame in 1..=120 {
                let file = d.join(format!("{frame:06}.png"));
                if file.is_file() && ![33, 60, 90].contains(&frame) {
                    kept.push((file.clone(), hash_file(&file)?, fs::metadata(&file)?.modified()?));
                }
            }
            assert!(kept.len() >= 92);
            fs::remove_file(d.join("000033.png"))?;
            fs::write(d.join("000060.png"), [0u8; 20])?;
            fs::copy(
                Path::new(s(&test, "path")).join("000060.png"),
                d.join("000090.png"),
            )?;
            cmd(j, "start")?;
            wait(&a, j, "done")?;
            for (file, hash, modified) in &kept {
                assert_eq!(&hash_file(file)?, hash);
                assert_eq!(&fs::metadata(file)?.modified()?, modified);
            }
            println!("Preserved all {} previously valid frames, unchanged hashes and timestamps", kept.len());
        } else {
            wait(&a, j, "done")?;
        }
        println!("done {}", j["path"]);
    }
    assert!(p["id"].is_string());
    Ok(())
}
fn infer(a: &App, input: V) -> Result<V> {
    let status = a.call("agent_status", json!({}))?;
    println!(
        "Codex {} ChatGPT={} MCP={} {}",
        status["version"], status["loggedIn"], status["mcp"], status["mcpError"]
    );
    ensure!(
        status["auth"] == "chatgpt" && status["mcp"] == true,
        "Authentication or MCP unavailable"
    );
    a.call("agent_start", input)?;
    let start = Instant::now();
    loop {
        let reply = a.call("agent_poll", json!({}))?;
        if reply["state"] != "running" {
            println!(
                "Reply {} after {:?}: {} {}",
                reply["state"],
                start.elapsed(),
                reply["text"],
                reply["operations"]
            );
            ensure!(reply["state"] == "done", "Inference failed");
            return Ok(reply);
        }
        ensure!(start.elapsed().as_secs() < 1800, "Timed out");
        sleep(350);
    }
}
#[test]
#[ignore = "Consumes a ChatGPT turn on the bundled nonprivate sample"]
fn real_revision() -> Result<()> {
    let app = prepare()?;
    launch(&app)?;
    let a = |act: &str, v: V| app.call(act, v);
    let data = &app.db.root;
    fs::write(
        root().join("tmp/revision-dir.txt"),
        data.to_string_lossy().as_bytes(),
    )?;
    let result = (|| -> Result<()> {
        a("views", json!({"mode":"camera"}))?;
        a("seek", json!({"frame":60}))?;
        sleep(700);
        a("select", json!({"view":"camera","x":0.31,"y":0.45}))?;
        let mut state = a("state", json!({}))?;
        let mut cap = a("capture", json!({"view":"camera","frame":60}))?;
        ensure!(cap["selected"]["name"] == "Tall_03", "Target");
        let path = cap["path"].take();
        cap.as_object_mut().unwrap().remove("dataUrl");
        fs::copy(path.as_str().unwrap(), data.join("before.png"))?;
        a("save_as", json!({"path":data.join("before.blend")}))?;
        let course = a("path", json!({}))?;
        a("seek", json!({"frame":61}))?;
        a("select", json!({"view":"camera","x":0.23,"y":0.45}))?;
        let other = a("state", json!({}))?;
        ensure!(
            other["frame"] == 61 && other["selected"]["id"] != cap["selected"]["id"],
            "Selection didn't change"
        );
        println!(
            "Frozen {} F{} actual {} F{}",
            cap["selected"]["name"], cap["frame"], other["selected"]["name"], other["frame"]
        );
        state["refs"] = json!([cap]);
        state.as_object_mut().unwrap().remove("recovery");
        let reply = infer(
            &app,
            json!({"agent":"codex","scene":state,"images":[path],"text":"只把这扇门换成灰绿色，其他保持不变。"}),
        )?;
        let ops = &reply["operations"];
        fs::write(data.join("proposal.json"), serde_json::to_vec_pretty(ops)?)?;
        ensure!(
            ops.as_array().is_some_and(|v| v.len() == 1)
                && ops[0]["op"] == "material"
                && ops[0]["id"] == cap["selected"]["id"],
            "Not a single material change"
        );
        let result = a(
            "apply",
            json!({"operations":ops,"version":state["version"],"approved":true}),
        )?;
        println!("Change {} {}", result["version"], result["changes"]);
        a("seek", json!({"frame":60}))?;
        a("select", json!({"view":"camera","x":0.31,"y":0.45}))?;
        let after = a("capture", json!({"view":"camera","frame":60}))?;
        fs::copy(s(&after, "path"), data.join("after.png"))?;
        ensure!(after["hash"] != cap["hash"], "No visible change");
        a("save_as", json!({"path":data.join("after.blend")}))?;
        ensure!(a("path", json!({}))? == course, "Camera changed");
        a("undo", json!({"version":result["version"],"approved":true}))?;
        a("seek", json!({"frame":60}))?;
        a("select", json!({"view":"camera","x":0.31,"y":0.45}))?;
        let restored = a("capture", json!({"view":"camera","frame":60}))?;
        fs::copy(s(&restored, "path"), data.join("undo.png"))?;
        ensure!(restored["hash"] == cap["hash"], "Undo image mismatch");
        Ok(())
    })();
    let close = a("close", json!({"discard":true}));
    result?;
    close?;
    Ok(())
}
#[test]
#[ignore = "Uses ChatGPT on an independently generated reference image"]
fn blind_build() -> Result<()> {
    let app = prepare()?;
    let a = |act: &str, v: V| app.call(act, v);
    let p = a(
        "open",
        json!({"name":"Blind image","blender":test_blender()}),
    )?;
    let data = &app.db.root;
    fs::write(
        root().join("tmp/blind-dir.txt"),
        data.to_string_lossy().as_bytes(),
    )?;
    let run = (|| -> Result<()> {
        let state = a("state", json!({}))?;
        ensure!(state["objects"] == json!([]), "Not empty");
        let src = root().join("tmp/blind.png");
        let image = a("import", json!({"path":src}))?;
        let prompt="按图还原为可漫游的独立可编辑厨房。前景红色岛台的白色台面长边为2.00米。建立参考摄影机、材质和灯光，说明比例、遮挡区假设。";
        let reply = infer(
            &app,
            json!({"text":prompt,"images":[image["path"]],"agent":"codex","scene":{"version":state["version"],"objects":[]}}),
        )?;
        let ops = &reply["operations"];
        fs::write(
            data.join("proposal.json"),
            serde_json::to_vec_pretty(
                &json!({"prompt":prompt,"summary":reply["text"],"operations":ops}),
            )?,
        )?;
        ensure!(
            ops.as_array().is_some_and(
                |a| a.len() > 3 && a.iter().all(|x| matches!(s(x, "op"), "create" | "camera"))
            ),
            "Unexpected operations"
        );
        a(
            "apply",
            json!({"operations":ops,"version":state["version"],"approved":true}),
        )?;
        a("save", json!({}))?;
        let st = a("state", json!({}))?;
        ensure!(
            st["objects"].as_array().unwrap().len() >= 4,
            "Missing geometry"
        );
        fs::write(
            data.join("objects.json"),
            serde_json::to_vec_pretty(&st["objects"])?,
        )?;
        a("views", json!({"mode":"dual"}))?;
        sleep(900);
        let cap = a("capture", json!({"view":"camera","frame":st["frame"]}))?;
        fs::copy(s(&cap, "path"), data.join("view.png"))?;
        a(
            "navigate",
            json!({"view":"scene","mode":"orbit","dx":320,"dy":-40}),
        )?;
        sleep(350);
        let side = a("capture", json!({"view":"scene","frame":st["frame"]}))?;
        fs::copy(s(&side, "path"), data.join("side.png"))?;
        a("close", json!({}))?;
        a(
            "open",
            json!({"id":p["id"],"blender":test_blender()}),
        )?;
        let saved = a("state", json!({}))?;
        ensure!(
            saved["objects"].as_array().unwrap().len() == st["objects"].as_array().unwrap().len(),
            "Reopen mismatch"
        );
        Ok(())
    })();
    let close = a("close", json!({"discard":true}));
    run?;
    close?;
    Ok(())
}
#[test]
#[ignore = "Reopens the blind model, performs a real single-object follow up"]
fn blind_followup() -> Result<()> {
    let dir = PathBuf::from(fs::read_to_string(root().join("tmp/blind-dir.txt"))?);
    let data = root().join("tmp").join("followup");
    fs::create_dir_all(&data)?;
    let app = App::new(
        dir,
        std::env::current_exe()?
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .to_path_buf(),
    )?;
    let a = |act: &str, v: V| app.call(act, v);
    let prj = app.db.list("project:")?.pop().unwrap();
    let threads = app.db.connect_for_test()?;
    a(
        "open",
        json!({"id":prj["id"],"blender":test_blender()}),
    )?;
    let run = (|| -> Result<()> {
        a("views", json!({"mode":"scene"}))?;
        sleep(500);
        println!("pose {}", a("pose", json!({}))?);
        for (i, (yaw, vert)) in [(-200, 35), (-85, 0), (-91, 0), (-105, 0)]
            .into_iter()
            .enumerate()
        {
            if i == 0 {
                a("navigate", json!({"mode":"zoom","dy":-630}))?;
            }
            a("navigate", json!({"mode":"orbit","dx":yaw,"dy":vert}))?;
            sleep(260);
            let cap = a("capture", json!({"view":"scene"}))?;
            fs::copy(s(&cap, "path"), data.join(format!("orbit{i}.png")))?;
        }
        a("views", json!({"mode":"camera"}))?;
        sleep(500);
        a("select", json!({"view":"camera","x":0.57,"y":0.7}))?;
        let mut st = a("state", json!({}))?;
        println!("picked {}", st["selected"]);
        ensure!(
            s(&st["selected"], "name").contains("岛台"),
            "Unexpected target"
        );
        let cap = a("capture", json!({"view":"camera"}))?;
        st["refs"] = json!([{"frame":st["frame"],"instance":st["instance"],"version":st["version"],"view":"camera","selected":st["selected"]}]);
        st.as_object_mut().unwrap().remove("recovery");
        let reply = infer(
            &app,
            json!({"agent":"codex","effort":"low","thread":threads,"text":"继续上一个厨房，只把选中的岛台柜体改成深蓝色，白色台面和其他部分不变。","images":[cap["path"]],"scene":st}),
        )?;
        let ops = &reply["operations"];
        ensure!(
            ops.as_array().is_some_and(|v| v.len() == 1)
                && ops[0]["op"] == "material"
                && ops[0]["id"] == st["selected"]["id"],
            "Invalid followup"
        );
        a(
            "apply",
            json!({"version":st["version"],"approved":true,"operations":ops}),
        )?;
        let after = a("capture", json!({"view":"camera"}))?;
        ensure!(after["hash"] != cap["hash"], "No change");
        fs::copy(s(&after, "path"), data.join("second.png"))?;
        a("save_as", json!({"path":data.join("second.blend")}))?;
        Ok(())
    })();
    let close = a("close", json!({"discard":true}));
    run?;
    close?;
    Ok(())
}
#[test]
#[ignore = "Uses one Codex turn on the isolated camera sample"]
fn real_motion() -> Result<()> {
    let app = prepare()?;
    launch(&app)?;
    let a = |act: &str, v: V| app.call(act, v);
    let run = (|| -> Result<()> {
        a("views", json!({"mode":"dual"}))?;
        a("seek", json!({"frame":60}))?;
        let course = a("path", json!({}))?;
        let mut st = a("state", json!({}))?;
        st["path"] = course.clone();
        st.as_object_mut().unwrap().remove("recovery");
        let img = a("capture", json!({"view":"camera","frame":60}))?;
        let reply = infer(
            &app,
            json!({"agent":"codex","effort":"low","text":"请只改 Shot.01 的 F045 至 F075 中段，F060 抬高摄影机 0.25 米作为最高点，锁定首尾和区间外运动与投影。","scene":st,"images":[img["path"]]}),
        )?;
        let ops = &reply["operations"];
        ensure!(
            ops.as_array().is_some_and(|v| v.len() == 1)
                && ops[0]["op"] == "lift"
                && ops[0]["start"] == 45
                && ops[0]["end"] == 75
                && ops[0]["peak"] == 60
                && ops[0]["dz"] == 0.25,
            "Outside authorized interval"
        );
        a(
            "apply",
            json!({"operations":ops,"approved":true,"version":st["version"]}),
        )?;
        let after = a("path", json!({}))?;
        let rows = |value: &V| value["samples"].as_array().unwrap().clone();
        for (i, (old, new)) in rows(&course).into_iter().zip(rows(&after)).enumerate() {
            if !(45..=75).contains(&(i + 1)) {
                ensure!(old == new, "Camera drift")
            }
            if i == 59 {
                ensure!(
                    (new["position"][2].as_f64().unwrap()
                        - old["position"][2].as_f64().unwrap()
                        - 0.25)
                        .abs()
                        < 1e-5,
                    "Wrong peak"
                );
            }
        }
        fs::write(
            root().join("docs/dev/evidence/motion.json"),
            serde_json::to_vec_pretty(&json!({"plan":ops,"before":course,"after":after}))?,
        )?;
        Ok(())
    })();
    let close = a("close", json!({"discard":true}));
    run?;
    close?;
    Ok(())
}
#[test]
#[ignore = "Requires independent model produced by blind_build"]
fn side_views() -> Result<()> {
    let app = prepare()?;
    let a = |act: &str, v: V| app.call(act, v);
    let src = root().join("outputs/samples/T15/from-image.blend");
    a(
        "open",
        json!({"path":src,"blender":test_blender()}),
    )?;
    let run = (|| -> Result<()> {
        a("views", json!({"mode":"scene"}))?;
        a("navigate", json!({"mode":"reference"}))?;
        sleep(350);
        let original = a("state", json!({}))?;
        let mut poses = vec![a("pose", json!({}))?];
        for (i, input) in [
            json!({"mode":"walk","phase":"start","right":2.05,"dz":4.3}),
            json!({"mode":"walk","dx":-226,"dy":60}),
            json!({"mode":"walk","right":1.98,"dz":0.45}),
            json!({"mode":"walk","dx":-192,"dy":0}),
        ]
        .into_iter()
        .enumerate()
        {
            a("navigate", input)?;
            sleep(200);
            let pose = a("pose", json!({}))?;
            poses.push(pose);
            let cap = a("capture", json!({"view":"scene"}))?;
            fs::copy(s(&cap, "path"), root().join(format!("tmp/walk-{i}.png")))?;
        }
        a("navigate", json!({"mode":"walk","phase":"cancel"}))?;
        let state = a("state", json!({}))?;
        ensure!(
            original["position"] == state["position"]
                && original["rotation"] == state["rotation"]
                && original["lens"] == state["lens"],
            "Navigation moved camera"
        );
        fs::write(
            root().join("docs/dev/evidence/T15/walk.json"),
            serde_json::to_vec_pretty(&poses)?,
        )?;
        Ok(())
    })();
    let close = a("close", json!({"discard":true}));
    run?;
    close?;
    Ok(())
}
#[test]
#[ignore = "Real Blender, read-only and invalid request tests"]
fn guarded_writes() -> Result<()> {
    let app = prepare()?;
    let p = launch(&app)?;
    let a = |act: &str, v: V| app.call(act, v);
    let run = (|| -> Result<()> {
        let st = a("state", json!({}))?;
        let obj = st["objects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["name"] == "Tall_03")
            .unwrap();
        let move_obj =
            json!({"approved":true,"id":obj["id"],"version":st["version"],"delta":[0.12,0,0]});
        a("prefs", json!({"prefs":{"permission":"read"}}))?;
        for act in ["save", "move", "delete", "undo", "apply"] {
            assert!(a(act, move_obj.clone()).is_err());
        }
        a("prefs", json!({"prefs":{"permission":"ask"}}))?;
        assert!(a("apply",json!({"approved":true,"operations":[{"op":"delete","id":obj["id"]}],"version":st["version"]})).is_err());
        assert!(a("snapshot", json!({"path":p["path"]})).is_err());
        assert!(a("save_as", json!({"path":p["path"]})).is_err());
        assert!(a(
            "agent_start",
            json!({"agent":"codex","scene":{"version":999},"text":"invalid"})
        )
        .is_err());
        assert!(a(
            "agent_start",
            json!({"agent":"codex","scene":st,"thread":"unknown-id","text":"invalid"})
        )
        .is_err());
        assert!(a(
            "agent_start",
            json!({"agent":"codex","images":[p["path"]],"scene":st,"text":"invalid"})
        )
        .is_err());
        let guarded = a("state", json!({}))?;
        assert_eq!(guarded["version"], st["version"]);
        assert_eq!(guarded["objects"], st["objects"]);
        let asset = a(
            "import",
            json!({"path":root().join("outputs/samples/HD.mp4"),"time":2.5}),
        )?;
        ensure!(
            asset["dataUrl"]
                .as_str()
                .is_some_and(|x| x.starts_with("data:image/png;base64,")),
            "Frame extraction failed"
        );
        let dup = a(
            "import",
            json!({"path":root().join("outputs/samples/UHD.mp4"),"time":2.5}),
        )?;
        assert_ne!(dup["hash"], asset["hash"]);
        let mut bad = json!({"camera":st["camera"],"width":321,"height":360,"name":"test","engine":"BLENDER_WORKBENCH","samples":1,"fps":24,"start":1,"end":100,"format":"mp4"});
        assert!(a("enqueue", bad.clone()).is_err());
        bad["width"] = json!(640);
        bad["format"] = json!("png");
        let task = a("enqueue", bad)?;
        let id = &task["id"];
        a("job", json!({"id":id,"command":"start"}))?;
        sleep(2100);
        a("job", json!({"id":id,"command":"cancel"}))?;
        let end = wait(&app, &task, "cancelled")?;
        println!("Cancelled after {}", end["completed"]);
        a("job", json!({"id":id,"command":"remove"}))?;
        assert!(Path::new(s(&task, "root")).join("input.blend").exists());
        Ok(())
    })();
    let close = a("close", json!({"discard":true}));
    run?;
    close?;
    Ok(())
}
#[test]
#[ignore = "T20. Four independent Codex requests on project-generated nonprivate frames"]
fn camera_inputs() -> Result<()> {
    let app = prepare()?;
    let a = |act: &str, v: V| app.call(act, v);
    launch(&app)?;
    let result = (|| -> Result<()> {
        let mut images = vec![];
        let mut poses = vec![];
        a("views", json!({"mode":"camera"}))?;
        let before = a("path", json!({}))?;
        for f in [1, 120] {
            a("seek", json!({"frame":f}))?;
            let cap = a("capture", json!({"frame":f,"view":"camera"}))?;
            images.push(cap["path"].clone());
            poses.push(json!({"frame":f,"position":cap["pose"]["position"],"rotation":cap["pose"]["rotation"],"lens":cap["pose"]["lens"]}));
        }
        let evidence = root().join("docs/dev/evidence/T20");
        fs::create_dir_all(&evidence)?;
        for (i, input) in [
            "按两张图片的先后顺序估计起止构图，给出误差与推断。",
            "按照保存的两组机位作为精确首尾。",
            "从厨房入口右侧向左缓慢横移一米，平稳推进半米，一直朝着橱柜。",
            "按两张首尾图和保存的首尾机位，两端严格以保存机位为准，中段略抬高，F060 增加中间关键帧，比两端高度均值高 0.12 米。",
        ]
        .iter()
        .enumerate()
        {
            let name = format!("Test.{}", i + 1);
            if let Ok(choice) = std::env::var("WB_SHOT_TEST") {
                if name != choice {
                    continue;
                }
            }
            let mut st = a("state", json!({}))?;
            st.as_object_mut().unwrap().remove("recovery");
            let refs = if i == 0 || i == 3 {
                images.clone()
            } else {
                vec![]
            };
            if i == 1 || i == 3 {
                st["poses"] = json!(poses);
            }
            let prompt=format!("为当前厨房新建可编辑运镜 {name}，24fps F001 至 F120，保留旧相机。{input} 只提交一个 camera 操作，使用字符串 create=「{name}」和含 position、rotation、lens 的 keys，旋转为 XYZ 弧度，省略 name 字段。");
            let reply = infer(
                &app,
                json!({"agent":"codex","text":prompt,"effort":"low","scene":st,"images":refs}),
            )?;
            let ops = &reply["operations"];
            let mut report = json!({"prompt":prompt,"images":refs.len(),"poses":st["poses"],"operations":ops,"summary":reply["text"]});
            fs::write(
                evidence.join(format!("{name}.json")),
                serde_json::to_vec_pretty(&report)?,
            )?;
            ensure!(
                ops.as_array().is_some_and(|v| v.len() == 1)
                    && ops[0]["op"] == "camera"
                    && ops[0]["create"] == name
                    && ops[0]["keys"].is_array(),
                "Not an independent shot"
            );
            a(
                "apply",
                json!({"version":st["version"],"operations":ops,"approved":true}),
            )?;
            let next = a("state", json!({}))?;
            let path = a("path", json!({}))?;
            ensure!(
                next["camera"] == name && path["samples"].as_array().unwrap().len() == 120,
                "Bad shot"
            );
            ensure!(
                path["keys"]["position"]
                    .as_array()
                    .is_some_and(|v| v.len() > 1),
                "No editable movement"
            );
            if i == 1 || i == 3 {
                for (index, reference) in [(0usize, &poses[0]), (119usize, &poses[1])] {
                    for field in ["position", "rotation"] {
                        for axis in 0..3 {
                            let a = path["samples"][index][field][axis].as_f64().context("actual")?;
                            let b = reference[field][axis].as_f64().context("saved")?;
                            ensure!((a-b).abs()<1e-4, "Endpoint {index} changed {field}");
                        }
                    }
                    ensure!(path["samples"][index]["lens"] == reference["lens"],"Endpoint lens changed");
                }
            }
            if i == 3 {
                let expected = 0.12 + 0.5 * (poses[0]["position"][2].as_f64().context("start Z")? + poses[1]["position"][2].as_f64().context("end Z")?);
                let actual = path["samples"][59]["position"][2].as_f64().context("F060 Z")?;
                report["midpoint"] = path["samples"][59].clone();
                ensure!((actual-expected).abs()<0.001, "Expected F060 Z={expected}, got {actual}");
                println!("Test.4: both saved poses match, F060 Z={actual}, expected={expected}");
            }
            report["keys"] = path["keys"].clone();
            report["actual"] = json!([path["samples"][0], path["samples"][119]]);
            for f in [1, 120] {
                a("seek", json!({"frame":f}))?;
                let cap = a("capture", json!({"frame":f,"view":"camera"}))?;
                fs::copy(s(&cap, "path"), evidence.join(format!("{name}-{f}.png")))?;
            }
            fs::write(
                evidence.join(format!("{name}.json")),
                serde_json::to_vec_pretty(&report)?,
            )?;
            a(
                "camera",
                json!({"name":"Shot.01","version":next["version"],"approved":true}),
            )?;
            a("seek", json!({"frame":before["samples"][0]["frame"]}))?;
            let back = a("path", json!({}))?;
            ensure!(back == before, "Original changed at matching frame");
            println!(
                "{}: original at F001 and 120 matrices, keys, optics unchanged",
                name
            );
        }
        a(
            "save_as",
            json!({"path":root().join("outputs/samples").join(format!("shots-{}.blend",new_id()))}),
        )?;
        Ok(())
    })();
    let close = a("close", json!({"discard":true}));
    result?;
    close?;
    Ok(())
}
#[test]
fn private_library() -> Result<()> {
    let a = prepare()?;
    let id = new_id();
    let dir = a.db.root.join("projects").join(&id);
    let session = dir.join("sessions").join(new_id());
    fs::create_dir_all(&session)?;
    fs::create_dir_all(dir.join("assets"))?;
    fs::write(session.join("scene.rgba"), [0; 1024])?;
    let input = dir.join("main.blend");
    fs::copy(root().join("examples/kitchen/Kitchen-A.blend"), &input)?;
    let key = format!("project:{id}");
    a.db.set(
        &key,
        &json!({"id":id,"name":"PRIVATE","path":input,"sha256":hash_file(&input)?}),
    )?;
    a.call(
        "persist",
        json!({"id":id,"doc":{"text":"sensitive content","attachments":["secret.png"]}}),
    )?;
    let preview = a.call("diagnostics", json!({}))?;
    let dest = a.db.root.join("report.json");
    let req = json!({"path":dest});
    a.call("export_diagnostics", req.clone())?;
    let saved = fs::read_to_string(&dest)?;
    assert_eq!(serde_json::from_str::<V>(&saved)?, preview);
    assert!(
        !saved.contains("sensitive")
            && !saved.contains("PRIVATE")
            && !saved.contains("secret.png")
            && !saved.contains(&id)
    );
    assert!(a.call("export_diagnostics", req).is_err());
    let sizes = a.call("cache", json!({}))?;
    assert_eq!(sizes["bytes"], 1024);
    assert!(a.call("clear_cache", json!({"bytes":0,"files":1})).is_err());
    a.call("clear_cache", sizes)?;
    assert!(!session.join("scene.rgba").exists());
    let away = a.db.root.join("transferred");
    fs::rename(&dir, &away)?;
    assert!(a
        .call(
            "relocate",
            json!({"id":id,"folder":root().join("examples/kitchen")})
        )
        .is_err());
    a.call("relocate", json!({"id":id,"folder":away}))?;
    assert_eq!(hash_file(&input)?, hash_file(&away.join("main.blend"))?);
    assert_eq!(a.db.project(&id)?["doc"]["text"], "sensitive content");
    a.db.set("recent", &json!(id))?;
    a.call("forget", json!({"id":id}))?;
    assert!(input.is_file());
    assert!(a.db.project(&id).is_err());
    assert!(a.db.get("recent")?.is_null());
    assert_eq!(a.db.list("unlisted:")?[0]["id"], id);
    a.call("relist", json!({"id":id}))?;
    assert_eq!(a.db.project(&id)?["doc"]["text"], "sensitive content");
    Ok(())
}
#[test]
#[ignore = "Independent render faults and project switching"]
fn output_faults() -> Result<()> {
    let app = prepare()?;
    let a = |act: &str, v: V| app.call(act, v);
    let first = launch(&app)?;
    let settings = json!({"camera":"Shot.01","width":640,"height":360,"start":1,"end":120,"fps":24,"engine":"BLENDER_WORKBENCH","format":"png","name":"inspection","samples":1,"denoise":false,"frames":[1,60,90,120]});
    let mut bad = settings.clone();
    bad["folder"] = first["path"].clone();
    assert!(a("enqueue", bad).is_err());
    let mut large = settings.clone();
    large["frames"] = V::Null;
    large["end"] = json!(1000000);
    large["height"] = json!(8000);
    large["width"] = json!(12000);
    assert!(a("enqueue", large)
        .unwrap_err()
        .to_string()
        .contains("Insufficient"));
    let mut clash = settings.clone();
    clash["format"] = json!("mov");
    clash["transparent"] = json!(true);
    assert!(a("enqueue", clash).is_err());
    let view = a("enqueue", settings.clone())?;
    assert!(a("enqueue", settings.clone()).is_err());
    a("job", json!({"id":view["id"],"command":"start"}))?;
    a("close", json!({}))?;
    let b = a(
        "open",
        json!({"name":"Other","blender":test_blender()}),
    )?;
    let done = wait(&app, &view, "done")?;
    ensure!(
        done["elapsedMs"].as_u64().unwrap_or(0) > 0,
        "Render duration missing"
    );
    println!("4-frame preview duration {} ms", done["elapsedMs"]);
    ensure!(
        done["project"] == first["id"] && b["id"] != done["project"],
        "Project crossed"
    );
    assert!(a("state", json!({}))?["objects"]
        .as_array()
        .unwrap()
        .is_empty());
    a("close", json!({}))?;
    let previous = hash_file(&Path::new(s(&done, "path")).join("000060.png"))?;
    let old = app.db.root.join("projects").join(s(&first, "id"));
    let moved = app.db.root.join("moved");
    fs::rename(old, &moved)?;
    a("relocate", json!({"id":first["id"],"folder":moved}))?;
    a(
        "open",
        json!({"id":first["id"],"blender":test_blender()}),
    )?;
    let mut settings = settings;
    settings["name"] = json!("broken");
    let bad = a("enqueue", settings)?;
    a("close", json!({}))?;
    fs::write(
        Path::new(s(&bad, "root")).join("input.blend"),
        b"interrupted",
    )?;
    a("job", json!({"id":bad["id"],"command":"start"}))?;
    let failed = wait(&app, &bad, "error")?;
    assert!(s(&failed, "error").contains("Snapshot changed"));
    assert_eq!(
        previous,
        hash_file(&Path::new(s(&done, "path")).join("000060.png"))?
    );
    println!("4 PNGs in A, project B remained empty. Relocation preserved snapshots and previews. Corrupt input rejected: {}",failed["error"]);
    Ok(())
}
#[test]
#[ignore = "Exercises preflight and snapshot isolation using two local Blender processes"]
fn snapshot_isolation() -> Result<()> {
    let app = prepare()?;
    let a = |act: &str, v: V| app.call(act, v);
    let root = &app.db.root;
    let p = launch(&app)?;
    let st = a("state", json!({}))?;
    let config = |w: i64, h: i64, name: &str| json!({"camera":"Shot.01","width":w,"height":h,"name":name,"engine":"BLENDER_WORKBENCH","samples":1,"denoise":false,"format":"png","frames":[60],"start":1,"end":120,"fps":24});
    let hd = a("enqueue", config(1920, 1080, "hd"))?;
    let uhd = a("enqueue", config(3840, 2160, "uhd"))?;
    let changed=app.link.lock().unwrap().as_mut().unwrap().rpc("apply",json!({"version":st["version"],"operations":[{"op":"material","id":"017855fb576b418fbb3f9af4da5c684e","color":[0.85,0.03,0.07]},{"op":"camera","width":480,"height":270}]}))?;
    ensure!(changed["version"] != st["version"], "Missing edit");
    let later = a("enqueue", config(1920, 1080, "after"))?;
    a("close", json!({"discard":true}))?;
    let mut colors = vec![];
    for task in [&hd, &uhd, &later] {
        a("job", json!({"command":"start","id":task["id"]}))?;
        wait(&app, task, "done")?;
        let im = image::open(Path::new(s(task, "path")).join("000060.png"))?.to_rgb8();
        let col = im.get_pixel(im.width() / 3, im.height() / 3).0;
        println!(
            "{} {} x {} door RGB {:?} version={}",
            task["name"],
            im.width(),
            im.height(),
            col,
            task["version"]
        );
        colors.push(col);
    }
    ensure!(
        colors[0]
            .iter()
            .zip(colors[1])
            .all(|(&a, b)| a.abs_diff(b) < 5)
            && colors[0] != colors[2],
        "Snapshot isolation failed"
    );
    let missing = root.join("missing.blend");
    let mut cmd = native::command(test_blender());
    let r=cmd.args(["-b","--factory-startup","--disable-autoexec"]).arg(s(&p,"path")).args(["--python-exit-code","7","--python-expr",
 "import bpy,sys;i=bpy.data.images.new('Absent',width=32,height=32);i.use_fake_user=True;i.filepath='//missing.png';i.source='FILE';bpy.ops.wm.save_as_mainfile(filepath=sys.argv[-1])","--"]).arg(&missing).output()?;
    ensure!(r.status.success(), "Failed to create missing image fixture");
    a(
        "open",
        json!({"blender":test_blender(),"path":missing}),
    )?;
    let bad = a("enqueue", config(640, 360, "missing"));
    a("close", json!({"discard":true}))?;
    assert!(bad
        .unwrap_err()
        .to_string()
        .contains("External dependencies"));
    println!("Missing texture refused before queueing");
    Ok(())
}

// This test uses an actual graphical sample and an actual render, then terminates a
// separate SQLite writer in the middle of a transaction. It never kills the GUI.
#[test]
#[ignore = "Requires interactive Blender, Python and a disposable project"]
fn recent_crash_recovery() -> Result<()> {
    let app = prepare()?;
    let data = app.db.root.clone();
    let res = app.resources.clone();
    let project = launch(&app)?;
    let id = s(&project, "id");
    let r = |act: &str, a: V| app.call(act, a);
    let result = (|| -> Result<(V, V)> {
        r("views", json!({"mode":"camera"}))?;
        r("seek", json!({"frame":60}))?;
        let cap = r("capture", json!({"view":"camera","frame":60}))?;
        r(
            "persist",
            json!({"id":id,"doc":{"frame":60,"assets":[cap]}}),
        )?;
        let j = r(
            "enqueue",
            json!({"camera":"Shot.01","width":960,"height":540,"format":"png","fps":24,"engine":"BLENDER_WORKBENCH","samples":1,"start":1,"end":120,"name":"stability","denoise":false}),
        )?;
        Ok((cap, j))
    })();
    r("close", json!({"discard":true}))?;
    let (cap, j) = result?;
    let job_id = s(&j, "id");
    r("job", json!({"id":job_id,"command":"start"}))?;
    let key = format!("job:{job_id}");
    let start = Instant::now();
    loop {
        let state = app.db.get(&key)?;
        if state["completed"].as_u64().unwrap_or(0) > 0 {
            break;
        }
        ensure!(
            state["state"] == "rendering" && start.elapsed().as_secs() < 90,
            "Render failed"
        );
        sleep(35)
    }
    r("job", json!({"id":job_id,"command":"pause"}))?;
    let paused = wait(&app, &j, "paused")?;
    let good = paused["completed"].as_u64().unwrap();
    let dir = PathBuf::from(s(&j, "root"));
    let files = [
        PathBuf::from(s(&project, "path")),
        PathBuf::from(s(&cap, "path")),
        dir.join("input.blend"),
        dir.join("frames/000001.png"),
    ];
    let hashes = || {
        files
            .iter()
            .map(|p| hash_file(p))
            .collect::<Result<Vec<_>>>()
    };
    let before = hashes()?;
    let cache = r("cache", json!({}))?;
    r("clear_cache", cache)?;
    r("forget", json!({"id":id}))?;
    assert!(app.db.project(id).is_err());
    drop(app);
    let exit=std::process::Command::new("python.exe").args(["-I","-c",
    "import sys,os,sqlite3; db=sqlite3.connect(sys.argv[1]);db.execute('BEGIN IMMEDIATE');db.execute('DELETE FROM kv');os._exit(73)"]).arg(data.join("index.sqlite3")).status()?;
    assert_eq!(exit.code(), Some(73));
    let app = App::new(data, res)?;
    assert_eq!(app.db.list("unlisted:")?[0]["id"], id);
    app.call("relist", json!({"id":id}))?;
    assert_eq!(app.db.project(id)?["doc"]["assets"][0], cap);
    assert_eq!(app.db.get(&key)?, paused);
    assert_eq!(before, hashes()?);
    println!("Uncommitted SQLite process exited 73. Reopened, restored project, F060 attachment, paused job with {good} frames. Project, capture, input snapshot and F001 hashes unchanged.");
    Ok(())
}

/// Independent T14/T27 check. Run via tests/desktop/r11-storage-drives.ps1 -Blender.
#[test]
#[ignore = "Requires graphical Blender and an ACL-restricted empty test folder"]
fn r11_render_denials() -> Result<()> {
    let token = std::env::var("WB_TEST_DENIED")?;
    let id = uuid::Uuid::parse_str(&token)?;
    let denied = root().join("tmp").join(format!("storage-{id}")).join("read-only");
    ensure!(denied.is_dir() && fs::read_dir(&denied)?.next().is_none(), "Use the test harness");
    let app = prepare()?;
    let project = launch(&app)?;
    let call = |act: &str, arg: V| app.call(act, arg);
    let result = (|| -> Result<()> {
        let original = hash_file(Path::new(s(&project,"path")))?;
        let mut task = json!({"name":"protected","format":"mp4","engine":"BLENDER_WORKBENCH",
            "camera":"Shot.01","width":640,"height":360,"fps":24,"start":1,"end":24,"samples":1,
            "folder":denied});
        let error = call("enqueue",task.clone()).unwrap_err();
        assert!(error.to_string().contains("not writable"),"{error}");
        assert!(fs::read_dir(&denied)?.next().is_none());
        let file = app.db.root.join("protected.mp4");
        fs::copy(root().join("outputs/samples/HD.mp4"), &file)?;
        let before=hash_file(&file)?;
        task["folder"]=json!(app.db.root);
        let exists=call("enqueue",task).unwrap_err();
        assert!(exists.to_string().contains("already exists"),"{exists}");
        assert_eq!(hash_file(&file)?,before);
        assert_eq!(call("jobs",json!({}))?,json!([]));
        call("prefs",json!({"prefs":{"permission":"read"}}))?;
        assert!(call("save",json!({})).is_err());
        let no=denied.join("outside.blend");
        assert!(call("save_as",json!({"path":no})).is_err());
        assert!(!no.exists());
        assert_eq!(hash_file(Path::new(s(&project,"path")))?,original);
        let report=app.db.root.join("sanitized.json");
        let diag=call("export_diagnostics",json!({"path":report}))?;
        assert_eq!(diag,call("diagnostics",json!({}))?);
        assert_eq!(diag,serde_json::from_slice::<V>(&fs::read(report)?)?);
        assert!(!diag.to_string().contains(s(&project,"id")));
        println!("Denied target remained empty. Name conflict preserved HD checksum {before}.");
        println!("Read-only save and write-denied copy rejected. Original unchanged. Diagnostics: {diag}");
        Ok(())
    })();
    call("close",json!({"discard":true}))?;
    result
}
