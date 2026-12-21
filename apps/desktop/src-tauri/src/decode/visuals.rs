use super::*;
use image::{ImageDecoder, ImageFormat, ImageReader, Limits};
use std::io::Cursor;

pub(super) fn identify(bytes: &[u8], ext: &str) -> Option<&'static str> {
    if bytes.starts_with(b"8BPS") {
        return Some("psd");
    }
    let raw = matches!(
        ext,
        "raw" | "arw" | "cr2" | "cr3" | "nef" | "orf" | "dng" | "raf" | "rw2" | "pef"
    );
    match image::guess_format(bytes).ok() {
        Some(ImageFormat::Jpeg) => Some("jpeg"),
        Some(ImageFormat::Png) => Some("png"),
        Some(ImageFormat::WebP) => Some("webp"),
        Some(ImageFormat::Tiff) if !raw => Some("tiff"),
        Some(ImageFormat::Bmp) => Some("bmp"),
        Some(ImageFormat::Gif) => Some("gif"),
        _ if raw
            && (bytes.starts_with(b"II")
                || bytes.starts_with(b"MM")
                || bytes.starts_with(b"FUJIFILMCCD-RAW")
                || bytes.get(4..8) == Some(b"ftyp")) =>
        {
            Some("raw")
        }
        _ => None,
    }
}

// Embedded camera and Photoshop JPEG previews are independent of the sensor
// data or layer stack. Never cast an arbitrary nested file as a preview.
fn embedded(raw: &[u8]) -> Result<&[u8]> {
    let mut from = 0;
    let mut best = &raw[0..0];
    for _ in 0..256 {
        let Some(offset) = raw[from..].windows(3).position(|p| p == b"\xff\xd8\xff") else {
            break;
        };
        let start = from + offset;
        let Some(stop) = raw[start..].windows(2).position(|p| p == b"\xff\xd9") else {
            break;
        };
        from = start + stop + 2;
        if from - start > best.len() {
            best = &raw[start..from]
        }
    }
    ensure!(
        !best.is_empty(),
        "No embedded JPEG. A dedicated RAW or layer decoder is needed."
    );
    Ok(best)
}

pub(super) fn read(file: File, fmt: &str, a: &V) -> Result<V> {
    let original = a["mode"] == "original";
    let bytes = read_limit(
        file,
        if original {
            ORIGINAL_LIMIT
        } else {
            FORMAT_LIMIT
        },
    )?;
    let nested = matches!(fmt, "psd" | "raw");
    let bytes = if nested { embedded(&bytes)? } else { &bytes };
    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(16384);
    limits.max_image_height = Some(16384);
    limits.max_alloc = Some((128 * MIB) as u64);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().context("Invalid image")?;
    let (w, h) = decoder.dimensions();
    ensure!(
        w > 0
            && h > 0
            && u64::from(w) * u64::from(h) <= 36_000_000
            && decoder.total_bytes() <= 128 * MIB as u64,
        "Image exceeds preview budget. Original retained."
    );
    let orientation = decoder
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut result = json!({"format":fmt,"width":w,"height":h,"orientation":orientation.to_exif(),
        "text":format!("{fmt}, {w} × {h} px")});
    let native = matches!(fmt, "png" | "jpeg" | "webp");
    result["originalAvailable"] = json!(native && bytes.len() <= ORIGINAL_LIMIT);
    if nested {
        result["partial"] = json!(true);
        result["warning"] =
            json!("Embedded JPEG preview only. RAW samples and layer contents were not decoded.");
    } else if matches!(fmt, "gif" | "tiff") {
        result["warning"] = json!("First frame or page. Original retained.");
    }
    if a["mode"] == "text" || a["mode"] == "search" {
        return Ok(result);
    }
    let bound = if thumbnail(a) {
        128
    } else if a["mode"] == "preview" {
        1800
    } else {
        2560
    };
    if original
        || (native
            && bytes.len() <= IMAGE_LIMIT
            && w.max(h) <= bound
            && orientation == image::metadata::Orientation::NoTransforms)
    {
        // Validate the raster before handing the original encoded bytes to the client.
        // Preserve EXIF and ICC profiles, including for an explicit full-resolution read.
        let _ = image::DynamicImage::from_decoder(decoder).context("Image decoding failed")?;
        result["dataUrl"] = json!(format!(
            "data:image/{fmt};base64,{}",
            STANDARD.encode(bytes)
        ));
        result["original"] = json!(true);
        return Ok(result);
    }
    if native {
        result["partial"] = json!(true);
        result["warning"] = if bytes.len() <= ORIGINAL_LIMIT {
            json!("Decoded preview. Use mode original for the full source image.")
        } else {
            json!("Decoded preview. Original exceeds the 20 MiB image limit. Byte ranges remain available.")
        };
    }
    let mut image = image::DynamicImage::from_decoder(decoder).context("Image decoding failed")?;
    image.apply_orientation(orientation);
    if image.width().max(image.height()) > bound {
        image = image.thumbnail(bound, bound);
        result["resized"] = json!(true);
    }
    let mut out = Cursor::new(Vec::new());
    image.write_to(&mut out, ImageFormat::Png)?;
    if out.position() > IMAGE_LIMIT as u64 {
        out = Cursor::new(Vec::new());
        image
            .thumbnail(1200, 1200)
            .write_to(&mut out, ImageFormat::Png)?;
        result["resized"] = json!(true);
    }
    if result["resized"] == true {
        result["partial"] = json!(true);
    }
    result["dataUrl"] = json!(image_url(out.get_ref(), "image/png")?);
    Ok(result)
}
