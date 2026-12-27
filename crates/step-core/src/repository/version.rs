//! Module versions: the conf `Version`, compared number by number between the dots.

use std::cmp::Ordering;

/// The version of a module whose conf names none.
pub const DEFAULT: &str = "1.0";

/// A missing part counts as zero (`2` equals `2.0`), and a part that is not a number too.
pub fn compare(a: &str, b: &str) -> Ordering {
    let parts = |v: &str| -> Vec<String> {
        let mut p: Vec<String> = v
            .trim()
            .split('.')
            .map(|s| {
                let digits: String = s.chars().take_while(char::is_ascii_digit).collect();
                digits.trim_start_matches('0').to_owned()
            })
            .collect();
        while p.last().is_some_and(String::is_empty) {
            p.pop();
        }
        p
    };
    // Without leading zeros, the longer number is the larger one, whatever its size.
    let (a, b) = (parts(a), parts(b));
    let key =
        |p: &[String]| -> Vec<(usize, String)> { p.iter().map(|s| (s.len(), s.clone())).collect() };
    key(&a).cmp(&key(&b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_are_compared_as_numbers() {
        assert_eq!(compare("2.10", "2.9"), Ordering::Greater);
        assert_eq!(compare("384.0", "141.0"), Ordering::Greater);
        assert_eq!(compare("2", "2.0.0"), Ordering::Equal);
        assert_eq!(compare("1.02", "1.2"), Ordering::Equal);
        assert_eq!(compare("1.0", "1.0.1"), Ordering::Less);
        assert_eq!(compare("99999999999999999999.1", "2"), Ordering::Greater);
    }
}
