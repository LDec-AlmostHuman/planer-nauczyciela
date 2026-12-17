//! Counting the items of a streamed JSON answer: objects opened at a given depth.

/// Brace depth of streamed JSON, outside strings.
#[derive(Debug, Default)]
pub(super) struct Scan {
    depth: u32,
    in_string: bool,
    escaped: bool,
}

impl Scan {
    /// Feed text; returns how many objects opened at `at` depth.
    pub(super) fn feed(&mut self, text: &str, at: u32) -> u32 {
        let mut opened = 0;
        for c in text.chars() {
            if self.in_string {
                match (self.escaped, c) {
                    (true, _) => self.escaped = false,
                    (false, '\\') => self.escaped = true,
                    (false, '"') => self.in_string = false,
                    _ => {}
                }
                continue;
            }
            match c {
                '"' => self.in_string = true,
                '{' => {
                    self.depth += 1;
                    opened += u32::from(self.depth == at);
                }
                '}' => self.depth = self.depth.saturating_sub(1),
                _ => {}
            }
        }
        opened
    }
}
