//! The only boundary shared by attachment UI commands and model readers.
use super::*;
use std::collections::HashSet;

#[cfg(windows)]
pub(crate) fn clipboard() -> Result<V> {
    use windows::Win32::{
        System::DataExchange::{
            CloseClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard,
        },
        UI::Shell::{DragQueryFileW, HDROP},
    };
    const CF_HDROP: u32 = 15;
    struct Clipboard;
    impl Drop for Clipboard {
        fn drop(&mut self) {
            unsafe {
                let _ = CloseClipboard();
            }
        }
    }
    // The clipboard owns the DROPFILES handle. Query it only for an explicit
    // paste and close it on this thread even if a filename is invalid.
    unsafe {
        if IsClipboardFormatAvailable(CF_HDROP).is_err() {
            return Ok(json!([]));
        }
        OpenClipboard(None).context("无法读取剪贴板。Clipboard busy. Paste again.")?;
        let _clipboard = Clipboard;
        let drop = HDROP(GetClipboardData(CF_HDROP)?.0);
        let n = DragQueryFileW(drop, u32::MAX, None);
        ensure!(n <= 4096, "Too many files on clipboard");
        let mut files = vec![];
        for i in 0..n {
            let len = DragQueryFileW(drop, i, None);
            ensure!((1..=32767).contains(&len), "Invalid clipboard path");
            let mut buffer = vec![0; len as usize + 1];
            ensure!(
                DragQueryFileW(drop, i, Some(&mut buffer)) == len,
                "Clipboard contents changed"
            );
            files.push(String::from_utf16(&buffer[..len as usize])?);
        }
        Ok(json!(files))
    }
}
#[cfg(not(windows))]
pub(crate) fn clipboard() -> Result<V> {
    Ok(json!([]))
}

fn scope(db: &Store, project: &str, session: &str, active: bool) -> Result<()> {
    uuid::Uuid::parse_str(project)?;
    uuid::Uuid::parse_str(session)?;
    let doc = db.get(&format!("doc:{project}"))?;
    let mut found = doc["sessions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| c["id"] == session);
    ensure!(
        found.next().is_some_and(|c| c["archived"] != true)
            && found.next().is_none()
            && (!active || doc["active"] == session),
        "会话已切换，请重新确认。Review attachments in the original chat."
    );
    Ok(())
}

fn decode_scope(db: &Store, a: &V) -> Result<V> {
    if a["mode"] == "bytes" {
        return references::read_db(db, a);
    }
    let mut v = references::decoded(db, a, |path, name| decode::read(path, name, a))?;
    if a["page"].is_number() {
        v["page"] = a["page"].clone()
    }

    Ok(v)
}
impl App {
    pub(crate) fn reference_call(&self, act: &str, a: &V) -> Result<V> {
        let project = s(a, "project");
        let open = self.link.lock().unwrap().as_ref().map(|l| l.id.clone());
        ensure!(
            open.as_deref()
                .map_or(self.db.get("scratch")? == project, |id| id == project),
            "Project changed"
        );
        // A queued copy may finish in the background. Its scope stays pinned to
        // the original draft. A foreground read always requires that exact chat.
        scope(
            &self.db,
            project,
            s(a, "session"),
            !matches!(
                act,
                "ref_import" | "ref_cancel" | "ref_status" | "ref_revoke"
            ),
        )?;
        match act {
            "ref_read" => decode_scope(&self.db, a),
            _ => references::dispatch(self, act, a),
        }
    }
}

// Prefer explicit ranges even when an older client cannot call a read tool.
fn range(text: &str) -> Option<(u64, u64)> {
    let lower = text.to_lowercase();
    let tail = ["offset", "偏移"]
        .into_iter()
        .find_map(|key| lower.split_once(key).map(|(_, s)| s))?;
    let mut numbers = tail
        .split(|c: char| !c.is_ascii_digit())
        .filter(|n| !n.is_empty())
        .filter_map(|v| v.parse::<u64>().ok());
    Some((
        numbers.next()?,
        numbers.next().unwrap_or(64).clamp(1, 65536),
    ))
}

fn requested_time(text: &str) -> Option<f64> {
    let lower = text.to_lowercase();
    for (index, unit) in lower.match_indices(['秒', 's']) {
        let before = lower[..index].trim_end();
        let digits = before
            .rsplit(|x: char| !x.is_ascii_digit() && x != '.')
            .next()?;
        if unit == "s"
            && lower[index + 1..].starts_with(|c: char| c.is_alphabetic())
            && !lower[index..].starts_with("sec")
        {
            continue;
        }
        if let Ok(t) = digits.parse::<f64>() {
            if (0.0..=864000.0).contains(&t) {
                return Some(t);
            }
        }
    }
    None
}

fn source_data(db: &Store, base: &V, request: &V, prompt: &str) -> Result<V> {
    let mut a = base.clone();
    for field in [
        "mode", "offset", "limit", "time", "page", "query", "line", "lines", "track",
    ] {
        if let Some(v) = request.get(field) {
            a[field] = v.clone()
        }
    }
    if request["initial"] != true {
        return decode_scope(db, &a);
    }
    if let Some(time) = requested_time(prompt) {
        a["time"] = json!(time);
    }
    let mut value=decode_scope(db,&a).unwrap_or_else(|_|json!({"format":"binary","warning":"Decoder unavailable. Only a byte range is provided."}));
    if value["format"] == "binary" || (value["text"].is_null() && value["dataUrl"].is_null()) {
        let (offset, count) = range(prompt).unwrap_or((0, 256));
        a["offset"] = json!(offset);
        a["limit"] = json!(count);
        let mut raw = references::read_db(db, &a)?;
        raw["format"] = json!("binary");
        raw["partial"] = json!(true);
        raw["warning"] = json!("Raw hexadecimal bytes only. Structure not decoded.");
        return Ok(raw);
    }
    // Avoid filling the context with a single long document. Label the gap,
    // and keep the tail reachable even for files larger than one decoder page.
    if let Some(t) = value["text"].as_str() {
        let total = value["total"].as_u64().unwrap_or(t.len() as u64);
        if t.len() > 32768 || (value["nextOffset"].is_number() && total > 32768) {
            let mut sample = t[..t.floor_char_boundary(t.len().min(16384))].to_owned();
            let mut tail = t[t.ceil_char_boundary(t.len().saturating_sub(16384))..].to_owned();
            let mut at = t.len() - tail.len();
            if total > t.len() as u64 {
                a["offset"] = json!(total.saturating_sub(16384));
                a["limit"] = json!(16384);
                if let Ok(page) = decode_scope(db, &a) {
                    if let Some(text) = page["text"].as_str() {
                        at = page["offset"].as_u64().unwrap_or(total - 16384) as usize;
                        tail = text.to_owned()
                    }
                }
            }
            sample.push_str(&format!(
                "\n[... omitted range ...]\n[excerpt near byte {at}]\n{tail}"
            ));
            value["text"] = json!(sample);
            value["partial"] = json!(true);
            value["warning"] = json!(
                "Head and tail excerpts only. Use read_reference to search or page the middle."
            );
        }
    }
    Ok(value)
}

fn exclusions(value: &V) -> Result<HashSet<String>> {
    Ok(serde_json::from_value::<Vec<String>>(value.clone())?
        .into_iter()
        .collect())
}
pub(crate) fn bind(db: Arc<Store>, a: &V) -> Result<Option<wb_agents::References>> {
    if a["references"].is_null() {
        return Ok(None);
    }
    let refs = a["references"]
        .as_array()
        .context("Invalid reference list")?;
    if refs.is_empty() {
        return Ok(None);
    }
    ensure!(refs.len() <= 4096, "Too many attachments");
    let (project, session) = (s(a, "project").to_owned(), s(a, "session").to_owned());
    scope(&db, &project, &session, false)?;
    let mut ids = HashSet::new();
    let mut grants = vec![];
    let mut entries = vec![];
    let mut keys = vec![];
    for item in refs {
        let id = s(item, "refId");
        ensure!(ids.insert(id), "Duplicate reference");
        let key = json!({"project":project,"session":session,"refId":id,"limit":10000});
        let list = references::list_db(&db, &key)?;
        let frozen = exclusions(&item["excluded"])?;
        ensure!(
            exclusions(&list["excluded"])? == frozen,
            "Selection changed. Review attachments."
        );
        let members = list["items"]
            .as_array()
            .context("Missing attachment list")?;
        ensure!(
            list["total"] == members.len() && members.len() > frozen.len(),
            "Select readable files or remove empty groups"
        );
        for m in members.iter().filter(|m| m["excluded"] != true) {
            ensure!(entries.len() < 4096, "Select up to 4096 items per message");
            entries.push(json!({"group":list["name"],"refId":id,"member":m["id"],"name":m["name"],"size":m["size"]}));
            keys.push(json!({"project":project,"session":session,"refId":id,"member":m["id"]}));
        }
        grants.push((
            json!({"project":project,"session":session,"refId":id,"limit":0}),
            frozen,
        ))
    }
    let question = s(a, "text").to_owned();
    let db2 = db.clone();
    Ok(Some(wb_agents::References::new(
        entries,
        Box::new(move |i, req| {
            let key = keys.get(i).ok_or("Not attached")?;
            source_data(&db2, key, req, &question).map_err(|_| "Reference unavailable".into())
        }),
        Box::new(move || {
            scope(&db, &project, &session, false).map_err(|_| "Chat no longer accessible")?;
            for (key, frozen) in &grants {
                let current = references::list_db(&db, key).map_err(|_| "Reference revoked")?;
                if exclusions(&current["excluded"]).map_err(|_| "Invalid scope")? != *frozen {
                    return Err("Reference selection changed. Review and resend.".into());
                }
            }
            Ok(())
        }),
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn video_position() {
        assert_eq!(requested_time("附件，2.0 秒的画面"), Some(2.0));
        assert_eq!(
            requested_time("read sheets and frames at 10.5s"),
            Some(10.5)
        );
        assert!(requested_time("file 33scene").is_none());
    }
    #[test]
    fn attaches_binary_ranges() {
        assert_eq!(range("Read offset 24 length 15"), Some((24, 15)));
        assert_eq!(range("偏移量 303 读 9 字节"), Some((303, 9)));
        assert!(range("image no. 3").is_none());
    }

    #[test]
    fn desktop_grants_require_a_live_chat_and_matching_selection() -> Result<()> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .unwrap()
            .join("tmp")
            .join(format!("grants-{}", new_id()));
        fs::create_dir_all(&root)?;
        let scratch = root.join("library");
        let app = App::new(scratch, PathBuf::new())?;
        let id = app.scratch()?["id"].clone();
        let chat = new_id();
        let other = new_id();
        let f = root.join("无扩展名");
        fs::write(&f, format!("{}\nfinal line", "line\n".repeat(60000)))?;
        let mut req = json!({"project":id,"session":chat,"refId":new_id(),"path":f});
        let persist = |current: &str, archived: bool| {
            app.call("persist",json!({"id":id,"doc":{"active":current,"sessions":[{"id":chat,"archived":archived},{"id":other}]}}))
        };
        assert!(app.reference_call("ref_import", &req).is_err());
        persist(&chat, false)?;
        app.reference_call("ref_import", &req)?;
        req["member"] = json!("1");
        let mut send = json!({"project":id,"session":chat,"references":[{"refId":req["refId"],"excluded":[]} ]});
        assert!(bind(app.db.clone(), &send)?.is_some());
        references::decoded(&app.db, &req, |p, _| {
            assert!(fs::OpenOptions::new().write(true).open(p).is_err());
            Ok(())
        })?;
        let raw = source_data(&app.db, &req, &json!({"initial":true}), "")?;
        assert_eq!(raw["partial"], true);
        assert!(s(&raw, "text").ends_with("final line"));
        req["mode"] = json!("bytes");
        req["limit"] = json!(2);
        assert_eq!(app.reference_call("ref_read", &req)?["hex"], "6c69");
        persist(&other, false)?;
        assert!(app.reference_call("ref_read", &req).is_err());
        req["session"] = json!(other);
        assert!(app.reference_call("ref_read", &req).is_err());
        req["session"] = json!(chat);
        persist(&chat, false)?;
        send["references"][0]["excluded"] = json!(["1"]);
        assert!(bind(app.db.clone(), &send).is_err());
        send["references"][0]["excluded"] = json!([]);
        persist(&chat, true)?;
        assert!(bind(app.db.clone(), &send).is_err());
        persist(&chat, false)?;
        app.reference_call("ref_revoke", &req)?;
        assert!(bind(app.db.clone(), &send).is_err());
        assert!(app.reference_call("ref_read", &req).is_err());
        Ok(())
    }
}
