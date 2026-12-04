//! Birth/survival rules in B/S notation, such as `B3/S23`.

/// The ways a rule string can be invalid.
#[derive(Debug, PartialEq)]
pub enum RuleError {
    /// The text is not in the form `B<digits>/S<digits>`.
    BadFormat,
    /// A neighbor count was not a digit from 0 to 8.
    BadDigit(char),
}

/// A birth/survival rule for a cellular automaton.
#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    /// `birth[n]` is true if a dead cell with `n` live neighbors is born.
    birth: [bool; 9],
    /// `survive[n]` is true if a live cell with `n` live neighbors survives.
    survive: [bool; 9],
}

impl Rule {
    /// Reads a rule written like `B3/S23`.
    ///
    /// # Errors
    /// Returns a [`RuleError`] if the text is not valid B/S notation.
    pub fn parse(text: &str) -> Result<Rule, RuleError> {
        let parts: Vec<&str> = text.split('/').collect();
        if parts.len() != 2 {
            return Err(RuleError::BadFormat);
        }
        let birth = parse_counts(parts[0], 'B')?;
        let survive = parse_counts(parts[1], 'S')?;
        Ok(Rule { birth, survive })
    }

    /// Decides whether a cell is alive in the next round.
    pub fn next_state(&self, alive: bool, neighbors: usize) -> bool {
        if neighbors > 8 {
            return false;
        }
        if alive {
            self.survive[neighbors]
        } else {
            self.birth[neighbors]
        }
    }
}

/// Reads one half of a rule, such as `B3` or `S23`.
fn parse_counts(part: &str, letter: char) -> Result<[bool; 9], RuleError> {
    let mut chars = part.chars();
    if chars.next() != Some(letter) {
        return Err(RuleError::BadFormat);
    }
    let mut table = [false; 9];
    for c in chars {
        match c.to_digit(10) {
            Some(d) if d <= 8 => table[d as usize] = true,
            _ => return Err(RuleError::BadDigit(c)),
        }
    }
    Ok(table)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_game_of_life() {
        let rule = Rule::parse("B3/S23").unwrap();
        assert!(rule.next_state(false, 3));
        assert!(!rule.next_state(false, 2));
        assert!(rule.next_state(true, 2));
        assert!(rule.next_state(true, 3));
        assert!(!rule.next_state(true, 4));
    }

    #[test]
    fn parses_cave_rule() {
        let rule = Rule::parse("B5678/S5678").unwrap();
        assert!(rule.next_state(false, 5));
        assert!(rule.next_state(true, 8));
        assert!(!rule.next_state(true, 4));
    }

    #[test]
    fn rejects_bad_rules() {
        assert_eq!(Rule::parse("B3"), Err(RuleError::BadFormat));
        assert_eq!(Rule::parse("S23/B3"), Err(RuleError::BadFormat));
        assert_eq!(Rule::parse("B9/S23"), Err(RuleError::BadDigit('9')));
        assert_eq!(Rule::parse("B3/S2x"), Err(RuleError::BadDigit('x')));
    }
}
