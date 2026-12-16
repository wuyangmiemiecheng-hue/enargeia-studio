// Embedded Blender Python snippets only: GPL-3.0-or-later. Host code: MIT.
use super::*;

fn test_blender() -> PathBuf {
    std::env::var_os("WB_BLENDER").map(PathBuf::from)
        .or_else(|| crate::native::choices().into_iter().next())
        .expect("Choose a trusted Blender executable with WB_BLENDER")
}


fn repo() -> Result<PathBuf> {
    Ok(Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()?)
}
fn isolated(root: &Path) -> Result<App> {
    let resource = root.join("res");
    if !resource.exists() {
        fs::create_dir_all(resource.join("addon"))?;
        for script in fs::read_dir(repo()?.join("packages/blender-addon"))? {
            let p = script?.path();
            if p.extension().is_some_and(|e| e == "py") {
                fs::copy(&p, resource.join("addon").join(p.file_name().unwrap()))?;
            }
        }
        fs::copy(
            repo()?.join("packages/render/worker.py"),
            resource.join("worker.py"),
        )?;
        fs::copy(
            repo()?.join("examples/kitchen/Kitchen-A.blend"),
            resource.join("Kitchen-A.blend"),
        )?;
    }
    App::new(root.to_path_buf(), resource)
}

#[test]
#[ignore = "Invoked in a subprocess by r10_render only"]
fn interrupt_child() -> Result<()> {
    let Some(run) = std::env::var_os("WB_TEST_RENDER_RUN") else {
        return Ok(());
    };
    let id = std::env::var("WB_TEST_INTERRUPT_PUBLICATION")?;
    uuid::Uuid::parse_str(&id)?;
    let root = repo()?
        .join("tmp")
        .join(uuid::Uuid::parse_str(&run.to_string_lossy())?.to_string());
    ensure!(root.join("res/worker.py").is_file(), "Missing test library");
    let a = isolated(&root)?;
    let j = a.db.get(&key(&id))?;
    ensure!(j["state"] == "queued", "Expected queued test");
    a.queue.run(&key(&id), &j)?;
    bail!("Render returned without interruption")
}
fn interrupted(root: &Path, job: &V) -> Result<V> {
    let result = command(std::env::current_exe()?)
        .args([
            "--exact",
            "render::r10::interrupt_child",
            "--ignored",
            "--nocapture",
        ])
        .env("WB_TEST_RENDER_RUN", root.file_name().unwrap())
        .env("WB_TEST_INTERRUPT_PUBLICATION", s(job, "id"))
        .output()?;
    ensure!(
        result.status.code() == Some(73),
        "Subprocess didn't terminate at publication: {} {}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let db = rusqlite::Connection::open(root.join("index.sqlite3"))?;
    let raw: String = db.query_row("SELECT v FROM kv WHERE k=?1", [key(s(job, "id"))], |r| {
        r.get(0)
    })?;
    let pending: V = serde_json::from_str(&raw)?;
    ensure!(
        pending["state"] == "encoding"
            && pending["publication"]["sha256"].is_string()
            && Path::new(s(job, "path")).exists(),
        "Interruption point incorrect"
    );
    drop(db);
    let app = isolated(root)?;
    let done = app.db.get(&key(s(job, "id")))?;
    ensure!(
        done["state"] == "done" && done["outputSha256"] == pending["publication"]["sha256"],
        "Did not adopt output: {}",
        done["error"]
    );
    Ok(done)
}
fn camera(app: &App, mut arg: V) -> Result<V> {
    arg["approved"] = json!(true);
    arg["version"] = app.call("state", json!({}))?["version"].clone();
    app.call("camera", arg)?;
    app.call("state", json!({}))
}
fn settings(state: &V, name: &str, format: &str) -> V {
    let mut args = json!({"name":name,"format":format,"engine":"BLENDER_WORKBENCH","samples":1,"denoise":false,"transparent":false});
    for field in [
        "camera", "cameraId", "version", "width", "height", "fps", "start", "end",
    ] {
        args[field] = state[field].clone();
    }
    if format == "png" {
        args["frames"] = json!([state["start"], state["end"]]);
    }
    args
}
fn run(app: &App, job: &V) -> Result<V> {
    let k = key(s(job, "id"));
    app.queue.run(&k, job)?;
    let result = app.db.get(&k)?;
    ensure!(result["state"] == "done", "Incomplete output");
    Ok(result)
}
fn compare(job: &V, test: &V) -> Result<V> {
    let settings = &job["settings"];
    let frame = settings["start"].as_i64().unwrap();
    let work = Frames::new(job)?.png(frame);
    let reference = Frames::new(test)?.png(frame);
    let a = image::open(&reference)?.into_rgb8();
    let b = image::open(&work)?.into_rgb8();
    ensure!(a == b, "Test image differs from movie source");
    let video = Path::new(s(job, "path"));
    verify_file(video, settings)?;
    let result = command(find("ffmpeg.exe").unwrap())
        .args(["-nostdin", "-v", "error", "-i"])
        .arg(video)
        .args(["-frames:v", "1", "-pix_fmt", "rgb24", "-f", "rawvideo", "-"])
        .output()?;
    ensure!(
        result.status.success() && result.stdout.len() == a.as_raw().len(),
        "No matching video frame"
    );
    let mae = a
        .into_raw()
        .into_iter()
        .zip(&result.stdout)
        .map(|(p, &q)| f64::from(p.abs_diff(q)))
        .sum::<f64>()
        / result.stdout.len() as f64;
    ensure!(mae < 8.0, "Movie deviates from test frame: {mae}");
    let fields = json!({"shot":settings["camera"],"width":settings["width"],"height":settings["height"],"fps":settings["fps"],"from":frame,"to":settings["end"],"decodedFrames":job["total"],"videoSha256":hash_file(video)?,"firstFrameMAE":mae,"firstFramePixelsEqualToTest":true,"testSha256":hash_file(&reference)?,"elapsedMs":job["elapsedMs"]});
    Ok(fields)
}

#[test]
#[ignore = "Isolated Kitchen-A, Blender and ffmpeg, two real process interruptions"]
fn r10_render() -> Result<()> {
    let root = repo()?.join("tmp").join(new_id());
    println!("R10 run {}", root.file_name().unwrap().to_string_lossy());
    let app = isolated(&root)?;
    let sample = repo()?.join("examples/kitchen/Kitchen-A.blend");
    let original = hash_file(&sample)?;
    let project = app.call(
        "open",
        json!({"sample":true,"blender":test_blender()}),
    )?;
    let main = Path::new(s(&project, "path"));
    let original_main = hash_file(main)?;
    let jobs = main.parent().unwrap().join("jobs");
    let a = camera(
        &app,
        json!({"width":384,"height":216,"start":57,"end":64,"fps":24}),
    )?;
    ensure!(
        a["renderRisks"] == json!([]),
        "Unexpected risks: {}",
        a["renderRisks"]
    );
    let a_args = settings(&a, "landscape", "mp4");
    let db = rusqlite::Connection::open(root.join("index.sqlite3"))?;
    db.execute_batch("CREATE TRIGGER fail_job BEFORE INSERT ON kv WHEN NEW.k LIKE 'job:%' BEGIN SELECT RAISE(ABORT,'test-registration-failure'); END;")?;
    let failure = app.call("enqueue", a_args.clone()).unwrap_err();
    ensure!(
        failure.to_string().contains("test-registration-failure"),
        "{failure:#}"
    );
    ensure!(
        fs::read_dir(&jobs)?.count() == 0 && hash_file(main)? == original_main,
        "Snapshot rollback unsafe"
    );
    db.execute_batch("DROP TRIGGER fail_job;")?;
    drop(db);
    let movie_a = app.call("enqueue", a_args.clone())?;
    let b = camera(
        &app,
        json!({"duplicate":"Portrait","width":216,"height":384,"fps":30,"start":73,"end":78,"shiftX":0.22}),
    )?;
    ensure!(
        b["camera"] == "Portrait" && b["cameraId"] != a["cameraId"],
        "Missing separate camera"
    );
    let mut mismatch = a_args;
    mismatch["version"] = b["version"].clone();
    mismatch["name"] = json!("wrong-shot");
    ensure!(
        app.call("enqueue", mismatch).is_err() && fs::read_dir(&jobs)?.count() == 1,
        "Stale camera accepted"
    );
    let movie_b = app.call("enqueue", settings(&b, "portrait", "mov"))?;
    let back_a = camera(&app, json!({"name":a["camera"]}))?;
    let preview_a = app.call("enqueue", settings(&back_a, "test-a", "png"))?;
    let back_b = camera(&app, json!({"name":b["camera"]}))?;
    let preview_b = app.call("enqueue", settings(&back_b, "test-b", "png"))?;
    for field in [
        "cameraId", "camera", "width", "height", "fps", "start", "end",
    ] {
        ensure!(
            a[field] == back_a[field] && b[field] == back_b[field],
            "Cross shot {field}"
        );
    }
    app.call("close", json!({"discard":true}))?;
    drop(app);
    let a_done = interrupted(&root, &movie_a)?;
    let b_preview = interrupted(&root, &preview_b)?;
    let app = isolated(&root)?;
    let b_done = run(&app, &movie_b)?;
    let a_preview = run(&app, &preview_a)?;
    let a_check = compare(&a_done, &a_preview)?;
    let b_check = compare(&b_done, &b_preview)?;
    let f = Frames::new(&a_done)?;
    let (p, q) = (f.png(59), f.png(60));
    let old = fs::read(&p)?;
    let next = fs::read(&q)?;
    ensure!(old != next, "Sample frames identical");
    let good = hash_file(&f.png(58))?;
    fs::write(&p, &next)?;
    fs::write(&q, &old)?;
    fs::write(f.png(61), b"damaged")?;
    fs::remove_file(f.png(63))?;
    ensure!(preview(&a_done, 59).is_err(), "Untrusted frame shown");
    let mut retry = a_done.clone();
    retry["path"] = json!(root.join("repaired.mp4"));
    retry["state"] = json!("rendering");
    let k = key(s(&retry, "id"));
    app.db.set(&k, &retry)?;
    run(&app, &retry)?;
    let plan = || -> Result<V> {
        Ok(serde_json::from_slice(&fs::read(
            Path::new(s(&retry, "root")).join("plan.json"),
        )?)?)
    };
    let pending = plan()?["pending"].clone();
    ensure!(
        pending == json!([59, 60, 61, 63]),
        "Bad repair plan: {pending}"
    );
    ensure!(
        good == hash_file(&f.png(58))? && f.check(60, true).is_ok(),
        "Frame proof invalid"
    );
    let mut mismatched = retry.clone();
    mismatched["settings"]["samples"] = json!(5);
    ensure!(
        Frames::new(&mismatched)?.check(58, true).is_err(),
        "Mismatched settings accepted"
    );
    let mut foreign = a_done.clone();
    foreign["state"] = json!("encoding");
    foreign["publication"]["sha256"] = json!("invalid");
    app.db.set(&k, &foreign)?;
    drop(app);
    let app = isolated(&root)?;
    let unclaimed = app.db.get(&k)?;
    ensure!(
        unclaimed["state"] == "error"
            && hash_file(Path::new(s(&a_done, "path")))? == a_check["videoSha256"],
        "Unmatched output changed"
    );
    app.call("job", json!({"id":retry["id"],"command":"retryAs"}))?;
    for _ in 0..600 {
        if !app.queue.busy() {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let saved = app.db.get(&k)?;
    ensure!(
        saved["state"] == "done"
            && saved["path"] != a_done["path"]
            && plan()?["pending"] == json!([]),
        "Retry as a new file failed: {}",
        saved["error"]
    );
    ensure!(
        hash_file(&sample)? == original && hash_file(main)? == original_main,
        "Source changed"
    );
    let result = json!({"run":root.file_name().unwrap().to_string_lossy(),"sampleSha256":original,"registrationRollback":true,"staleCameraRejected":true,"sourcePreserved":true,"shots":[a_check,b_check],"interruptedAfterPublication":[{"format":"mp4","exit":73,"before":"encoding","after":a_done["state"]},{"format":"png","exit":73,"before":"encoding","after":b_preview["state"]}],"frameRepair":{"swapped":[59,60],"damaged":61,"missing":63,"rerendered":pending,"preservedF058":good,"unverifiedPreviewRejected":true},"mismatchedReceiptPreserved":true,"retryAsPending":plan()?["pending"]});
    let dir = repo()?.join("docs/dev/evidence/R10");
    fs::create_dir_all(&dir)?;
    fs::write(dir.join("render.json"), serde_json::to_vec_pretty(&result)?)?;
    println!("{}", result);
    Ok(())
}

fn blender_check(src: &Path, expr: &str, output: &Path) -> Result<()> {
    let result = command(test_blender())
        .args(["-b", "--factory-startup", "--disable-autoexec"])
        .arg(src)
        .args(["--python-exit-code", "8", "--python-expr", expr, "--"])
        .arg(output)
        .output()?;
    ensure!(
        result.status.success(),
        "Blender fixture: {} {}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    Ok(())
}
#[test]
#[ignore = "Requires local Blender. Isolated real scene containing all six render risks"]
fn r10_render_risks() -> Result<()> {
    let root = repo()?.join("tmp").join(new_id());
    let app = isolated(&root)?;
    let fixture = root.join("native.blend");
    let sample = repo()?.join("examples/kitchen/Kitchen-A.blend");
    let source = hash_file(&sample)?;
    blender_check(
        &sample,
        r#"
import bpy,sys
s=bpy.context.scene
r=s.render
s.compositing_node_group=bpy.data.node_groups.new("Complex","CompositorNodeTree")
r.use_compositing=True
editor=s.sequence_editor_create()
editor.strips.new_effect(name="Color",type="COLOR",channel=1,frame_start=1,length=120)
r.use_sequencer=True
s.timeline_markers.new("Camera cut",frame=1).camera=s.camera
r.image_settings.file_format="PNG"
r.image_settings.color_depth='16'
r.use_multiview=True
r.use_border=True
r.resolution_x,r.resolution_y=320,180
bpy.ops.wm.save_as_mainfile(filepath=sys.argv[-1],copy=True)
"#,
        &fixture,
    )?;
    let original = hash_file(&fixture)?;
    app.call(
        "open",
        json!({"path":fixture,"blender":test_blender()}),
    )?;
    let s = app.call("state", json!({}))?;
    ensure!(
        s["renderRisks"]
            == json!([
                "compositor",
                "sequencer",
                "markers",
                "high-bit-depth",
                "multiview",
                "border"
            ]),
        "Risks missing: {}",
        s["renderRisks"]
    );
    let mut p = settings(&s, "test", "png");
    let denial = app.call("enqueue", p.clone()).unwrap_err().to_string();
    ensure!(denial.contains("needs confirmation"), "{denial}");
    p["acceptedRisks"] = json!(["markers"]);
    ensure!(
        app.call("enqueue", p.clone()).is_err(),
        "Partial consent accepted"
    );
    let native = root.join("preserved.blend");
    app.call("save_as", json!({"path":native}))?;
    p["acceptedRisks"] = s["renderRisks"].clone();
    let test = app.call("enqueue", p)?;
    app.call("close", json!({}))?;
    run(&app, &test)?;
    ensure!(
        matches!(
            image::open(Frames::new(&test)?.png(1))?.color(),
            image::ColorType::Rgb8
        ),
        "Intermediate not 8-bit RGB"
    );
    blender_check(
        &native,
        r#"
import bpy
s=bpy.context.scene
r=s.render
assert r.use_compositing and s.compositing_node_group
assert r.use_sequencer and len(s.sequence_editor.strips)>0
assert any(m.camera for m in s.timeline_markers)
assert r.image_settings.color_depth=="16" and r.use_multiview and r.use_border
"#,
        &native,
    )?;
    ensure!(
        hash_file(&fixture)? == original && hash_file(&sample)? == source,
        "Source changed"
    );
    let result = json!({"run":root.file_name().unwrap().to_string_lossy(),"detected":s["renderRisks"],"deniedWithoutConsent":denial,"partialRejected":true,"explicitAcknowledgement":"8-bit RGB PNG rendered","nativeCopyReopened":"16-bit PNG, compositor, sequencer, camera marker, multiview and border retained","sourcesPreserved":true});
    let dir = repo()?.join("docs/dev/evidence/R10");
    fs::create_dir_all(&dir)?;
    fs::write(
        dir.join("render-risks.json"),
        serde_json::to_vec_pretty(&result)?,
    )?;
    println!("{}", result);
    Ok(())
}
