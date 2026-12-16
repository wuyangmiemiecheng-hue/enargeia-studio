//! A manual gesture can only change lens millimetres on its bound camera.
//! Agent batches still enter through check_proposal and the MCP bridge.
use super::{s, V};
use anyhow::{ensure, Context, Result};

pub(super) fn validate(action: &str, a: &V, project: &str, instance: &str) -> Result<()> {
    let args = a.as_object().context("Expected lens arguments")?;
    ensure!(
        args.keys().all(|k| matches!(
            k.as_str(),
            "project" | "instance" | "version" | "cameraId" | "gesture" | "lens" | "opId"
        )),
        "A focus gesture can only edit lens millimetres"
    );
    ensure!(
        a["project"] == project
            && a["instance"] == instance
            && a["version"].as_u64().is_some()
            && !s(a, "cameraId").is_empty(),
        "Missing or expired camera binding"
    );
    uuid::Uuid::parse_str(s(a, "gesture"))?;
    if matches!(action, "lens_preview" | "lens_commit") {
        ensure!(
            a["lens"]
                .as_f64()
                .is_some_and(|n| (1.0..=5000.0).contains(&n)),
            "Focal length must be 1–5000 mm"
        );
    } else {
        ensure!(!args.contains_key("lens"), "Unexpected lens value");
    }
    Ok(())
}

#[test]
fn only_user_lens_gestures() {
    use serde_json::json;
    let base = json!({"project":"one","instance":"two","version":1,"cameraId":"shot",
                     "gesture":super::new_id(),"lens":64});
    assert!(validate("lens_commit", &base, "one", "two").is_ok());
    assert!(validate("lens_begin", &base, "one", "two").is_err());
    assert!(validate("lens_preview", &base, "other", "two").is_err());
    for (key, value) in [
        ("cameraId", json!("")),
        ("instance", json!("old")),
        ("gesture", json!(false)),
        ("lens", json!(5001)),
        ("version", json!(-1)),
        ("operations", json!([])),
        ("approved", json!(true)),
        ("name", json!("B")),
    ] {
        let mut args = base.clone();
        args[key] = value;
        assert!(validate("lens_commit", &args, "one", "two").is_err());
    }
}
