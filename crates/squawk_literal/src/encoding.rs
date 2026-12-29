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
    use super::{Base64Kind, check_base64};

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
