//! Strict container handling. No archive entry becomes an OS path. A member
//! can itself be an archive, but it is never expanded recursively.
use super::*;
use std::io::BufReader;
const BAD: &str = "归档已损坏或格式不支持。Corrupt or unsupported archive.";
const UNSAFE: &str = "成员路径不安全、重复或包含链接。Unsafe, duplicate or linked member.";
const ENCRYPTED: &str =
    "不支持加密归档，请选择解密后的副本。Encrypted archive. Attach a decrypted copy.";

#[derive(Default)]
struct Names {
    seen: HashSet<String>,
    files: HashSet<String>,
    dirs: HashSet<String>,
    bytes: u64,
    prefix_bytes: usize,
}

impl Names {
    fn add(&mut self, raw: &str, dir: bool, size: u64) -> Result<String> {
        let name = raw.replace('\\', "/");
        let name = if dir {
            name.strip_suffix('/').unwrap_or(&name)
        } else {
            &name
        };
        ensure!(
            name.len() <= MAX_PATH_BYTES
                && name.split('/').count() <= 48
                && self.seen.len() < MAX_ENTRIES,
            "{LIMIT}"
        );
        ensure!(name.split('/').all(storage::legal_name), "{UNSAFE}");
        let key = name.to_uppercase();
        ensure!(self.seen.insert(key.clone()), "{UNSAFE}");
        for (index, _) in key.match_indices('/') {
            ensure!(!self.files.contains(&key[..index]), "{UNSAFE}");
            if !self.dirs.contains(&key[..index]) {
                self.prefix_bytes += index;
                ensure!(self.prefix_bytes <= 8 << 20, "{LIMIT}");
                self.dirs.insert(key[..index].to_owned());
            }
        }
        if dir {
            ensure!(size == 0, "{UNSAFE}");
            self.dirs.insert(key);
        } else {
            ensure!(!self.dirs.contains(&key), "{UNSAFE}");
            self.files.insert(key);
        }
        self.bytes = self.bytes.saturating_add(size);
        ensure!(self.bytes <= MAX_EXPANDED, "{LIMIT}");
        Ok(name.into())
    }
}

// Cap allocation before zip allocates its directory. Detect duplicate exact
// names that a name-indexed reader might otherwise collapse. No split disks,
// ZIP64 directories, prepended programs or trailing streams.
pub(crate) fn check_zip(file: &mut File) -> Result<usize> {
    let size = file.metadata()?.len();
    let mut tail = vec![0; size.min(65535 + 22) as usize];
    file.seek(SeekFrom::End(-(tail.len() as i64)))?;
    file.read_exact(&mut tail)?;
    let start = tail
        .windows(4)
        .rposition(|v| v == b"PK\x05\x06")
        .context(BAD)?;
    let end = &tail[start..];
    ensure!(end.len() >= 22, "{BAD}");
    let u16le = |i| u16::from_le_bytes([end[i], end[i + 1]]) as usize;
    let u32le = |i| u32::from_le_bytes([end[i], end[i + 1], end[i + 2], end[i + 3]]) as u64;
    let count = u16le(10);
    let directory = u32le(16);
    ensure!(
        u16le(4) == 0 && u16le(6) == 0 && u16le(8) == count && u16le(20) + 22 == end.len(),
        "{BAD}"
    );
    ensure!(count <= MAX_ENTRIES && u32le(12) <= 16 << 20, "{LIMIT}");
    ensure!(directory + u32le(12) == size - end.len() as u64, "{BAD}");
    // The ZIP reader normalizes Unix modes. Inspect the original Windows
    // attributes as well, and count headers before allocating a name index.
    file.seek(SeekFrom::Start(directory))?;
    {
        let mut dir = BufReader::new(&mut *file);
        for _ in 0..count {
            let mut header = [0; 46];
            dir.read_exact(&mut header).context(BAD)?;
            ensure!(&header[..4] == b"PK\x01\x02", "{BAD}");
            let field = |n| u16::from_le_bytes([header[n], header[n + 1]]) as i64;
            ensure!(field(8) & 0x41 == 0, "{ENCRYPTED}");
            ensure!(field(38) & 0x400 == 0 && field(34) == 0, "{UNSAFE}");
            ensure!(field(28) <= MAX_PATH_BYTES as i64, "{LIMIT}");
            dir.seek_relative(field(28) + field(30) + field(32))?;
        }
        ensure!(dir.stream_position()? == size - end.len() as u64, "{BAD}");
    }
    file.rewind()?;
    {
        let mut zip = zip::ZipArchive::new(BufReader::new(&mut *file)).context(BAD)?;
        ensure!(zip.len() == count, "{UNSAFE}");
        let mut names = Names::default();
        let mut ranges = Vec::new();
        for idx in 0..count {
            let entry = zip.by_index_raw(idx).context(BAD)?;
            ensure!(!entry.encrypted(), "{ENCRYPTED}");
            ensure!(
                !entry.is_symlink()
                    && matches!(
                        entry.unix_mode().unwrap_or_default() & 0o170000,
                        0 | 0o040000 | 0o100000
                    ),
                "{UNSAFE}"
            );
            let label = zip_name(&entry)?;
            names.add(&label, entry.is_dir(), entry.size())?;
            let start = entry.data_start().context(BAD)?;
            let limit = start.checked_add(entry.compressed_size()).context(BAD)?;
            ensure!(entry.header_start() < start && limit <= directory, "{BAD}");
            ranges.push((entry.header_start(), limit));
        }
        ranges.sort_unstable();
        ensure!(ranges.first().is_none_or(|v| v.0 == 0), "{BAD}");
        ensure!(ranges.windows(2).all(|v| v[0].1 <= v[1].0), "{UNSAFE}");
    }
    file.rewind()?;
    Ok(count)
}
fn zip_name<R: Read>(entry: &zip::read::ZipFile<'_, R>) -> Result<String> {
    let bytes = entry.name_raw();
    ensure!(bytes.len() <= MAX_PATH_BYTES, "{LIMIT}");
    if let Ok(name) = std::str::from_utf8(bytes) {
        return Ok(name.into());
    }
    let (decoded, failed) = encoding_rs::GBK.decode_without_bom_handling(bytes);
    Ok(if failed {
        entry.name().to_owned()
    } else {
        decoded.into_owned()
    })
}

impl Import {
    pub(super) fn expand(&mut self, path: &Path, format: &str) -> Result<Option<String>> {
        let mut f = File::open(path)?;
        let mut names = Names::default();
        match format {
            "zip" => {
                let count = check_zip(&mut f)?;
                let mut zip = zip::ZipArchive::new(BufReader::new(f)).context(BAD)?;
                ensure!(zip.len() == count, "{BAD}");
                if zip.index_for_name("[Content_Types].xml").is_some() {
                    for (part, kind) in [
                        ("word/document.xml", "docx"),
                        ("xl/workbook.xml", "xlsx"),
                        ("ppt/presentation.xml", "pptx"),
                    ] {
                        if zip.index_for_name(part).is_some() {
                            return Ok(Some(kind.into()));
                        }
                    }
                }
                for i in 0..count {
                    self.check()?;
                    let entry = zip.by_index(i).context(BAD)?;
                    let size = entry.size();
                    let name = names.add(&zip_name(&entry)?, entry.is_dir(), size)?;
                    if !entry.is_dir() {
                        let item = self.ingest(name, entry, size, MAX_EXPANDED).context(BAD)?;
                        self.add(item);
                    }
                }
            }
            "tar" | "tgz" => {
                let stream: Box<dyn Read> = if format == "tgz" {
                    Box::new(flate2::read::GzDecoder::new(f))
                } else {
                    Box::new(f)
                };
                // Raw entries avoid unbounded PAX/GNU extension allocations.
                let mut archive =
                    tar::Archive::new(BufReader::new(stream.take(MAX_EXPANDED + (16 << 20))));
                for entry in archive.entries()?.raw(true) {
                    self.check()?;
                    let entry = entry.context(BAD)?;
                    let kind = entry.header().entry_type();
                    ensure!(kind.is_file() || kind.is_dir(), "{UNSAFE}");
                    let size = entry.size();
                    let raw = entry.path_bytes();
                    let relative = std::str::from_utf8(&raw).context(BAD)?;
                    let name = names.add(relative, kind.is_dir(), size)?;
                    if !kind.is_dir() {
                        let item = self.ingest(name, entry, size, MAX_EXPANDED).context(BAD)?;
                        self.add(item);
                    }
                }
                ensure!(!names.seen.is_empty(), "{BAD}");
            }
            "7z" => external::expand(self, path, format, &mut names)?,
            "rar" => {
                // 7-Zip exposes separate RAR4 and RAR5 decoders. Keep the
                // public family label and pin both listing and extraction.
                let mut header = [0; 8];
                f.read_exact(&mut header).context(BAD)?;
                let decoder = match &header {
                    b"Rar!\x1a\x07\x01\x00" => "rar5",
                    _ if header.starts_with(b"Rar!\x1a\x07\x00") => "rar",
                    _ => bail!("{BAD}"),
                };
                external::expand(self, path, decoder, &mut names)?;
            }
            _ => bail!("{BAD}"),
        }
        Ok(None)
    }
}
mod external;
