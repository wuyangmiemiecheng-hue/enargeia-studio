use super::*;
use std::{
    process::Stdio,
    thread,
    time::{Duration, Instant},
};

pub(super) fn recognized(head: &[u8], ext: &str) -> bool {
    head.get(4..8) == Some(b"ftyp")
        || head.starts_with(b"OggS")
        || head.starts_with(b"fLaC")
        || head.starts_with(b"ID3")
        || head.starts_with(b"\x1aE\xdf\xa3")
        || (head.starts_with(b"RIFF") && matches!(head.get(8..12), Some(b"AVI " | b"WAVE")))
        || (matches!(ext, "mp3" | "aac")
            && head.first() == Some(&0xff)
            && head.get(1).is_some_and(|b| b & 0xe0 == 0xe0))
        || (ext == "ts" && head.first() == Some(&0x47))
        || (ext == "mov" && matches!(head.get(4..8), Some(b"mdat" | b"moov" | b"wide")))
        || (matches!(ext, "wmv" | "wma") && head.starts_with(b"\x30\x26\xb2\x75"))
}

// Pass only an already-open, seekable descriptor. Deny file/URL protocols,
// playlists, scripting filters, externally linked media and sidecar discovery.
fn run(file: &mut File, probe: bool, args: &[&str], limit: usize) -> Result<Vec<u8>> {
    let tool = crate::native::find(if probe { "ffprobe.exe" } else { "ffmpeg.exe" })
        .context("Install FFmpeg and ffprobe with fd protocol support")?;
    file.rewind()?;
    let mut cmd = crate::native::command(tool);
    cmd.env_remove("FFREPORT").args([
        "-v",
        "error",
        "-max_alloc",
        "134217728",
        "-protocol_whitelist",
        "fd",
        "-format_whitelist",
        "mov,matroska,webm,avi,wav,mp3,flac,ogg,aac,mpegts,asf",
        "-max_streams",
        "64",
        "-probesize",
        "5000000",
        "-analyzeduration",
        "5000000",
    ]);
    if !probe {
        cmd.args(["-nostdin", "-threads", "2", "-max_pixels", "36000000"]);
    }
    let mut child = cmd
        .args(args)
        .stdin(Stdio::from(file.try_clone()?))
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .context("Could not start FFmpeg")?;
    let stdout = child.stdout.take().context("Missing media stream")?;
    let reader = thread::spawn(move || read_limit(stdout, limit));
    let deadline = Instant::now() + Duration::from_secs(12);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let bytes = reader
                    .join()
                    .map_err(|_| anyhow::anyhow!("Media read interrupted"))??;
                ensure!(
                    status.success() && !bytes.is_empty(),
                    "Unable to decode this stream or timestamp. Check FFmpeg fd support."
                );
                return Ok(bytes);
            }
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = reader.join();
                bail!("Media read timed out")
            }
        }
    }
}

pub(super) fn read(mut file: File, a: &V) -> Result<V> {
    ensure!(
        a["track"].is_null()
            || matches!(a["track"].as_str(), Some("audio" | "subtitles" | "video")),
        "Unsupported media track"
    );
    let time = if a["time"].is_null() {
        0.0
    } else {
        a["time"].as_f64().context("Expected seconds")?
    };
    ensure!((0.0..=604800.0).contains(&time), "Invalid timestamp");
    let metadata:V=serde_json::from_slice(&run(&mut file,true,&["-i","fd:","-show_entries",
        "format=duration,format_name:stream=index,codec_type,codec_name,width,height,sample_rate,channels,duration,avg_frame_rate:stream_disposition=attached_pic","-of","json"],128*1024)?)?;
    let streams = metadata["streams"]
        .as_array()
        .context("Media streams unavailable")?;
    let has = |kind: &str| {
        streams
            .iter()
            .any(|s| s["codec_type"] == kind && s["disposition"]["attached_pic"] != 1)
    };
    ensure!(has("audio") || has("video"), "No decodable audio or video");
    let fmt = if has("video") { "video" } else { "audio" };
    let mut description = format!("Media metadata {}\n", metadata);
    let mut image = None;
    let mut audio = None;
    let mut note = "Stream metadata only. Audio was not transcribed.";
    let start = format!("{time:.6}");
    if a["track"] == "subtitles" {
        let data = run(
            &mut file,
            false,
            &[
                "-ss", &start, "-i", "fd:", "-t", "30", "-map", "0:s:0", "-f", "srt", "pipe:1",
            ],
            65536,
        )?;
        description.push_str(&String::from_utf8(data)?);
        note = "Embedded subtitles for up to 30 seconds. No audio transcription.";
    } else if a["track"] == "audio" {
        let data = run(
            &mut file,
            false,
            &[
                "-ss", &start, "-i", "fd:", "-t", "10", "-map", "0:a:0", "-ac", "1", "-ar",
                "16000", "-f", "wav", "pipe:1",
            ],
            400_000,
        )?;
        ensure!(data.len() > 80, "No audio at this timestamp");
        audio = Some(image_url(&data, "audio/wav")?);
        note = "Audio excerpt of up to 10 seconds. This is not a transcript.";
    } else if has("video") && !matches!(a["mode"].as_str(), Some("text" | "search")) {
        let bound = if thumbnail(a) { 128 } else { 1920 };
        let filter = format!(
            "scale=w=min({bound}\\,iw):h=min({bound}\\,ih):force_original_aspect_ratio=decrease"
        );
        let data = run(
            &mut file,
            false,
            &[
                "-ss",
                &start,
                "-i",
                "fd:",
                "-map",
                "0:V:0",
                "-an",
                "-sn",
                "-dn",
                "-frames:v",
                "1",
                "-vf",
                &filter,
                "-threads",
                "2",
                "-f",
                "image2pipe",
                "-c:v",
                "png",
                "pipe:1",
            ],
            IMAGE_LIMIT,
        )?;
        ensure!(
            data.starts_with(b"\x89PNG\r\n\x1a\n"),
            "Missing video frame"
        );
        image = Some(image_url(&data, "image/png")?);
        description.push_str(&format!("Video frame requested at {start} s."));
        note = "Single frame only. Audio was not transcribed.";
    }
    let mut result = text::page(&description, fmt, a)?;
    result["time"] = json!(time);
    if let Some(url) = image {
        result["dataUrl"] = json!(url);
    }
    if let Some(url) = audio {
        result["audioUrl"] = json!(url);
    }
    result["partial"] = json!(true);
    result["warning"] = json!(note);
    Ok(result)
}
