use super::*;
use encoding_rs::{Encoding, GB18030, UTF_8};

fn clean(text: &str) -> bool {
    !text
        .chars()
        .any(|c| c.is_control() && !matches!(c, '\t' | '\r' | '\n' | '\x0c'))
}

fn utf8_prefix(input: &[u8]) -> bool {
    std::str::from_utf8(input)
        .err()
        .is_none_or(|err| err.error_len().is_none())
}

/// UTF-8 byte ranges in the extracted text. Line numbers are one-based.
/// Return a continuation at a character boundary even for a very long line.
pub(super) fn page(source: &str, fmt: &str, a: &V) -> Result<V> {
    let limit = number(a, "limit", TEXT_LIMIT)?.min(TEXT_LIMIT);
    ensure!(limit >= 4, "Text page must allow at least four bytes");
    let offset = number(a, "offset", 0)?.min(source.len());
    let mut start = source.ceil_char_boundary(offset);
    if !a["line"].is_null() {
        let line = number(a, "line", 1)?;
        ensure!(
            line > 0 && offset == 0,
            "Choose either a byte offset or a line starting at 1"
        );
        if line > 1 {
            start = source
                .match_indices('\n')
                .nth(line - 2)
                .map_or(source.len(), |(p, _)| p + 1);
        }
    }
    let line0 = source[..start].bytes().filter(|&b| b == b'\n').count() + 1;
    let mut end = source.floor_char_boundary(start.saturating_add(limit).min(source.len()));
    let mut data = json!({"format":fmt,"total":source.len(),"offset":start,"line":line0});
    let body = if a["mode"] == "search" {
        let term = a["query"]
            .as_str()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        ensure!(
            (1..=512).contains(&term.len()),
            "Enter a search query of 1–512 bytes"
        );
        let mut out = String::new();
        let mut at = start;
        let mut count = 0;
        for (i, line) in source[start..].split_inclusive('\n').enumerate() {
            if let Some(pos) = line.to_ascii_lowercase().find(&term) {
                let first = line.floor_char_boundary(pos.saturating_sub(180));
                let last = line.ceil_char_boundary((pos + term.len() + 280).min(line.len()));
                let entry = format!("L{}: {}\n", i + line0, line[first..last].trim_end());
                if count == 128 || entry.len() + out.len() > limit {
                    ensure!(count > 0, "Increase text limit for this search result");
                    break;
                }
                out.push_str(&entry);
                count += 1;
            }
            at += line.len();
        }
        end = at;
        data["matches"] = json!(count);
        out
    } else {
        let lines = number(a, "lines", usize::MAX)?;
        ensure!(lines > 0, "Requested line count must be positive");
        if let Some((pos, _)) = source[start..end].match_indices('\n').nth(lines - 1) {
            end = start + pos + 1;
        }
        source[start..end].to_owned()
    };
    data["text"] = json!(body);
    data["partial"] = json!(start > 0 || end < source.len() || a["mode"] == "search");
    if end < source.len() {
        data["nextOffset"] = json!(end);
    }
    Ok(data)
}

pub(super) fn read(mut file: File, len: u64, head: &[u8], a: &V) -> Result<V> {
    // For large sources use bounded windows in source bytes, without storing a
    // copy in the chat. A UTF-8/GB multibyte sequence may cross the boundary.
    const WINDOW: u64 = 8 * MIB as u64;
    let (encoding, bom) = Encoding::for_bom(head)
        .unwrap_or_else(|| (if utf8_prefix(head) { UTF_8 } else { GB18030 }, 0));
    let large = len > WINDOW;
    let base = if large {
        number(a, "offset", 0)?.min(len as usize)
    } else {
        0
    };
    let mut skip = base.max(bom);
    if base > 0 {
        if encoding == UTF_8 {
            // A requested tail may start part-way through a UTF-8 sequence.
            file.seek(SeekFrom::Start(skip as u64))?;
            let mut lead = [0; 3];
            let n = file.read(&mut lead)?;
            skip += lead[..n].iter().take_while(|&&b| b & 0xc0 == 0x80).count();
        } else if encoding == encoding_rs::UTF_16LE || encoding == encoding_rs::UTF_16BE {
            skip = skip.next_multiple_of(2).min(len as usize);
        }
    }
    file.seek(SeekFrom::Start(skip as u64))?;
    let take = (len - skip as u64).min(WINDOW);
    let more = skip as u64 + take < len;
    let mut raw = vec![0; take as usize];
    file.read_exact(&mut raw)?;
    let range = if more { 0..=3 } else { 0..=0 };
    let mut decoded = None;
    for cut in range {
        let bytes = &raw[..raw.len() - cut];
        let mut used = encoding;
        let value = encoding
            .decode_without_bom_handling_and_without_replacement(bytes)
            .or_else(|| {
                if encoding == UTF_8 && bom == 0 && (!more || !utf8_prefix(bytes)) {
                    used = GB18030;
                    used.decode_without_bom_handling_and_without_replacement(bytes)
                } else {
                    None
                }
            });
        if let Some(text) = value.filter(|v| clean(v)) {
            decoded = Some((text, used));
            break;
        }
    }
    let Some((text, used)) = decoded else {
        return Ok(unknown());
    };
    let mut params = a.clone();
    if large {
        params["offset"] = json!(0);
    }
    let mut result = page(&text, "text", &params)?;
    result["encoding"] = json!(used.name());
    if large {
        let utf8 = number(&result, "nextOffset", text.len())?;
        let cursor = if used == UTF_8 {
            utf8
        } else if used == encoding_rs::UTF_16LE || used == encoding_rs::UTF_16BE {
            text[..utf8].encode_utf16().count() * 2
        } else {
            used.encode(&text[..utf8]).0.len()
        };
        let next = skip + cursor;
        result["total"] = json!(len);
        result["offset"] = json!(skip);
        if next < len as usize {
            result["nextOffset"] = json!(next);
        }
        result["partial"] = json!(true);
        result["warning"]=json!("Large file. Continue at nextOffset. Byte offsets are in the original file, lines relative to the window.");
    }
    Ok(result)
}
