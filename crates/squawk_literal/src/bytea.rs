use text_size::{TextRange, TextSize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ByteaInputError {
    InvalidHexDigit { range: TextRange },
    OddHexDigits,
    InvalidEscape { range: TextRange },
}

// see: https://github.com/postgres/postgres/blob/b82d69abf64fc0c2fc6fdd491d7cecb8244680c2/src/backend/utils/adt/bytea.c#L201
pub fn check_bytea(text: &str) -> Result<(), ByteaInputError> {
    decoded_len(text).map(|_| ())
}

pub fn decoded_len(text: &str) -> Result<usize, ByteaInputError> {
    match text.strip_prefix(r"\x") {
        Some(hex) => check_hex(hex, 2),
        None => check_escape(text),
    }
}

pub fn hex_decoded_len(text: &str) -> Result<usize, ByteaInputError> {
    check_hex(text, 0)
}

fn char_range(text: &str, offset: usize) -> TextRange {
    let c = text[offset..].chars().next().unwrap_or_default();
    TextRange::at(TextSize::try_from(offset).unwrap(), TextSize::of(c))
}

// see: https://github.com/postgres/postgres/blob/b82d69abf64fc0c2fc6fdd491d7cecb8244680c2/src/backend/utils/adt/encode.c#L271
fn check_hex(hex: &str, start: usize) -> Result<usize, ByteaInputError> {
    let bytes = hex.as_bytes();
    let mut i = 0;
    let mut len = 0;
    while i < bytes.len() {
        if matches!(bytes[i], b' ' | b'\n' | b'\t' | b'\r') {
            i += 1;
            continue;
        }
        for _ in 0..2 {
            let Some(byte) = bytes.get(i) else {
                return Err(ByteaInputError::OddHexDigits);
            };
            if !byte.is_ascii_hexdigit() {
                let mut range = char_range(hex, i);
                range += TextSize::try_from(start).unwrap();
                return Err(ByteaInputError::InvalidHexDigit { range });
            }
            i += 1;
        }
        len += 1;
    }
    Ok(len)
}

fn check_escape(text: &str) -> Result<usize, ByteaInputError> {
    let bytes = text.as_bytes();
    let mut i = 0;
    let mut len = 0;
    while i < bytes.len() {
        len += 1;
        if bytes[i] != b'\\' {
            i += 1;
            continue;
        }
        if let Some([b'0'..=b'3', b'0'..=b'7', b'0'..=b'7']) = bytes.get(i + 1..i + 4) {
            i += 4;
            continue;
        }
        if bytes.get(i + 1) == Some(&b'\\') {
            i += 2;
            continue;
        }
        let end = match text[i + 1..].chars().next() {
            Some(c) => i + 1 + c.len_utf8(),
            None => i + 1,
        };
        let range = TextRange::new(
            TextSize::try_from(i).unwrap(),
            TextSize::try_from(end).unwrap(),
        );
        return Err(ByteaInputError::InvalidEscape { range });
    }
    Ok(len)
}

#[cfg(test)]
mod tests {
    use text_size::{TextRange, TextSize};

    use super::{ByteaInputError, check_bytea};

    fn range(start: u32, len: u32) -> TextRange {
        TextRange::at(TextSize::new(start), TextSize::new(len))
    }

    #[test]
    fn decoded_lengths() {
        assert_eq!(super::decoded_len(r"\x"), Ok(0));
        assert_eq!(super::decoded_len(r"\x12 34"), Ok(2));
        assert_eq!(super::decoded_len(r"\000\\"), Ok(2));
        assert_eq!(super::decoded_len("é"), Ok(2));
    }

    #[test]
    fn hex() {
        assert_eq!(check_bytea(r"\x"), Ok(()));
        assert_eq!(check_bytea(r"\x1234"), Ok(()));
        assert_eq!(check_bytea(r"\xDEADbeef"), Ok(()));
        assert_eq!(check_bytea("\\x12 34\n\t\r56 "), Ok(()));
        assert_eq!(check_bytea(r"\x123"), Err(ByteaInputError::OddHexDigits));
        assert_eq!(
            check_bytea(r"\x12g4"),
            Err(ByteaInputError::InvalidHexDigit { range: range(4, 1) })
        );
        assert_eq!(
            check_bytea(r"\x 1 2"),
            Err(ByteaInputError::InvalidHexDigit { range: range(4, 1) })
        );
        assert_eq!(
            check_bytea(r"\x1é"),
            Err(ByteaInputError::InvalidHexDigit { range: range(3, 2) })
        );
    }

    #[test]
    fn escape() {
        assert_eq!(check_bytea(""), Ok(()));
        assert_eq!(check_bytea("abc"), Ok(()));
        assert_eq!(check_bytea(r"abc\377\\"), Ok(()));
        assert_eq!(check_bytea(r"\000"), Ok(()));
        assert_eq!(
            check_bytea(r"\X12"),
            Err(ByteaInputError::InvalidEscape { range: range(0, 2) })
        );
        assert_eq!(
            check_bytea(r"abc\"),
            Err(ByteaInputError::InvalidEscape { range: range(3, 1) })
        );
        assert_eq!(
            check_bytea(r"abc\9"),
            Err(ByteaInputError::InvalidEscape { range: range(3, 2) })
        );
        assert_eq!(
            check_bytea(r"abc\400"),
            Err(ByteaInputError::InvalidEscape { range: range(3, 2) })
        );
        assert_eq!(
            check_bytea(r"abc\37"),
            Err(ByteaInputError::InvalidEscape { range: range(3, 2) })
        );
        assert_eq!(
            check_bytea(r" \x12"),
            Err(ByteaInputError::InvalidEscape { range: range(1, 2) })
        );
    }
}
