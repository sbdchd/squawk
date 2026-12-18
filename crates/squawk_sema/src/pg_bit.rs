use squawk_rowan::{TextRange, TextSize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BitInputError {
    InvalidBinaryDigit { range: TextRange },
    InvalidHexDigit { range: TextRange },
}

// see: https://github.com/postgres/postgres/blob/b82d69abf64fc0c2fc6fdd491d7cecb8244680c2/src/backend/utils/adt/varbit.c#L147
pub(crate) fn parse_bit(text: &str) -> Result<usize, BitInputError> {
    let (hex, start) = match text.as_bytes().first() {
        Some(b'b' | b'B') => (false, 1),
        Some(b'x' | b'X') => (true, 1),
        _ => (false, 0),
    };
    let mut len = 0;
    for (offset, c) in text[start..].char_indices() {
        let valid = if hex {
            c.is_ascii_hexdigit()
        } else {
            matches!(c, '0' | '1')
        };
        if !valid {
            let start = TextSize::try_from(start + offset).unwrap();
            let range = TextRange::at(start, TextSize::of(c));
            return Err(if hex {
                BitInputError::InvalidHexDigit { range }
            } else {
                BitInputError::InvalidBinaryDigit { range }
            });
        }
        len += if hex { 4 } else { 1 };
    }
    Ok(len)
}

#[cfg(test)]
mod tests {
    use squawk_rowan::{TextRange, TextSize};

    use super::{BitInputError, parse_bit};

    fn range(start: u32, len: u32) -> TextRange {
        TextRange::at(TextSize::new(start), TextSize::new(len))
    }

    #[test]
    fn bits() {
        assert_eq!(parse_bit(""), Ok(0));
        assert_eq!(parse_bit("101"), Ok(3));
        assert_eq!(parse_bit("b101"), Ok(3));
        assert_eq!(parse_bit("B"), Ok(0));
        assert_eq!(parse_bit("x1f"), Ok(8));
        assert_eq!(parse_bit("XaF0"), Ok(12));
        assert_eq!(
            parse_bit("102"),
            Err(BitInputError::InvalidBinaryDigit { range: range(2, 1) })
        );
        assert_eq!(
            parse_bit("b1é"),
            Err(BitInputError::InvalidBinaryDigit { range: range(2, 2) })
        );
        assert_eq!(
            parse_bit(" 1"),
            Err(BitInputError::InvalidBinaryDigit { range: range(0, 1) })
        );
        assert_eq!(
            parse_bit("x1g"),
            Err(BitInputError::InvalidHexDigit { range: range(2, 1) })
        );
    }
}
