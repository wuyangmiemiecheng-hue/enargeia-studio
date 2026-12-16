//! Explicitly opt in. No authentication or model inference required.
use serde_json::{json, Value};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Child, Command},
    thread::sleep,
    time::{Duration, Instant},
};
use wb_agents::{mcp_apply, Agent};

struct Project {
    dir: PathBuf,
    instance: String,
    child: Child,
}

impl Project {
    fn launch() -> Self {
        let agent = Path::new(env!("CARGO_MANIFEST_DIR"));
        let id = uuid::Uuid::new_v4().to_string();
        let dir = env::temp_dir().join(format!("WB-MCP-{id}"));
        fs::create_dir(&dir).unwrap();
        for sub in ["in", "out"] {
            fs::create_dir(dir.join(sub)).unwrap();
        }
        let main = dir.join("main.blend");
        fs::copy(agent.join("../../examples/kitchen/Kitchen-A.blend"), &main).unwrap();
        let log = fs::File::create_new(dir.join("blender.log")).unwrap();
        let mut cmd = Command::new(
            env::var_os("WB_BLENDER").unwrap_or_else(|| "blender.exe".into()),
        );
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        let child = cmd
            .env("TEMP", &dir)
            .env("TMP", &dir)
            .args([
                "--factory-startup",
                "--disable-autoexec",
                "--window-geometry",
                "0",
                "0",
                "800",
                "600",
            ])
            .arg(&main)
            .arg("--python")
            .arg(agent.join("../blender-addon/bridge.py"))
            .arg("--")
            .arg(&dir)
            .arg(&id)
            .arg(main)
            .stderr(log.try_clone().unwrap())
            .stdout(log)
            .spawn()
            .unwrap();
        Self {
            dir,
            instance: id,
            child,
        }
    }
    fn operation(&mut self, action: &str, args: Value) -> Value {
        let op = uuid::Uuid::new_v4().to_string();
        let req = json!({"opId":op,"instance":self.instance,"action":action,"args":args});
        let tmp = self.dir.join("in").join(format!("{op}.tmp"));
        let resp = self.dir.join("out").join(format!("{op}.json"));
        fs::write(&tmp, req.to_string()).unwrap();
        fs::rename(&tmp, tmp.with_extension("json")).unwrap();
        let t = Instant::now();
        while !resp.exists() {
            assert!(self.child.try_wait().unwrap().is_none());
            assert!(t.elapsed() < Duration::from_secs(25), "Blender timeout");
            sleep(Duration::from_millis(30));
        }
        let payload: Value = serde_json::from_slice(&fs::read(resp).unwrap()).unwrap();
        assert_eq!(payload["ok"], true, "{payload}");
        payload["data"].clone()
    }
}
impl Drop for Project {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
#[ignore = "Requires graphical Blender, pinned addon and Python venv. Tests isolated scene only."]
fn live_mcp() {
    let mut p = Project::launch();
    let state = p.operation("state", json!({}));
    let version = state["version"].clone();
    let id = state["objects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["name"] == "Tall_03")
        .unwrap()["id"]
        .clone();
    let s = Agent::new()
        .call(
            "agent_status",
            json!({"sessionDir":p.dir,"instance":p.instance}),
        )
        .unwrap();
    println!(
        "MCP {} {:?} {}",
        s["mcpVersion"], s["mcpInfo"], s["mcpError"]
    );
    assert_eq!(s["mcp"], true);
    let op = uuid::Uuid::new_v4().to_string();
    let plan = json!({"version":version,"operations":[{"op":"material","id":id,"color":[0.21,0.32,0.22]}]});
    let result = mcp_apply(&p.dir, &p.instance, &op, plan.clone()).unwrap();
    assert_eq!(result["changes"][0]["id"], id);
    assert!(Path::new(result["recovery"].as_str().unwrap()).is_file());
    assert!(mcp_apply(&p.dir, &p.instance, &op, plan.clone())
        .unwrap_err()
        .contains("Existing"));
    assert!(mcp_apply(
        &p.dir,
        "wrong",
        &uuid::Uuid::new_v4().to_string(),
        plan.clone()
    )
    .unwrap_err()
    .contains("Wrong instance"));
    assert!(
        mcp_apply(&p.dir, &p.instance, &uuid::Uuid::new_v4().to_string(), plan)
            .unwrap_err()
            .contains("Stale")
    );
    assert_eq!(
        p.operation("state", json!({}))["version"],
        result["version"]
    );
    let reverted = p.operation("undo", json!({"version":result["version"]}));
    println!("MCP applied one approved operation v{version}→{}, rejected replay, wrong instance and stale write, undo v{}",result["version"],reverted["version"]);
    p.operation("shutdown", json!({}));
    let _ = p.child.wait();
}
