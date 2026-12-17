//! Public release metadata only. This module never retrieves or runs an asset.
use reqwest::{redirect::Policy, Client, StatusCode};
use serde_json::{json, Value};
use std::time::Duration;

const API: &str = "https://api.github.com/repos/wuyangmiemiecheng-hue/enargeia-studio/releases/latest";
const RELEASES: &str = "https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases";
const MAX_BYTES: usize = 512 * 1024;

// Official releases use exactly vMAJOR.MINOR.PATCH with canonical numeric parts.
fn version_parts(version: &str) -> Option<[u64; 3]> {
    if version.len() > 62 {
        return None;
    }
    let mut parts = version.split('.');
    let mut numbers = [0; 3];
    for n in &mut numbers {
        let part = parts.next()?;
        if part.is_empty()
            || !part.bytes().all(|b| b.is_ascii_digit())
            || (part.starts_with('0') && part.len() > 1)
        {
            return None;
        }
        *n = part.parse().ok()?;
    }
    parts.next().is_none().then_some(numbers)
}

/// No web-supplied URL is accepted by the native open command.
pub fn release_page(version: &str) -> Option<String> {
    if version.is_empty() {
        return Some(RELEASES.to_owned());
    }
    version_parts(version)?;
    Some(format!("{RELEASES}/tag/v{version}"))
}

fn evaluate(
    metadata: &Value,
    installed: [u64; 3],
    is_preview: bool,
) -> Result<Value, &'static str> {
    if metadata["draft"].as_bool() != Some(false) || metadata["prerelease"].as_bool() != Some(false) {
        return Err("release-invalid");
    }
    let version = metadata["tag_name"]
        .as_str()
        .and_then(|tag| tag.strip_prefix('v'))
        .ok_or("release-invalid")?;
    let target = version_parts(version).ok_or("release-invalid")?;
    let assets = metadata["assets"].as_array().ok_or("release-assets")?;
    let installer = format!("Enargeia_{version}_x64-setup.exe");
    for name in [installer.clone(), format!("{installer}.sha256")] {
        if !assets.iter().any(|a| {
            a["name"].as_str() == Some(name.as_str())
                && a["state"] == "uploaded"
                && a["size"].as_u64().is_some_and(|n| n > 0)
        }) {
            return Err("release-assets");
        }
    }
    Ok(json!({
        "configured": true,
        "channel": "github",
        "available": target > installed || (target == installed && is_preview),
        "ahead": target < installed,
        "version": version,
    }))
}

fn validate_status(status: StatusCode) -> Result<(), &'static str> {
    match status {
        StatusCode::OK => Ok(()),
        StatusCode::NOT_FOUND => Err("release-missing"),
        StatusCode::TOO_MANY_REQUESTS | StatusCode::FORBIDDEN => Err("release-limit"),
        _ => Err("release-network"),
    }
}

fn append_chunk(body: &mut Vec<u8>, chunk: &[u8]) -> Result<(), &'static str> {
    if chunk.len() > MAX_BYTES.saturating_sub(body.len()) {
        return Err("release-invalid");
    }
    body.extend_from_slice(chunk);
    Ok(())
}

pub(super) async fn check(installed: [u64; 3], is_preview: bool) -> Result<Value, String> {
    let mut response = Client::builder()
        .https_only(true)
        .redirect(Policy::none())
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(15))
        .user_agent("Enargeia-Desktop")
        .build()
        .map_err(|_| "release-network")?
        .get(API)
        .header("Accept", "application/vnd.github+json")
        .header("Cache-Control", "no-cache")
        .header("X-GitHub-Api-Version", "2026-03-10")
        .send()
        .await
        .map_err(|_| "release-network")?;
    validate_status(response.status())?;
    if response.content_length().is_some_and(|n| n > MAX_BYTES as u64) {
        return Err("release-invalid".into());
    }
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| "release-network")? {
        append_chunk(&mut body, &chunk)?;
    }
    let metadata: Value = serde_json::from_slice(&body).map_err(|_| "release-invalid")?;
    evaluate(&metadata, installed, is_preview).map_err(String::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Value {
        json!({
            "tag_name":"v1.10.0", "draft":false, "prerelease":false,
            "html_url":"https://example.invalid/untrusted",
            "assets":[
                {"name":"Enargeia_1.10.0_x64-setup.exe","state":"uploaded","size":3584},
                {"name":"Enargeia_1.10.0_x64-setup.exe.sha256","state":"uploaded","size":96}
            ]
        })
    }

    #[test]
    fn compares_numeric_versions_and_never_downgrades() {
        let data = fixture();
        let check = |v, p| evaluate(&data, v, p).unwrap();
        assert_eq!(check([1, 9, 9], false)["available"], true);
        assert_eq!(check([1, 10, 0], false)["available"], false);
        assert_eq!(check([1, 10, 0], true)["available"], true);
        assert_eq!(check([1, 11, 0], false)["ahead"], true);
        assert_eq!(check([1, 11, 0], false)["available"], false);
        assert_eq!(check([1, 9, 9], false)["channel"], "github");
        assert_eq!(release_page("1.10.0").unwrap(), format!("{RELEASES}/tag/v1.10.0"));
        assert_eq!(release_page("").unwrap(), RELEASES);
    }

    #[test]
    fn rejects_unsafe_versions_drafts_and_incomplete_assets() {
        for malformed in [
            "1.0", "1.0.0-rc.1", "01.0.0", "1.0.0.1", "1.0.+1", "1.0.0/x",
            "https://example.invalid", "1.0.0#test", "1.0.0?query", "1.0.0\n"
        ] {
            assert!(release_page(malformed).is_none());
            let mut f = fixture();
            f["tag_name"] = json!(format!("v{malformed}"));
            assert!(evaluate(&f, [1, 0, 0], false).is_err());
        }
        for field in ["draft", "prerelease"] {
            let mut f = fixture();
            f[field] = json!(true);
            assert!(evaluate(&f, [1, 0, 0], false).is_err());
            f[field] = Value::Null;
            assert!(evaluate(&f, [1, 0, 0], false).is_err());
        }
        for (field, value) in [
            ("name", json!("Enargeia_1.10.0_arm64-setup.exe")),
            ("state", json!("starter")),
            ("size", json!(0)),
        ] {
            let mut f = fixture();
            f["assets"][0][field] = value;
            assert!(evaluate(&f, [1, 0, 0], false).is_err());
        }
        let mut f = fixture();
        f["assets"].as_array_mut().unwrap().pop();
        assert_eq!(evaluate(&f, [1, 0, 0], false), Err("release-assets"));
    }

    #[test]
    fn distinguishes_service_errors_and_rejects_oversized_streams() {
        for (code, reason) in [
            (403, "release-limit"), (429, "release-limit"), (404, "release-missing"),
            (301, "release-network"), (502, "release-network"), (204, "release-network"),
        ] {
            assert_eq!(validate_status(StatusCode::from_u16(code).unwrap()), Err(reason));
        }
        validate_status(StatusCode::OK).unwrap();
        let mut body = vec![0; MAX_BYTES - 1];
        append_chunk(&mut body, &[1]).unwrap();
        assert_eq!(append_chunk(&mut body, &[2]), Err("release-invalid"));
        assert_eq!(body.len(), MAX_BYTES);
    }

    #[test]
    fn requires_both_uploaded_files_and_a_canonical_numeric_tag() {
        for index in 0..2 {
            for (field, value) in [
                ("size", json!(0)), ("size", json!(-2)), ("size", json!("11")),
                ("state", json!("starter")), ("name", json!("other.exe")),
            ] {
                let mut f = fixture();
                f["assets"][index][field] = value;
                assert_eq!(evaluate(&f, [1, 9, 0], false), Err("release-assets"));
            }
        }
        for tag in ["v18446744073709551616.0.0", "1.10.0", " v1.10.0", "V1.10.0"] {
            let mut f = fixture();
            f["tag_name"] = json!(tag);
            assert_eq!(evaluate(&f, [1, 9, 0], false), Err("release-invalid"));
        }
        assert_eq!(evaluate(&fixture(), [1, 9, 0], false).unwrap()["available"], true);
    }

    #[test]
    #[ignore = "Opt-in public request to GitHub Releases. No project data is sent."]
    fn official_release_metadata() {
        let found = tokio::runtime::Runtime::new().unwrap()
            .block_on(check([0, 0, 0], false)).unwrap();
        assert_eq!(found["channel"], "github");
        assert_eq!(found["available"], true);
    }
}
