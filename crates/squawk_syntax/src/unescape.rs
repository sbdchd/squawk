use std::fmt;
use std::iter::Peekable;
use std::ops::{Range, RangeInclusive};
use std::str::CharIndices;

use squawk_rowan::TextSize;

use crate::decoded_text::DecodedText;

const HIGH_SURROGATE: RangeInclusive<u32> = 0xD800..=0xDBFF;
const LOW_SURROGATE: RangeInclusive<u32> = 0xDC00..=0xDFFF;
const MAX_CODEPOINT: u32 = 0x0010_FFFF;

struct HighSurrogate {
    range: Range<usize>,
    value: u32,
}

pub enum UnicodeEscapeKind {
    Extended,
    Short,
}

impl UnicodeEscapeKind {
    fn count(&self) -> u32 {
        match self {
            UnicodeEscapeKind::Extended => 6,
            UnicodeEscapeKind::Short => 4,
        }
    }
}

pub enum UnicodeEscError {
    InvalidEscape,
    InvalidSurrogatePair,
    OutOfRange,
    Nul,
    RequiresHexDigits {
        kind: UnicodeEscapeKind,
        escape_char: char,
    },
}

impl fmt::Display for UnicodeEscError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidEscape => f.write_str("invalid Unicode escape sequence"),
            Self::InvalidSurrogatePair => f.write_str("invalid Unicode surrogate pair"),
            Self::OutOfRange => f.write_str("Unicode escape value out of range"),
            Self::Nul => f.write_str("null characters are not allowed in strings"),
            Self::RequiresHexDigits { .. } => f.write_str("incomplete Unicode escape"),
        }
    }
}

impl UnicodeEscError {
    pub fn help(&self) -> Option<String> {
        match self {
            Self::InvalidEscape | Self::InvalidSurrogatePair | Self::OutOfRange | Self::Nul => None,
            Self::RequiresHexDigits { kind, escape_char } => {
                let required = kind.count();
                let plus = match kind {
                    UnicodeEscapeKind::Extended => "+",
                    UnicodeEscapeKind::Short => "",
                };
                let xs = "X".repeat(required as usize);
                Some(format!(
                    "expected {required} hex digits, like `{escape_char}{plus}{xs}`"
                ))
            }
        }
    }
}

pub fn escape_unicode_esc_str<F>(text: &str, escape_char: char, mut callback: F)
where
    F: FnMut(Range<usize>, Result<char, UnicodeEscError>),
{
    let mut chars = text.char_indices().peekable();
    let mut high_surrogate: Option<HighSurrogate> = None;

    while let Some((escape_start, c)) = chars.next() {
        if c != escape_char {
            if let Some(high) = high_surrogate.take() {
                callback(high.range, Err(UnicodeEscError::InvalidSurrogatePair));
            }
            callback(escape_start..escape_start + c.len_utf8(), Ok(c));
            continue;
        }
        let kind = match chars.peek() {
            Some(&(_, c)) if c == escape_char => {
                chars.next();
                if let Some(high) = high_surrogate.take() {
                    callback(high.range, Err(UnicodeEscError::InvalidSurrogatePair));
                }
                let end = escape_start + escape_char.len_utf8() * 2;
                callback(escape_start..end, Ok(escape_char));
                continue;
            }
            Some(&(_, '+')) => {
                chars.next();
                UnicodeEscapeKind::Extended
            }
            Some(&(_, c)) if c.is_ascii_hexdigit() => UnicodeEscapeKind::Short,
            _ => {
                let end = chars
                    .next()
                    .map(|(i, c)| i + c.len_utf8())
                    .unwrap_or(text.len());
                if let Some(high) = high_surrogate.take() {
                    callback(high.range, Err(UnicodeEscError::InvalidSurrogatePair));
                }
                callback(escape_start..end, Err(UnicodeEscError::InvalidEscape));
                continue;
            }
        };
        let mut codepoint: u32 = 0;
        let mut got_all = true;
        let mut last_end = chars.peek().map(|&(i, _)| i).unwrap_or(text.len());
        for _ in 0..kind.count() {
            let radix = 16;
            let Some(&(i, ch)) = chars.peek() else {
                got_all = false;
                break;
            };
            let Some(d) = ch.to_digit(radix) else {
                got_all = false;
                break;
            };
            chars.next();
            codepoint = codepoint * radix + d;
            last_end = i + ch.len_utf8();
        }
        if !got_all {
            if let Some(high) = high_surrogate.take() {
                callback(high.range, Err(UnicodeEscError::InvalidSurrogatePair));
            }
            callback(
                escape_start..last_end,
                Err(UnicodeEscError::RequiresHexDigits { kind, escape_char }),
            );
            continue;
        }
        if let Some(high) = high_surrogate.take() {
            if LOW_SURROGATE.contains(&codepoint) {
                let combined = 0x10000 + ((high.value - 0xD800) << 10) + (codepoint - 0xDC00);
                let ch = char::from_u32(combined).unwrap();
                callback(high.range.start..last_end, Ok(ch));
                continue;
            }
            callback(
                high.range.start..last_end,
                Err(UnicodeEscError::InvalidSurrogatePair),
            );
            continue;
        }
        if codepoint == 0 {
            callback(escape_start..last_end, Err(UnicodeEscError::Nul));
        } else if codepoint > MAX_CODEPOINT {
            callback(escape_start..last_end, Err(UnicodeEscError::OutOfRange));
        } else if HIGH_SURROGATE.contains(&codepoint) {
            high_surrogate = Some(HighSurrogate {
                range: escape_start..last_end,
                value: codepoint,
            });
        } else if LOW_SURROGATE.contains(&codepoint) {
            callback(
                escape_start..last_end,
                Err(UnicodeEscError::InvalidSurrogatePair),
            );
        } else {
            let ch = char::from_u32(codepoint).unwrap();
            callback(escape_start..last_end, Ok(ch));
        }
    }
    if let Some(high) = high_surrogate {
        callback(high.range, Err(UnicodeEscError::InvalidSurrogatePair));
    }
}

pub enum EscUnit {
    Char(char),
    Byte(u8),
}

struct Digits {
    value: u32,
    count: usize,
    end: usize,
}

fn take_digits(
    chars: &mut Peekable<CharIndices<'_>>,
    radix: u32,
    max: usize,
    mut value: u32,
    mut end: usize,
) -> Digits {
    let mut count = 0;
    while count < max
        && let Some((i, d)) = chars.next_if(|&(_, d)| d.is_digit(radix))
    {
        value = value * radix + d.to_digit(radix).unwrap();
        end = i + 1;
        count += 1;
    }
    Digits { value, count, end }
}

pub fn escape_esc_str<F>(text: &str, mut callback: F)
where
    F: FnMut(Range<usize>, Result<EscUnit, UnicodeEscError>),
{
    let mut chars = text.char_indices().peekable();
    let mut high_surrogate: Option<HighSurrogate> = None;

    while let Some((start, c)) = chars.next() {
        let unicode = c == '\\' && matches!(chars.peek(), Some(&(_, 'u' | 'U')));
        if !unicode && let Some(high) = high_surrogate.take() {
            callback(high.range, Err(UnicodeEscError::InvalidSurrogatePair));
        }
        if c == '\'' && chars.next_if(|&(_, next)| next == '\'').is_some() {
            callback(start..start + 2, Ok(EscUnit::Char('\'')));
            continue;
        }
        if c != '\\' {
            callback(start..start + c.len_utf8(), Ok(EscUnit::Char(c)));
            continue;
        }
        let Some((_, next)) = chars.next() else {
            callback(start..start + 1, Ok(EscUnit::Char('\\')));
            break;
        };
        let end = start + 1 + next.len_utf8();
        let simple = match next {
            'b' => Some('\x08'),
            'f' => Some('\x0C'),
            'n' => Some('\n'),
            'r' => Some('\r'),
            't' => Some('\t'),
            _ => None,
        };
        if let Some(ch) = simple {
            callback(start..end, Ok(EscUnit::Char(ch)));
            continue;
        }
        let byte_digits = match next {
            '0'..='7' => Some(take_digits(
                &mut chars,
                8,
                2,
                next.to_digit(8).unwrap(),
                end,
            )),
            'x' if chars.peek().is_some_and(|&(_, d)| d.is_ascii_hexdigit()) => {
                Some(take_digits(&mut chars, 16, 2, 0, end))
            }
            _ => None,
        };
        if let Some(digits) = byte_digits {
            let byte = digits.value.to_le_bytes()[0];
            let result = if byte == 0 {
                Err(UnicodeEscError::Nul)
            } else {
                Ok(EscUnit::Byte(byte))
            };
            callback(start..digits.end, result);
            continue;
        }
        if !matches!(next, 'u' | 'U') {
            callback(start..end, Ok(EscUnit::Char(next)));
            continue;
        }
        let required = if next == 'u' { 4 } else { 8 };
        let digits = take_digits(&mut chars, 16, required, 0, end);
        if digits.count < required {
            if let Some(high) = high_surrogate.take() {
                callback(high.range, Err(UnicodeEscError::InvalidSurrogatePair));
            }
            continue;
        }
        let codepoint = digits.value;
        let end = digits.end;
        if let Some(high) = high_surrogate.take() {
            if LOW_SURROGATE.contains(&codepoint) {
                let combined = 0x10000 + ((high.value - 0xD800) << 10) + (codepoint - 0xDC00);
                let ch = char::from_u32(combined).unwrap();
                callback(high.range.start..end, Ok(EscUnit::Char(ch)));
            } else {
                callback(
                    high.range.start..end,
                    Err(UnicodeEscError::InvalidSurrogatePair),
                );
            }
            continue;
        }
        if codepoint == 0 {
            callback(start..end, Err(UnicodeEscError::Nul));
        } else if codepoint > MAX_CODEPOINT {
            callback(start..end, Err(UnicodeEscError::OutOfRange));
        } else if HIGH_SURROGATE.contains(&codepoint) {
            high_surrogate = Some(HighSurrogate {
                range: start..end,
                value: codepoint,
            });
        } else if LOW_SURROGATE.contains(&codepoint) {
            callback(start..end, Err(UnicodeEscError::InvalidSurrogatePair));
        } else {
            let ch = char::from_u32(codepoint).unwrap();
            callback(start..end, Ok(EscUnit::Char(ch)));
        }
    }
    if let Some(high) = high_surrogate {
        callback(high.range, Err(UnicodeEscError::InvalidSurrogatePair));
    }
}

pub enum EscStrError {
    Unicode(UnicodeEscError),
    InvalidUtf8,
}

#[derive(Default)]
pub struct EscStrValidator {
    bytes: Vec<u8>,
    ranges: Vec<Range<usize>>,
}

impl EscStrValidator {
    pub fn part<F>(&mut self, text: &str, offset: usize, callback: &mut F)
    where
        F: FnMut(Range<usize>, EscStrError),
    {
        escape_esc_str(text, |range, result| {
            let range = offset + range.start..offset + range.end;
            match result {
                Ok(EscUnit::Byte(byte)) => {
                    self.bytes.push(byte);
                    self.ranges.push(range);
                }
                Ok(EscUnit::Char(_)) => self.check_bytes(callback),
                Err(err) => {
                    self.check_bytes(callback);
                    callback(range, EscStrError::Unicode(err));
                }
            }
        });
    }

    pub fn finish<F>(mut self, callback: &mut F)
    where
        F: FnMut(Range<usize>, EscStrError),
    {
        self.check_bytes(callback);
    }

    fn check_bytes<F>(&mut self, callback: &mut F)
    where
        F: FnMut(Range<usize>, EscStrError),
    {
        let mut i = 0;
        for chunk in self.bytes.utf8_chunks() {
            i += chunk.valid().len();
            let len = chunk.invalid().len();
            if len > 0 {
                let range = self.ranges[i].start..self.ranges[i + len - 1].end;
                callback(range, EscStrError::InvalidUtf8);
                i += len;
            }
        }
        self.bytes.clear();
        self.ranges.clear();
    }
}

// https://github.com/postgres/postgres/blob/228a1f9542792c6533ef74c2e7aefad0da1d9a7a/src/backend/parser/parser.c#L350
const fn is_valid_uescape_char(byte: u8) -> bool {
    !byte.is_ascii_hexdigit()
        && byte != b'+'
        && byte != b'\''
        && byte != b'"'
        && !matches!(
            byte,
            b' ' | b'\t' | b'\n' | b'\r' | /* b'\v' */ 0x0B | /* b'\f' */ 0x0C
        )
}

pub fn uescape_char(text: &str) -> Option<char> {
    let inner = text.strip_prefix('\'')?.strip_suffix('\'')?;
    let &[byte] = inner.as_bytes() else {
        return None;
    };
    is_valid_uescape_char(byte).then(|| char::from(byte))
}

pub fn decode_plain_string(inner: &str, start_pos: TextSize, out: &mut DecodedText) {
    let mut chars = inner.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        let pos = start_pos + TextSize::try_from(i).unwrap();
        if c == '\'' && chars.peek().is_some_and(|&(_, next)| next == '\'') {
            chars.next();
        }
        out.push_char(c, pos);
    }
}

struct EscBuffer {
    bytes: Vec<u8>,
    pos: TextSize,
}

impl EscBuffer {
    fn new(pos: TextSize) -> Self {
        Self { bytes: vec![], pos }
    }

    fn push(&mut self, byte: u8, pos: TextSize) {
        if self.bytes.is_empty() {
            self.pos = pos;
        }
        self.bytes.push(byte);
    }

    fn drain(&mut self, out: &mut DecodedText) {
        if self.bytes.is_empty() {
            return;
        }
        match std::str::from_utf8(&self.bytes) {
            Ok(text) => out.push_str(text, self.pos),
            Err(err) if err.error_len().is_some() => {
                out.push_str(&String::from_utf8_lossy(&self.bytes), self.pos);
            }
            Err(_) => return,
        }
        self.bytes.clear();
    }

    fn flush(&mut self, out: &mut DecodedText) {
        if self.bytes.is_empty() {
            return;
        }
        out.push_str(&String::from_utf8_lossy(&self.bytes), self.pos);
        self.bytes.clear();
    }
}

pub fn decode_esc_string(inner: &str, start_pos: TextSize, out: &mut DecodedText) {
    let mut esc = EscBuffer::new(start_pos);
    escape_esc_str(inner, |range, result| {
        let pos = start_pos + TextSize::try_from(range.start).unwrap();
        match result {
            Ok(EscUnit::Byte(byte)) => {
                esc.push(byte, pos);
                esc.drain(out);
            }
            Ok(EscUnit::Char(c)) => {
                esc.flush(out);
                out.push_char(c, pos);
            }
            Err(_) => (),
        }
    });
    esc.flush(out);
}

pub fn decode_unicode_esc_string(
    inner: &str,
    start_pos: TextSize,
    escape_char: char,
    out: &mut DecodedText,
) {
    let mut dequoted = DecodedText::new(start_pos);
    decode_plain_string(inner, start_pos, &mut dequoted);

    escape_unicode_esc_str(dequoted.text(), escape_char, |range, result| {
        if let Ok(ch) = result {
            out.push_char(
                ch,
                dequoted.source_pos(TextSize::try_from(range.start).unwrap()),
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use insta::assert_snapshot;

    use super::*;

    fn unicode_escape_events(text: &str, escape_char: char) -> String {
        let mut events = vec![];

        escape_unicode_esc_str(text, escape_char, |range, result| {
            let entry = match result {
                Ok(ch) => format!("{}..{} ok {ch:?}", range.start, range.end),
                Err(err) => format!("{}..{} err {err}", range.start, range.end),
            };
            events.push(entry);
        });

        events.join("\n")
    }

    fn decode_escape_string(inner: &str) -> String {
        let mut out = DecodedText::new(TextSize::new(0));
        decode_esc_string(inner, TextSize::new(0), &mut out);
        out.into_text()
    }

    fn decode_unicode_escape_string(inner: &str, escape_char: char) -> String {
        let mut out = DecodedText::new(TextSize::new(0));
        decode_unicode_esc_string(inner, TextSize::new(0), escape_char, &mut out);
        out.into_text()
    }

    #[test]
    fn ok() {
        assert_snapshot!(unicode_escape_events(r"hello world", '\\'), @"
        0..1 ok 'h'
        1..2 ok 'e'
        2..3 ok 'l'
        3..4 ok 'l'
        4..5 ok 'o'
        5..6 ok ' '
        6..7 ok 'w'
        7..8 ok 'o'
        8..9 ok 'r'
        9..10 ok 'l'
        10..11 ok 'd'
        ");
    }

    #[test]
    fn incomplete_unicode_escape_breaks_surrogate_pairing() {
        assert_snapshot!(unicode_escape_events(r"\D800\006\DC00", '\\'), @"
        0..5 err invalid Unicode surrogate pair
        5..9 err incomplete Unicode escape
        9..14 err invalid Unicode surrogate pair
        ");
    }

    #[test]
    fn invalid_unicode_escape_breaks_surrogate_pairing() {
        assert_snapshot!(unicode_escape_events(r"\D800\Q\DC00", '\\'), @"
        0..5 err invalid Unicode surrogate pair
        5..7 err invalid Unicode escape sequence
        7..12 err invalid Unicode surrogate pair
        ");
    }

    #[test]
    fn invalid_unicode_escape_does_not_emit_literal_char() {
        assert_snapshot!(unicode_escape_events(r"\0061\Q\0062", '\\'), @"
        0..5 ok 'a'
        5..7 err invalid Unicode escape sequence
        7..12 ok 'b'
        ");
    }

    #[test]
    fn invalid_unicode_escape_works_with_custom_escape_char() {
        assert_snapshot!(unicode_escape_events("!0061!Q!0062", '!'), @"
        0..5 ok 'a'
        5..7 err invalid Unicode escape sequence
        7..12 ok 'b'
        ");
    }

    #[test]
    fn valid_unicode_escape_after_high_surrogate_only_emits_error() {
        assert_snapshot!(unicode_escape_events(r"\D800\0061", '\\'), @"0..10 err invalid Unicode surrogate pair");
    }

    #[test]
    fn decode_escape_string_hex_bytes_as_utf8() {
        assert_snapshot!(decode_escape_string(r"\xC3\xA9"), @"é");
    }

    #[test]
    fn decode_escape_string_skips_nul_byte() {
        assert_snapshot!(decode_escape_string(r"a\000b"), @"ab");
    }

    #[test]
    fn escape_string_incomplete_byte_escape() {
        assert_snapshot!(decode_escape_string(r"\xc3a"), @"�a");
        assert_snapshot!(decode_escape_string(r"\xc3"), @"�");
    }

    #[test]
    fn escape_string_trailing_backslash() {
        assert_snapshot!(decode_escape_string(r"a\"), @r"a\");
        assert_snapshot!(decode_escape_string(r"\xC3\"), @r"�\");
    }

    #[test]
    fn decode_escape_string_surrogate_pair() {
        assert_snapshot!(decode_escape_string(r"\uD83D\uDE00"), @"😀");
    }

    #[test]
    fn decode_unicode_string_collapses_doubled_quotes() {
        assert_snapshot!(decode_unicode_escape_string("a''b", '\\'), @"a'b");
    }
}
