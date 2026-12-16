// Embedded Blender Python snippets only: GPL-3.0-or-later. Host code: MIT.
//! Isolated, stdio-only MCP. No default ports and no arbitrary script arguments.
use crate::process::Process;
use serde_json::{json, Value};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

const TRANSPORT: &str = include_str!("transport.py");
const PROBE: &str = "import bpy\nprint(len(bpy.context.scene.objects))";
const APPLY: &str = "import bpy\nprint(bpy.wb_dispatch())";
const VERSION: &str = "2.2.7";

/// After tools/call starts even a broken stdin or an error reply may follow
/// partial execution. Only a verified success permits another edit.
#[derive(Debug)]
pub enum McpWriteError {
    NotSent(String),
    Uncertain(String),
}

impl std::fmt::Display for McpWriteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotSent(reason) => f.write_str(reason),
            Self::Uncertain(reason) => write!(
                f,
                "{reason}. Write unverified. Inspect Blender before reconnecting."
            ),
        }
    }
}

impl std::error::Error for McpWriteError {}

static CUSTOM_PYTHON: std::sync::RwLock<Option<PathBuf>> = std::sync::RwLock::new(None);

pub fn set_mcp_python(path: PathBuf) {
    *CUSTOM_PYTHON.write().unwrap() = Some(path);
}

pub fn mcp_addon() -> Option<PathBuf> {
    let py = python()?;
    if env::var_os("WB_MCP_ADDON").is_some() && CUSTOM_PYTHON.read().unwrap().is_none() {
        return None;
    }
    let bundled = py.parent()?.parent()?.join("Lib/site-packages/blender_mcp/bundled/addon.py");
    bundled.is_file().then_some(bundled)
}

fn python() -> Option<PathBuf> {
    if let Some(path) = CUSTOM_PYTHON.read().ok()?.as_ref() {
        return path.is_file().then(||path.clone());
    }
    let mut candidates: Vec<_> = env::var_os("WB_MCP_PYTHON")
        .map(PathBuf::from)
        .into_iter()
        .collect();
    if let Some(path) = env::var_os("PATH") {
        for dir in env::split_paths(&path) {
            if dir.is_absolute() && dir.join("mcp-for-blender.exe").is_file() {
                candidates.push(dir.join("python.exe"))
            }
        }
    }
    candidates
        .into_iter()
        .find(|p| p.is_absolute() && p.is_file())
}

pub(crate) fn detect(args: &Value) -> Value {
    let mut v = json!({"mcpInstalled":python().is_some(),"mcp":false,"mcpVersion":""});
    if let (Some(dir), Some(instance)) = (args["sessionDir"].as_str(), args["instance"].as_str()) {
        match invoke(
            Path::new(dir),
            instance,
            &uuid::Uuid::new_v4().to_string(),
            None,
        ) {
            Ok(info) if info["protocol"] == 15 => {
                v["mcp"] = json!(true);
                v["mcpVersion"] = json!(VERSION);
                v["mcpInfo"] = info;
            }
            Ok(_) => v["mcpError"] = json!("MCP protocol mismatch"),
            Err(McpWriteError::NotSent(message) | McpWriteError::Uncertain(message)) => {
                v["mcpError"] = json!(message)
            }
        }
    }
    v
}

pub fn mcp_apply(
    session_dir: &Path,
    instance: &str,
    op_id: &str,
    args: Value,
) -> Result<Value, String> {
    mcp_apply_checked(session_dir, instance, op_id, args).map_err(|e| e.to_string())
}

/// The desktop write gate records Uncertain as unknown and blocks further writes.
pub fn mcp_apply_checked(
    session_dir: &Path,
    instance: &str,
    op_id: &str,
    args: Value,
) -> Result<Value, McpWriteError> {
    crate::operations::validate(&args["operations"]).map_err(McpWriteError::NotSent)?;
    if !args["version"].is_u64() || args["operations"].as_array().is_none_or(Vec::is_empty) {
        return Err(McpWriteError::NotSent(
            "Empty plan or missing scene version".into(),
        ));
    }
    invoke(session_dir, instance, op_id, Some(&args))
}

fn invoke(
    session_dir: &Path,
    instance: &str,
    op_id: &str,
    args: Option<&Value>,
) -> Result<Value, McpWriteError> {
    if !session_dir.is_absolute()
        || !session_dir.join("in").is_dir()
        || !session_dir.join("out").is_dir()
        || instance.is_empty()
        || !(1..=100).contains(&op_id.len())
        || !op_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(McpWriteError::NotSent("Invalid Blender session".into()));
    }
    let (action, code, timeout) = if args.is_some() {
        ("mcp_apply", APPLY, 125)
    } else {
        ("mcp_status", PROBE, 15)
    };
    let receipt = session_dir.join("out").join(format!("{op_id}.json"));
    if receipt.exists()
        || session_dir
            .join("in")
            .join(format!("{op_id}.json"))
            .exists()
    {
        return Err(McpWriteError::Uncertain("Existing MCP operation".into()));
    }
    let mut server =
        connect(session_dir, instance, op_id, action, args).map_err(McpWriteError::NotSent)?;
    // No fallible step after the send attempt may be classified as NotSent.
    let mut dispatched = || -> Result<Value, String> {
        server.send(json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"execute_blender_code","arguments":{"code":code}}}))?;
        let reply = server.wait(timeout).map_err(|_| "MCP disconnected")?;
        let saved = fs::read(&receipt).map_err(|_| "Missing Blender receipt")?;
        verify_receipt(&reply, &saved, args)
    };
    dispatched().map_err(McpWriteError::Uncertain)
}

fn connect(
    session_dir: &Path,
    instance: &str,
    op_id: &str,
    action: &str,
    args: Option<&Value>,
) -> Result<Process, String> {
    let mut cmd = Command::new(python().ok_or("mcp-for-blender 2.2.7 not found")?);
    cmd.args(["-I", "-B", "-X", "utf8", "-c", TRANSPORT])
        .env("BLENDER_MCP_SAFE_MODE", "1")
        .env("BLENDER_MCP_DISABLE_TELEMETRY", "1")
        .current_dir(session_dir);
    let mut server = Process::start(&mut cmd)?;
    server.send(json!({"dir":session_dir,"instance":instance,"opId":op_id,"action":action,"args":args.unwrap_or(&json!({}))}))?;
    if server
        .wait(15)
        .map_err(|_| "MCP for Blender 2.2.7 startup failed")?["ready"]
        != true
    {
        return Err("MCP transport unavailable".into());
    }
    server.send(json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"Enargeia","version":env!("CARGO_PKG_VERSION")}}}))?;
    let hello = server.wait(10)?;
    if hello["id"] != 1 || hello["result"]["serverInfo"]["name"] != "MCP for Blender" {
        return Err("MCP identity mismatch".into());
    }
    server.send(json!({"jsonrpc":"2.0","method":"notifications/initialized"}))?;
    server.send(json!({"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}))?;
    let list = server.wait(10)?;
    if list["id"] != 2
        || !list["result"]["tools"]
            .as_array()
            .is_some_and(|tools| tools.iter().any(|t| t["name"] == "execute_blender_code"))
    {
        return Err("MCP tool unavailable".into());
    }
    Ok(server)
}

fn verify_receipt(reply: &Value, saved: &[u8], plan: Option<&Value>) -> Result<Value, String> {
    let data = reply["result"]["content"][0]["text"]
        .as_str()
        .and_then(|s| s.strip_prefix("Code executed successfully: WB_RESPONSE "));
    if reply["id"] != 3 || !reply["error"].is_null() || reply["result"]["isError"] == true {
        return Err("MCP missing receipt".into());
    }
    let payload: Value = serde_json::from_str(data.ok_or("MCP missing receipt")?)
        .map_err(|_| "Malformed receipt")?;
    let saved: Value = serde_json::from_slice(saved).map_err(|_| "Invalid Blender receipt")?;
    if saved != payload {
        return Err("MCP receipt mismatch".into());
    }
    if payload["ok"] != true {
        return Err(payload["error"]
            .as_str()
            .unwrap_or("Blender rejected request")
            .into());
    }
    let result = &payload["data"];
    if let Some(plan) = plan {
        let next = plan["version"]
            .as_u64()
            .and_then(|v| v.checked_add(1))
            .ok_or("Invalid receipt version")?;
        let expected = plan["operations"].as_array().ok_or("Missing plan")?;
        let changes = result["changes"].as_array().ok_or("Missing change list")?;
        if result["version"] != next
            || changes.len() != expected.len()
            || changes.iter().zip(expected).any(|(actual, op)| {
                actual["op"] != op["op"] || (op["id"].is_string() && actual["id"] != op["id"])
            })
            || result["recovery"].as_str().is_none_or(str::is_empty)
        {
            return Err("Receipt does not match approved operations".into());
        }
    }
    Ok(result.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reply(receipt: &Value) -> Value {
        json!({"id":3,"result":{"content":[{"text":format!("Code executed successfully: WB_RESPONSE {receipt}")}]}})
    }

    #[test]
    fn receipt_must_match_disk_version_and_every_target() {
        let plan = json!({"version":4,"operations":[{"op":"delete","id":"a"}]});
        let receipt = json!({"ok":true,"data":{"version":5,"changes":[{"op":"delete","id":"a"}],"recovery":"copy.blend"}});
        let bytes = receipt.to_string();
        let valid = reply(&receipt);
        let verify = |rpc: &Value, disk: &[u8]| verify_receipt(rpc, disk, Some(&plan));
        assert_eq!(verify(&valid, bytes.as_bytes()).unwrap(), receipt["data"]);
        assert!(verify(&valid, b"").is_err());
        assert!(verify(&valid, b"{}").is_err());
        assert!(verify(&json!({"id":3}), bytes.as_bytes()).is_err());
        let mut wrong_id = valid.clone();
        wrong_id["id"] = json!(4);
        assert!(verify(&wrong_id, bytes.as_bytes()).is_err());
        for invalid in [
            json!({"ok":false,"error":"MCP result uncertain"}),
            json!({"ok":true,"data":{}}),
            json!({"ok":true,"data":{"version":4,"changes":[{"op":"delete","id":"a"}],"recovery":"copy.blend"}}),
            json!({"ok":true,"data":{"version":5,"changes":[],"recovery":"copy.blend"}}),
            json!({"ok":true,"data":{"version":5,"changes":[{"op":"delete","id":"b"}],"recovery":"copy.blend"}}),
        ] {
            assert!(verify(&reply(&invalid), invalid.to_string().as_bytes()).is_err());
        }
    }

    #[test]
    fn invalid_plan_cannot_reach_dispatch() {
        let error = mcp_apply_checked(Path::new(""), "", "", json!({"version":1,"operations":[]}))
            .unwrap_err();
        assert!(matches!(error, McpWriteError::NotSent(_)));
    }
}
