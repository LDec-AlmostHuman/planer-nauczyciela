//! Slide and notes-page drawing for the PPTX writer: text boxes with explicit positions (inches
//! converted to EMU), the slide layout (title, rule, bullets, example box, footer) and notes.

use super::pptx_parts::{DECL, NS, TREE_HEAD, esc};
use crate::AI_NOTICE;
use domain::studio::Slide;

const EMU: f64 = 914_400.0;
const TEXT: &str = "1E2421";
const GREEN: &str = "1F4D3A";
const MUTED: &str = "6B7672";

fn emu(inches: f64) -> i64 {
    (inches * EMU).round() as i64
}

/// One run paragraph; `bullet` adds a round bullet with a hanging indent.
fn para(text: &str, size: u32, bold: bool, color: &str, bullet: bool) -> String {
    let ppr = if bullet {
        r#"<a:pPr marL="342900" indent="-342900"><a:spcBef><a:spcPts val="600"/></a:spcBef><a:buFont typeface="Arial"/><a:buChar char="•"/></a:pPr>"#
    } else {
        r#"<a:pPr><a:spcBef><a:spcPts val="300"/></a:spcBef><a:buNone/></a:pPr>"#
    };
    let b = if bold { r#" b="1""# } else { "" };
    format!(
        r#"<a:p>{ppr}<a:r><a:rPr lang="pl-PL" sz="{}"{b} dirty="0"><a:solidFill><a:srgbClr val="{color}"/></a:solidFill></a:rPr><a:t>{}</a:t></a:r></a:p>"#,
        size * 100,
        // Polish typography (Phase 14): no-break spaces in slide text.
        esc(&domain::typography::polish(text))
    )
}

/// Text box shape with optional fill.
fn shape(
    id: u32,
    name: &str,
    pos: (f64, f64, f64, f64),
    fill: Option<&str>,
    anchor: &str,
    paras: &str,
) -> String {
    let fill = fill.map_or("<a:noFill/>".to_string(), |c| {
        format!(r#"<a:solidFill><a:srgbClr val="{c}"/></a:solidFill>"#)
    });
    let body = if paras.is_empty() {
        "<a:p><a:endParaRPr lang=\"pl-PL\"/></a:p>"
    } else {
        paras
    };
    format!(
        r#"<p:sp><p:nvSpPr><p:cNvPr id="{id}" name="{name}"/><p:cNvSpPr txBox="1"/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="{}" y="{}"/><a:ext cx="{}" cy="{}"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom>{fill}</p:spPr><p:txBody><a:bodyPr wrap="square" lIns="91440" rIns="91440" tIns="45720" bIns="45720" anchor="{anchor}"><a:normAutofit/></a:bodyPr><a:lstStyle/>{body}</p:txBody></p:sp>"#,
        emu(pos.0),
        emu(pos.1),
        emu(pos.2),
        emu(pos.3)
    )
}

/// The largest of `sizes` (points) at which `texts` fit a box of `w` x `h` inches, one paragraph
/// per text. Phase 20 (the pilot teacher: slide text ran over the footer): the size was chosen only by the
/// number of bullets and the box relied on "shrink on overflow", which PowerPoint applies but
/// Keynote ignores. Estimate: a character is about half the font size wide, a line 1.2 x the size,
/// plus a little space between paragraphs.
pub fn fit_size(texts: &[&str], w: f64, h: f64, sizes: &[u32]) -> u32 {
    let room = h * 72.0;
    for &size in sizes {
        let pt = f64::from(size);
        let per_line = ((w * 72.0) / (pt * 0.5)).floor().max(1.0);
        let lines: f64 = texts
            .iter()
            .map(|t| (t.chars().count() as f64 / per_line).ceil().max(1.0))
            .sum();
        if lines * pt * 1.2 + texts.len() as f64 * 4.0 <= room {
            return size;
        }
    }
    sizes.last().copied().unwrap_or(12)
}

/// One slide: title, accent rule, bullets, optional example box, AI notice and footer.
pub fn slide_xml(s: &Slide, footer: &str) -> String {
    let body_w = if s.example.is_some() { 7.4 } else { 12.13 };
    let texts: Vec<&str> = s.bullets.iter().map(String::as_str).collect();
    let size = fit_size(&texts, body_w - 0.2, 4.6, &[22, 20, 18, 16, 14, 12]);
    let bullets: String = s
        .bullets
        .iter()
        .map(|b| para(b, size, false, TEXT, true))
        .collect();
    let mut tree = shape(
        2,
        "Tytuł",
        (0.6, 0.4, 12.13, 1.05),
        None,
        "b",
        &para(&s.title, 32, true, GREEN, false),
    );
    tree.push_str(&shape(
        3,
        "Linia",
        (0.6, 1.52, 1.2, 0.06),
        Some("C8873A"),
        "t",
        "",
    ));
    tree.push_str(&shape(
        4,
        "Treść",
        (0.6, 1.8, body_w, 4.8),
        None,
        "t",
        &bullets,
    ));
    if let Some(x) = &s.example {
        let ex_size = fit_size(&["Przykład", x.as_str()], 4.23, 4.6, &[18, 16, 14, 12]);
        let ex = para("Przykład", 16, true, GREEN, false) + &para(x, ex_size, false, TEXT, false);
        tree.push_str(&shape(
            5,
            "Przykład",
            (8.3, 1.8, 4.43, 4.8),
            Some("EEF4F1"),
            "t",
            &ex,
        ));
    }
    let foot = para(AI_NOTICE, 9, false, MUTED, false) + &para(footer, 9, false, MUTED, false);
    tree.push_str(&shape(
        6,
        "Stopka",
        (0.6, 6.78, 12.13, 0.6),
        None,
        "b",
        &foot,
    ));
    format!(
        "{DECL}<p:sld {NS}><p:cSld><p:spTree>{TREE_HEAD}{tree}</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sld>"
    )
}

/// Notes page with the slide image placeholder and the speaker notes.
pub fn notes_xml(notes: &str) -> String {
    let image = format!(
        r#"<p:sp><p:nvSpPr><p:cNvPr id="2" name="Obraz slajdu"/><p:cNvSpPr><a:spLocks noGrp="1" noRot="1" noChangeAspect="1"/></p:cNvSpPr><p:nvPr><p:ph type="sldImg"/></p:nvPr></p:nvSpPr><p:spPr><a:xfrm><a:off x="{}" y="{}"/><a:ext cx="{}" cy="{}"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr></p:sp>"#,
        emu(0.75),
        emu(0.75),
        emu(6.0),
        emu(3.375)
    );
    let paras: String = notes
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| para(l, 12, false, TEXT, false))
        .collect();
    let body = if paras.is_empty() {
        "<a:p><a:endParaRPr lang=\"pl-PL\"/></a:p>".to_string()
    } else {
        paras
    };
    let text = format!(
        r#"<p:sp><p:nvSpPr><p:cNvPr id="3" name="Notatki"/><p:cNvSpPr><a:spLocks noGrp="1"/></p:cNvSpPr><p:nvPr><p:ph type="body" idx="1"/></p:nvPr></p:nvSpPr><p:spPr><a:xfrm><a:off x="{}" y="{}"/><a:ext cx="{}" cy="{}"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr/><a:lstStyle/>{body}</p:txBody></p:sp>"#,
        emu(0.75),
        emu(4.4),
        emu(6.0),
        emu(5.6)
    );
    format!(
        "{DECL}<p:notes {NS}><p:cSld><p:spTree>{TREE_HEAD}{image}{text}</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:notes>"
    )
}

#[cfg(test)]
mod tests {
    use super::fit_size;

    const SIZES: [u32; 6] = [22, 20, 18, 16, 14, 12];

    #[test]
    fn test_short_slides_keep_the_large_size_and_long_ones_shrink() {
        assert_eq!(fit_size(&["Krótko", "Dwa punkty"], 11.9, 4.6, &SIZES), 22);
        let long = "Uczniowie analizują przykłady kampanii reklamowych i porównują ich zasięg, częstotliwość oraz koszt dotarcia do grupy docelowej.";
        let many = [long; 6];
        let size = fit_size(&many, 7.2, 4.6, &SIZES);
        assert!(size < 22, "{size}");
        // The chosen size really fits by the same estimate, the next larger one does not.
        let fits = |pt: u32| {
            let per_line = ((7.2 * 72.0) / (f64::from(pt) * 0.5)).floor();
            let lines = 6.0 * (long.chars().count() as f64 / per_line).ceil();
            lines * f64::from(pt) * 1.2 + 24.0 <= 4.6 * 72.0
        };
        assert!(fits(size));
        assert!(size == 22 || !fits(SIZES[SIZES.iter().position(|s| *s == size).unwrap() - 1]));
    }
}
