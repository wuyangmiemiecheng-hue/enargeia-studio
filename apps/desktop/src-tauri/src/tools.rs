//! Native selection only. The renderer cannot provide an executable path.
use super::*;
use tauri_plugin_dialog::DialogExt;

static ENCODER: RwLock<Option<PathBuf>> = RwLock::new(None);

pub fn encoder(name: &str) -> Option<PathBuf> {
    if !matches!(name, "ffmpeg.exe" | "ffprobe.exe") {
        return None;
    }
    ENCODER
        .read()
        .ok()?
        .as_ref()
        .map(|dir| dir.join(name))
        .filter(|p| p.is_file())
}

fn check(kind: &str, path: &Path) -> Result<()> {
    let parent = path.parent().context("Missing program directory")?;
    ensure!(
        path.is_absolute() && path.is_file(),
        "Local executable required"
    );
    match kind {
        "mcp" => {
            ensure!(
                path.ends_with("python.exe") && parent.join("mcp-for-blender.exe").is_file(),
                "Select the mcp-for-blender environment's Scripts/python.exe"
            );
            let lib = parent
                .parent()
                .context("Invalid Python environment")?
                .join("Lib/site-packages");
            ensure!(
                lib.join("mcp_for_blender-2.2.7.dist-info/METADATA")
                    .is_file()
                    && hash_file(&lib.join("blender_mcp/bundled/addon.py"))?
                        == "a7b3873aed8405bd2785292ab9b916a4392129f82a02a336b62ac14aa121828b",
                "Expected mcp-for-blender 2.2.7 and bundled add-on 1.8"
            );
        }
        "encoder" => ensure!(
            path.ends_with("ffmpeg.exe") && parent.join("ffprobe.exe").is_file(),
            "Choose ffmpeg.exe with ffprobe.exe in the same directory"
        ),
        _ => bail!("Unknown dependency"),
    }
    Ok(())
}

fn set(kind: &str, path: &Path) {
    if kind == "mcp" {
        wb_agents::set_mcp_python(path.to_owned());
    } else {
        *ENCODER.write().unwrap() = path.parent().map(Path::to_owned);
    }
}

pub fn restore(db: &Store) -> Result<()> {
    // Preserve the portable installation layout. A saved choice overrides
    // auto-detection. Explicit environment and PATH tools take precedence.
    if std::env::var_os("WB_MCP_PYTHON").is_none()
        && std::env::var_os("WB_MCP_ADDON").is_none()
        && native::find("mcp-for-blender.exe").is_none()
    {
        for dir in native::portable_roots() {
            let py = dir.join("codex-integration/venv/Scripts/python.exe");
            if dir.join("blender.exe").is_file() && check("mcp", &py).is_ok() {
                set("mcp", &py);
                break;
            }
        }
    }
    for kind in ["encoder", "mcp"] {
        let value = db.get(&format!("tool:{kind}"))?;
        if let Some(file) = value.as_str().map(Path::new) {
            if check(kind, file).is_ok() {
                set(kind, file);
            }
        }
    }
    Ok(())
}

pub fn codecs() -> V {
    let test = || -> Option<bool> {
        let ff = native::find("ffmpeg.exe")?;
        let probe = native::find("ffprobe.exe")?;
        let codecs = native::command(ff)
            .args(["-hide_banner", "-encoders"])
            .output()
            .ok()?;
        let decoder = native::command(probe).arg("-version").output().ok()?;
        Some(
            codecs.status.success()
                && decoder.status.success()
                && String::from_utf8_lossy(&codecs.stdout).contains("libx264"),
        )
    };
    json!(test().unwrap_or(false))
}

#[tauri::command]
pub(crate) async fn choose_tool(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<App>>,
    kind: String,
) -> Result<bool, String> {
    let host = state.inner().clone();
    let title = match kind.as_str() {
        "encoder" => "FFmpeg · ffmpeg.exe + ffprobe.exe",
        "mcp" => "mcp-for-blender 2.2.7 · Scripts/python.exe",
        _ => return Err("Unknown dependency".into()),
    };
    tokio::task::spawn_blocking(move || -> Result<bool> {
        let file = app
            .dialog()
            .file()
            .set_title(title)
            .add_filter("Windows", &["exe"])
            .blocking_pick_file();
        let Some(file) = file else { return Ok(false) };
        let path = file.into_path()?;
        check(&kind, &path)?;
        let _ready = host.lifecycle.read().unwrap();
        host.storage.writable()?;
        let guard = host.link.lock().unwrap();
        ensure!(
            guard.is_none() && !host.queue.busy(),
            "Close the project and finish active jobs first"
        );
        host.db.set(&format!("tool:{kind}"), &json!(path))?;
        set(&kind, &path);
        Ok(true)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| format!("{e:#}"))
}
