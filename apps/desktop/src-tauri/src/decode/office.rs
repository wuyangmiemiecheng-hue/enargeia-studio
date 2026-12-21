//! Parse only the document parts we display. Never activate Office, macros,
//! formula evaluators, URL handlers, package relationships or embedded objects.
use super::*;
use quick_xml::{
    events::{BytesStart, Event},
    Reader,
};
use std::collections::HashMap;
use zip::ZipArchive;

const XML_LIMIT: usize = 12 * MIB;
const OUTPUT: usize = 8 * MIB;

struct Package {
    archive: ZipArchive<File>,
    left: usize,
}
impl Package {
    fn xml(&mut self, name: &str) -> Result<String> {
        let mut entry = self
            .archive
            .by_name(name)
            .context("Missing Office component")?;
        ensure!(
            entry.size() <= XML_LIMIT.min(self.left) as u64,
            "Office XML exceeds the size limit"
        );
        let bytes = read_limit(&mut entry, XML_LIMIT.min(self.left))?;
        self.left -= bytes.len();
        Ok(String::from_utf8(bytes).context("Office XML requires UTF-8")?)
    }
    fn has(&self, name: &str) -> bool {
        self.archive.index_for_name(name).is_some()
    }
}

fn attribute(node: &BytesStart<'_>, key: &[u8]) -> Result<String> {
    for attr in node.attributes().with_checks(false).take(64) {
        let attr = attr?;
        if attr.key.as_ref() == key {
            ensure!(attr.value.len() <= 1024, "Office attribute too long");
            let value = std::str::from_utf8(&attr.value)?;
            return Ok(quick_xml::escape::unescape(value)?.into_owned());
        }
    }
    Ok(String::new())
}

enum Part<'a> {
    Start(BytesStart<'a>),
    End(Vec<u8>),
    Text(String),
}

fn walk(xml: &str, mut visit: impl FnMut(Part<'_>) -> Result<()>) -> Result<()> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().expand_empty_elements = true;
    let mut depth = 0u16;
    for _ in 0..1_000_000 {
        match reader.read_event().context("Invalid Office XML")? {
            Event::Start(node) => {
                depth += 1;
                ensure!(depth < 128, "Office XML nesting limit exceeded");
                visit(Part::Start(node))?;
            }
            Event::End(node) => {
                depth = depth.checked_sub(1).context("Unmatched Office tag")?;
                visit(Part::End(node.local_name().as_ref().to_vec()))?;
            }
            Event::Text(text) => visit(Part::Text(text.decode()?.into_owned()))?,
            Event::CData(text) => visit(Part::Text(text.decode()?.into_owned()))?,
            Event::GeneralRef(entity) => {
                let name = entity.decode()?;
                ensure!(name.len() <= 16, "Unsupported XML entity");
                let text = quick_xml::escape::unescape(&format!("&{name};"))?.into_owned();
                visit(Part::Text(text))?;
            }
            Event::DocType(_) => bail!("Document type declarations are not supported"),
            Event::Eof if depth == 0 => return Ok(()),
            Event::Eof => bail!("Incomplete Office XML"),
            _ => {}
        }
    }
    bail!("Too many XML events in Office document")
}

fn paragraphs(xml: &str, out: &mut String) -> Result<()> {
    let mut in_text = false;
    walk(xml, |node| {
        match node {
            Part::Start(n) => match n.local_name().as_ref() {
                b"t" => in_text = true,
                b"br" | b"cr" => out.push('\n'),
                b"tab" => out.push('\t'),
                _ => {}
            },
            Part::End(t) => match t.as_slice() {
                b"t" => in_text = false,
                b"p" | b"tr" => out.push('\n'),
                b"tc" => out.push('\t'),
                _ => {}
            },
            Part::Text(s) if in_text => out.push_str(&s),
            _ => {}
        }
        ensure!(
            out.len() <= OUTPUT,
            "Document text exceeds the output limit"
        );
        Ok(())
    })
}

// Accept only numbered, local worksheet and slide parts. Traversal sequences,
// absolute filesystem paths and external references never reach a file API.
fn safe_member(target: &str, folder: &str, stem: &str) -> Option<String> {
    let prefix = format!("{folder}/{stem}");
    let number = target.strip_prefix(&prefix)?.strip_suffix(".xml")?;
    if number.is_empty() || number.len() > 7 || !number.bytes().all(|x| x.is_ascii_digit()) {
        return None;
    }
    Some(target.to_owned())
}

fn parts(package: &mut Package, is_sheet: bool) -> Result<Vec<(String, String)>> {
    let (top, main, folder, stem) = if is_sheet {
        ("xl", "workbook", "worksheets", "sheet")
    } else {
        ("ppt", "presentation", "slides", "slide")
    };
    let mut targets = HashMap::new();
    let mut pages = Vec::new();
    let manifest = format!("{top}/_rels/{main}.xml.rels");
    if package.has(&manifest) {
        walk(&package.xml(&manifest)?, |event| {
            if let Part::Start(tag) = event {
                if tag.local_name().as_ref() == b"Relationship"
                    && attribute(&tag, b"TargetMode")? != "External"
                {
                    let target = attribute(&tag, b"Target")?;
                    let path = target.strip_prefix(&format!("/{top}/")).unwrap_or(&target);
                    if let Some(path) = safe_member(path, folder, stem) {
                        ensure!(targets.len() < 4096, "Too many Office parts");
                        targets.insert(attribute(&tag, b"Id")?, format!("{top}/{path}"));
                    }
                }
            }
            Ok(())
        })?;
    }
    let xml = package.xml(&format!("{top}/{main}.xml"))?;
    walk(&xml, |event| {
        if let Part::Start(tag) = event {
            if tag.local_name().as_ref()
                == if is_sheet {
                    &b"sheet"[..]
                } else {
                    &b"sldId"[..]
                }
            {
                let rel = attribute(&tag, b"r:id")?;
                let idx = pages.len() + 1;
                let target = if !package.has(&manifest) {
                    format!("{top}/{folder}/{stem}{idx}.xml")
                } else {
                    targets
                        .get(&rel)
                        .context("Unsupported or external Office part")?
                        .to_owned()
                };
                ensure!(idx <= 2048, "Too many slides or worksheets");
                pages.push((attribute(&tag, b"name")?, target));
            }
        }
        Ok(())
    })?;
    ensure!(!pages.is_empty(), "Document has no readable pages");
    Ok(pages)
}

fn strings(package: &mut Package) -> Result<Vec<String>> {
    let mut values = Vec::new();
    if package.has("xl/sharedStrings.xml") {
        let mut active = false;
        let mut value = String::new();
        walk(&package.xml("xl/sharedStrings.xml")?, |e| {
            match e {
                Part::Start(n) if n.local_name().as_ref() == b"t" => active = true,
                Part::Text(s) if active => value.push_str(&s),
                Part::End(n) if n == b"t" => active = false,
                Part::End(n) if n == b"si" => {
                    ensure!(values.len() < 200_000, "Too many Excel strings");
                    values.push(std::mem::take(&mut value));
                }
                _ => {}
            }
            Ok(())
        })?;
    }
    Ok(values)
}

fn sheet(xml: &str, shared: &[String], out: &mut String) -> Result<()> {
    let mut loc = String::new();
    let mut kind = String::new();
    let mut cell = String::new();
    let mut value = false;
    let mut formula = false;
    walk(xml, |e| {
        match e {
            Part::Start(n) => match n.local_name().as_ref() {
                b"c" => {
                    loc = attribute(&n, b"r")?;
                    kind = attribute(&n, b"t")?;
                    cell.clear();
                    formula = false;
                    value = false
                }
                b"v" | b"t" => value = true,
                b"f" => formula = true,
                _ => {}
            },
            Part::Text(s) if value => cell.push_str(&s),
            Part::End(n) => match n.as_slice() {
                b"v" | b"t" => value = false,
                b"c" => {
                    if !cell.is_empty() || formula {
                        out.push_str(&loc);
                        if formula {
                            out.push_str(" [formula cache only]")
                        }
                        out.push_str(" = ");
                        let value = if kind == "s" {
                            shared
                                .get(
                                    cell.parse::<usize>()
                                        .context("Invalid shared string index")?,
                                )
                                .context("Missing shared string")?
                        } else {
                            &cell
                        };
                        out.push_str(value);
                        out.push('\n');
                    }
                }
                _ => {}
            },
            _ => {}
        }
        ensure!(
            out.len() <= OUTPUT,
            "Spreadsheet text exceeds the output limit"
        );
        Ok(())
    })
}

pub(super) fn read(mut file: File, a: &V) -> Result<V> {
    let count = crate::references::check_zip(&mut file)?;
    let archive = ZipArchive::new(file).context("Invalid Office package")?;
    ensure!(archive.len() == count, "Ambiguous Office package");
    let mut pkg = Package {
        archive,
        left: 32 * MIB,
    };
    if pkg.has("word/document.xml") {
        let mut out = String::new();
        paragraphs(&pkg.xml("word/document.xml")?, &mut out)?;
        let mut result = text::page(&out, "docx", a)?;
        result["warning"] =
            json!("Document body and table text only. Embedded objects are excluded.");
        return Ok(result);
    }
    let sheets = pkg.has("xl/workbook.xml");
    if !sheets && !pkg.has("ppt/presentation.xml") {
        return Ok(unknown());
    }
    let order = parts(&mut pkg, sheets)?;
    let page = number(a, "page", 0)?;
    ensure!(page <= order.len(), "Page outside Office document");
    let mut out = String::new();
    let cells = if sheets { strings(&mut pkg)? } else { vec![] };
    for (idx, (title, path)) in order.iter().enumerate() {
        let n = idx + 1;
        if page > 0 && n != page {
            continue;
        }
        if sheets {
            out.push_str(&format!("[Sheet {n} · {title}]\n"));
            sheet(&pkg.xml(path)?, &cells, &mut out)?;
        } else {
            out.push_str(&format!("[Slide {n}]\n"));
            paragraphs(&pkg.xml(path)?, &mut out)?;
        }
    }
    let mut result = text::page(&out, if sheets { "xlsx" } else { "pptx" }, a)?;
    result["pages"] = json!(order.len());
    if page > 0 {
        result["page"] = json!(page);
        if order.len() > 1 {
            result["partial"] = json!(true);
        }
    }
    result["warning"] = if sheets {
        json!("Stored cell values only. Formulas and external links are never evaluated.")
    } else {
        json!("Slide text only. Images and speaker notes are excluded.")
    };
    Ok(result)
}
