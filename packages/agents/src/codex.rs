//! App Server protocol checked against 0.178 and 0.179. Dynamic reads are optional.
mod session;
use crate::{
    editor_input, operations,
    process::{hidden, Process},
    references::{self, Group, Groups, References},
    Task,
};
use serde_json::{json, Value};
pub use session::{inspect_session, Session};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::Ordering,
    time::{Duration, Instant},
};

const WRITER_BUSY: &str = "Another Codex window is writing to this conversation. Finish or close that conversation there, then retry here. No new turn was sent.";
fn rpc_error(method: &str, err: &Value) -> String {
    let code = err["code"].as_i64().unwrap_or_default();
    if method == "thread/resume"
        && code == -32600
        && err["message"]
            .as_str()
            .is_some_and(|m| m.contains("already has an active writer"))
    {
        return WRITER_BUSY.into();
    }
    format!("Codex {method} failed ({code})")
}

#[test]
fn only_writer_contention_is_retryable_without_exposing_server_text() {
    let error = json!({"code":-32600,"message":"thread test-id already has an active writer"});
    assert_eq!(rpc_error("thread/resume", &error), WRITER_BUSY);
    assert_ne!(rpc_error("turn/start", &error), WRITER_BUSY);
    assert!(!rpc_error("thread/resume", &error).contains("test-id"));
    assert_ne!(
        rpc_error(
            "thread/resume",
            &json!({"code":-32600,"message":"unknown thread"})
        ),
        WRITER_BUSY
    );
}

const DISABLE: &[&str] = &[
    "apps",
    "plugins",
    "hooks",
    "memories",
    "shell_tool",
    "unified_exec",
    "code_mode",
    "browser_use",
    "computer_use",
    "multi_agent",
    "multi_agent_v2",
    "image_generation",
    "view_image",
    "remote_control",
    "skill_mcp_dependency_install",
    "shell_snapshot",
];

fn executable() -> Option<PathBuf> {
    let mut paths = vec![];
    if let Some(local) = env::var_os("LOCALAPPDATA") {
        let bin = PathBuf::from(local).join("OpenAI/Codex/bin");
        if let Ok(list) = fs::read_dir(&bin) {
            for entry in list.flatten() {
                if entry.path().is_dir() {
                    paths.push(entry.path().join("codex.exe"))
                }
            }
            paths.sort_by_key(|p| {
                std::cmp::Reverse(fs::metadata(p).and_then(|m| m.modified()).ok())
            });
        }
        paths.push(bin.join("codex.exe"));
    }
    if let Some(path) = env::var_os("PATH") {
        paths.extend(
            env::split_paths(&path)
                .filter(|p| p.is_absolute())
                .map(|p| p.join(if cfg!(windows) { "codex.exe" } else { "codex" })),
        );
    }
    paths.into_iter().find(|p| p.is_file())
}

fn workspace() -> Result<PathBuf, String> {
    let dir = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir)
        .join("EnargeiaData/Agent");
    fs::create_dir_all(&dir).map_err(|_| "Could not prepare isolated Agent directory")?;
    Ok(dir)
}

fn cli(exe: &Path, subcommands: &[&str]) -> Result<String, String> {
    let output = hidden(
        Command::new(exe)
            .args(subcommands)
            .current_dir(workspace()?),
    )
    .output()
    .map_err(|_| "Could not run local Codex")?;
    if !output.status.success() {
        return Err("Codex CLI inventory unavailable".into());
    }
    String::from_utf8(output.stdout).map_err(|_| "Invalid Codex CLI response".into())
}

struct Server {
    process: Process,
    servers: Value,
    cwd: PathBuf,
    seq: i64,
}

impl Server {
    fn open(exe: &Path) -> Result<Self, String> {
        let cwd = workspace()?;
        let mut cmd = Command::new(exe);
        cmd.current_dir(&cwd).args([
            "app-server",
            "--stdio",
            "-c",
            "web_search=\"disabled\"",
            "-c",
            "project_doc_max_bytes=0",
            "-c",
            "sandbox_mode=\"read-only\"",
        ]);
        for feature in DISABLE {
            cmd.args(["--disable", feature]);
        }
        // A blank MCP table merges with the user's defaults. Disable names individually
        // in both process and thread overrides. Never log this CLI inventory.
        let mut servers = json!({});
        let mut list = vec!["mcp", "list"];
        for feature in DISABLE {
            list.extend(["--disable", *feature]);
        }
        for line in cli(exe, &list)?.lines() {
            let Some(name) = line.split_whitespace().next() else {
                continue;
            };
            if name == "Name" || name == "No" {
                continue;
            }
            if !name
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
            {
                return Err("Cannot safely isolate local MCP server".into());
            }
            cmd.args(["-c", &format!("mcp_servers.{name}.enabled=false")]);
            servers[name] = json!({"enabled":false});
        }
        let mut server = Self {
            process: Process::start(&mut cmd)?,
            servers,
            cwd,
            seq: 0,
        };
        server.rpc("initialize",json!({"clientInfo":{"name":"enargeia","version":env!("CARGO_PKG_VERSION"),"title":"Enargeia"},"capabilities":{"experimentalApi":true}}))?;
        server
            .process
            .send(json!({"method":"initialized","params":{}}))?;
        Ok(server)
    }

    fn rpc(&mut self, method: &str, params: Value) -> Result<Value, String> {
        self.seq += 1;
        let id = self.seq;
        self.process
            .send(json!({"id":id,"method":method,"params":params}))?;
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let Some(message) = self
                .process
                .receive(deadline.saturating_duration_since(Instant::now()))?
            else {
                return Err(format!("Codex {method} timeout"));
            };
            if message.get("method").is_some() {
                if message.get("id").is_some() {
                    return Err("Unexpected Codex authorization request. Nothing approved".into());
                }
                continue;
            }
            if message["id"] == id {
                if let Some(result) = message.get("result") {
                    return Ok(result.clone());
                }
                return Err(rpc_error(method, &message["error"]));
            }
        }
    }

    fn auth(&mut self) -> Result<Value, String> {
        Ok(self.rpc("account/read", json!({"refreshToken":false}))?["account"]["type"].clone())
    }

    fn catalog(&mut self) -> Result<Value, String> {
        let models = self.rpc("model/list", json!({"modelProvider":"openai","limit":100}))?;
        let mut names = vec![];
        let mut images = vec![];
        let mut efforts = json!({});
        for model in models["data"].as_array().ok_or("Malformed model list")? {
            let Some(name) = model["model"].as_str() else {
                continue;
            };
            names.push(name);
            if model["inputModalities"]
                .as_array()
                .is_some_and(|list| list.iter().any(|v| v == "image"))
            {
                images.push(name)
            }
            efforts[name] = json!(model["supportedReasoningEfforts"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|e| e["reasoningEffort"].as_str())
                .collect::<Vec<_>>());
        }
        Ok(json!({"models":names,"efforts":efforts,"imageModels":images}))
    }

    fn thread(
        &mut self,
        args: &Value,
        probe: bool,
        binding: Option<&Session>,
    ) -> Result<String, String> {
        if self.auth()? != "chatgpt" {
            return Err("Sign in to Codex with ChatGPT. No API fallback".into());
        }
        let previous = args["thread"].as_str().filter(|s| !s.is_empty());
        let project_id = if let Some(session) = binding {
            self.scope(session, previous)?
        } else {
            None
        };
        let instructions = if args["chatOnly"] == true {
            operations::CONVERSATION
        } else if args["discussion"] == true {
            operations::DISCUSSION
        } else {
            operations::INSTRUCTIONS
        };
        let mut params = json!({"cwd":self.cwd,"approvalPolicy":"on-request","sandbox":"read-only",
            "config":{"project_doc_max_bytes":0,"mcp_servers":self.servers},
            "developerInstructions":instructions});
        if args["referenceTurn"] == true {
            params["developerInstructions"] =
                json!(format!("{instructions}\n{}", references::POLICY));
            if previous.is_none() && args["readTool"] == true {
                params["dynamicTools"] = json!([references::tool()]);
            }
        }
        let model = args["model"].as_str().filter(|s| !s.is_empty());
        if let Some(m) = model {
            params["model"] = json!(m);
        }
        let result = if let Some(t) = previous {
            let id = uuid::Uuid::parse_str(t).map_err(|_| "Invalid session id")?;
            if !self.cwd.join(id.to_string()).is_file() {
                return Err("Unknown Enargeia thread. Start a new session".into());
            }
            let meta = self.rpc("thread/read", json!({"threadId":t,"includeTurns":false}))?;
            if meta["thread"]["id"] != t
                || project_id
                    .as_ref()
                    .is_some_and(|id| meta["thread"]["projectId"] != *id)
            {
                return Err("Codex thread moved. Local history retained.".into());
            }
            let declared = meta["thread"]["cwd"]
                .as_str()
                .ok_or("Missing thread workspace")?;

            if fs::canonicalize(declared)
                .ok()
                .is_none_or(|p| Some(p) != fs::canonicalize(&self.cwd).ok())
            {
                return Err("Thread belongs to another application".into());
            }
            params["threadId"] = json!(t);
            params["excludeTurns"] = json!(true);
            // Resuming with a cwd selects its default execution environment even
            // when the original conversation explicitly used no environments.
            params.as_object_mut().unwrap().remove("cwd");
            // Only retry a refused resume, never turn/start or a timed-out request.
            // Do not create, fork or take over a thread held by another client.
            let mut waits = [250, 750, 1500].into_iter();
            let mut resumed = loop {
                match self.rpc("thread/resume", params.clone()) {
                    Err(e) if e == WRITER_BUSY => {
                        let Some(ms) = waits.next() else {
                            return Err(e);
                        };
                        std::thread::sleep(Duration::from_millis(ms));
                        if let Some(session) = binding {
                            session::check(
                                &session.expected,
                                &self.active_account()?,
                                &session.binding,
                            )?;
                        }
                    }
                    other => break other?,
                }
            };
            if resumed["thread"]["id"] != t {
                return Err("Resumed wrong thread".into());
            }
            if !resumed["thread"]["environments"]
                .as_array()
                .is_some_and(Vec::is_empty)
            {
                self.rpc(
                    "thread/settings/update",
                    json!({"threadId":t,"environments":[]}),
                )?;
                let fresh = self.rpc("thread/read", json!({"threadId":t,"includeTurns":false}))?;
                resumed["thread"] = fresh["thread"].clone();
            }
            resumed
        } else {
            if let Some(id) = project_id.as_ref() {
                params["projectId"] = json!(id);
            }
            params["ephemeral"] = json!(probe);
            params["environments"] = json!([]);
            self.rpc("thread/start", params)?
        };

        if !session::same_dir(&result["thread"]["cwd"], &self.cwd)
            || project_id
                .as_ref()
                .is_some_and(|id| result["thread"]["projectId"] != *id)
            || result["sandbox"]["type"] != "readOnly"
            || result["sandbox"]["networkAccess"] != false
            || result["approvalPolicy"] != "on-request"
            || result["modelProvider"] != "openai"
            || !result["thread"]["environments"]
                .as_array()
                .is_some_and(Vec::is_empty)
            || model.is_some_and(|m| result["model"] != m)
        {
            return Err(
                "Unexpected Codex model or execution permissions. Inference blocked".into(),
            );
        }
        let id = result["thread"]["id"]
            .as_str()
            .ok_or("No Codex thread")?
            .to_owned();
        let thread_id = uuid::Uuid::parse_str(&id).map_err(|_| "Malformed Codex thread")?;
        if previous.is_some_and(|t| t != id) {
            return Err("Resumed wrong thread".into());
        }
        if previous.is_none() && !probe {
            fs::File::create_new(self.cwd.join(thread_id.to_string()))
                .map_err(|_| "Unable to bind Codex thread")?;
        }
        // Commit before any tool discovery, turn/start or UI polling. The
        // binding outlives cancellation, delayed replies and app restarts.
        if let Some(session) = binding {
            (session.persist)(
                json!({"account":session.expected,"thread":id,"cwd":self.cwd,
                "legacy":self.cwd!=session.cwd,"projectId":project_id}),
            )?;
        }
        let statuses = self.rpc("mcpServerStatus/list", json!({"threadId":id,"limit":100}))?;
        if !statuses["nextCursor"].is_null()
            || statuses["data"].as_array().is_none_or(|rows| {
                rows.iter().any(|s| {
                    !s["tools"]
                        .as_object()
                        .is_some_and(serde_json::Map::is_empty)
                        || !s["resources"].as_array().is_some_and(Vec::is_empty)
                })
            })
        {
            return Err("Another MCP is available in the Codex thread. Inference blocked".into());
        }
        Ok(id)
    }
}

// No token-file reads. Project only a short label to the local UI.
fn account_label(account: &Value) -> Option<String> {
    if account["type"] != "chatgpt" {
        return None;
    }
    if let Some(name) = account["displayName"].as_str().map(str::trim) {
        if !name.is_empty() && !name.contains('@') && !name.chars().any(char::is_control) {
            return Some(name.chars().take(48).collect());
        }
    }
    let (local, domain) = account["email"].as_str()?.trim().split_once('@')?;
    if local.is_empty() || domain.is_empty() || domain.contains('@') {
        return None;
    }
    let first = local.chars().next().filter(|c| c.is_alphanumeric())?;
    let domain_first = domain.chars().next().filter(|c| c.is_alphanumeric())?;
    Some(format!("{first}***@{domain_first}***"))
}

#[cfg(test)]
#[test]
fn account_label_uses_only_public_display_fields() {
    assert_eq!(
        account_label(&json!({"type":"chatgpt","displayName":"溪"})).as_deref(),
        Some("溪")
    );
    assert_eq!(
        account_label(&json!({"type":"chatgpt","email":"alex@example.com"})).as_deref(),
        Some("a***@e***")
    );
    assert!(account_label(&json!({"type":"apiKey","email":"alex@example.com"})).is_none());
    assert!(account_label(&json!({"type":"chatgpt","email":null})).is_none());
}

fn account_status(server: &mut Server) -> Result<Value, String> {
    let info = server.rpc("account/read", json!({"refreshToken":false}))?;
    let auth = &info["account"]["type"];
    Ok(
        json!({"auth":auth,"loggedIn":auth=="chatgpt","accountLabel":account_label(&info["account"]),
        "accountKey":session::account_key(&info)}),
    )
}

pub fn identity() -> Value {
    executable()
        .and_then(|exe| {
            Server::open(&exe)
                .and_then(|mut s| account_status(&mut s))
                .ok()
        })
        .unwrap_or_else(
            || json!({"auth":null,"loggedIn":false,"accountLabel":null,"accountKey":null}),
        )
}

pub fn status() -> Value {
    let mut status = json!({"installed":false,"loggedIn":false,"version":"","models":[],"skills":[],"efforts":{},"imageModels":[]});
    let Some(exe) = executable() else {
        return status;
    };
    status["installed"] = json!(true);
    let result = (|| -> Result<(), String> {
        status["version"] = json!(cli(&exe, &["--version"])?.trim());
        let mut server = Server::open(&exe)?;
        status
            .as_object_mut()
            .unwrap()
            .extend(account_status(&mut server)?.as_object().unwrap().clone());
        if !status["auth"].is_null() && status["auth"] != "chatgpt" {
            return Err("ChatGPT login required for inference".into());
        }
        let catalog = server.catalog()?;
        for key in ["models", "efforts", "imageModels"] {
            status[key] = catalog[key].clone();
        }
        let skills = server.rpc("skills/list", json!({"cwds":[server.cwd]}))?;
        status["skills"] = json!(skills["data"][0]["skills"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|s| s["enabled"] != false)
            .filter_map(|s| s["name"].as_str())
            .collect::<Vec<_>>());
        Ok(())
    })();
    if let Err(e) = result {
        status["error"] = json!(e)
    }
    status
}

// Probe the actual local schema once for this executable version. An older
// client can still receive the same native images and host-prepared ranges.
fn supports_reader(exe: &Path) -> bool {
    let Ok(dir) = workspace().map(|p| p.join(uuid::Uuid::new_v4().to_string())) else {
        return false;
    };
    if fs::create_dir(&dir).is_err() {
        return false;
    }
    let supported = (|| -> Option<bool> {
        let res = hidden(
            Command::new(exe)
                .args([
                    "app-server",
                    "generate-json-schema",
                    "--experimental",
                    "--out",
                ])
                .arg(&dir)
                .current_dir(&dir),
        )
        .output()
        .ok()?;
        if !res.status.success() {
            return None;
        }
        let start: Value =
            serde_json::from_slice(&fs::read(dir.join("v2/ThreadStartParams.json")).ok()?).ok()?;
        let schema = dir.join("DynamicToolCallParams.json");
        Some(
            schema.is_file()
                && start["properties"]["dynamicTools"].is_object()
                && start["definitions"]["DynamicToolSpec"]["oneOf"]
                    .as_array()?
                    .iter()
                    .any(|v| v["properties"]["type"]["enum"][0] == "function"),
        )
    })()
    .unwrap_or(false);
    // Only the private, freshly allocated schema export, never a supplied path.
    let _ = fs::remove_dir_all(dir);
    supported
}
pub fn infer(
    task: &Task,
    args: &Value,
    binding: Option<Session>,
    scope: Option<&References>,
) -> Result<(String, Value), String> {
    let exe = executable().ok_or("Codex unavailable")?;
    let mut config = args.clone();
    config["referenceTurn"] = json!(scope.is_some());
    config["readTool"] = json!(
        scope.is_some()
            && args["thread"].as_str().is_none_or(str::is_empty)
            && supports_reader(&exe)
    );
    let mut groups = Groups::new(scope);
    let mut batch = groups.take(task)?;
    let mut server = Server::open(&exe)?;
    server.process.graceful_on_drop();
    task.event("initialize");
    task.check()?;
    let id = server.thread(&config, false, binding.as_ref())?;
    task.set("thread", json!(id));
    task.set("directory", json!(server.cwd));
    task.event(if args["thread"].as_str().is_some_and(|s| !s.is_empty()) {
        "thread/resume"
    } else {
        "thread/start"
    });
    task.check()?;
    loop {
        let last = batch.last;
        let result = run_turn(&mut server, task, args, binding.as_ref(), scope, &id, batch)?;
        if last {
            return Ok(result);
        }
        batch = groups.take(task)?;
    }
}

fn run_turn(
    server: &mut Server,
    task: &Task,
    args: &Value,
    binding: Option<&Session>,
    scope: Option<&References>,
    id: &str,
    batch: Group,
) -> Result<(String, Value), String> {
    let plain = !batch.last || args["chatOnly"] == true || args["discussion"] == true;
    let mut input = editor_input(args)?;
    input.extend(batch.inputs);
    let mut params = json!({"threadId":id,"input":input,"environments":[]});
    if !plain {
        params["outputSchema"] = operations::schema();
    }
    if let Some(effort) = args["effort"].as_str().filter(|s| !s.is_empty()) {
        params["effort"] = json!(effort)
    }
    if let Some(session) = binding.as_ref() {
        session::check(
            &session.expected,
            &server.active_account()?,
            &session.binding,
        )?;
    }
    task.check()?;
    if let Some(src) = scope {
        src.verify()?;
    }
    let result = server.rpc("turn/start", params)?;
    let tid = result["turn"]["id"].as_str().ok_or("Missing turn id")?;
    task.event("turn/start");
    task.record(&batch.receipts, batch.total);
    let mut interrupt = false;
    let mut deadline = Instant::now() + Duration::from_secs(1800);
    let mut final_text = String::new();
    let mut current = String::new();
    let mut item_id = Value::Null;
    while Instant::now() < deadline {
        if task.stop.load(Ordering::Acquire) && !interrupt {
            interrupt = true;
            server.process.send(
                json!({"id":10000,"method":"turn/interrupt","params":{"threadId":id,"turnId":tid}}),
            )?;
            task.event("turn/interrupt");
            deadline = Instant::now() + Duration::from_secs(5)
        }
        let Some(msg) = server.process.receive(Duration::from_millis(100))? else {
            continue;
        };
        let Some(method) = msg["method"].as_str() else {
            continue;
        };
        if msg.get("id").is_some() {
            if method == "item/tool/call" && !interrupt {
                let result = references::respond(task, scope, &msg["params"], id, tid)?;
                server
                    .process
                    .send(json!({"id":msg["id"],"result":result}))?;
                continue;
            }
            task.event("Approval declined");
            server.process.send(json!({"id":msg["id"],"error":{"code":-32601,"message":"No external tools authorized"}}))?;
            return Err("Unexpected tool request declined. No changes made".into());
        }
        let p = &msg["params"];
        if p["threadId"] != id || (!p["turnId"].is_null() && p["turnId"] != tid) {
            continue;
        }
        match method {
            "item/agentMessage/delta" => {
                if item_id != p["itemId"] {
                    current.clear();
                    item_id = p["itemId"].clone()
                }
                current.push_str(p["delta"].as_str().unwrap_or(""));
                if current.len() > 4 * 1024 * 1024 {
                    return Err("Proposal too large".into());
                }
                if batch.last && current.len() < 16 * 1024 {
                    task.set(
                        "text",
                        if plain {
                            json!(discussion_delta(&current))
                        } else {
                            json!(summary_prefix(&current))
                        },
                    )
                }
            }
            "item/started" | "item/completed" => {
                if method == "item/completed" && p["item"]["type"] == "agentMessage" {
                    final_text = p["item"]["text"].as_str().unwrap_or("").to_owned()
                }
                task.event(&format!(
                    "{method} {}",
                    p["item"]["type"].as_str().unwrap_or("unknown")
                ));
            }
            "turn/completed" if p["turn"]["id"] == tid => {
                task.event("turn/completed");
                // Best effort after the completed turn. Shutdown closes only
                // our stdio connection and does not change stored history.
                if batch.last {
                    server.seq += 1;
                    let _ = server.process.send(
                        json!({"id":server.seq,"method":"thread/unsubscribe","params":{"threadId":id}}),
                    );
                }
                task.check()?;
                if p["turn"]["status"] != "completed" {
                    let code = p["turn"]["error"]["codexErrorInfo"]
                        .as_str()
                        .unwrap_or("unknown");
                    return Err(format!("Codex turn failed ({code})"));
                }
                if !batch.last && final_text.trim().is_empty() && current.trim().is_empty() {
                    return Err("Empty response to attachment batch".into());
                }
                if plain {
                    let text = if final_text.is_empty() {
                        current
                    } else {
                        final_text
                    };
                    if text.trim().is_empty() {
                        return Err("No reply from Codex".into());
                    }
                    return discussion_result(text);
                }
                return operations::parse(if final_text.is_empty() {
                    &current
                } else {
                    &final_text
                });
            }
            _ => {}
        }
    }
    Err("Codex timeout. Check thread before resending".into())
}

// A resumed edit thread can still emit its previous answer/operations envelope.
// Discussion mode must never apply or stream such a proposal.
fn discussion_delta(text: &str) -> String {
    let value = text.trim_start();
    if value.starts_with('{') {
        return summary_prefix(value);
    }
    if value.starts_with("```") {
        return String::new();
    }
    text.to_owned()
}

fn discussion_result(text: String) -> Result<(String, Value), String> {
    let value = text.trim();
    let body = value
        .strip_prefix("```json")
        .or_else(|| value.strip_prefix("```"))
        .and_then(|s| s.strip_suffix("```"))
        .unwrap_or(value)
        .trim();
    if let Ok(reply) = serde_json::from_str::<Value>(body) {
        if let Some(operations) = reply.get("operations") {
            if operations.as_array().is_none_or(|ops| !ops.is_empty()) {
                return Err("Read-only discussion rejected a proposal. No changes made.".into());
            }
            let answer = reply["answer"]
                .as_str()
                .filter(|answer| !answer.trim().is_empty())
                .ok_or("No reply from Codex")?;
            return Ok((answer.to_owned(), json!([])));
        }
    }
    Ok((text, json!([])))
}

fn summary_prefix(s: &str) -> String {
    let Some(prefix) = s
        .trim_start()
        .strip_prefix('{')
        .and_then(|s| s.trim_start().strip_prefix("\"answer\""))
        .and_then(|s| s.trim_start().strip_prefix(':'))
        .and_then(|s| s.trim_start().strip_prefix('"'))
    else {
        return String::new();
    };
    let mut escaped = false;
    let mut end = prefix.len();
    for (idx, ch) in prefix.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' => escaped = true,
            '"' => {
                end = idx;
                break;
            }
            _ => {}
        }
    }
    if escaped {
        end = end.saturating_sub(1);
    }
    let fragment = &prefix[..end];
    serde_json::from_str(&format!("\"{fragment}\"")).unwrap_or_else(|_| {
        fragment
            .rsplit_once("\\u")
            .and_then(|(p, _)| serde_json::from_str(&format!("\"{p}\"")).ok())
            .unwrap_or_default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn discussion_never_displays_or_applies_the_resumed_edit_envelope() {
        let wrapped = r#"{"answer":"Tall_02 没有木纹贴图","operations":[]}"#;
        assert_eq!(discussion_delta(wrapped), "Tall_02 没有木纹贴图");
        assert_eq!(
            discussion_result(wrapped.into()).unwrap(),
            ("Tall_02 没有木纹贴图".into(), json!([]))
        );
        assert_eq!(discussion_result("银杏".into()).unwrap().0, "银杏");
        assert!(discussion_result(r#"{"answer":"x","operations":["edit"]}"#.into()).is_err());
    }

    #[test]
    fn natural_stream_decodes_json_without_leaking_the_plan() {
        let body = r#"{"answer":"你好「门」\n\"OK\"","operations":["private"]}"#;
        assert_eq!(summary_prefix(body), "你好「门」\n\"OK\"");
        assert_eq!(summary_prefix(r#"{"answer":"partial\"#), "partial");
        assert_eq!(summary_prefix(r#"{"operations":["answer"]}"#), "");
        assert!(account_label(&json!({"type":"chatgpt","email":"x@@a"})).is_none());
        assert_eq!(
            account_label(&json!({"type":"chatgpt","displayName":"界".repeat(200)}))
                .unwrap()
                .chars()
                .count(),
            48
        );
    }
    #[test]
    #[ignore = "Requires signed-in local Codex. Creates only an ephemeral thread; never calls turn/start."]
    fn live_reference_handshake() {
        let exe = executable().unwrap();
        assert!(supports_reader(&exe));
        Server::open(&exe)
            .unwrap()
            .thread(
                &json!({"referenceTurn":true,"readTool":true,"chatOnly":true}),
                true,
                None,
            )
            .unwrap();
    }
    #[test]
    #[ignore = "Needs a local account. Does not send any inference request."]
    fn live_codex_handshake() {
        let v = status();
        println!(
            "version={} auth={} models={} skills={} error={}",
            v["version"],
            v["auth"],
            v["models"].as_array().unwrap().len(),
            v["skills"].as_array().unwrap().len(),
            v["error"]
        );
        assert_eq!(v["auth"], "chatgpt");
        let mut server = Server::open(&executable().unwrap()).unwrap();
        server.thread(&json!({}), true, None).unwrap();
    }
}
#[cfg(test)]
mod session_tests {
    use super::*;
    #[test]
    #[ignore = "Requires a Workbench-created thread ID in WB_RESUME_THREAD; never calls turn/start."]
    fn live_codex_resume() {
        let id =
            env::var("WB_RESUME_THREAD").expect("Specify the approved Workbench test thread ID");
        let mut server = Server::open(&executable().unwrap()).unwrap();
        let resumed = server.thread(&json!({"thread":id}), false, None).unwrap();
        assert!(resumed == id);
        println!("Verified Workbench thread/read and thread/resume with an isolated tool catalog");
    }
}
