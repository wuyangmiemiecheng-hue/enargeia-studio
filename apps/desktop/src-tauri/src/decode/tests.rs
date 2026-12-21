use super::*;
use std::{
    fs,
    io::{Cursor, Write},
    path::PathBuf,
};

struct Fixture(PathBuf);

impl Fixture {
    fn new(data: impl AsRef<[u8]>) -> Self {
        let path = std::env::temp_dir().join(format!("{}.refdata", uuid::Uuid::new_v4()));
        fs::File::create_new(&path)
            .unwrap()
            .write_all(data.as_ref())
            .unwrap();
        Self(path)
    }

    fn office(entries: &[(&str, &str)]) -> Self {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for &(name, value) in entries {
            zip.start_file(
                name,
                zip::write::SimpleFileOptions::default()
                    .compression_method(zip::CompressionMethod::Stored),
            )
            .unwrap();
            zip.write_all(value.as_bytes()).unwrap();
        }
        Self::new(zip.finish().unwrap().into_inner())
    }

    fn view(&self, opts: V) -> V {
        read(&self.0, "no-extension", &opts).unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

#[test]
fn text_detects_bom_gb_and_preserves_line_positions() {
    let original = "甲乙\r\nMarker 中文\nthird";
    let gb = Fixture::new(encoding_rs::GB18030.encode(original).0);
    let utf16 = Fixture::new(
        [0xff, 0xfe]
            .into_iter()
            .chain(original.encode_utf16().flat_map(u16::to_le_bytes))
            .collect::<Vec<_>>(),
    );
    let utf8 = Fixture::new(format!("\u{feff}{original}"));
    for file in [&gb, &utf16, &utf8] {
        assert_eq!(
            file.view(json!({"line":2,"lines":1}))["text"],
            "Marker 中文\n"
        );
        let hits = file.view(json!({"mode":"search","query":"marker"}));
        assert_eq!(hits["matches"], 1);
        assert_eq!(hits["text"], "L2: Marker 中文\n");
    }
}

#[test]
fn unicode_continuation_and_long_line_tail() {
    let file = Fixture::new(format!("{}tail", "六".repeat(90_000)));
    let start = file.view(json!({}));
    let next = start["nextOffset"].as_u64().unwrap();
    assert!(next <= TEXT_LIMIT as u64 && next > 200_000);
    assert_eq!(start["text"].as_str().unwrap().len() as u64, next);
    let tail = file.view(json!({"offset":next}));
    assert!(tail["text"].as_str().unwrap().ends_with("tail"));
    let result = file.view(json!({"mode":"search","query":"tail"}));
    assert!(result["text"].as_str().unwrap().contains("tail"));
    assert!(result["text"].as_str().unwrap().len() < 256);
}

#[test]
fn large_source_windows_resume_at_utf8_character_boundaries() {
    let file = Fixture::new(format!("{}END", "例".repeat(2_800_000)));
    let first = file.view(json!({"mode":"search","query":"END"}));
    assert_eq!(first["matches"], 0);
    assert!(first["nextOffset"].is_number());
    let next = file.view(json!({"offset":first["nextOffset"],"mode":"search","query":"END"}));
    assert_eq!(next["matches"], 1);
    assert_eq!(file.view(json!({"offset":8399999}))["text"], "END");
}

#[test]
fn empty_unknown_and_invalid_ranges() {
    assert_eq!(Fixture::new([]).view(json!({}))["total"], 0);
    let bin = Fixture::new([0u8, 0xff, 0x01, 0x02]);
    assert_eq!(
        read(&bin.0, "spoof.png", &json!({})).unwrap()["format"],
        "binary"
    );
    let file = Fixture::new("text");
    for opts in [
        json!({"line":0}),
        json!({"offset":-1}),
        json!({"limit":1}),
        json!({"page":0}),
        json!({"mode":"search"}),
        json!(null),
    ] {
        assert!(read(&file.0, "test", &opts).is_err());
    }
}

#[test]
fn office_text_is_inert_and_xml_resolves_standard_entities() {
    let file = Fixture::office(&[
        (
            "word/document.xml",
            "<w:document><w:tc><w:p><w:t>A &amp; B &#x4e2d;</w:t></w:p></w:tc></w:document>",
        ),
        ("word/vbaProject.bin", "hidden"),
    ]);
    assert_eq!(file.view(json!({}))["text"], "A & B 中\n\t");
    let dtd = Fixture::office(&[("word/document.xml", "<!DOCTYPE test><w:document/>")]);
    assert!(read(&dtd.0, "x.docx", &json!({})).is_err());
    let traversal = Fixture::office(&[("word/document.xml", "<x/>"), ("../x", "no")]);
    assert!(read(&traversal.0, "x.docx", &json!({})).is_err());
}

#[test]
fn spreadsheet_addresses_and_formula_cache() {
    let file = Fixture::office(&[
        (
            "xl/workbook.xml",
            r#"<sheets><sheet name="Schedule" r:id="r1"/></sheets>"#,
        ),
        (
            "xl/_rels/workbook.xml.rels",
            r#"<Relationship Id="r1" Target="/xl/worksheets/sheet3.xml"/>"#,
        ),
        (
            "xl/sharedStrings.xml",
            "<sst><si><t>Order </t><r><t>七</t></r></si></sst>",
        ),
        (
            "xl/worksheets/sheet3.xml",
            r#"<row><c r="D7" t="s"><v>0</v></c><c r="A1"><f>1+2</f><v>45</v></c></row>"#,
        ),
    ]);
    assert_eq!(
        file.view(json!({"page":1}))["text"],
        "[Sheet 1 · Schedule]\nD7 = Order 七\nA1 [formula cache only] = 45\n"
    );
}

#[test]
fn slide_order_uses_internal_relationships_only() {
    let deck = Fixture::office(&[
        (
            "ppt/presentation.xml",
            r#"<p:sldIdLst><p:sldId r:id="a"/><p:sldId r:id="b"/></p:sldIdLst>"#,
        ),
        (
            "ppt/_rels/presentation.xml.rels",
            r#"<Relationships><Relationship Id="b" Target="slides/slide1.xml"/><Relationship Id="a" Target="slides/slide2.xml"/></Relationships>"#,
        ),
        ("ppt/slides/slide1.xml", "<p:p><a:t>second</a:t></p:p>"),
        ("ppt/slides/slide2.xml", "<p:p><a:t>first</a:t></p:p>"),
    ]);
    assert_eq!(deck.view(json!({"page":2}))["text"], "[Slide 2]\nsecond\n");
    assert!(read(&deck.0, "deck", &json!({"page":3})).is_err());
    let external = Fixture::office(&[
        ("ppt/presentation.xml", r#"<p:sldId r:id="x"/>"#),
        (
            "ppt/_rels/presentation.xml.rels",
            r#"<Relationship Id="x" TargetMode="External" Target="slides/slide1.xml"/>"#,
        ),
        ("ppt/slides/slide1.xml", "<p:p>hidden</p:p>"),
    ]);
    assert!(read(&external.0, "deck", &json!({})).is_err());
}

#[test]
fn raster_magic_wins_over_suffix_and_preview_is_bounded() {
    let mut buf = Cursor::new(Vec::new());
    image::DynamicImage::new_rgba8(400, 200)
        .write_to(&mut buf, image::ImageFormat::Png)
        .unwrap();
    let data = buf.into_inner();
    let file = Fixture::new(&data);
    let result = read(&file.0, "wrong.pdf", &json!({})).unwrap();
    assert_eq!(result["dataUrl"], image_url(&data, "image/png").unwrap());
    let thumb = file.view(json!({"mode":"preview","thumb":true}));
    let raw = STANDARD
        .decode(
            thumb["dataUrl"]
                .as_str()
                .unwrap()
                .split_once(',')
                .unwrap()
                .1,
        )
        .unwrap();
    let png = image::load_from_memory(&raw).unwrap();
    assert_eq!((png.width(), png.height()), (128, 64));
}

#[test]
fn local_geometry_and_invalid_binary_scene() {
    let obj = Fixture::new("v -1 -1 3\nv 4 2 3\n");
    let info = read(&obj.0, "shape.obj", &json!({})).unwrap();
    assert_eq!(
        info["geometry"]["localDimensionsInExcerpt"],
        json!([5., 3., 0.])
    );
    let json = r#"{"asset":{"version":"2.0"},"nodes":[{"name":"Cabinet"}],"buffers":[{"uri":"ignored.bin"}]}"#;
    let mut glb = b"glTF".to_vec();
    for n in [2, 20 + json.len(), json.len()] {
        glb.extend((n as u32).to_le_bytes());
    }
    glb.extend(b"JSON");
    glb.extend(json.as_bytes());
    let summary = Fixture::new(glb).view(json!({}));
    assert_eq!(summary["text"], "nodes[0] Cabinet\n");
    for bad in [
        &b"BLENDER17-01v0520OB\0\0"[..],
        b"glTF",
        b"Kaydara FBX Binary  \0",
    ] {
        assert!(read(&Fixture::new(bad).0, "object", &json!({})).is_err());
    }
}

#[test]
fn original_mode_preserves_large_rasters_and_checks_media_type() {
    let mut buf = Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(3100, 100)
        .write_to(&mut buf, image::ImageFormat::Png)
        .unwrap();
    let file = Fixture::new(buf.get_ref());
    let reduced = file.view(json!({"mode":"auto"}));
    assert_eq!(reduced["partial"], true);
    assert_eq!(reduced["originalAvailable"], true);
    let original = file.view(json!({"mode":"original"}));
    assert_eq!(original["original"], true);
    assert_eq!(
        original["dataUrl"],
        image_url(buf.get_ref(), "image/png").unwrap()
    );
    assert_ne!(original["dataUrl"], reduced["dataUrl"]);
    assert!(read(
        &Fixture::new("not an image").0,
        "fake.png",
        &json!({"mode":"original"})
    )
    .is_err());
    assert!(ORIGINAL_LIMIT.div_ceil(3) * 4 + "data:image/jpeg;base64,".len() < 27 * MIB);
}
