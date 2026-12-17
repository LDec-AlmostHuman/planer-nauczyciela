//! Plan wynikowy - requirements per unit on five levels (landscape table).

use crate::docx_util::{base, cell, cell_lines, heading, pack, para};
use crate::{ExportData, ExportError};
use docx_rs::{Table, TableRow};
use domain::materials::Requirements;

const W: [usize; 6] = [2600, 2400, 2400, 2400, 2400, 2400];

/// Level labels with their items, konieczne -> wykraczające.
pub fn levels(r: &Requirements) -> [(&'static str, &Vec<String>); 5] {
    [
        ("Konieczne (dopuszczający)", &r.konieczne),
        ("Podstawowe (dostateczny)", &r.podstawowe),
        ("Rozszerzające (dobry)", &r.rozszerzajace),
        ("Dopełniające (bardzo dobry)", &r.dopelniajace),
        ("Wykraczające (celujący)", &r.wykraczajace),
    ]
}

/// Build `plan-wynikowy.docx`.
pub fn plan_docx(d: &ExportData) -> Result<Vec<u8>, ExportError> {
    let doc = base(d, true, "Plan wynikowy")
        .add_paragraph(heading("Plan wynikowy", 32))
        .add_paragraph(para(&d.class_line()))
        .add_paragraph(para(&format!(
            "Rok szkolny {} | nauczyciel: {}",
            d.school_year, d.teacher_name
        )));
    let empty = Requirements::default();
    let mut header = vec![cell("Dział", W[0], true)];
    for (i, (label, _)) in levels(&empty).iter().enumerate() {
        header.push(cell(label, W[i + 1], true));
    }
    let mut rows = vec![TableRow::new(header)];
    for (index, title, m) in d.units_with_materials() {
        let mut row = vec![cell(&format!("{index}. {title}"), W[0], false)];
        for (i, (_, items)) in levels(&m.requirements).iter().enumerate() {
            row.push(cell_lines(items, W[i + 1]));
        }
        rows.push(TableRow::new(row));
    }
    pack(doc.add_table(Table::new(rows)))
}
