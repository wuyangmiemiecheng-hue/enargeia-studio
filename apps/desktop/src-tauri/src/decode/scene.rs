//! Static geometry and identity information only. No linked libraries, Python
//! drivers, material scripts, external buffers or URLs are resolved.
use super::*;
use std::collections::HashMap;
use std::fmt::Write;

fn int<const N: usize>(data: &[u8], pos: usize) -> Option<[u8; N]> {
    data.get(pos..pos.checked_add(N)?)?.try_into().ok()
}
fn word(data: &[u8], pos: usize) -> Option<usize> {
    Some(u32::from_le_bytes(int(data, pos)?) as usize)
}
fn pointer(data: &[u8], pos: usize) -> Option<u64> {
    Some(u64::from_le_bytes(int(data, pos)?))
}
fn scalar(data: &[u8], pos: usize) -> Option<f32> {
    let val = f32::from_le_bytes(int(data, pos)?);
    val.is_finite().then_some(val)
}
fn xyz(data: &[u8], pos: usize) -> Option<[f32; 3]> {
    Some([
        scalar(data, pos)?,
        scalar(data, pos + 4)?,
        scalar(data, pos + 8)?,
    ])
}
fn name(data: &[u8]) -> Option<&str> {
    let len = data.iter().take(258).position(|b| *b == 0)?;
    std::str::from_utf8(&data[..len])
        .ok()
        .filter(|s| !s.is_empty() && !s.chars().any(char::is_control))
}
#[derive(Default)]
struct Bounds {
    min: [f32; 3],
    max: [f32; 3],
    vertices: usize,
}
impl Bounds {
    fn include(&mut self, point: [f32; 3]) {
        if self.vertices == 0 {
            self.min = point;
            self.max = point;
        }
        for (i, n) in point.iter().enumerate() {
            self.min[i] = self.min[i].min(*n);
            self.max[i] = self.max[i].max(*n);
        }
        self.vertices += 1;
    }
    fn dimensions(&self) -> [f32; 3] {
        std::array::from_fn(|i| self.max[i] - self.min[i])
    }
}

pub(super) fn describe(doc: &mut V, fmt: &str) {
    let Some(text) = doc["text"].as_str() else {
        return;
    };
    if fmt == "obj" {
        let mut bounds = Bounds::default();
        for line in text.lines() {
            let mut cols = line.split_ascii_whitespace();
            if cols.next() != Some("v") {
                continue;
            }
            if let (Some(Ok(x)), Some(Ok(y)), Some(Ok(z))) = (
                cols.next().map(str::parse::<f32>),
                cols.next().map(str::parse::<f32>),
                cols.next().map(str::parse::<f32>),
            ) {
                if [x, y, z].iter().all(|v| v.is_finite()) {
                    bounds.include([x, y, z]);
                }
            }
        }
        if bounds.vertices > 0 {
            doc["geometry"] = json!({"verticesInExcerpt":bounds.vertices,"localDimensionsInExcerpt":bounds.dimensions()});
        }
    }
}

fn gltf_text(model: &V) -> Result<String> {
    let mut out = String::new();
    ensure!(
        model["asset"]["version"].is_string(),
        "Missing glTF version"
    );
    for kind in ["scenes", "nodes", "cameras", "meshes", "materials"] {
        for (i, data) in model[kind].as_array().into_iter().flatten().enumerate() {
            let label = data["name"].as_str().unwrap_or("");
            writeln!(out, "{kind}[{i}] {label}")?;
            for key in [
                "mesh",
                "camera",
                "type",
                "scale",
                "translation",
                "rotation",
                "matrix",
                "perspective",
                "orthographic",
            ] {
                if !data[key].is_null() {
                    writeln!(out, "  {key}: {}", data[key])?;
                }
            }
            for primitive in data["primitives"].as_array().into_iter().flatten() {
                if let Some(index) = primitive["attributes"]["POSITION"].as_u64() {
                    let a = &model["accessors"][index as usize];
                    writeln!(
                        out,
                        "  Local vertices {} bounds {} to {}",
                        a["count"], a["min"], a["max"]
                    )?;
                }
                ensure!(out.len() <= 2 * MIB, "glTF overview too large");
            }
            ensure!(out.len() <= 2 * MIB, "glTF overview too large");
        }
    }
    Ok(out)
}

pub(super) fn glb(mut file: File, a: &V) -> Result<V> {
    let mut header = [0u8; 20];
    file.read_exact(&mut header)?;
    ensure!(
        word(&header, 4) == Some(2) && header[16..20] == *b"JSON",
        "Expected a glTF 2.0 JSON chunk"
    );
    let len = word(&header, 12).context("Invalid GLB length")?;
    ensure!(len <= 4 * MIB, "GLB JSON exceeds parser limit");
    let mut bytes = vec![0; len];
    file.read_exact(&mut bytes)?;
    let model: V = serde_json::from_slice(&bytes).context("Invalid GLB JSON")?;
    let mut result = text::page(&gltf_text(&model)?, "glb", a)?;
    result["warning"] =
        json!("Stored glTF nodes and local bounds only. No external buffers loaded.");
    result["partial"] = json!(true);
    Ok(result)
}

// Binary FBX stores node headers, typed property records and absolute end
// offsets. Read only the first string identifiers in Objects entries.
pub(super) fn fbx(file: File, a: &V) -> Result<V> {
    let bytes = read_limit(file, FORMAT_LIMIT)?;
    let version = word(&bytes, 23).context("Invalid FBX")?;
    let wide = version >= 7500;
    let header = if wide { 25 } else { 13 };
    let mut out = format!("Binary FBX {version}\n");
    let mut bounds = vec![(27, bytes.len())];
    let mut budget = 200_000;
    while let Some((mut pos, end)) = bounds.pop() {
        while pos + header <= end {
            ensure!(budget > 0, "Too many FBX nodes");
            budget -= 1;
            let read = |at| {
                if wide {
                    pointer(&bytes, at).and_then(|n| usize::try_from(n).ok())
                } else {
                    word(&bytes, at)
                }
            };
            let next = read(pos).context("Invalid FBX node")?;
            if next == 0 {
                break;
            }
            let count =
                read(pos + if wide { 16 } else { 8 }).context("Invalid FBX property count")?;
            let size = bytes[pos + header - 1] as usize;
            let name_start = pos + header;
            let data_start = name_start + size;
            ensure!(
                next <= end && next >= data_start && count <= next - data_start,
                "Invalid FBX boundaries"
            );
            let key = &bytes[name_start..data_start];
            if key == b"Objects" {
                bounds.push((data_start + count, next));
            }
            if matches!(key, b"Model" | b"Geometry" | b"Material" | b"NodeAttribute") {
                let record = &bytes[data_start..data_start + count];
                if record.first() == Some(&b'L') && record.get(9) == Some(&b'S') {
                    if let Some(n) = word(record, 10).filter(|n| *n <= 1024) {
                        if let Some(part) = record.get(14..14 + n) {
                            let id = part.split(|b| *b == 0).next().unwrap_or_default();
                            writeln!(
                                out,
                                "{} {}",
                                String::from_utf8_lossy(key),
                                String::from_utf8_lossy(id)
                            )?;
                        }
                    }
                }
            }
            ensure!(out.len() < 2 * MIB, "FBX overview too large");
            pos = next;
        }
    }
    let mut result = text::page(&out, "fbx", a)?;
    result["partial"] = json!(true);
    result["warning"] =
        json!("Stored FBX identifiers only. Geometry and animation were not evaluated.");
    Ok(result)
}

// Preflight the advertised zstd window *before* allocating a decoder.
fn zstd_frame(input: &[u8]) -> Result<()> {
    let d = *input.get(4).context("Truncated Zstandard frame")?;
    ensure!(d & 3 == 0, "Referenced Zstandard dictionary not supported");
    let window = if d & 32 != 0 {
        let n = [1, 2, 4, 8][(d >> 6) as usize];
        let mut size = [0; 8];
        size[..n].copy_from_slice(input.get(5..5 + n).context("Invalid Zstandard frame")?);
        u64::from_le_bytes(size).saturating_add(if n == 2 { 256 } else { 0 })
    } else {
        let v = *input.get(5).context("Truncated Zstandard window")?;
        let base = 1u64 << (10 + (v >> 3));
        base + (base / 8) * u64::from(v & 7)
    };
    ensure!(window <= 32 * MIB as u64, "Zstandard window limit exceeded");
    Ok(())
}
fn blend_bytes(file: File) -> Result<Vec<u8>> {
    let raw = read_limit(file, FORMAT_LIMIT)?;
    if raw.starts_with(b"BLENDER") {
        return Ok(raw);
    }
    if raw.starts_with(&[31, 139]) {
        return read_limit(flate2::read::MultiGzDecoder::new(&raw[..]), FORMAT_LIMIT);
    }
    let mut out = Vec::new();
    let mut bytes = &raw[..];
    for _ in 0..4096 {
        if bytes.is_empty() {
            return Ok(out);
        }
        if bytes.starts_with(&[0x5e, 0x2a, 0x4d, 0x18]) {
            let n = word(bytes, 4).context("Invalid seek table")?;
            bytes = bytes.get(8 + n..).context("Truncated seek table")?;
            continue;
        }
        ensure!(
            bytes.starts_with(&[40, 181, 47, 253]),
            "Invalid compressed Blender data"
        );
        zstd_frame(bytes)?;
        let mut stream = ruzstd::decoding::StreamingDecoder::new(bytes)
            .map_err(|_| anyhow::anyhow!("Invalid Blender compression"))?;
        let count = (FORMAT_LIMIT - out.len() + 1) as u64;
        (&mut stream).take(count).read_to_end(&mut out)?;
        ensure!(out.len() <= FORMAT_LIMIT, "Expanded Blender file too large");
        bytes = stream.into_inner();
    }
    bail!("Too many compressed frames")
}

type Layout = HashMap<(String, String), usize>;

fn offsets(bytes: &[u8]) -> Option<Layout> {
    struct Scan<'a>(&'a [u8], usize);
    impl<'a> Scan<'a> {
        fn tag(&mut self, s: &[u8]) -> Option<()> {
            self.1 = self.1.next_multiple_of(4);
            let item = self.0.get(self.1..self.1 + s.len())?;
            self.1 += s.len();
            (item == s).then_some(())
        }
        fn word(&mut self) -> Option<usize> {
            let v = word(self.0, self.1)?;
            self.1 += 4;
            Some(v)
        }
        fn short(&mut self) -> Option<usize> {
            let v = u16::from_le_bytes(int(self.0, self.1)?);
            self.1 += 2;
            Some(v as usize)
        }
        fn names(&mut self) -> Option<Vec<&'a str>> {
            let n = self.word()?;
            if n > 65536 {
                return None;
            }
            let mut names = Vec::with_capacity(n);
            for _ in 0..n {
                let name = name(self.0.get(self.1..)?)?;
                self.1 += name.len() + 1;
                names.push(name);
            }
            Some(names)
        }
    }
    let mut scan = Scan(bytes, 0);
    scan.tag(b"SDNANAME")?;
    let fields = scan.names()?;
    scan.tag(b"TYPE")?;
    let types = scan.names()?;
    scan.tag(b"TLEN")?;
    let sizes = (0..types.len())
        .map(|_| scan.short())
        .collect::<Option<Vec<_>>>()?;
    scan.tag(b"STRC")?;
    let count = scan.word()?;
    if count > 32768 {
        return None;
    }
    let mut layout = Layout::new();
    let mut budget = 300000usize;
    for _ in 0..count {
        let ty = types.get(scan.short()?)?;
        let n = scan.short()?;
        budget = budget.checked_sub(n)?;
        let interesting = matches!(
            *ty,
            "ID" | "Object"
                | "Camera"
                | "Mesh"
                | "CustomData"
                | "CustomDataLayer"
                | "AttributeStorage"
                | "Attribute"
                | "AttributeArray"
        );
        let mut offset = 0usize;
        for _ in 0..n {
            let kind = scan.short()?;
            let field = fields.get(scan.short()?)?;
            if !interesting {
                continue;
            }
            let mut size = if field.contains('*') {
                8
            } else {
                *sizes.get(kind)?
            };
            for dim in field.split('[').skip(1) {
                size = size.checked_mul(dim.split(']').next()?.parse::<usize>().ok()?)?;
            }
            if layout.len() > 8192 || offset > 4 * MIB {
                return None;
            }
            layout.insert(
                (ty.to_string(), field.split('[').next()?.to_owned()),
                offset,
            );
            offset = offset.checked_add(size)?;
        }
    }
    Some(layout)
}

// Mesh positions moved from CustomDataLayer to AttributeStorage in recent
// Blender versions. Only inspect arrays that match the declared vertex count.
fn mesh_bounds(
    layout: &Layout,
    blocks: &HashMap<u64, &[u8]>,
    mesh: &[u8],
    budget: &mut usize,
) -> Option<[f32; 3]> {
    let at = |t: &str, n: &str| layout.get(&(t.to_owned(), n.to_owned())).copied();
    let count = word(mesh, at("Mesh", "totvert")?)?;
    if count == 0 {
        return None;
    }
    let follow =
        |data: &[u8], ty: &str, field: &str| blocks.get(&pointer(data, at(ty, field)?)?).copied();
    let modern = || {
        let attributes = mesh.get(at("Mesh", "attribute_storage")?..)?;
        let table = follow(attributes, "AttributeStorage", "*dna_attributes")?;
        let n = word(attributes, at("AttributeStorage", "dna_attributes_num")?)?;
        if !(1..=256).contains(&n) || table.len() < n || table.len() % n != 0 {
            return None;
        }
        let position = table
            .chunks_exact(table.len() / n)
            .find(|attr| follow(attr, "Attribute", "*name").and_then(name) == Some("position"))?;
        let array = follow(position, "Attribute", "*data")?;
        if pointer(array, at("AttributeArray", "size")?)? != count as u64 {
            return None;
        }
        follow(array, "AttributeArray", "*data")
    };
    let legacy = || {
        let data = mesh.get(at("Mesh", "vdata")?..)?;
        let layers = follow(data, "CustomData", "*layers")?;
        let n = word(data, at("CustomData", "totlayer")?)?;
        if !(1..=256).contains(&n) || layers.len() < n || layers.len() % n != 0 {
            return None;
        }
        let pos = at("CustomDataLayer", "name")?;
        let layer = layers
            .chunks_exact(layers.len() / n)
            .find(|v| v.get(pos..).and_then(name) == Some("position"))?;
        follow(layer, "CustomDataLayer", "*data")
    };
    let points = modern().or_else(legacy)?;
    *budget = budget.checked_sub(count)?;
    let mut bb = Bounds::default();
    for v in points.get(..count.checked_mul(12)?)?.chunks_exact(12) {
        bb.include(xyz(v, 0)?);
    }
    Some(bb.dimensions())
}

pub(super) fn blend(file: File, a: &V) -> Result<V> {
    let bytes = blend_bytes(file)?;
    let modern = bytes.starts_with(b"BLENDER17-01v");
    ensure!(
        modern || bytes.starts_with(b"BLENDER-v"),
        "Expected a 64-bit little-endian Blender file"
    );
    let (mut pos, header) = if modern { (17, 32) } else { (12, 24) };
    let mut blocks = HashMap::new();
    let mut ids = Vec::new();
    let mut layout = Layout::new();
    let mut terminated = false;
    let mut records = 0;
    while pos + 4 <= bytes.len() {
        let code = &bytes[pos..pos + 4];
        if code == b"ENDB" {
            terminated = true;
            break;
        }
        ensure!(
            records < 200_000 && ids.len() < 32768,
            "Too many Blender data blocks"
        );
        let ptr = pointer(&bytes, pos + 8).context("Missing Blender block identifier")?;
        let n = if modern {
            pointer(&bytes, pos + 16).and_then(|v| usize::try_from(v).ok())
        } else {
            word(&bytes, pos + 4)
        }
        .context("Invalid Blender block length")?;
        pos += header;
        let next = pos.checked_add(n).context("Invalid Blender block length")?;
        let body = bytes.get(pos..next).context("Truncated Blender block")?;
        if matches!(
            code,
            b"OB\0\0" | b"CA\0\0" | b"SC\0\0" | b"ME\0\0" | b"MA\0\0"
        ) {
            ids.push((&code[..2], body));
        } else if code == b"DNA1" {
            layout = offsets(body).context("Unsupported Blender DNA layout")?;
        }
        records += 1;
        blocks.insert(ptr, body);
        pos = next;
    }
    ensure!(terminated, "Missing Blender end block");
    let get = |ty: &str, field: &str| layout.get(&(ty.to_owned(), field.to_owned())).copied();
    let pos = get("ID", "name").context("Missing ID layout")?;
    let mut out = String::new();
    let mut budget = 2_000_000;
    for (code, payload) in ids {
        let Some(data) = payload
            .get(pos..)
            .and_then(|v| v.strip_prefix(code))
            .and_then(name)
        else {
            continue;
        };
        let kind = match code {
            b"OB" => "Object",
            b"CA" => "Camera",
            b"SC" => "Scene",
            b"ME" => "Mesh",
            _ => "Material",
        };
        write!(out, "{kind} {data}")?;
        if code == b"OB" {
            if let Some(link) = get("Object", "*data")
                .and_then(|o| pointer(payload, o))
                .and_then(|id| blocks.get(&id))
                .and_then(|x| x.get(pos..))
                .and_then(name)
            {
                if let Some(mesh) = link.strip_prefix("ME") {
                    write!(out, " mesh {mesh}")?;
                }
                if let Some(camera) = link.strip_prefix("CA") {
                    write!(out, " camera {camera}")?;
                }
            }
            for field in ["loc", "size"] {
                if let Some(x) = get("Object", field).and_then(|o| xyz(payload, o)) {
                    write!(
                        out,
                        " {} {x:?}",
                        if field == "loc" { "location" } else { "scale" }
                    )?;
                }
            }
        }
        if code == b"CA" {
            if let Some(lens) = get("Camera", "lens").and_then(|o| scalar(payload, o)) {
                write!(out, " lens {lens} mm")?;
            }
        }
        if code == b"ME" {
            if let Some(dims) = mesh_bounds(&layout, &blocks, payload, &mut budget) {
                write!(out, " local dimensions {dims:?}")?;
            }
        }
        out.push('\n');
        ensure!(out.len() <= 2 * MIB, "Scene overview exceeds limit");
    }
    ensure!(!out.is_empty(), "No readable Blender scene records");
    let mut result = text::page(&out, "blend", a)?;
    result["partial"] = json!(true);
    result["warning"]=json!("Stored datablocks and local coordinates. Mesh bounds exclude modifiers and object transforms. No scripts or linked assets were evaluated.");
    Ok(result)
}
