//! Use only in-memory WinRT streams. No shell preview handler or file association.
use super::*;
use std::time::{Duration, Instant};
use windows::{
    Data::Pdf::{PdfDocument, PdfPageRenderOptions},
    Graphics::Imaging::{BitmapDecoder, BitmapEncoder},
    Media::Ocr::OcrEngine,
    Storage::Streams::{DataReader, DataWriter, InMemoryRandomAccessStream},
};

// The renderer runs on the host worker. Avoid waiting indefinitely for
// document parsing, rendering or an optional OCR language pack.
macro_rules! finish {
    ($operation:expr, $deadline:expr) => {{
        let pending = $operation?;
        while pending.Status()?.0 == 0 {
            if Instant::now() > $deadline {
                let _ = pending.Cancel();
                bail!("PDF page processing timed out");
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        pending.GetResults()?
    }};
}

fn recognize(stream: &InMemoryRandomAccessStream, deadline: Instant) -> Result<String> {
    stream.Seek(0)?;
    let engine = OcrEngine::TryCreateFromUserProfileLanguages()?;
    let decoder = finish!(BitmapDecoder::CreateAsync(stream), deadline);
    let bitmap = finish!(decoder.GetSoftwareBitmapAsync(), deadline);
    let result = finish!(engine.RecognizeAsync(&bitmap), deadline);
    Ok(result.Text()?.to_string_lossy())
}

pub(super) fn read(data: Vec<u8>, a: &V) -> Result<V> {
    let deadline = Instant::now() + Duration::from_secs(15);
    let stream = InMemoryRandomAccessStream::new()?;
    let writer = DataWriter::CreateDataWriter(&stream.GetOutputStreamAt(0)?)?;
    writer.WriteBytes(&data)?;
    let count = finish!(writer.StoreAsync(), deadline);
    ensure!(count as usize == data.len(), "Incomplete PDF stream");
    writer.DetachStream()?;
    stream.Seek(0)?;
    let document = finish!(PdfDocument::LoadFromStreamAsync(&stream), deadline);
    let pages = document.PageCount()?;
    let page = number(a, "page", 1)?;
    ensure!((1..=pages as usize).contains(&page), "Page outside PDF");
    let view = document.GetPage(page as u32 - 1)?;
    let size = view.Size()?;
    ensure!(
        size.Width.is_finite() && size.Height.is_finite() && size.Width > 0.0 && size.Height > 0.0,
        "Invalid PDF page size"
    );
    let scale = (if thumbnail(a) { 128.0 } else { 1800.0 }) / size.Width.max(size.Height);
    let options = PdfPageRenderOptions::new()?;
    options.SetDestinationWidth((size.Width * scale).round().clamp(1.0, 1800.0) as u32)?;
    options.SetDestinationHeight((size.Height * scale).round().clamp(1.0, 1800.0) as u32)?;
    options.SetBitmapEncoderId(BitmapEncoder::PngEncoderId()?)?;
    let output = InMemoryRandomAccessStream::new()?;
    finish!(
        view.RenderWithOptionsToStreamAsync(&output, &options),
        deadline
    );
    view.Close()?;
    let len = output.Size()?;
    ensure!(
        (1..=IMAGE_LIMIT as u64).contains(&len),
        "PDF page exceeds preview budget"
    );
    let reader = DataReader::CreateDataReader(&output.GetInputStreamAt(0)?)?;
    let count = finish!(reader.LoadAsync(len as u32), deadline);
    ensure!(count as u64 == len, "Incomplete page image");
    let mut png = vec![0; count as usize];
    reader.ReadBytes(&mut png)?;
    let ocr = if thumbnail(a) {
        String::new()
    } else {
        recognize(&output, deadline).unwrap_or_default()
    };
    let caption = format!("PDF page {page}/{pages}\n{ocr}");
    let mut result = text::page(&caption, "pdf", a)?;
    result["page"] = json!(page);
    result["pages"] = json!(pages);
    result["dataUrl"] = json!(image_url(&png, "image/png")?);
    result["partial"] = json!(pages > 1 || result["partial"] == true);
    result["warning"] = if ocr.trim().is_empty() {
        json!("Page image only. OCR unavailable or no text detected.")
    } else {
        json!("Rendered page with Windows OCR. Check recognition against the page image.")
    };
    Ok(result)
}
