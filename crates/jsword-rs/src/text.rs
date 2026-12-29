//! Turning module bytes into text, as `JSword`'s `SwordUtil.decode` does.

use encoding_rs::WINDOWS_1252;

/// Decode module bytes. `charset` is `WINDOWS-1252` (`JSword`'s name for `Latin-1`) or `UTF-8`.
///
/// For Windows-1252, control characters other than tab, line feed and carriage return, and the
/// bytes undefined in the code page (0x81, 0x8D, 0x8F, 0x90, 0x9D), become a space, as in `JSword`.
/// For UTF-8, invalid bytes become U+FFFD. The raw bytes stay available to callers, so nothing is lost.
#[must_use]
pub fn decode(data: &[u8], charset: &str) -> String {
    if charset == "WINDOWS-1252" {
        let cleaned: Vec<u8> = data
            .iter()
            .map(|&c| {
                let bad = (c < 0x20 && c != 0x09 && c != 0x0A && c != 0x0D)
                    || matches!(c, 0x81 | 0x8D | 0x8F | 0x90 | 0x9D);
                if bad {
                    b' '
                } else {
                    c
                }
            })
            .collect();
        let (s, _, _) = WINDOWS_1252.decode(&cleaned);
        s.into_owned()
    } else {
        String::from_utf8_lossy(data).into_owned()
    }
}

/// Java `String.trim()`.
#[must_use]
pub fn java_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c <= ' ')
}

/// Compare as Java `String.compareTo` does (by UTF-16 code unit).
#[must_use]
pub fn java_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latin1_cleans_controls_and_decodes_high_bytes() {
        assert_eq!(decode(b"a\x01b\xe9", "WINDOWS-1252"), "a b\u{e9}");
        assert_eq!(decode(b"x\x80", "WINDOWS-1252"), "x\u{20ac}");
    }

    #[test]
    fn utf8_replaces_invalid_bytes() {
        assert_eq!(decode(b"a\xffb", "UTF-8"), "a\u{fffd}b");
    }
}
