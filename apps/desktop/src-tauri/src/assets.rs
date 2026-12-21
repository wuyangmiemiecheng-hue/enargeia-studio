use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use std::io::Cursor;
pub fn preview(file: &Path, limit: u32) -> Result<String> {
    let im = image::open(file)?;
    let mut buf = Cursor::new(Vec::new());
    im.thumbnail(limit, limit)
        .write_to(&mut buf, image::ImageFormat::Png)?;
    Ok(format!(
        "data:image/png;base64,{}",
        STANDARD.encode(buf.into_inner())
    ))
}
pub fn owned(dir: &Path, path: &str) -> Result<PathBuf> {
    let f = PathBuf::from(path);
    ensure!(
        f.is_file() && f.canonicalize()?.starts_with(dir.canonicalize()?)
            && !f.canonicalize()?.extension().is_some_and(|ext|ext.eq_ignore_ascii_case("refdata")),
        "Missing or inaccessible project asset"
    );
    Ok(f)
}
pub fn import(dir: &Path, v: &V) -> Result<V> {
    fs::create_dir_all(dir)?;
    let src = Path::new(s(v, "path"));
    let data = s(v, "dataUrl");
    let mut name = src
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(s(v, "name"))
        .to_string();
    if name.is_empty() {
        name = "Image.png".to_string()
    }
    let mut ext = Path::new(&name)
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase();
    let tmp = dir.join(format!("{}.tmp", new_id()));
    if !data.is_empty() {
        let (head, body) = data.split_once(',').context("Invalid image")?;
        ext = match head {
            "data:image/jpeg;base64" => "jpg",
            "data:image/png;base64" => "png",
            "data:image/webp;base64" => "webp",
            _ => bail!("Unsupported clipboard format"),
        }
        .into();
        ensure!(body.len() < 48_000_000, "Image too large");
        fs::write(&tmp, STANDARD.decode(body)?)?;
    } else {
        ensure!(
            src.is_absolute() && src.is_file() && !s(v, "path").starts_with(r"\\"),
            "Choose a local file"
        );
        if let Some(time) = v["time"].as_f64() {
            ensure!(
                time >= 0.
                    && matches!(ext.as_str(), "mp4" | "mkv" | "mov" | "avi" | "webm" | "m4v"),
                "Unsupported video"
            );
            let result = native::command(native::find("ffmpeg.exe").context("Install FFmpeg")?)
                .args([
                    "-nostdin",
                    "-v",
                    "error",
                    "-ss",
                    &time.to_string(),
                    "-protocol_whitelist",
                    "file",
                    "-i",
                ])
                .arg(src)
                .args(["-frames:v", "1", "-f", "image2", "-c:v", "png"])
                .arg(&tmp)
                .output()?;
            ensure!(
                result.status.success() && tmp.exists(),
                "Failed to extract frame"
            );
            ext = "png".into();
        } else {
            ensure!(
                matches!(
                    ext.as_str(),
                    "png"
                        | "jpg"
                        | "jpeg"
                        | "webp"
                        | "txt"
                        | "md"
                        | "json"
                        | "csv"
                        | "pdf"
                        | "blend"
                        | "obj"
                        | "fbx"
                        | "glb"
                        | "gltf"
                        | "stl"
                ),
                "Unsupported file type"
            );
            ensure!(src.metadata()?.len() < 1_000_000_000, "File too large");
            fs::copy(src, &tmp)?;
        }
    }
    let hash = hash_file(&tmp)?;
    let file = dir.join(format!("{hash}.{ext}"));
    if !file.exists() {
        fs::rename(tmp, &file)?;
    } else {
        ensure!(hash_file(&file)? == hash, "Asset changed");
        fs::remove_file(tmp)?;
    }
    let mut result = json!({"name":name,"hash":hash,"path":file,"time":v["time"]});
    if matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp") {
        result["dataUrl"] = json!(preview(&file, 1800)?);
        result["image"] = json!(true);
    }
    if matches!(ext.as_str(), "txt" | "md" | "json" | "csv") && file.metadata()?.len() <= 128_000 {
        result["text"] = json!(fs::read_to_string(&file)?);
    }
    Ok(result)
}
