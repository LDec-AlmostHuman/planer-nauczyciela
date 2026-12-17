//! Simple arithmetic check: a calculation "… = c" written in task texts and answers is recomputed.
//! Only plain numbers, the four operations and brackets; anything else is left to the teacher.
//!
//! Phase 27 (the real-model run of the pilot teacher's test 4, 2026-12-14): the whole calculation is read.
//! Only its last two numbers were, so the correct "(1500 - 1000) / 1000 * 100 = 50%" was reported
//! as "1000 * 100 = 50", and "1 000 * 2 = 2 000" as "000 * 2 = 2".

const OPERATORS: &str = "+-−*×·:/";

fn fmt(x: f64) -> String {
    let r = (x * 100.0).round() / 100.0;
    if r.fract() == 0.0 {
        format!("{r:.0}")
    } else {
        format!("{r}").replace('.', ",")
    }
}

fn is_gap(c: char) -> bool {
    matches!(c, ' ' | '\u{a0}' | '\u{202f}')
}

/// Wrong calculations as (calculation, correct result).
pub fn calc_errors(text: &str) -> Vec<(String, String)> {
    let text = &without_zloty(text);
    let mut out = Vec::new();
    let mut start = 0;
    for (at, _) in text.match_indices('=') {
        if let Some(e) = wrong(&text[start..at], &text[at + 1..]) {
            out.push(e);
        }
        start = at + 1;
    }
    out
}

/// The text without the "zł" after its amounts. 2026-12-15: a worksheet's key said "900 zł + 150 zł
/// + 600 zł + 1200 zł = 3000 zł", and with the currency in it the sum was not read.
fn without_zloty(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find("zł") {
        let (before, after) = (&rest[..i], &rest[i + "zł".len()..]);
        let amount = before
            .trim_end_matches(is_gap)
            .ends_with(|c: char| c.is_ascii_digit());
        if amount && !after.starts_with(char::is_alphanumeric) {
            out.push_str(before.trim_end_matches(is_gap));
        } else {
            out.push_str(&rest[..i + "zł".len()]);
        }
        rest = after;
    }
    out.push_str(rest);
    out
}

/// The calculation at the end of `before`, when it is not what `after` begins with.
fn wrong(before: &str, after: &str) -> Option<(String, String)> {
    let expr = calculation(before)?;
    let after = after.trim_start_matches(is_gap);
    let minus = after.starts_with(['-', '−']);
    let digits = after.trim_start_matches(['-', '−']);
    let (r, len) = number(digits)?;
    let r = if minus { -r } else { r };
    let tail = &digits[len..];
    // "2 + 3 = 4 + 1": the other side is a calculation too.
    let mut next = tail.trim_start_matches(is_gap).chars();
    if next.next().is_some_and(|c| OPERATORS.contains(c))
        && next
            .find(|c| !is_gap(*c))
            .is_some_and(|c| c.is_ascii_digit() || c == '(')
    {
        return None;
    }
    let v = value(expr)?;
    let is = |x: f64| (x - r).abs() <= 0.01 + x.abs() * 1e-6;
    // "15 / 60 = 25%" is right too.
    let percent = tail.trim_start_matches(is_gap).starts_with('%');
    if is(v) || (percent && is(v * 100.0)) {
        return None;
    }
    let shown = &after[..after.len() - tail.len()];
    Some((format!("{expr} = {shown}"), fmt(v)))
}

/// The plain calculation `before` ends with; `None` when something else is a part of it
/// ("B1 + 2", "3x + 2", "10% * 5").
fn calculation(before: &str) -> Option<&str> {
    let part = |c: char| {
        c.is_ascii_digit()
            || is_gap(c)
            || matches!(c, '.' | ',' | '(' | ')')
            || OPERATORS.contains(c)
    };
    let from = before
        .char_indices()
        .rev()
        .take_while(|(_, c)| part(*c))
        .last()?
        .0;
    let outside = before[..from].chars().next_back();
    let mut run = &before[from..];
    // A number glued to a letter belongs to a name or an unknown ("B1", "x2").
    if outside.is_some_and(|c| c.is_alphanumeric() || c == '%')
        && !run.starts_with(is_gap)
        && run.starts_with(|c: char| c.is_ascii_digit() || OPERATORS.contains(c))
    {
        // "Zysk: 2 + 3": the colon ends a word, the calculation begins after it.
        run = run.strip_prefix(':').filter(|r| r.starts_with(is_gap))?;
    }
    // The end of the text before it: "Wynik. 2 + 2", "… 5 zł, 2 + 2".
    run = run.trim_matches(|c: char| is_gap(c) || matches!(c, '.' | ','));
    // "Zadanie 1: 2 + 2" - a label, not a division.
    while let Some(i) = run.find(": ") {
        if run[..i].chars().all(|c| c.is_ascii_digit()) {
            run = run[i + 2..].trim_start_matches(is_gap);
        } else {
            break;
        }
    }
    // A sentence or a list before it: "w 2024. 2 + 2", "1) 2 + 2".
    if let Some(i) = run.rfind(". ").or_else(|| run.rfind(", ")) {
        run = run[i + 2..].trim_start_matches(is_gap);
    }
    if let Some((label, rest)) = run.split_once(") ")
        && label.chars().all(|c| c.is_ascii_digit())
    {
        run = rest.trim_start_matches(is_gap);
    }
    if run.starts_with(|c| OPERATORS.contains(c)) {
        // "- 12 : 4" is a list's line; after a word it is a part of something longer.
        let line = outside.is_none_or(|c| c == '\n');
        run = run
            .strip_prefix(['-', '−'])
            .filter(|_| line)?
            .trim_start_matches(is_gap);
    }
    // One number alone is not a calculation.
    run.contains(|c| OPERATORS.contains(c)).then_some(run)
}

/// The number `s` begins with and its length; "1 000" with the gap between thousands.
fn number(s: &str) -> Option<(f64, usize)> {
    let digits = |s: &str| s.bytes().take_while(u8::is_ascii_digit).count();
    let mut len = digits(s);
    if len == 0 {
        return None;
    }
    let mut whole = s[..len].to_string();
    if len <= 3 {
        while let Some(gap) = s[len..].chars().next().filter(|c| is_gap(*c)) {
            let group = &s[len + gap.len_utf8()..];
            if digits(group) != 3 {
                break;
            }
            whole.push_str(&group[..3]);
            len += gap.len_utf8() + 3;
        }
    }
    if let Some(rest) = s[len..].strip_prefix(['.', ',']) {
        let d = digits(rest);
        if d > 0 {
            whole.push('.');
            whole.push_str(&rest[..d]);
            len += 1 + d;
        }
    }
    Some((whole.parse().ok()?, len))
}

/// The value of a whole expression.
fn value(s: &str) -> Option<f64> {
    let mut p = Parser { rest: s };
    let v = p.sum()?;
    p.skip();
    (p.rest.is_empty() && v.is_finite()).then_some(v)
}

struct Parser<'a> {
    rest: &'a str,
}

impl Parser<'_> {
    fn skip(&mut self) {
        self.rest = self.rest.trim_start_matches(is_gap);
    }

    /// Take the next character when it is one of `set`.
    fn take(&mut self, set: &str) -> Option<char> {
        self.skip();
        let c = self.rest.chars().next().filter(|c| set.contains(*c))?;
        self.rest = &self.rest[c.len_utf8()..];
        Some(c)
    }

    fn sum(&mut self) -> Option<f64> {
        let mut v = self.product()?;
        while let Some(op) = self.take("+-−") {
            let b = self.product()?;
            v = if op == '+' { v + b } else { v - b };
        }
        Some(v)
    }

    fn product(&mut self) -> Option<f64> {
        let mut v = self.factor()?;
        while let Some(op) = self.take("*×·:/") {
            let b = self.factor()?;
            v = if matches!(op, ':' | '/') {
                v / b
            } else {
                v * b
            };
        }
        Some(v)
    }

    fn factor(&mut self) -> Option<f64> {
        if self.take("-−").is_some() {
            return Some(-self.factor()?);
        }
        if self.take("(").is_some() {
            let v = self.sum()?;
            self.take(")")?;
            return Some(v);
        }
        self.skip();
        let (v, len) = number(self.rest)?;
        self.rest = &self.rest[len..];
        Some(v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_amounts_in_zloty_are_added_up() {
        let wrong = "900 zł + 150 zł + 600 zł + 1200 zł = 3000 zł";
        assert_eq!(
            calc_errors(wrong),
            [("900 + 150 + 600 + 1200 = 3000".into(), "2850".into())]
        );
        for right in [
            "20 zł + 10 zł = 30 zł.",
            "1\u{a0}000 zł * 0,4 = 400 zł, reszta: 600 zł",
            "Złoty (zł) = 100 groszy",
            "100 zł + 23% = 123 zł",
            "5 zł za 10 m² = 50 zł",
        ] {
            assert!(calc_errors(right).is_empty(), "{right}");
        }
    }

    #[test]
    fn test_calc_errors_finds_wrong_results_only() {
        assert!(calc_errors("1000 × 3% = 30, czyli 1000 * 0,03 = 30").is_empty());
        assert!(calc_errors("Lata 1832-1834: emigracja. Wynik 2 + 2 = 4.").is_empty());
        let e = calc_errors("Zysk: 1500 * 0,03 = 30 zł; 12 : 4 = 3");
        assert_eq!(e, vec![("1500 * 0,03 = 30".to_string(), "45".to_string())]);
        assert_eq!(calc_errors("7 / 2 = 3")[0].1, "3,5");
    }

    #[test]
    fn test_the_whole_calculation_is_read() {
        for right in [
            "ROI = (1500 - 1000) / 1000 * 100 = 50%",
            "2 + 3 * 4 = 14",
            "1 000 * 2 = 2 000 zł",
            "15 / 60 = 25%",
            "2 + 3 = 4 + 1",
            "Zadanie 1: 2 + 2 = 4",
            "1) 2 + 2 = 4",
            "- 12 : 4 = 3",
            "5 - 8 = -3",
        ] {
            assert!(
                calc_errors(right).is_empty(),
                "{right}: {:?}",
                calc_errors(right)
            );
        }
        assert_eq!(
            calc_errors("Całkowity budżet = (800 + 1200 + 1000) / 1.3 = 1846 zł"),
            vec![(
                "(800 + 1200 + 1000) / 1.3 = 1846".to_string(),
                "2307,69".to_string()
            )]
        );
        assert_eq!(
            calc_errors("Zadanie 1: 2 + 2 = 5"),
            vec![("2 + 2 = 5".to_string(), "4".to_string())]
        );
        assert_eq!(calc_errors("W 2024. 2 + 2 = 5")[0].0, "2 + 2 = 5");
    }

    #[test]
    fn test_what_is_not_plain_numbers_is_left_to_the_teacher() {
        for other in [
            "x + 2 = 5",
            "2x + 3 + 2 = 9",
            "B1+2 = 5",
            "10 / 0 = 5",
            "=SUMA(B2:B10)/2 = 3",
            "data 14.12.2026 = 5",
            "(2 + 3 = 4",
            "=",
            "ą= 3",
        ] {
            assert!(
                calc_errors(other).is_empty(),
                "{other}: {:?}",
                calc_errors(other)
            );
        }
    }
}
