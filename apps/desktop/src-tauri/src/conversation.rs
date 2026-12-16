//! Native ownership of Codex conversations, independent of WebView autosave.
use super::*;

impl App {
    pub(crate) fn scratch(&self) -> Result<V> {
        let mut key = self.db.get("scratch")?;
        if key.is_null() {
            key = json!(new_id());
            self.db.set("scratch", &key)?;
        }
        let id = key.as_str().context("Invalid notebook")?;
        uuid::Uuid::parse_str(id)?;
        Ok(json!({"id":id,"doc":self.db.chat_doc(id)?}))
    }

    pub(crate) fn conversation(&self, project: &str, a: &mut V) -> Result<wb_agents::Session> {
        let local = s(a, "session").to_owned();
        uuid::Uuid::parse_str(&local)?;
        uuid::Uuid::parse_str(project)?;
        let account = s(a, "accountKey").to_owned();
        ensure!(
            account.len() == 64,
            "Check the current ChatGPT sign-in before sending"
        );
        let doc = self.db.get(&format!("doc:{project}"))?;
        let sessions = doc["sessions"]
            .as_array()
            .context("Save the local chat first")?;
        let mut matches = sessions.iter().filter(|chat| chat["id"] == local);
        let chat = matches.next().context("Local chat not found")?;
        ensure!(
            matches.next().is_none() && chat["agent"] == "codex" && chat["archived"] != true,
            "Chat changed. Review the selected conversation."
        );
        let binding = self.db.get(&format!("binding:{project}:{local}"))?;
        let mut thread = None;
        for id in [s(a, "thread"), s(chat, "thread"), s(&binding, "thread")]
            .into_iter()
            .chain(
                chat["history"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|m| s(&m["reply"], "thread")),
            )
            .filter(|id| !id.is_empty())
        {
            ensure!(
                thread.is_none_or(|t| t == id),
                "Conflicting thread IDs. Keep local history and start a new chat."
            );
            thread = Some(id);
        }
        if let Some(t) = thread {
            uuid::Uuid::parse_str(t)?;
            let owner = self.db.get(&format!("owner:{t}"))?;
            ensure!(
                self.db.get(&format!("thread:{t}"))? == project
                    && (owner == json!([project, local])
                        || (owner.is_null()
                            && (chat["thread"] == t
                                || chat["history"].as_array().is_some_and(|h| h
                                    .iter()
                                    .any(|m| m["reply"]["thread"] == t))))),
                "Thread belongs to another conversation or project. Local history retained."
            );
            if !binding.is_null() {
                ensure!(
                    binding["agent"] == "codex"
                        && binding["account"] == account
                        && binding["session"] == local
                        && binding["project"] == project,
                    "Codex account changed. Restore the previous login or start a new chat."
                );
            }
            a["thread"] = json!(t);
        } else {
            ensure!(
                binding.is_null()
                    && !chat["history"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .any(|m| m["task"]["id"] != a["opId"]
                            && (m["reply"]["state"] == "done"
                                || m["reply"]["state"] == "running"
                                || m["reply"].is_null())),
                "Previous thread is not recoverable. Start a new chat. Your local history is safe."
            );
        }
        let meta = self.db.get(&format!("project:{project}"))?;
        let name = if meta["id"] == project {
            s(&meta, "name")
                .trim()
                .chars()
                .filter(|c| !c.is_control() && !matches!(c, '/' | '\\'))
                .take(96)
                .collect::<String>()
        } else {
            ensure!(
                self.db.get("scratch")? == project,
                "Project no longer active"
            );
            "Enargeia Chat".to_owned()
        };
        let id = project.to_owned();
        let db = self.db.clone();
        Ok(wb_agents::Session {
            project: id.clone(),
            name: if name.is_empty() {
                "Enargeia".into()
            } else {
                name
            },
            cwd: db.codex_dir(project)?,
            binding,
            expected: account,
            persist: Box::new(move |binding| {
                db.bind_thread(&id, &local, binding)
                    .map_err(|_| "Could not confirm thread ownership. No message sent.".to_owned())
            }),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn isolated() -> Result<App> {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../tmp")
            .join(new_id());
        App::new(dir, PathBuf::new())
    }
    #[test]
    fn resume_before_first_poll_and_after_restart() -> Result<()> {
        let app = isolated()?;
        let id = new_id();
        let local = new_id();
        let t = new_id();
        let acct = "a".repeat(64);
        let doc = json!({"sessions":[{"id":local,"agent":"codex","history":[],"text":"keep me"}]});
        app.db
            .set(&format!("project:{id}"), &json!({"id":id,"name":"111"}))?;
        app.db.set(&format!("doc:{id}"), &doc)?;
        let mut args = json!({"accountKey":acct,"session":local});
        let session = app.conversation(&id, &mut args)?;
        let record = json!({"account":acct,"thread":t,"cwd":session.cwd,"legacy":false,"projectId":"native"});
        (session.persist)(record.clone()).map_err(anyhow::Error::msg)?;
        drop(session);
        app.db.set(&format!("doc:{id}"), &doc)?;
        let dir = app.db.root.clone();
        drop(app);
        let app = App::new(dir, PathBuf::new())?;
        app.conversation(&id, &mut args)?;
        assert_eq!(args["thread"], t);
        let restored = app.db.project(&id)?;
        assert_eq!(restored["doc"]["sessions"][0]["thread"], t);
        assert_eq!(restored["doc"]["sessions"][0]["text"], "keep me");
        args["accountKey"] = json!("b".repeat(64));
        assert!(app.conversation(&id, &mut args).is_err());
        assert!(app.db.bind_thread(&id, &new_id(), record.clone()).is_err());
        assert!(app
            .db
            .bind_thread(&new_id(), &local, record.clone())
            .is_err());
        let mut wrong = record;
        let t2 = new_id();
        wrong["thread"] = json!(t2);
        assert!(app.db.bind_thread(&id, &local, wrong).is_err());
        assert!(app.db.get(&format!("thread:{t2}"))?.is_null());
        Ok(())
    }
    #[test]
    fn legacy_and_notebook_stay_separate() -> Result<()> {
        let app = isolated()?;
        let notebook = app.scratch()?;
        let t = new_id();
        let local = new_id();
        let project = new_id();
        app.db.set(
            &format!("project:{project}"),
            &json!({"id":project,"name":"111"}),
        )?;
        let doc = json!({"sessions":[{"id":local,"agent":"codex","thread":t,"history":[]}]});
        app.db.set(&format!("doc:{project}"), &doc)?;
        let mut args = json!({"accountKey":"a".repeat(64),"session":local});
        assert!(app.conversation(&project, &mut args).is_err());
        app.db.set(&format!("thread:{t}"), &json!(project))?;
        let old = app.conversation(&project, &mut args)?;
        assert!(old.binding.is_null());
        assert_eq!(args["thread"], t);
        let other = s(&notebook, "id");
        app.db.set(&format!("doc:{other}"), &doc)?;
        assert!(app.conversation(other, &mut args).is_err());
        assert_eq!(app.db.get(&format!("doc:{project}"))?, doc);
        Ok(())
    }
}
