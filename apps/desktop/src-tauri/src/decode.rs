//! Read-only views of a single, already authorized regular file.
//! Paths are supplied by the reference store. A filename only hints at a decoder.
use anyhow::{bail, ensure, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value as V};
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
};

mod media;
mod office;
mod pdf;
mod scene;
#[cfg(test)]
mod tests;
mod text;
mod visuals;

const MIB: usize = 1024 * 1024;
const TEXT_LIMIT: usize = 256 * 1024;
const IMAGE_LIMIT: usize = 12 * MIB;
const FORMAT_LIMIT: usize = 64 * MIB;

fn number(a: &V, key: &str, default: usize) -> Result<usize> {
    if a[key].is_null() {
        return Ok(default);
    }
    a[key]
        .as_u64()
        .and_then(|v| usize::try_from(v).ok())
        .context("Expected a non-negative integer")
}

fn read_limit(reader: impl Read, max: usize) -> Result<Vec<u8>> {
    let mut buf = Vec::new();
    reader.take(max as u64 + 1).read_to_end(&mut buf)?;
    ensure!(
        buf.len() <= max,
        "Decoder limit exceeded. Read a byte range instead."
    );
    Ok(buf)
}

fn image_url(buf: &[u8], mime: &str) -> Result<String> {
    ensure!(buf.len() <= IMAGE_LIMIT, "Preview exceeds size limit");
    Ok(format!("data:{mime};base64,{}", STANDARD.encode(buf)))
}

fn thumbnail(a: &V) -> bool {
    a["mode"] == "preview" && a["thumb"] == true
}

fn unknown() -> V {
    json!({"format":"binary","warning":"No compatible decoder. Raw bytes remain available."})
}

/// Dispatch only bounded reads. No attachment, macro, document URL, or script
/// is ever passed to a shell or associated application.
pub(crate) fn read(path: &Path, name: &str, a: &V) -> Result<V> {
    ensure!(a.is_object(), "Expected read options");
    let mode = a["mode"].as_str().unwrap_or("auto");
    ensure!(
        matches!(mode, "auto" | "preview" | "text" | "search"),
        "Unsupported read mode"
    );
    ensure!(number(a, "page", 1)? > 0, "Page numbers start at 1");
    let mut file = File::open(path).context("Cannot read managed file")?;
    let len = file.metadata()?.len();
    if len == 0 {
        return Ok(json!({"format":"empty","total":0,"text":"Empty file (0 bytes)"}));
    }
    let ext = Path::new(name)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let mut bytes = vec![0u8; len.min(4096) as usize];
    file.read_exact(&mut bytes)?;
    file.rewind()?;
    let head = bytes.as_slice();

    if head.starts_with(b"PK\x03\x04") {
        return office::read(file, a);
    }
    if head.starts_with(b"%PDF-") {
        return pdf::read(read_limit(file, FORMAT_LIMIT)?, a);
    }
    if head.starts_with(b"BLENDER")
        || (ext == "blend"
            && (head.starts_with(&[0x28, 0xb5, 0x2f, 0xfd]) || head.starts_with(&[0x1f, 0x8b])))
    {
        return scene::blend(file, a);
    }
    if head.starts_with(b"glTF") {
        return scene::glb(file, a);
    }
    if head.starts_with(b"Kaydara FBX Binary  \0") {
        return scene::fbx(file, a);
    }
    if let Some(mime) = visuals::identify(head, &ext) {
        return visuals::read(file, mime, a);
    }
    if media::recognized(head, &ext) {
        return media::read(file, a);
    }
    let mut doc = text::read(file, len, head, a)?;
    if matches!(ext.as_str(), "obj" | "gltf" | "fbx" | "dxf" | "csv" | "tsv")
        && doc["format"] == "text"
    {
        doc["format"] = json!(ext);
        if ext == "obj" || ext == "gltf" {
            scene::describe(&mut doc, &ext);
        }
    }
    Ok(doc)
}
