#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnistrError {
    InvalidEscape,
    InvalidCodePoint(u32),
    InvalidSurrogatePair,
}

pub fn check_unistr(text: &str) -> Result<(), UnistrError> {
    let mut rest = text.as_bytes();
    let mut pair_first = false;
    while let Some(position) = rest.iter().position(|byte| *byte == b'\\') {
        if pair_first && position > 0 {
            return Err(UnistrError::InvalidSurrogatePair);
        }
        rest = &rest[position..];
        if rest.get(1) == Some(&b'\\') {
            if pair_first {
                return Err(UnistrError::InvalidSurrogatePair);
            }
            rest = &rest[2..];
            continue;
        }
        let (digits, offset) = match rest.get(1) {
            Some(b'u') if hex_digits(&rest[2..], 4) => (4, 2),
            Some(b'+') if hex_digits(&rest[2..], 6) => (6, 2),
            Some(b'U') if hex_digits(&rest[2..], 8) => (8, 2),
            _ if hex_digits(&rest[1..], 4) => (4, 1),
            _ => return Err(UnistrError::InvalidEscape),
        };
        let value = rest[offset..offset + digits]
            .iter()
            .fold(0u32, |value, digit| {
                (value << 4) | char::from(*digit).to_digit(16).unwrap_or(0)
            });
        if value == 0 || value > 0x10_ffff {
            return Err(UnistrError::InvalidCodePoint(value));
        }
        let second = (0xdc00..=0xdfff).contains(&value);
        if pair_first != second {
            return Err(UnistrError::InvalidSurrogatePair);
        }
        pair_first = (0xd800..=0xdbff).contains(&value);
        rest = &rest[offset + digits..];
    }
    if pair_first {
        return Err(UnistrError::InvalidSurrogatePair);
    }
    Ok(())
}

fn hex_digits(bytes: &[u8], count: usize) -> bool {
    bytes
        .get(..count)
        .is_some_and(|digits| digits.iter().all(u8::is_ascii_hexdigit))
}

#[cfg(test)]
mod tests {
    use super::{UnistrError, check_unistr};

    #[test]
    fn escapes() {
        assert_eq!(check_unistr("abc"), Ok(()));
        assert_eq!(check_unistr(r"\\"), Ok(()));
        assert_eq!(check_unistr(r"d\0061t\+000061"), Ok(()));
        assert_eq!(check_unistr(r"\u0061\U00000061"), Ok(()));
        assert_eq!(check_unistr(r"\0061x"), Ok(()));

        assert_eq!(check_unistr(r"\u"), Err(UnistrError::InvalidEscape));
        assert_eq!(check_unistr(r"\"), Err(UnistrError::InvalidEscape));
        assert_eq!(check_unistr(r"\006"), Err(UnistrError::InvalidEscape));
        assert_eq!(check_unistr(r"\+00006"), Err(UnistrError::InvalidEscape));
        assert_eq!(check_unistr(r"\x"), Err(UnistrError::InvalidEscape));

        assert_eq!(check_unistr(r"\d83d\de00"), Ok(()));
        assert_eq!(check_unistr(r"\ud83d\+00de00"), Ok(()));
        assert_eq!(
            check_unistr(r"\d800"),
            Err(UnistrError::InvalidSurrogatePair)
        );
        assert_eq!(
            check_unistr(r"\dc00"),
            Err(UnistrError::InvalidSurrogatePair)
        );
        assert_eq!(
            check_unistr(r"\d800x"),
            Err(UnistrError::InvalidSurrogatePair)
        );
        assert_eq!(
            check_unistr(r"\d800\\"),
            Err(UnistrError::InvalidSurrogatePair)
        );
        assert_eq!(
            check_unistr(r"\d800\0061"),
            Err(UnistrError::InvalidSurrogatePair)
        );

        assert_eq!(
            check_unistr(r"\0000"),
            Err(UnistrError::InvalidCodePoint(0))
        );
        assert_eq!(
            check_unistr(r"\U00110000"),
            Err(UnistrError::InvalidCodePoint(0x11_0000))
        );
    }
}
