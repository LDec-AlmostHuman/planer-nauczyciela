//! Phase 23 Stage 2, step H2: a pupil's place in a class - the register number ("numer w
//! dzienniku") and a 4-digit PIN printed on a slip. Planer keeps no name: the teacher reads
//! "nr 7" and finds the pupil in the school's e-register.

/// The highest register number (a class of up to 60).
pub const MAX_NUMBER: i16 = 60;

/// Digits of a PIN.
pub const PIN_LEN: usize = 4;

/// A register number Planer accepts.
pub fn valid_number(n: i16) -> bool {
    (1..=MAX_NUMBER).contains(&n)
}

/// A PIN as typed: exactly four digits, spaces around it ignored.
pub fn normalize_pin(typed: &str) -> Option<String> {
    let t = typed.trim();
    (t.len() == PIN_LEN && t.bytes().all(|b| b.is_ascii_digit())).then(|| t.to_string())
}

/// The numbers to add so that the class has `1..=count`, given the ones it has.
pub fn missing_numbers(have: &[i16], count: i16) -> Vec<i16> {
    (1..=count.min(MAX_NUMBER))
        .filter(|n| !have.contains(n))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_register_numbers_and_pins() {
        assert!(valid_number(1) && valid_number(60));
        assert!(!valid_number(0) && !valid_number(61));
        assert_eq!(normalize_pin(" 0427 ").as_deref(), Some("0427"));
        for bad in ["427", "04271", "04a7", "", "٠٤٢٧"] {
            assert_eq!(normalize_pin(bad), None, "{bad}");
        }
    }

    #[test]
    fn test_only_the_missing_numbers_are_added() {
        assert_eq!(missing_numbers(&[], 3), vec![1, 2, 3]);
        assert_eq!(missing_numbers(&[1, 2, 5], 6), vec![3, 4, 6]);
        assert_eq!(missing_numbers(&[1, 2, 3], 2), Vec::<i16>::new());
        assert_eq!(missing_numbers(&[], 99).len(), 60);
    }
}
