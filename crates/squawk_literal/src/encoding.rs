#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Hex,
    Base64,
    Base64Url,
    Escape,
}

impl Format {
    pub fn parse(text: &str) -> Option<Self> {
        if text.eq_ignore_ascii_case("hex") {
            Some(Self::Hex)
        } else if text.eq_ignore_ascii_case("base64") {
            Some(Self::Base64)
        } else if text.eq_ignore_ascii_case("base64url") {
            Some(Self::Base64Url)
        } else if text.eq_ignore_ascii_case("escape") {
            Some(Self::Escape)
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Base64Kind {
    Standard,
    Url,
}

pub fn check_base64(text: &str, kind: Base64Kind) -> bool {
    let mut position = 0;
    let mut padding = false;
    for byte in text.bytes() {
        match byte {
            b' ' | b'\t' | b'\n' | b'\r' => continue,
            b'=' => {
                if !padding {
                    if !matches!(position, 2 | 3) {
                        return false;
                    }
                    padding = true;
                }
            }
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'+' | b'/' => {}
            b'-' | b'_' if kind == Base64Kind::Url => {}
            _ => return false,
        }
        position = (position + 1) % 4;
    }
    position == 0 || (kind == Base64Kind::Url && matches!(position, 2 | 3))
}

#[cfg(test)]
mod tests {
    use super::{Base64Kind, Format, check_base64};

    #[test]
    fn format_names() {
        assert_eq!(Format::parse("HEX"), Some(Format::Hex));
        assert_eq!(Format::parse("base64"), Some(Format::Base64));
        assert_eq!(Format::parse("Base64Url"), Some(Format::Base64Url));
        assert_eq!(Format::parse("escape"), Some(Format::Escape));
        assert_eq!(Format::parse(" hex "), None);
        assert_eq!(Format::parse("nope"), None);
    }

    #[test]
    fn standard() {
        for text in [
            "",
            "YQ==",
            "YWI=",
            "YWJj",
            "Y Q = =\n",
            "YR==",
            "YQ==Yg==",
            "YQ======",
        ] {
            assert!(check_base64(text, Base64Kind::Standard), "{text}");
        }
        for text in [
            "a",
            "YQ",
            "=AAA",
            "A===",
            "YWJ?",
            "YWJé",
            "YW-_",
            "YWJj\u{000c}",
        ] {
            assert!(!check_base64(text, Base64Kind::Standard), "{text}");
        }
    }

    #[test]
    fn url() {
        for text in ["YQ", "YWI", "YW-_", "YQ==", "YW+/"] {
            assert!(check_base64(text, Base64Kind::Url), "{text}");
        }
        assert!(!check_base64("a", Base64Kind::Url));
    }
}
