use std::cell::Cell;
use std::fmt;

use serde::de::{DeserializeSeed, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};
use text_size::{TextRange, TextSize};

use crate::numeric::{self, NumericInputError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JsonType {
    Json,
    Jsonb,
}

impl fmt::Display for JsonType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            JsonType::Json => "json",
            JsonType::Jsonb => "jsonb",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JsonInputError {
    InvalidSyntax { range: Option<TextRange> },
    InvalidSurrogate { range: TextRange },
    UnsupportedEscape { range: TextRange },
    NumericOverflow { range: TextRange },
}

// see: https://github.com/postgres/postgres/blob/b82d69abf64fc0c2fc6fdd491d7cecb8244680c2/src/common/jsonapi.c#L745
pub fn check_json(text: &str, ty: JsonType) -> Result<(), JsonInputError> {
    if let Err(error) = serde_json::from_str::<IgnoredAny>(text) {
        return Err(JsonInputError::InvalidSyntax {
            range: syntax_error_range(text, &error),
        });
    }
    match ty {
        JsonType::Json => Ok(()),
        JsonType::Jsonb => check_jsonb(text),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplicateKey {
    pub key: String,
    pub range: Option<TextRange>,
}

pub fn duplicate_key(text: &str) -> Option<DuplicateKey> {
    let duplicate = Cell::new(None);
    let mut deserializer = serde_json::Deserializer::from_str(text);
    let _ = UniqueKeys {
        text,
        duplicate: &duplicate,
    }
    .deserialize(&mut deserializer);
    duplicate.into_inner()
}

#[derive(Clone, Copy)]
struct UniqueKeys<'a> {
    text: &'a str,
    duplicate: &'a Cell<Option<DuplicateKey>>,
}

impl<'de> DeserializeSeed<'de> for UniqueKeys<'_> {
    type Value = ();

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<(), D::Error> {
        deserializer.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for UniqueKeys<'_> {
    type Value = ();

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a json value")
    }

    fn visit_bool<E>(self, _: bool) -> Result<(), E> {
        Ok(())
    }

    fn visit_i64<E>(self, _: i64) -> Result<(), E> {
        Ok(())
    }

    fn visit_u64<E>(self, _: u64) -> Result<(), E> {
        Ok(())
    }

    fn visit_f64<E>(self, _: f64) -> Result<(), E> {
        Ok(())
    }

    fn visit_str<E>(self, _: &str) -> Result<(), E> {
        Ok(())
    }

    fn visit_unit<E>(self) -> Result<(), E> {
        Ok(())
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<(), A::Error> {
        while seq.next_element_seed(self)?.is_some() {}
        Ok(())
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<(), A::Error> {
        let mut keys: Vec<String> = vec![];
        while let Some(key) = map.next_key_seed(KeySeed { text: self.text })? {
            if keys.contains(&key.key) {
                let first = self.duplicate.take();
                self.duplicate.set(first.or(Some(key)));
            } else {
                keys.push(key.key);
            }
            map.next_value_seed(self)?;
        }
        Ok(())
    }
}

struct KeySeed<'a> {
    text: &'a str,
}

impl<'de> DeserializeSeed<'de> for KeySeed<'_> {
    type Value = DuplicateKey;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<DuplicateKey, D::Error> {
        deserializer.deserialize_str(self)
    }
}

impl<'de> Visitor<'de> for KeySeed<'_> {
    type Value = DuplicateKey;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a json object key")
    }

    fn visit_borrowed_str<E>(self, key: &'de str) -> Result<DuplicateKey, E> {
        Ok(DuplicateKey {
            key: key.to_owned(),
            range: quoted_range(self.text, key),
        })
    }

    fn visit_str<E>(self, key: &str) -> Result<DuplicateKey, E> {
        Ok(DuplicateKey {
            key: key.to_owned(),
            range: None,
        })
    }
}

fn quoted_range(text: &str, key: &str) -> Option<TextRange> {
    let start = (key.as_ptr() as usize).checked_sub(text.as_ptr() as usize)?;
    let end = start + key.len();
    if start == 0 || end >= text.len() {
        return None;
    }
    Some(text_range(start - 1, end + 1))
}

// see: https://github.com/postgres/postgres/blob/b82d69abf64fc0c2fc6fdd491d7cecb8244680c2/src/backend/utils/adt/jsonb.c#L371
fn check_jsonb(text: &str) -> Result<(), JsonInputError> {
    let bytes = text.as_bytes();
    let mut i = 0;
    while let Some(&byte) = bytes.get(i) {
        match byte {
            b'"' => i = check_jsonb_string(bytes, i + 1)?,
            b'-' | b'0'..=b'9' => {
                let start = i;
                while bytes.get(i).is_some_and(|byte| {
                    matches!(byte, b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
                }) {
                    i += 1;
                }
                if numeric::check_numeric(&text[start..i], None)
                    == Err(NumericInputError::FormatOverflow)
                {
                    return Err(JsonInputError::NumericOverflow {
                        range: text_range(start, i),
                    });
                }
            }
            _ => i += 1,
        }
    }
    Ok(())
}

// see: https://github.com/postgres/postgres/blob/b82d69abf64fc0c2fc6fdd491d7cecb8244680c2/src/common/jsonapi.c#L2013
fn check_jsonb_string(bytes: &[u8], mut i: usize) -> Result<usize, JsonInputError> {
    loop {
        match bytes.get(i) {
            Some(b'"') | None => return Ok(i + 1),
            Some(b'\\') => {
                let Some(code) = unicode_escape(bytes, i) else {
                    i += 2;
                    continue;
                };
                let range = text_range(i, i + 6);
                match code {
                    0 => return Err(JsonInputError::UnsupportedEscape { range }),
                    0xD800..=0xDBFF => {
                        if !unicode_escape(bytes, i + 6)
                            .is_some_and(|low| (0xDC00..=0xDFFF).contains(&low))
                        {
                            return Err(JsonInputError::InvalidSurrogate { range });
                        }
                        i += 12;
                    }
                    0xDC00..=0xDFFF => {
                        return Err(JsonInputError::InvalidSurrogate { range });
                    }
                    _ => i += 6,
                }
            }
            Some(_) => i += 1,
        }
    }
}

fn unicode_escape(bytes: &[u8], i: usize) -> Option<u16> {
    let [b'\\', b'u', digits @ ..] = bytes.get(i..i + 6)? else {
        return None;
    };
    u16::from_str_radix(std::str::from_utf8(digits).ok()?, 16).ok()
}

fn syntax_error_range(text: &str, error: &serde_json::Error) -> Option<TextRange> {
    let line_start = if error.line() <= 1 {
        0
    } else {
        text.match_indices('\n').nth(error.line() - 2)?.0 + 1
    };
    let start = line_start + error.column().checked_sub(1)?;
    let c = text.get(start..)?.chars().next()?;
    Some(text_range(start, start + c.len_utf8()))
}

fn text_range(start: usize, end: usize) -> TextRange {
    TextRange::new(
        TextSize::try_from(start).unwrap(),
        TextSize::try_from(end).unwrap(),
    )
}

#[cfg(test)]
mod tests {
    use insta::assert_snapshot;
    use text_size::{TextRange, TextSize};

    use super::{
        DuplicateKey,
        JsonInputError::{InvalidSurrogate, InvalidSyntax, NumericOverflow, UnsupportedEscape},
        JsonType::{Json, Jsonb},
        check_json, duplicate_key,
    };
    use crate::test_render::render_range;

    fn range(start: u32, end: u32) -> TextRange {
        TextRange::new(TextSize::new(start), TextSize::new(end))
    }

    #[test]
    fn check_jsons() {
        for text in [
            r#"{"a": [1, -0, 1.5e-3, 1E+2, true, false, null]}"#,
            r#"{"a": 1, "a": 2}"#,
            " \r\n\t1 ",
            r#""\/\b\f\n\r\t\"\\""#,
            r#""\ud83d\ude00""#,
            "\"\u{7f}é\"",
            &"1".repeat(500),
            &format!("0.{}1", "0".repeat(1000)),
            &format!("{}{}", "[".repeat(1_000_000), "]".repeat(1_000_000)),
        ] {
            assert_eq!(check_json(text, Json), Ok(()), "{text}");
            assert_eq!(check_json(text, Jsonb), Ok(()), "{text}");
        }

        for (text, expected) in [
            ("", None),
            (" ", Some(range(0, 1))),
            ("01", Some(range(1, 2))),
            ("1.", Some(range(1, 2))),
            (".5", Some(range(0, 1))),
            ("+1", Some(range(0, 1))),
            ("-", Some(range(0, 1))),
            ("1e", Some(range(1, 2))),
            ("NaN", Some(range(0, 1))),
            ("Infinity", Some(range(0, 1))),
            ("tru", Some(range(2, 3))),
            ("TRUE", Some(range(0, 1))),
            ("[1,]", Some(range(3, 4))),
            (r#"{"a": 1,}"#, Some(range(8, 9))),
            ("[1 2]", Some(range(3, 4))),
            ("{a: 1}", Some(range(1, 2))),
            ("'a'", Some(range(0, 1))),
            ("1 2", Some(range(2, 3))),
            ("[1]x", Some(range(3, 4))),
            ("// c\n1", Some(range(0, 1))),
            ("\u{c}1", Some(range(0, 1))),
            ("\u{a0}1", Some(range(0, 2))),
            ("\"a\tb\"", Some(range(1, 2))),
            (r#""\x41""#, Some(range(2, 3))),
            (r#""\v""#, Some(range(2, 3))),
            (r#""\u12""#, Some(range(5, 6))),
            ("[1,\n 2,]", Some(range(7, 8))),
            (&"[".repeat(1_000_000), Some(range(999_999, 1_000_000))),
        ] {
            let expected = Err(InvalidSyntax { range: expected });
            assert_eq!(check_json(text, Json), expected, "{text}");
            assert_eq!(check_json(text, Jsonb), expected, "{text}");
        }
    }

    #[test]
    fn check_jsonb_only() {
        for text in [
            r#""\u0000""#,
            r#""\ud800""#,
            r#""\ud800x""#,
            r#""\udc00""#,
            r#""\ud800\u0041""#,
            "1e99999999999999999999",
        ] {
            assert_eq!(check_json(text, Json), Ok(()), "{text}");
        }

        assert_eq!(
            check_json(r#"["a", "\u0000"]"#, Jsonb),
            Err(UnsupportedEscape {
                range: range(7, 13)
            })
        );
        assert_eq!(
            check_json(r#""\ud800""#, Jsonb),
            Err(InvalidSurrogate { range: range(1, 7) })
        );
        assert_eq!(
            check_json(r#""a\ud800x""#, Jsonb),
            Err(InvalidSurrogate { range: range(2, 8) })
        );
        assert_eq!(
            check_json(r#""\udc00""#, Jsonb),
            Err(InvalidSurrogate { range: range(1, 7) })
        );
        assert_eq!(
            check_json(r#""\ud800\u0041""#, Jsonb),
            Err(InvalidSurrogate { range: range(1, 7) })
        );
        assert_eq!(check_json(r#"{"a\\u0000": 1}"#, Jsonb), Ok(()));
        assert_eq!(
            check_json(r#"{"a": 1e99999999999999999999}"#, Jsonb),
            Err(NumericOverflow {
                range: range(6, 28)
            })
        );
        assert_eq!(
            check_json("[1e-99999999999999999999]", Jsonb),
            Err(NumericOverflow {
                range: range(1, 24)
            })
        );
        assert_eq!(
            check_json(r#"{"1e99999999999999999999": 1}"#, Jsonb),
            Ok(())
        );
    }

    #[track_caller]
    fn duplicate(text: &str) -> String {
        match duplicate_key(text) {
            None => "no duplicate".to_owned(),
            Some(DuplicateKey { key, range: None }) => format!("duplicate `{key}` without a range"),
            Some(DuplicateKey {
                key,
                range: Some(range),
            }) => render_range(text, range, &format!("duplicate `{key}`")),
        }
    }

    #[test]
    fn duplicate_keys() {
        assert_snapshot!(duplicate(r#"{"a": 1, "a": 2}"#), @r#"
        error: duplicate `a`
          ╭▸ 
        1 │ {"a": 1, "a": 2}
          ╰╴         ━━━
        "#);
        assert_snapshot!(duplicate(r#"[{"b": {"a": 1, "a": 2}}]"#), @r#"
        error: duplicate `a`
          ╭▸ 
        1 │ [{"b": {"a": 1, "a": 2}}]
          ╰╴                ━━━
        "#);
        assert_snapshot!(duplicate(r#"{"a": 1, "\u0061": 2}"#), @"duplicate `a` without a range");
        assert_snapshot!(duplicate(r#"{"\u0061": 1, "a": 2}"#), @r#"
        error: duplicate `a`
          ╭▸ 
        1 │ {"\u0061": 1, "a": 2}
          ╰╴              ━━━
        "#);
        assert_snapshot!(duplicate(r#"{"a": 1, "b": {"a": 2}}"#), @"no duplicate");
        assert_snapshot!(duplicate("not json"), @"no duplicate");
    }
}
