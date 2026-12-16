//! One bounded response per Blender evaluation. A request never reads a
//! previously published image just because its frame number happens to match.
use super::*;

fn field(bytes: &[u8]) -> Result<&str> {
    Ok(std::str::from_utf8(
        bytes.split(|v| *v == 0).next().unwrap_or_default(),
    )?)
}

fn verify(bytes: &[u8], ticket: &V, view: &str, frame: i32) -> Result<()> {
    ensure!(
        bytes.len() >= framebus::HEADER && &bytes[16..20] == b"WB03",
        "Bad surface"
    );
    let word = |i| u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap());
    ensure!(
        word(12) as i32 == frame
            && ticket["version"] == word(20)
            && ticket["instance"] == field(&bytes[24..72])?
            && ticket["camera"] == field(&bytes[72..328])?
            && field(&bytes[328..336])? == view
            && ticket["epoch"] == word(336)
            && ticket["request"] == word(340)
            && ticket["project"] == field(&bytes[344..392])?
            && ticket["cameraId"] == field(&bytes[392..648])?,
        "Playback source changed"
    );
    Ok(())
}

// A single transient destination for either transport. Preserve the frame
// blocks until the transport is known to avoid assembling a second full pair.
struct Packet(Vec<Vec<u8>>);

impl Packet {
    fn len(&self) -> usize {
        self.0.iter().map(|b| 4 + b.len()).sum()
    }
    fn write(&self, dest: &mut [u8]) {
        assert_eq!(dest.len(), self.len());
        let mut offset = 0;
        for chunk in &self.0 {
            dest[offset..offset + 4].copy_from_slice(&(chunk.len() as u32).to_le_bytes());
            offset += 4;
            dest[offset..offset + chunk.len()].copy_from_slice(chunk);
            offset += chunk.len();
        }
    }
    fn binary(&self) -> Vec<u8> {
        let mut dest = vec![0; self.len()];
        self.write(&mut dest);
        dest
    }
}

#[test]
fn shared_and_fallback_have_identical_layout() {
    let packet = Packet(vec![b"meta".to_vec(), vec![1, 2], vec![3]]);
    let mut dest = [0u8; 19];
    packet.write(&mut dest);
    assert_eq!(&dest[..], packet.binary());
    assert_eq!(&dest, b"\x04\0\0\0meta\x02\0\0\0\x01\x02\x01\0\0\0\x03");
}

fn evaluate(app: &App, ticket: &V, frame: i32) -> Result<Packet> {
    let _lifecycle = app.lifecycle.read().unwrap();
    let mut guard = app.link.lock().unwrap();
    let link = guard.as_mut().context("Blender disconnected")?;
    ensure!(
        !link.visible && ticket["instance"] == link.instance && ticket["project"] == link.id,
        "Inactive playback session"
    );
    let views: &[&str] = match s(&ticket, "mode") {
        "dual" => &["scene", "camera"],
        "scene" => &["scene"],
        "camera" => &["camera"],
        _ => bail!("Unknown viewport"),
    };
    let start = Instant::now();
    let queued = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default().as_micros() as u64;
    let mut reply = link.rpc_with(&new_id(), "seek", json!({"frame":frame,"ticket":ticket,"queuedUs":queued}), 3)?;
    ensure!(
        &reply["ticket"] == ticket && reply["frame"] == frame,
        "Evaluation mismatch"
    );
    let (extra_rpc, extra_camera) = if app
        .db
        .root
        .parent()
        .is_some_and(|p| p.ends_with("TestRuns"))
    {
        let delay = |k: &str| ticket[k].as_u64().unwrap_or(0).min(200);
        (delay("delayRpc"), delay("delayCamera"))
    } else {
        (0, 0)
    };
    if extra_rpc > 0 {
        std::thread::sleep(Duration::from_millis(extra_rpc));
    }
    let floor = u32::try_from(reply["generation"].as_u64().context("Missing generation")?)?;
    reply["rpcMs"] = json!(start.elapsed().as_secs_f64() * 1000.);
    let mut received = vec![vec![]; views.len()];
    loop {
        for (slot, view) in received.iter_mut().zip(views) {
            if slot.is_empty() {
                let image = native::frame(&link.dir, view, floor)?;
                if !image.is_empty() {
                    verify(&image, ticket, view, frame)?;
                    if extra_camera > 0 && *view == "camera" {
                        std::thread::sleep(Duration::from_millis(extra_camera));
                    }
                    reply[format!("{view}Ms")] = json!(start.elapsed().as_secs_f64() * 1000.);
                    *slot = image;
                }
            }
        }
        if received.iter().all(|b| !b.is_empty()) {
            break;
        }
        ensure!(
            start.elapsed() < Duration::from_millis(3000),
            "Timed out waiting for matching views"
        );
        ensure!(link.child.try_wait()?.is_none(), "Blender disconnected");
        framebus::wait_ready(&link.instance, 1);
    }
    let mut meta = serde_json::to_vec(&reply)?;
    // Keep pixel starts 32-bit aligned for image consumers. JSON permits trailing whitespace.
    meta.resize(meta.len().next_multiple_of(4), b' ');
    received.insert(0, meta);
    let packet = Packet(received);
    Ok(packet)
}

/// Only the WebView UI thread touches COM. Each publication owns fresh,
/// read-only memory, so a late JS task cannot observe a recycled surface.
fn share(view: tauri::webview::PlatformWebview, bytes: &Packet, info: &str) -> Result<()> {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2Environment12, ICoreWebView2_17, COREWEBVIEW2_SHARED_BUFFER_ACCESS_READ_ONLY,
    };
    use windows::core::{Interface, HSTRING};
    // SAFETY: the buffer is allocated for exactly bytes.len() bytes and
    // remains alive until after posting. No write occurs after publication.
    unsafe {
        let env: ICoreWebView2Environment12 = view.environment().cast()?;
        let core: ICoreWebView2_17 = view.controller().CoreWebView2()?.cast()?;
        let buffer = env.CreateSharedBuffer(bytes.len() as u64)?;
        let mut ptr = std::ptr::null_mut();
        buffer.Buffer(&mut ptr)?;
        ensure!(!ptr.is_null(), "Missing WebView buffer");
        bytes.write(std::slice::from_raw_parts_mut(ptr, bytes.len()));
        core.PostSharedBufferToScript(
            &buffer,
            COREWEBVIEW2_SHARED_BUFFER_ACCESS_READ_ONLY,
            &HSTRING::from(info),
        )?;
    }
    Ok(())
}

#[tauri::command]
pub(crate) async fn present(
    state: tauri::State<'_, Arc<App>>,
    window: tauri::WebviewWindow,
    ticket: V,
    frame: i32,
    shared: Option<bool>,
) -> Result<tauri::ipc::Response, String> {
    let app = state.inner().clone();
    tokio::task::spawn_blocking(move || -> Result<tauri::ipc::Response, String> {
        let bytes = evaluate(&app, &ticket, frame).map_err(|e| format!("{e:#}"))?;
        if shared == Some(true) {
            let info = json!({"kind":"wb03","request":ticket["request"],"epoch":ticket["epoch"]})
                .to_string();
            let (tx, rx) = std::sync::mpsc::sync_channel(1);
            window
                .with_webview(move |view| {
                    let sent = share(view, &bytes, &info).is_ok();
                    let _ = tx.send(if sent { vec![] } else { bytes.binary() });
                })
                .map_err(|e| e.to_string())?;
            return rx
                .recv_timeout(Duration::from_secs(3))
                .map(tauri::ipc::Response::new)
                .map_err(|e| e.to_string());
        }
        Ok(tauri::ipc::Response::new(bytes.binary()))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[test]
fn playback_header_requires_same_source_and_evaluation() {
    let ticket = json!({"version":3,"instance":"x","camera":"a","project":"p","cameraId":"u","epoch":4,"request":5});
    let mut b = vec![0; framebus::HEADER];
    b[16..20].copy_from_slice(b"WB03");
    for (i, v) in [
        (12, 60),
        (20, 3),
        (24, b'x'),
        (72, b'a'),
        (328, b'c'),
        (336, 4),
        (340, 5),
        (344, b'p'),
        (392, b'u'),
    ] {
        b[i] = v;
    }
    verify(&b, &ticket, "c", 60).unwrap();
    for i in [12, 16, 20, 24, 72, 328, 336, 340, 344, 392] {
        b[i] ^= 1;
        assert!(verify(&b, &ticket, "c", 60).is_err());
        b[i] ^= 1;
    }
}
