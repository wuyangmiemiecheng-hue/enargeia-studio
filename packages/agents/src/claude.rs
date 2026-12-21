//! Optional unmodified client. User selects their billing channel in the CLI.
use crate::{
    editor_input, operations,
    process::Process,
    references::{self, Group, Groups, References},
    Task,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};

fn executable() -> Option<PathBuf> {
    let mut paths = vec![];
    if let Some(home) = env::var_os("USERPROFILE") {
        paths.push(PathBuf::from(home).join(".local/bin/claude.exe"))
    }
    if let Some(path) = env::var_os("PATH") {
        paths.extend(
            env::split_paths(&path)
                .filter(|p| p.is_absolute())
                .map(|p| p.join("claude.exe")),
        )
    }
    paths.into_iter().find(|p| p.is_file())
}
fn auth(exe: &Path) -> Result<Value, String> {
    let process = Process::start(Command::new(exe).args(["auth", "status", "--json"]))?;
    process.wait(10)
}
pub fn status() -> Value {
    let Some(exe) = executable() else {
        return json!({"claude":false,"claudeLoggedIn":false});
    };
    let account = auth(&exe).unwrap_or_default();
    json!({"claude":true,"claudeLoggedIn":account["loggedIn"]==true,"claudeAuth":account["authMethod"]})
}

pub fn infer(
    task: &Task,
    args: &Value,
    scope: Option<&References>,
) -> Result<(String, Value), String> {
    let mut current = args.clone();
    let mut groups = Groups::new(scope);
    loop {
        let batch = groups.take(task)?;
        let last = batch.last;
        let (answer, ops) = run_batch(task, &current, batch, scope)?;
        if last {
            return Ok((
                answer,
                if args["chatOnly"] == true || args["discussion"] == true {
                    json!([])
                } else {
                    ops
                },
            ));
        }
        current["thread"] = task.result.lock().unwrap()["thread"].clone();
        if !current["thread"].is_string() {
            return Err("Claude did not preserve the attachment conversation".into());
        }
    }
}
fn run_batch(
    task: &Task,
    args: &Value,
    batch: Group,
    scope: Option<&References>,
) -> Result<(String, Value), String> {
    let exe = executable().ok_or("Claude Code unavailable")?;
    if auth(&exe)?["loggedIn"] != true {
        return Err("Sign into Claude Code first".into());
    }
    let dir = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir)
        .join("EnargeiaData/Claude");
    fs::create_dir_all(&dir).map_err(|_| "Unable to prepare Claude workspace")?;
    let mut cmd = Command::new(exe);
    cmd.current_dir(&dir).args([
        "-p",
        "--verbose",
        "--input-format",
        "stream-json",
        "--output-format",
        "stream-json",
        "--tools",
        "",
        "--strict-mcp-config",
        "--disallowedTools",
        "mcp__*",
        "--safe-mode",
        "--permission-mode",
        "dontAsk",
        "--system-prompt",
        &format!("{}\n{}", operations::INSTRUCTIONS, references::POLICY),
        "--json-schema",
        &operations::schema().to_string(),
    ]);
    if let Some(id) = args["thread"].as_str().filter(|s| !s.is_empty()) {
        let id = uuid::Uuid::parse_str(id)
            .map_err(|_| "Invalid Claude session")?
            .to_string();
        if !dir.join(&id).is_file() {
            return Err("Unknown Claude session".into());
        }
        cmd.args(["--resume", &id]);
    }
    let mut content = vec![];
    for item in editor_input(args)?.into_iter().chain(batch.inputs) {
        if let Some(image) = item["path"].as_str() {
            let bytes = fs::read(image).map_err(|_| "Image unavailable")?;
            let mime = if bytes.starts_with(b"\x89PNG") {
                "image/png"
            } else if bytes.starts_with(b"\xff\xd8\xff") {
                "image/jpeg"
            } else if bytes.get(8..12) == Some(b"WEBP") {
                "image/webp"
            } else {
                return Err("Invalid image".into());
            };
            content.push(json!({"type":"image","source":{"type":"base64","media_type":mime,"data":STANDARD.encode(bytes)}}));
        } else if let Some(url) = item["url"].as_str() {
            let (mime, body) = url
                .strip_prefix("data:")
                .and_then(|s| s.split_once(";base64,"))
                .ok_or("Invalid preview")?;
            if !matches!(mime, "image/png" | "image/jpeg" | "image/webp") {
                return Err("Invalid image encoding".into());
            }
            content.push(
                json!({"type":"image","source":{"type":"base64","media_type":mime,"data":body}}),
            );
        } else {
            content.push(json!({"type":"text","text":item["text"]}))
        }
    }
    task.check()?;
    if let Some(source) = scope {
        source.verify()?;
    }
    let mut client = Process::start(&mut cmd)?;
    client.send(json!({"type":"user","message":{"role":"user","content":content}}))?;
    let deadline = Instant::now() + Duration::from_secs(1800);
    while Instant::now() < deadline {
        task.check()?;
        let Some(event) = client.receive(Duration::from_millis(100))? else {
            continue;
        };
        if let Some(kind) = event["type"].as_str() {
            task.event(kind)
        }
        if event["type"] == "result" {
            if event["is_error"] != false {
                return Err("Claude Code request failed".into());
            }
            let id = uuid::Uuid::parse_str(event["session_id"].as_str().unwrap_or_default())
                .map_err(|_| "Invalid Claude session")?
                .to_string();
            if !dir.join(&id).exists() {
                fs::File::create_new(dir.join(&id)).map_err(|_| "Unable to bind Claude session")?;
            }
            task.set("thread", json!(id));
            let reply = operations::parse(&event["structured_output"].to_string())?;
            task.record(&batch.receipts, batch.total);
            return Ok(reply);
        }
    }
    Err("Claude Code timeout".into())
}
