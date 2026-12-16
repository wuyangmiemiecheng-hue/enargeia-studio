//! Offline storage boundary for T13. Uses the opId from the separate, real
//! transport-loss run. No UI, network, inference, or claim of UI recovery.
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value as V};
use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    time::Duration,
};
use uuid::Uuid;

#[allow(dead_code)]
#[path = "../src/db.rs"]
mod db;
fn s<'a>(v: &'a V, k: &str) -> &'a str {
    v[k].as_str().unwrap_or_default()
}

#[test]
#[ignore = "Requires packages/agents/tests/t13.py evidence; creates an isolated test database"]
fn t13_operation_and_drafts_remain_scoped() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let evidence = root.join("docs/dev/evidence/R11/host/T13");
    let record: V = serde_json::from_slice(&fs::read(evidence.join("mcp.json"))?)?;
    let op = s(&record, "opId");
    Uuid::parse_str(op)?;
    let version = record["beforeA"]["version"]
        .as_i64()
        .context("No original version")?;
    ensure!(
        record["duplicate"] == "Duplicate operation" && record["rejectedB"] == "Wrong instance",
        "First run the transport test"
    );
    let a = Uuid::new_v4().to_string();
    let b = Uuid::new_v4().to_string();
    let folder = root.join("tmp").join(format!("T13-store-{a}"));
    let store = db::Store::new(folder.clone())?;
    let mut expected = Vec::new();
    for (id, label) in [(&a, "A"), (&b, "B")] {
        let project = json!({"id":id,"name":"main","path":folder.join(id).join("main.blend")});
        let session = Uuid::new_v4().to_string();
        let history = if id == &a {
            json!([{"task":{"id":op,"session":session,"project":id,"scene":{"version":version}}}])
        } else {
            json!([])
        };
        let doc = json!({"active":session,"sessions":[{"id":session,"text":format!("draft-{label}"),
            "assets":[],"history":history}],"queue":[{"id":Uuid::new_v4().to_string(),"session":session,"project":id}]});
        store.set(&format!("project:{id}"), &project)?;
        store.set(&format!("doc:{id}"), &doc)?;
        expected.push(doc);
    }
    store.begin(op, &a, "apply", version)?;
    store.finish(op, "unknown")?;
    drop(store);

    let reopened = db::Store::new(folder.clone())?;
    let first = reopened.project(&a)?;
    let second = reopened.project(&b)?;
    assert_eq!(first["name"], second["name"]);
    assert_ne!(first["path"], second["path"]);
    assert_eq!(first["doc"], expected[0]);
    assert_eq!(second["doc"], expected[1]);
    for p in [&a, &b] {
        assert!(reopened.begin(op, p, "apply", version).is_err());
    }
    let c = rusqlite::Connection::open_with_flags(
        folder.join("index.sqlite3"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )?;
    let (count, project, status): (i64, String, String) = c.query_row(
        "SELECT count(*),project,status FROM operations WHERE id=?1",
        [op],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    assert_eq!(count, 1);
    assert_eq!(project, a);
    assert_eq!(status, "unknown");
    let proof = json!({
        "scope":"Independent SQLite persistence check with test drafts and queues, no UI",
        "sourceOperation":op,"operationRows":count,"status":status,
        "sameNameProjects":reopened.list("project:")?.len(),
        "firstDraft":first["doc"]["sessions"][0]["text"],
        "secondDraft":second["doc"]["sessions"][0]["text"],
        "firstHistory":first["doc"]["sessions"][0]["history"].as_array().unwrap().len(),
        "secondHistory":second["doc"]["sessions"][0]["history"].as_array().unwrap().len(),
        "queuedProjectBindingsIntact":first["doc"]["queue"][0]["project"] == a && second["doc"]["queue"][0]["project"] == b,
        "duplicateOperationRejectedInBoth":true
    });
    fs::write(
        evidence.join("store.json"),
        serde_json::to_vec_pretty(&proof)?,
    )?;
    println!("{proof}");
    Ok(())
}
