//! Fixed parts of the PPTX package: content types, relationships, theme, slide master, blank
//! layout and notes master. Slides use explicit shapes, so the master stays minimal.

/// Namespaces of PresentationML parts.
pub const NS: &str = r#"xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main""#;
const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const PKG_REL: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const CLR_MAP: &str = r#"bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" accent2="accent2" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink""#;
/// Empty group header of a shape tree.
pub const TREE_HEAD: &str = r#"<p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>"#;

/// XML declaration.
pub const DECL: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";

/// Escape text for XML.
pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Relationships part from (id, type suffix, target).
pub fn rels(items: &[(String, &str, String)]) -> String {
    let body: String = items
        .iter()
        .map(|(id, t, target)| {
            format!(r#"<Relationship Id="{id}" Type="{REL}/{t}" Target="{target}"/>"#)
        })
        .collect();
    format!("{DECL}<Relationships xmlns=\"{PKG_REL}\">{body}</Relationships>")
}

/// Root relationships.
pub fn root_rels() -> String {
    format!(
        "{DECL}<Relationships xmlns=\"{PKG_REL}\"><Relationship Id=\"rId1\" Type=\"{REL}/officeDocument\" Target=\"ppt/presentation.xml\"/>\
<Relationship Id=\"rId2\" Type=\"{PKG_REL}/metadata/core-properties\" Target=\"docProps/core.xml\"/>\
<Relationship Id=\"rId3\" Type=\"{REL}/extended-properties\" Target=\"docProps/app.xml\"/>\
<Relationship Id=\"rId4\" Type=\"{REL}/custom-properties\" Target=\"docProps/custom.xml\"/></Relationships>"
    )
}

/// Content types for `n` slides.
pub fn content_types(n: usize) -> String {
    let ct = "application/vnd.openxmlformats-officedocument";
    let mut o = format!(
        "{DECL}<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
<Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
<Default Extension=\"xml\" ContentType=\"application/xml\"/>\
<Override PartName=\"/ppt/presentation.xml\" ContentType=\"{ct}.presentationml.presentation.main+xml\"/>\
<Override PartName=\"/ppt/slideMasters/slideMaster1.xml\" ContentType=\"{ct}.presentationml.slideMaster+xml\"/>\
<Override PartName=\"/ppt/slideLayouts/slideLayout1.xml\" ContentType=\"{ct}.presentationml.slideLayout+xml\"/>\
<Override PartName=\"/ppt/notesMasters/notesMaster1.xml\" ContentType=\"{ct}.presentationml.notesMaster+xml\"/>\
<Override PartName=\"/ppt/theme/theme1.xml\" ContentType=\"{ct}.theme+xml\"/>\
<Override PartName=\"/ppt/theme/theme2.xml\" ContentType=\"{ct}.theme+xml\"/>\
<Override PartName=\"/ppt/presProps.xml\" ContentType=\"{ct}.presentationml.presProps+xml\"/>\
<Override PartName=\"/ppt/viewProps.xml\" ContentType=\"{ct}.presentationml.viewProps+xml\"/>\
<Override PartName=\"/ppt/tableStyles.xml\" ContentType=\"{ct}.presentationml.tableStyles+xml\"/>\
<Override PartName=\"/docProps/core.xml\" ContentType=\"application/vnd.openxmlformats-package.core-properties+xml\"/>\
<Override PartName=\"/docProps/app.xml\" ContentType=\"{ct}.extended-properties+xml\"/>\
<Override PartName=\"/docProps/custom.xml\" ContentType=\"{ct}.custom-properties+xml\"/>"
    );
    for i in 1..=n {
        o.push_str(&format!("<Override PartName=\"/ppt/slides/slide{i}.xml\" ContentType=\"{ct}.presentationml.slide+xml\"/>"));
        o.push_str(&format!("<Override PartName=\"/ppt/notesSlides/notesSlide{i}.xml\" ContentType=\"{ct}.presentationml.notesSlide+xml\"/>"));
    }
    o + "</Types>"
}

/// Theme (green palette of the portal, DejaVu-safe fonts).
pub fn theme(name: &str) -> String {
    let fill = r#"<a:solidFill><a:schemeClr val="phClr"/></a:solidFill>"#;
    let line = r#"<a:ln w="9525"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln>"#;
    format!(
        "{DECL}<a:theme xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" name=\"{name}\"><a:themeElements>\
<a:clrScheme name=\"Planer\"><a:dk1><a:srgbClr val=\"1E2421\"/></a:dk1><a:lt1><a:srgbClr val=\"FFFFFF\"/></a:lt1>\
<a:dk2><a:srgbClr val=\"1F4D3A\"/></a:dk2><a:lt2><a:srgbClr val=\"EEF4F1\"/></a:lt2><a:accent1><a:srgbClr val=\"1F4D3A\"/></a:accent1>\
<a:accent2><a:srgbClr val=\"C8873A\"/></a:accent2><a:accent3><a:srgbClr val=\"4F7C6A\"/></a:accent3><a:accent4><a:srgbClr val=\"8FB3A3\"/></a:accent4>\
<a:accent5><a:srgbClr val=\"6B7672\"/></a:accent5><a:accent6><a:srgbClr val=\"A94F3B\"/></a:accent6><a:hlink><a:srgbClr val=\"1F4D3A\"/></a:hlink>\
<a:folHlink><a:srgbClr val=\"4F7C6A\"/></a:folHlink></a:clrScheme><a:fontScheme name=\"Planer\">\
<a:majorFont><a:latin typeface=\"Calibri\"/><a:ea typeface=\"\"/><a:cs typeface=\"\"/></a:majorFont>\
<a:minorFont><a:latin typeface=\"Calibri\"/><a:ea typeface=\"\"/><a:cs typeface=\"\"/></a:minorFont></a:fontScheme>\
<a:fmtScheme name=\"Planer\"><a:fillStyleLst>{fill}{fill}{fill}</a:fillStyleLst><a:lnStyleLst>{line}{line}{line}</a:lnStyleLst>\
<a:effectStyleLst><a:effectStyle><a:effectLst/></a:effectStyle><a:effectStyle><a:effectLst/></a:effectStyle><a:effectStyle><a:effectLst/></a:effectStyle></a:effectStyleLst>\
<a:bgFillStyleLst>{fill}{fill}{fill}</a:bgFillStyleLst></a:fmtScheme></a:themeElements></a:theme>"
    )
}

/// Slide master with one blank layout.
pub fn master() -> String {
    format!(
        "{DECL}<p:sldMaster {NS}><p:cSld><p:bg><p:bgPr><a:solidFill><a:srgbClr val=\"FFFFFF\"/></a:solidFill><a:effectLst/></p:bgPr></p:bg>\
<p:spTree>{TREE_HEAD}</p:spTree></p:cSld><p:clrMap {CLR_MAP}/><p:sldLayoutIdLst><p:sldLayoutId id=\"2147483649\" r:id=\"rId1\"/></p:sldLayoutIdLst></p:sldMaster>"
    )
}

/// Blank layout.
pub fn layout() -> String {
    format!(
        "{DECL}<p:sldLayout {NS} type=\"blank\" preserve=\"1\"><p:cSld name=\"Pusty\"><p:spTree>{TREE_HEAD}</p:spTree></p:cSld>\
<p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sldLayout>"
    )
}

/// Notes master (portrait page, no placeholders - notes slides position their own shapes).
pub fn notes_master() -> String {
    format!(
        "{DECL}<p:notesMaster {NS}><p:cSld><p:spTree>{TREE_HEAD}</p:spTree></p:cSld><p:clrMap {CLR_MAP}/></p:notesMaster>"
    )
}

/// Presentation properties, view properties and table styles.
pub fn small_parts() -> [(&'static str, String); 3] {
    [
        (
            "ppt/presProps.xml",
            format!("{DECL}<p:presentationPr {NS}/>"),
        ),
        (
            "ppt/viewProps.xml",
            format!("{DECL}<p:viewPr {NS}><p:gridSpacing cx=\"76200\" cy=\"76200\"/></p:viewPr>"),
        ),
        (
            "ppt/tableStyles.xml",
            format!(
                "{DECL}<a:tblStyleLst xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" def=\"{{5C22544A-7EE6-4342-B048-85BDC9FD1C3A}}\"/>"
            ),
        ),
    ]
}
