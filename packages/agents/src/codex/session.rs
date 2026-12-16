use super::*;
use sha2::{Digest, Sha256};

/// All values are assembled by the native host. The model and the webview
/// cannot select an arbitrary directory, project or thread to resume.
pub struct Session {
    pub cwd: PathBuf,
    pub project: String,
    pub name: String,
    pub expected: String,
    pub binding: Value,
    pub persist: Box<dyn Fn(Value) -> Result<(), String> + Send>,
}

fn digest(value: &str) -> String {
    format!("{:x}", Sha256::digest(value.as_bytes()))
}

pub(super) fn account_key(info: &Value) -> Option<String> {
    let account = &info["account"];
    if account["type"] != "chatgpt" {
        return None;
    }
    let uid = info["userId"]
        .as_str()
        .filter(|id| !id.trim().is_empty())
        .or_else(|| account["email"].as_str().filter(|id| id.contains('@')))?;
    let workspace = info["workspaceRouting"]["chatgptAccountId"]
        .as_str()
        .or_else(|| account["workspaceName"].as_str())
        .unwrap_or_default();
    Some(digest(&format!("wb-account-v1\0{uid}\0{workspace}")))
}

pub(super) fn check(expected: &str, account: &str, binding: &Value) -> Result<(), String> {
    if expected.is_empty()
        || account != expected
        || (!binding.is_null() && binding["account"] != account)
    {
        return Err("Codex account changed or not identifiable. Recheck sign-in. Start a new chat for another account.".into());
    }
    Ok(())
}

impl Server {
    pub(super) fn active_account(&mut self) -> Result<String, String> {
        let info = self.rpc("account/read", json!({"refreshToken":false}))?;
        account_key(&info).ok_or_else(|| "No identifiable ChatGPT login. No API fallback.".into())
    }

    fn scoped_list(&mut self, thread: &str) -> Result<Value, String> {
        uuid::Uuid::parse_str(thread).map_err(|_| "Invalid thread")?;
        let response = self.rpc(
            "thread/list",
            json!({
                "sourceKinds":["appServer","vscode"],"currentAccountOnly":true,
                "includedThreadIds":[thread],"cwd":self.cwd,"limit":1,"useStateDbOnly":true
            }),
        )?;
        let row = &response["data"][0];
        if row["id"] != thread {
            return Err(
                "Cannot confirm this thread under the active account. Local history retained."
                    .into(),
            );
        }
        Ok(row.clone())
    }

    pub(super) fn scope(
        &mut self,
        session: &Session,
        thread: Option<&str>,
    ) -> Result<Option<String>, String> {
        let account = self.active_account()?;
        check(&session.expected, &account, &session.binding)?;
        let legacy =
            thread.is_some() && (session.binding.is_null() || session.binding["legacy"] == true);
        if !legacy {
            self.cwd = session.cwd.clone();
            fs::create_dir_all(&self.cwd)
                .map_err(|_| "Could not create Codex project directory")?;
        }
        if let Some(id) = thread {
            if !self
                .cwd
                .join(
                    uuid::Uuid::parse_str(id)
                        .map_err(|_| "Invalid thread")?
                        .to_string(),
                )
                .is_file()
            {
                return Err(
                    "Missing thread marker. Local history retained. Start a new chat.".into(),
                );
            }
            if session.binding.is_null() {
                // R09 had no account column. Never adopt an old conversation by
                // knowing its UUID alone, even if the old marker still exists.
                self.scoped_list(id)?;
            } else if session.binding["thread"] != id || session.binding["cwd"] != json!(self.cwd) {
                return Err("Session ownership changed. Local history retained.".into());
            }
            return Ok(session.binding["projectId"].as_str().map(str::to_owned));
        }
        if !session.binding.is_null() {
            return Err("Missing saved thread. Start another chat.".into());
        }
        // One native project per Workbench project and account. No mutations of
        // existing Codex projects, sidebar preferences or internal databases.
        let key = digest(&format!("wb-project-v1\0{}\0{account}", session.project));
        let result = self.rpc(
            "project/create",
            json!({"name":session.name,
            "idempotencyKey":key, "roots":[{"path":self.cwd}]}),
        );
        let project = match result {
            Err(e) if e.ends_with("(-32601)") => return Ok(None),
            Err(e) => return Err(e),
            Ok(v) => v["project"].clone(),
        };
        if project["roots"]
            .as_array()
            .is_none_or(|roots| roots.len() != 1)
            || !same_dir(&project["roots"][0]["path"], &self.cwd)
        {
            return Err("Codex project root mismatch. No turn started.".into());
        }
        Ok(Some(
            project["id"]
                .as_str()
                .filter(|id| !id.is_empty())
                .ok_or("Missing Codex project ID")?
                .into(),
        ))
    }
}

pub(super) fn same_dir(value: &Value, cwd: &Path) -> bool {
    value
        .as_str()
        .and_then(|p| fs::canonicalize(p).ok())
        .is_some_and(|p| Some(p) == fs::canonicalize(cwd).ok())
}

/// Explicit, metadata-only audit. No unfiltered history query or turn content.
pub fn inspect_session(session: Session) -> Result<Value, String> {
    let thread = session.binding["thread"]
        .as_str()
        .ok_or("No bound thread")?;
    let mut server = Server::open(&executable().ok_or("Codex unavailable")?)?;
    let project = server.scope(&session, Some(thread))?;
    let row = server.scoped_list(thread)?;
    if !same_dir(&row["cwd"], &server.cwd)
        || project.as_ref().is_some_and(|p| row["projectId"] != *p)
    {
        return Err("Project verification failed".into());
    }
    if let Some(id) = project.as_ref() {
        let read = server.rpc("project/read", json!({"projectId":id}))?;
        if read["project"]["id"] != *id
            || !same_dir(&read["project"]["roots"][0]["path"], &server.cwd)
        {
            return Err("Project path mismatch".into());
        }
    }
    let mut cursor = Value::Null;
    let mut turns = vec![];
    for _ in 0..100 {
        let result = server.rpc(
            "thread/turns/list",
            json!({"threadId":thread,"cursor":cursor,
            "sortDirection":"asc","itemsView":"notLoaded","deferImages":true,"limit":100}),
        )?;
        for turn in result["data"].as_array().ok_or("Invalid turn response")? {
            let id = turn["id"].as_str().ok_or("Missing turn ID")?;
            turns.push(json!({"key":&digest(id)[..16],"status":turn["status"]}));
        }
        cursor = result["nextCursor"].clone();
        if cursor.is_null() {
            break;
        }
    }
    Ok(
        json!({"thread":&digest(thread)[..16],"project":project.map(|p|digest(&p)[..16].to_string()),
        "source":row["source"],"turns":turns,"complete":cursor.is_null(),"cwdVerified":true}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_account_or_workspace_switch_and_missing_id() {
        let mut info = json!({"account":{"type":"chatgpt","email":"test@example.invalid"},"userId":"u1","workspaceRouting":{"chatgptAccountId":"w1"}});
        let key = account_key(&info).unwrap();
        assert!(!key.contains('@'));
        let saved = json!({"account":key});
        check(&key, &key, &saved).unwrap();
        info["workspaceRouting"]["chatgptAccountId"] = json!("w2");
        let switched = account_key(&info).unwrap();
        assert!(check(&key, &switched, &Value::Null).is_err());
        assert!(check(&switched, &switched, &saved).is_err());
        info["userId"] = json!("u2");
        assert_ne!(account_key(&info).unwrap(), switched);
        assert!(account_key(&json!({"account":{"type":"chatgpt"}})).is_none());
        assert!(account_key(&json!({"account":{"type":"apiKey","email":"a@b"}})).is_none());
    }
}
