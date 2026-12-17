//! Phase 21 (the pilot teacher: "Arkusz kalkulacyjny"): formulas of the spreadsheet. The XLSX file stores
//! formulas with English function names and a comma between arguments - a Polish name (SUMA,
//! JEŻELI) or a semicolon makes the cell an error when the file is opened, so both are errors
//! here, before the teacher downloads anything. A reference outside the sheet's data is a
//! warning.

use super::checks::{Check, check};
use serde_json::{Value, json};

/// Functions a school spreadsheet needs (English names, as stored in the file).
const FUNCTIONS: [&str; 58] = [
    "ABS",
    "AND",
    "AVERAGE",
    "AVERAGEIF",
    "CEILING",
    "CONCAT",
    "CONCATENATE",
    "COUNT",
    "COUNTA",
    "COUNTBLANK",
    "COUNTIF",
    "COUNTIFS",
    "DATE",
    "DAY",
    "FLOOR",
    "FV",
    "HLOOKUP",
    "IF",
    "IFERROR",
    "IFS",
    "INDEX",
    "INT",
    "LARGE",
    "LEFT",
    "LEN",
    "LOWER",
    "MATCH",
    "MAX",
    "MEDIAN",
    "MID",
    "MIN",
    "MOD",
    "MONTH",
    "NOT",
    "NPV",
    "OR",
    "PERCENTILE",
    "PMT",
    "POWER",
    "PRODUCT",
    "PV",
    "RANK",
    "RATE",
    "RIGHT",
    "ROUND",
    "ROUNDDOWN",
    "ROUNDUP",
    "SMALL",
    "SQRT",
    "STDEV",
    "SUM",
    "SUMIF",
    "SUMIFS",
    "SUMPRODUCT",
    "TEXT",
    "TODAY",
    "UPPER",
    "YEAR",
];

/// Function names in a formula (a name followed by "("), outside quoted text.
fn functions(f: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut word = String::new();
    let mut quoted = false;
    for c in f.chars() {
        if c == '"' {
            quoted = !quoted;
        }
        if quoted {
            word.clear();
            continue;
        }
        if c.is_alphanumeric() || c == '.' || c == '_' {
            word.push(c);
        } else {
            if c == '(' && !word.is_empty() {
                out.push(word.to_uppercase());
            }
            word.clear();
        }
    }
    out
}

/// A semicolon outside quoted text (the Polish argument separator).
fn semicolon(f: &str) -> bool {
    let mut quoted = false;
    f.chars().any(|c| {
        if c == '"' {
            quoted = !quoted;
        }
        !quoted && c == ';'
    })
}

/// Cell references (column index, row number) outside quoted text, skipping other sheets.
fn references(f: &str) -> Vec<(usize, usize)> {
    if f.contains('!') {
        return Vec::new();
    }
    let chars: Vec<char> = f.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    let mut quoted = false;
    while i < chars.len() {
        let c = chars[i];
        if c == '"' {
            quoted = !quoted;
        }
        let starts = !quoted
            && c.is_ascii_uppercase()
            && (i == 0 || !(chars[i - 1].is_alphanumeric() || chars[i - 1] == '_'));
        if !starts {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < chars.len() && j - i < 3 && (chars[j].is_ascii_uppercase() || chars[j] == '$') {
            j += 1;
        }
        let letters: String = chars[i..j].iter().filter(|c| **c != '$').collect();
        let mut k = j;
        while k < chars.len() && (chars[k].is_ascii_digit() || (k == j && chars[k] == '$')) {
            k += 1;
        }
        let digits: String = chars[j..k].iter().filter(|c| c.is_ascii_digit()).collect();
        let ends = k >= chars.len() || !(chars[k].is_alphanumeric() || chars[k] == '(');
        if !letters.is_empty() && letters.len() <= 2 && !digits.is_empty() && ends {
            let col = letters
                .bytes()
                .fold(0usize, |n, b| n * 26 + usize::from(b - b'A' + 1));
            out.push((col - 1, digits.parse().unwrap_or(0)));
        }
        i = k.max(i + 1);
    }
    out
}

/// Formula checks of every sheet.
pub fn run(sheet: &Value, out: &mut Vec<Check>) {
    let sheets = sheet.get("sheets").and_then(Value::as_array);
    for sh in sheets.map_or(&[][..], Vec::as_slice) {
        let name = sh.get("name").and_then(Value::as_str).unwrap_or_default();
        let rows = sh
            .get("rows")
            .and_then(Value::as_array)
            .map_or(&[][..], Vec::as_slice);
        let width = rows
            .iter()
            .filter_map(Value::as_array)
            .map(Vec::len)
            .max()
            .unwrap_or(0);
        for (ri, row) in rows.iter().enumerate() {
            for (ci, v) in row
                .as_array()
                .map_or(&[][..], Vec::as_slice)
                .iter()
                .enumerate()
            {
                let Some(f) = v.as_str().map(str::trim).and_then(|v| v.strip_prefix('=')) else {
                    continue;
                };
                let cell = format!("{}{}", column(ci), ri + 1);
                let at = |extra: Value| {
                    let mut p = json!({ "sheet": name, "cell": cell });
                    if let (Some(p), Some(e)) = (p.as_object_mut(), extra.as_object()) {
                        p.extend(e.clone());
                    }
                    p
                };
                if let Some(bad) = functions(f)
                    .into_iter()
                    .find(|n| !FUNCTIONS.contains(&n.as_str()))
                {
                    let p = at(json!({ "name": bad }));
                    out.push(check(
                        "error",
                        "formula_function",
                        Some("spreadsheet"),
                        None,
                        p,
                    ));
                }
                if semicolon(f) {
                    let p = at(json!({}));
                    out.push(check(
                        "error",
                        "formula_separator",
                        Some("spreadsheet"),
                        None,
                        p,
                    ));
                }
                let outside = references(f)
                    .into_iter()
                    .any(|(c, r)| c >= width || r == 0 || r > rows.len());
                if outside {
                    let p = at(json!({}));
                    out.push(check(
                        "warning",
                        "formula_ref",
                        Some("spreadsheet"),
                        None,
                        p,
                    ));
                }
            }
        }
    }
}

fn column(mut i: usize) -> String {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_functions_separators_and_references() {
        assert_eq!(functions("SUM(B2:B5)*ROUND(C2,2)"), ["SUM", "ROUND"]);
        assert_eq!(functions("IF(A2>0,\"SUMA(\",0)"), ["IF"]);
        assert!(semicolon("SUMA(B2;B3)") && !semicolon("IF(A1>0,\"a;b\",0)"));
        assert_eq!(
            references("A2*$B$10+SUM(C1:C3)"),
            [(0, 2), (1, 10), (2, 1), (2, 3)]
        );
        assert!(references("Dane!A1").is_empty());
        assert!(references("ROUND(A1,2)").contains(&(0, 1)));
    }

    #[test]
    fn test_spreadsheet_formula_checks() {
        let sheet = json!({ "sheets": [{ "name": "Dane", "rows": [
            ["Cena", "Ilość", "Wartość"],
            ["10", "3", "=A2*B2"],
            ["5", "2", "=SUMA(A3;B3)"],
            ["", "", "=A2*D9"]
        ]}]});
        let mut out = Vec::new();
        run(&sheet, &mut out);
        let codes: Vec<&str> = out.iter().map(|c| c.code).collect();
        assert_eq!(
            codes,
            ["formula_function", "formula_separator", "formula_ref"]
        );
        assert_eq!(out[0].params["cell"], "C3");
        assert_eq!(out[0].params["name"], "SUMA");
    }
}
