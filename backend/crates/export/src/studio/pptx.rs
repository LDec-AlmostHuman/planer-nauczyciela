//! Presentation as PPTX (16:9): title, bullets, an example box, AI notice and tracing footer on
//! every slide, speaker notes in the notes pages. Written as plain OOXML - no template file.

use super::StudioExport;
use super::pptx_parts::{
    DECL, NS, content_types, esc, layout, master, notes_master, rels, root_rels, small_parts, theme,
};
use super::pptx_shapes::{notes_xml, slide_xml};
use crate::{AI_NOTICE, ExportError};
use domain::studio::Presentation;
use std::io::Write;
use zip::write::SimpleFileOptions;

fn presentation_xml(n: usize) -> String {
    let ids: String = (1..=n)
        .map(|i| format!(r#"<p:sldId id="{}" r:id="rId{}"/>"#, 255 + i, 9 + i))
        .collect();
    format!(
        "{DECL}<p:presentation {NS} saveSubsetFonts=\"1\"><p:sldMasterIdLst><p:sldMasterId id=\"2147483648\" r:id=\"rId1\"/></p:sldMasterIdLst>\
<p:notesMasterIdLst><p:notesMasterId r:id=\"rId2\"/></p:notesMasterIdLst><p:sldIdLst>{ids}</p:sldIdLst>\
<p:sldSz cx=\"12192000\" cy=\"6858000\"/><p:notesSz cx=\"6858000\" cy=\"9144000\"/></p:presentation>"
    )
}

fn doc_props(e: &StudioExport, n: usize) -> [(&'static str, String); 3] {
    let when = e.meta.generated_at.format("%Y-%m-%dT%H:%M:%SZ");
    let core = format!(
        "{DECL}<cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:dcterms=\"http://purl.org/dc/terms/\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">\
<dc:title>{}</dc:title><dc:creator>Planer nauczyciela</dc:creator><cp:keywords>AI-generated</cp:keywords><dc:description>{}</dc:description>\
<dcterms:created xsi:type=\"dcterms:W3CDTF\">{when}</dcterms:created></cp:coreProperties>",
        esc(&e.proposal.title),
        esc(AI_NOTICE)
    );
    let app = format!(
        "{DECL}<Properties xmlns=\"http://schemas.openxmlformats.org/officeDocument/2006/extended-properties\"><Application>Planer nauczyciela</Application><Slides>{n}</Slides></Properties>"
    );
    let props = [
        ("ai_generated", "true".to_string()),
        ("ai_notice", AI_NOTICE.to_string()),
        ("school", e.meta.school_name.clone()),
        ("school_year", e.meta.school_year.clone()),
        ("licence_id", e.meta.licence_id.clone()),
    ];
    let body: String = props
        .iter()
        .enumerate()
        .map(|(i, (k, v))| format!(r#"<property fmtid="{{D5CDD505-2E9C-101B-9397-08002B2CF9AE}}" pid="{}" name="{k}"><vt:lpwstr>{}</vt:lpwstr></property>"#, i + 2, esc(v)))
        .collect();
    let custom = format!(
        "{DECL}<Properties xmlns=\"http://schemas.openxmlformats.org/officeDocument/2006/custom-properties\" xmlns:vt=\"http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes\">{body}</Properties>"
    );
    [
        ("docProps/core.xml", core),
        ("docProps/app.xml", app),
        ("docProps/custom.xml", custom),
    ]
}

/// Build `prezentacja.pptx`.
pub fn studio_pptx(e: &StudioExport) -> Result<Vec<u8>, ExportError> {
    let p: Presentation = e.typed()?;
    let n = p.slides.len();
    let footer = e.meta.footer();
    let r = |id: &str, t: &'static str, target: &str| (id.to_string(), t, target.to_string());
    let mut pres_rels = vec![
        r("rId1", "slideMaster", "slideMasters/slideMaster1.xml"),
        r("rId2", "notesMaster", "notesMasters/notesMaster1.xml"),
        r("rId3", "theme", "theme/theme1.xml"),
        r("rId4", "presProps", "presProps.xml"),
        r("rId5", "viewProps", "viewProps.xml"),
        r("rId6", "tableStyles", "tableStyles.xml"),
    ];
    pres_rels.extend((1..=n).map(|i| {
        (
            format!("rId{}", 9 + i),
            "slide",
            format!("slides/slide{i}.xml"),
        )
    }));
    let mut parts: Vec<(String, String)> = vec![
        ("[Content_Types].xml".into(), content_types(n)),
        ("_rels/.rels".into(), root_rels()),
        ("ppt/presentation.xml".into(), presentation_xml(n)),
        ("ppt/_rels/presentation.xml.rels".into(), rels(&pres_rels)),
        ("ppt/slideMasters/slideMaster1.xml".into(), master()),
        (
            "ppt/slideMasters/_rels/slideMaster1.xml.rels".into(),
            rels(&[
                r("rId1", "slideLayout", "../slideLayouts/slideLayout1.xml"),
                r("rId2", "theme", "../theme/theme1.xml"),
            ]),
        ),
        ("ppt/slideLayouts/slideLayout1.xml".into(), layout()),
        (
            "ppt/slideLayouts/_rels/slideLayout1.xml.rels".into(),
            rels(&[r("rId1", "slideMaster", "../slideMasters/slideMaster1.xml")]),
        ),
        ("ppt/notesMasters/notesMaster1.xml".into(), notes_master()),
        (
            "ppt/notesMasters/_rels/notesMaster1.xml.rels".into(),
            rels(&[r("rId1", "theme", "../theme/theme2.xml")]),
        ),
        ("ppt/theme/theme1.xml".into(), theme("Planer")),
        ("ppt/theme/theme2.xml".into(), theme("Planer notatki")),
    ];
    parts.extend(small_parts().into_iter().map(|(k, v)| (k.to_string(), v)));
    parts.extend(doc_props(e, n).into_iter().map(|(k, v)| (k.to_string(), v)));
    for (i, s) in p.slides.iter().enumerate() {
        let i = i + 1;
        parts.push((format!("ppt/slides/slide{i}.xml"), slide_xml(s, &footer)));
        parts.push((
            format!("ppt/slides/_rels/slide{i}.xml.rels"),
            rels(&[
                r("rId1", "slideLayout", "../slideLayouts/slideLayout1.xml"),
                r(
                    "rId2",
                    "notesSlide",
                    &format!("../notesSlides/notesSlide{i}.xml"),
                ),
            ]),
        ));
        parts.push((
            format!("ppt/notesSlides/notesSlide{i}.xml"),
            notes_xml(s.notes.as_deref().unwrap_or_default()),
        ));
        parts.push((
            format!("ppt/notesSlides/_rels/notesSlide{i}.xml.rels"),
            rels(&[
                r("rId1", "notesMaster", "../notesMasters/notesMaster1.xml"),
                r("rId2", "slide", &format!("../slides/slide{i}.xml")),
            ]),
        ));
    }
    let mut buf = std::io::Cursor::new(Vec::new());
    let mut zip = zip::ZipWriter::new(&mut buf);
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (name, body) in parts {
        zip.start_file(name, opts)
            .map_err(|e| ExportError::Docx(e.to_string()))?;
        zip.write_all(body.as_bytes())
            .map_err(|e| ExportError::Docx(e.to_string()))?;
    }
    zip.finish().map_err(|e| ExportError::Docx(e.to_string()))?;
    Ok(buf.into_inner())
}
