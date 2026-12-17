//! Phase 21 (the pilot teacher: "Arkusz kalkulacyjny"): the spreadsheet as XLSX, written as plain
//! SpreadsheetML like the presentation - no template file and no extra library. Two files from
//! one content: the pupils' file, where formula cells are empty and yellow, and the teacher's key,
//! where they hold the formulas (computed when the file is opened) and a "Klucz" sheet lists them.
//! The first sheet, "Polecenia", carries the title, the tasks, the AI notice and the footer.

use super::StudioExport;
use super::pptx_parts::{DECL, esc};
use crate::{AI_NOTICE, ExportError};
use domain::studio::{SheetData, Spreadsheet};
use std::io::Write;
use zip::write::SimpleFileOptions;

const MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const PKG_REL: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const CT: &str = "application/vnd.openxmlformats-officedocument";

/// Cell styles (index into `cellXfs`).
const BOLD: u8 = 1;
const TO_FILL: u8 = 2;
const WRAP: u8 = 3;
const MUTED: u8 = 4;

const STYLES: &str = r#"<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
<fonts count="3"><font><sz val="11"/><name val="Calibri"/></font><font><b/><sz val="11"/><name val="Calibri"/></font><font><sz val="9"/><color rgb="FF666666"/><name val="Calibri"/></font></fonts>
<fills count="3"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill><fill><patternFill patternType="solid"><fgColor rgb="FFFFF2CC"/><bgColor indexed="64"/></patternFill></fill></fills>
<borders count="2"><border><left/><right/><top/><bottom/><diagonal/></border><border><left style="thin"/><right style="thin"/><top style="thin"/><bottom style="thin"/><diagonal/></border></borders>
<cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs>
<cellXfs count="5"><xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/><xf numFmtId="0" fontId="1" fillId="0" borderId="0" xfId="0" applyFont="1"/><xf numFmtId="0" fontId="0" fillId="2" borderId="1" xfId="0" applyFill="1" applyBorder="1"/><xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0" applyAlignment="1"><alignment wrapText="1" vertical="top"/></xf><xf numFmtId="0" fontId="2" fillId="0" borderId="0" xfId="0" applyFont="1"/></cellXfs>
</styleSheet>"#;

/// Column name of a 0-based index: A, B, ..., Z, AA, ...
pub fn column(mut i: usize) -> String {
    let mut s = Vec::new();
    loop {
        s.push(b'A' + (i % 26) as u8);
        if i < 26 {
            break;
        }
        i = i / 26 - 1;
    }
    s.reverse();
    String::from_utf8(s).unwrap_or_default()
}

/// A number as written by the assistant ("12", "-3,5", "0.25"), for a numeric cell.
fn number(v: &str) -> Option<String> {
    let t = v.trim().replace(',', ".");
    let digits = t.strip_prefix('-').unwrap_or(&t);
    let ok = !digits.is_empty()
        && digits.chars().all(|c| c.is_ascii_digit() || c == '.')
        && digits.matches('.').count() <= 1
        && !digits.starts_with('.')
        && !digits.ends_with('.');
    ok.then_some(t)
}

/// One cell; `None` leaves it out. Only data sheets have formulas (`formulas`); elsewhere a
/// leading "=" is plain text, e.g. a formula listed in the key.
fn cell(r: &str, value: &str, style: u8, key: bool, formulas: bool) -> Option<String> {
    let v = value.trim();
    if let Some(f) = v.strip_prefix('=').filter(|_| formulas) {
        return Some(if key {
            format!(r#"<c r="{r}" s="{TO_FILL}"><f>{}</f></c>"#, esc(f))
        } else {
            format!(r#"<c r="{r}" s="{TO_FILL}"/>"#)
        });
    }
    if v.is_empty() {
        return None;
    }
    let s = if style == 0 {
        String::new()
    } else {
        format!(r#" s="{style}""#)
    };
    Some(match number(v) {
        Some(n) if style != BOLD => format!(r#"<c r="{r}"{s}><v>{n}</v></c>"#),
        _ => format!(
            r#"<c r="{r}"{s} t="inlineStr"><is><t xml:space="preserve">{}</t></is></c>"#,
            esc(v)
        ),
    })
}

/// A sheet from rows of (value, style).
fn sheet_xml(rows: &[Vec<(String, u8)>], widths: &[f32], key: bool, formulas: bool) -> String {
    let cols: String = widths
        .iter()
        .enumerate()
        .map(|(i, w)| {
            format!(
                r#"<col min="{0}" max="{0}" width="{w}" customWidth="1"/>"#,
                i + 1
            )
        })
        .collect();
    let body: String = rows
        .iter()
        .enumerate()
        .map(|(ri, row)| {
            let cells: String = row
                .iter()
                .enumerate()
                .filter_map(|(ci, (v, st))| {
                    cell(&format!("{}{}", column(ci), ri + 1), v, *st, key, formulas)
                })
                .collect();
            format!(r#"<row r="{}">{cells}</row>"#, ri + 1)
        })
        .collect();
    let cols = if cols.is_empty() {
        String::new()
    } else {
        format!("<cols>{cols}</cols>")
    };
    format!("{DECL}<worksheet xmlns=\"{MAIN}\">{cols}<sheetData>{body}</sheetData></worksheet>")
}

/// Sheet names: Excel's limits (31 characters, no `[]:*?/\`), unique, "Polecenia" and "Klucz"
/// kept for the fixed sheets.
fn names(sheets: &[SheetData]) -> Vec<String> {
    let mut used = vec!["polecenia".to_string(), "klucz".to_string()];
    let mut out = Vec::new();
    for (i, s) in sheets.iter().enumerate() {
        let clean: String = s
            .name
            .chars()
            .filter(|c| !"[]:*?/\\".contains(*c))
            .take(28)
            .collect();
        let base = match clean.trim() {
            "" => format!("Arkusz{}", i + 1),
            t => t.to_string(),
        };
        let mut name = base.clone();
        let mut n = 2;
        while used.contains(&name.to_lowercase()) {
            name = format!("{base} {n}");
            n += 1;
        }
        used.push(name.to_lowercase());
        out.push(name);
    }
    out
}

fn tasks_sheet(e: &StudioExport, s: &Spreadsheet, key: bool) -> String {
    let title = if key {
        format!("{} - klucz dla nauczyciela", s.title)
    } else {
        s.title.clone()
    };
    let mut rows = vec![
        vec![(title, BOLD)],
        vec![(e.context_line.clone(), MUTED)],
        vec![(String::new(), 0)],
    ];
    rows.extend(
        s.tasks
            .iter()
            .enumerate()
            .map(|(i, t)| vec![(format!("{}. {}", i + 1, t.trim()), WRAP)]),
    );
    if !key {
        rows.push(vec![(String::new(), 0)]);
        rows.push(vec![("Żółte komórki uzupełnij formułami.".into(), 0)]);
    }
    rows.push(vec![(String::new(), 0)]);
    rows.push(vec![(AI_NOTICE.into(), MUTED)]);
    rows.push(vec![(e.meta.footer(), MUTED)]);
    sheet_xml(&rows, &[110.0], key, false)
}

fn data_sheet(s: &SheetData, key: bool) -> String {
    let rows: Vec<Vec<(String, u8)>> = s
        .rows
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let style = if i == 0 { BOLD } else { 0 };
            r.iter().map(|v| (v.clone(), style)).collect()
        })
        .collect();
    let n = s.rows.iter().map(Vec::len).max().unwrap_or(1);
    sheet_xml(&rows, &vec![16.0; n], key, true)
}

/// "Klucz": every formula with its place.
fn key_sheet(s: &Spreadsheet, names: &[String]) -> String {
    let mut rows = vec![vec![
        ("Arkusz".to_string(), BOLD),
        ("Komórka".to_string(), BOLD),
        ("Formuła".to_string(), BOLD),
    ]];
    for (sheet, name) in s.sheets.iter().zip(names) {
        for (ri, row) in sheet.rows.iter().enumerate() {
            for (ci, v) in row.iter().enumerate() {
                if v.trim().starts_with('=') {
                    rows.push(vec![
                        (name.clone(), 0),
                        (format!("{}{}", column(ci), ri + 1), 0),
                        (v.trim().to_string(), 0),
                    ]);
                }
            }
        }
    }
    sheet_xml(&rows, &[22.0, 12.0, 60.0], true, false)
}

fn package(parts: &[(String, String)]) -> Result<Vec<u8>, ExportError> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let err = |e: &dyn std::fmt::Display| ExportError::Docx(format!("xlsx: {e}"));
    for (name, xml) in parts {
        zip.start_file(name.as_str(), opts).map_err(|e| err(&e))?;
        zip.write_all(xml.as_bytes()).map_err(|e| err(&e))?;
    }
    Ok(zip.finish().map_err(|e| err(&e))?.into_inner())
}

/// Build `arkusz-kalkulacyjny.xlsx` (pupils) or, with `key`, `arkusz-kalkulacyjny-klucz.xlsx`.
pub fn studio_xlsx(e: &StudioExport, key: bool) -> Result<Vec<u8>, ExportError> {
    let s: Spreadsheet = e.typed()?;
    let data_names = names(&s.sheets);
    let mut sheets: Vec<(String, String)> = vec![("Polecenia".into(), tasks_sheet(e, &s, key))];
    sheets.extend(
        s.sheets
            .iter()
            .zip(&data_names)
            .map(|(d, n)| (n.clone(), data_sheet(d, key))),
    );
    if key {
        sheets.push(("Klucz".into(), key_sheet(&s, &data_names)));
    }
    let n = sheets.len();
    let list: String = sheets
        .iter()
        .enumerate()
        .map(|(i, (name, _))| {
            format!(
                r#"<sheet name="{}" sheetId="{}" r:id="rId{}"/>"#,
                esc(name),
                i + 1,
                i + 1
            )
        })
        .collect();
    let workbook = format!(
        "{DECL}<workbook xmlns=\"{MAIN}\" xmlns:r=\"{REL}\"><sheets>{list}</sheets><calcPr calcId=\"191029\" fullCalcOnLoad=\"1\"/></workbook>"
    );
    let mut wb_rels: String = (1..=n)
        .map(|i| format!(r#"<Relationship Id="rId{i}" Type="{REL}/worksheet" Target="worksheets/sheet{i}.xml"/>"#))
        .collect();
    wb_rels.push_str(&format!(
        r#"<Relationship Id="rId{}" Type="{REL}/styles" Target="styles.xml"/>"#,
        n + 1
    ));
    let overrides: String = (1..=n)
        .map(|i| format!(r#"<Override PartName="/xl/worksheets/sheet{i}.xml" ContentType="{CT}.spreadsheetml.worksheet+xml"/>"#))
        .collect();
    let types = format!(
        "{DECL}<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
<Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
<Default Extension=\"xml\" ContentType=\"application/xml\"/>\
<Override PartName=\"/xl/workbook.xml\" ContentType=\"{CT}.spreadsheetml.sheet.main+xml\"/>\
<Override PartName=\"/xl/styles.xml\" ContentType=\"{CT}.spreadsheetml.styles+xml\"/>{overrides}\
<Override PartName=\"/docProps/core.xml\" ContentType=\"application/vnd.openxmlformats-package.core-properties+xml\"/></Types>"
    );
    let root = format!(
        "{DECL}<Relationships xmlns=\"{PKG_REL}\"><Relationship Id=\"rId1\" Type=\"{REL}/officeDocument\" Target=\"xl/workbook.xml\"/>\
<Relationship Id=\"rId2\" Type=\"{PKG_REL}/metadata/core-properties\" Target=\"docProps/core.xml\"/></Relationships>"
    );
    let when = e.meta.generated_at.format("%Y-%m-%dT%H:%M:%SZ");
    let core = format!(
        "{DECL}<cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:dcterms=\"http://purl.org/dc/terms/\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">\
<dc:title>{}</dc:title><dc:creator>Planer nauczyciela</dc:creator><cp:keywords>AI-generated</cp:keywords><dc:description>{}</dc:description>\
<dcterms:created xsi:type=\"dcterms:W3CDTF\">{when}</dcterms:created></cp:coreProperties>",
        esc(&s.title),
        esc(AI_NOTICE)
    );
    let mut parts = vec![
        ("[Content_Types].xml".to_string(), types),
        ("_rels/.rels".to_string(), root),
        ("docProps/core.xml".to_string(), core),
        ("xl/workbook.xml".to_string(), workbook),
        (
            "xl/_rels/workbook.xml.rels".to_string(),
            format!("{DECL}<Relationships xmlns=\"{PKG_REL}\">{wb_rels}</Relationships>"),
        ),
        ("xl/styles.xml".to_string(), format!("{DECL}{STYLES}")),
    ];
    for (i, (_, xml)) in sheets.into_iter().enumerate() {
        parts.push((format!("xl/worksheets/sheet{}.xml", i + 1), xml));
    }
    package(&parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_columns_numbers_and_names() {
        assert_eq!(column(0), "A");
        assert_eq!(column(25), "Z");
        assert_eq!(column(26), "AA");
        assert_eq!(column(27), "AB");
        assert_eq!(number("12,5").as_deref(), Some("12.5"));
        assert_eq!(number("-3").as_deref(), Some("-3"));
        assert_eq!(number("12 zł"), None);
        assert_eq!(number("1.2.3"), None);
        let sheets = [
            SheetData {
                name: "Klucz".into(),
                rows: vec![],
            },
            SheetData {
                name: "Dane: [maj]".into(),
                rows: vec![],
            },
            SheetData {
                name: "".into(),
                rows: vec![],
            },
        ];
        assert_eq!(names(&sheets), ["Klucz 2", "Dane maj", "Arkusz3"]);
    }

    #[test]
    fn test_pupils_cells_are_empty_and_the_key_holds_formulas() {
        assert_eq!(
            cell("C2", "=A2*B2", 0, false, true).unwrap(),
            r#"<c r="C2" s="2"/>"#
        );
        assert_eq!(
            cell("C2", "=A2*B2", 0, true, true).unwrap(),
            r#"<c r="C2" s="2"><f>A2*B2</f></c>"#
        );
        let text = r#"<c r="C2" t="inlineStr"><is><t xml:space="preserve">=A2*B2</t></is></c>"#;
        assert_eq!(cell("C2", "=A2*B2", 0, true, false).unwrap(), text);
        assert_eq!(
            cell("A1", "Cena", BOLD, false, true).unwrap(),
            r#"<c r="A1" s="1" t="inlineStr"><is><t xml:space="preserve">Cena</t></is></c>"#
        );
        assert_eq!(
            cell("B2", "4,5", 0, false, true).unwrap(),
            r#"<c r="B2"><v>4.5</v></c>"#
        );
        assert!(cell("B3", "  ", 0, false, true).is_none());
    }
}
