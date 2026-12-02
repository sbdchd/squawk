use crate::path::project_root;
use anyhow::{Context, Ok, Result};
use enum_iterator::{Sequence, all};
use rustc_hash::{FxHashMap, FxHashSet};
use squawk_line_index::UniversalNewlines;

const KWLIST: &str = "postgres/kwlist.h";
const PL_RESERVED_KWLIST: &str = "postgres/pl_reserved_kwlist.h";
const PL_UNRESERVED_KWLIST: &str = "postgres/pl_unreserved_kwlist.h";

struct KeywordMeta {
    pub(crate) category: KeywordCategory,
    pub(crate) label: KeywordLabel,
}

enum KeywordLabel {
    As,
    Bare,
}

/// related:
///   - [postgres/src/backend/utils/adt/misc.c](https://github.com/postgres/postgres/blob/08691ea958c2646b6aadefff878539eb0b860bb0/src/backend/utils/adt/misc.c#L452-L467/)
///   - [postgres docs: sql keywords appendix](https://www.postgresql.org/docs/17/sql-keywords-appendix.html)
///
/// The header file isn't enough though because `json_scalar` can be a function
/// name, but `between` cannot be
///
/// The Postgres parser special cases certain calls like `json_scalar`:
/// <https://github.com/postgres/postgres/blob/028b4b21df26fee67b3ce75c6f14fcfd3c7cf2ee/src/backend/parser/gram.y#L15684C8-L16145>
///
/// | Category     | Column | Table | Function | Type |
/// |--------------|--------|-------|----------|------|
/// | Unreserved   | Y      | Y     | Y        | Y    |
/// | Reserved     | N      | N     | N        | N    |
/// | ColName      | Y      | Y     | N        | Y    |
/// | TypeFuncName | N      | N     | Y        | Y    |
///
#[derive(Clone, Copy)]
enum KeywordCategory {
    Unreserved,
    Reserved,
    ColName,
    TypeFuncName,
}

#[derive(Clone, Copy, Sequence, PartialEq)]
enum KWType {
    ColumnTable,
    Type,
}

impl std::fmt::Display for KWType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            KWType::ColumnTable => "COLUMN_OR_TABLE_KEYWORDS",
            KWType::Type => "TYPE_KEYWORDS",
        })
    }
}

fn keyword_allowed(cat: KeywordCategory, kw_type: KWType) -> bool {
    match cat {
        KeywordCategory::Unreserved => match kw_type {
            KWType::ColumnTable => true,
            KWType::Type => true,
        },
        KeywordCategory::Reserved => match kw_type {
            KWType::ColumnTable => false,
            KWType::Type => false,
        },
        KeywordCategory::ColName => match kw_type {
            KWType::ColumnTable => true,
            KWType::Type => true,
        },
        KeywordCategory::TypeFuncName => match kw_type {
            KWType::ColumnTable => false,
            KWType::Type => true,
        },
    }
}

fn parse_header() -> Result<FxHashMap<String, KeywordMeta>> {
    let kwlist_file = project_root().join(KWLIST);
    let data = std::fs::read_to_string(kwlist_file).context("Failed to read kwlist.h")?;

    let mut keywords = FxHashMap::default();

    for line in data.universal_newlines() {
        if line.starts_with("PG_KEYWORD") {
            let line = line
                .split(&['(', ')'])
                .nth(1)
                .context("Invalid kwlist.h structure")?;

            let row_items: Vec<&str> = line.split(',').collect();

            match row_items[..] {
                [name, _value, category, is_bare_label] => {
                    let label = match is_bare_label.trim() {
                        "AS_LABEL" => KeywordLabel::As,
                        "BARE_LABEL" => KeywordLabel::Bare,
                        unexpected => anyhow::bail!("Unexpected label: {}", unexpected),
                    };

                    let category = match category.trim() {
                        "UNRESERVED_KEYWORD" => KeywordCategory::Unreserved,
                        "RESERVED_KEYWORD" => KeywordCategory::Reserved,
                        "COL_NAME_KEYWORD" => KeywordCategory::ColName,
                        "TYPE_FUNC_NAME_KEYWORD" => KeywordCategory::TypeFuncName,
                        unexpected => anyhow::bail!("Unexpected category: {}", unexpected),
                    };

                    let meta = KeywordMeta { category, label };
                    let name = name.trim().replace('\"', "");
                    keywords.insert(name, meta);
                }
                _ => anyhow::bail!("Problem reading kwlist.h row"),
            }
        }
    }

    Ok(keywords)
}

pub(crate) struct KeywordKinds {
    pub(crate) all: Vec<String>,
    pub(crate) bare_label: Vec<String>,
    pub(crate) as_label: Vec<String>,
    pub(crate) unreserved: Vec<String>,
    pub(crate) reserved: Vec<String>,
    pub(crate) col_name: Vec<String>,
    pub(crate) type_func_name: Vec<String>,
    pub(crate) col_table: Vec<String>,
    pub(crate) types: Vec<String>,
    pub(crate) plpgsql_reserved: Vec<String>,
    pub(crate) plpgsql_reserved_contextual: Vec<String>,
    pub(crate) plpgsql_unreserved: Vec<String>,
}

pub(crate) fn keyword_kinds() -> Result<KeywordKinds> {
    let keywords = parse_header()?;
    let mut bare_label_keywords = keywords
        .iter()
        .filter(|(_key, value)| match value.label {
            KeywordLabel::As => false,
            KeywordLabel::Bare => true,
        })
        .map(|(key, _value)| key.to_owned())
        .collect::<Vec<String>>();
    bare_label_keywords.sort();

    let mut as_label_keywords = keywords
        .iter()
        .filter(|(_key, value)| match value.label {
            KeywordLabel::As => true,
            KeywordLabel::Bare => false,
        })
        .map(|(key, _value)| key.to_owned())
        .collect::<Vec<String>>();
    as_label_keywords.sort();

    let mut unreserved_keywords = keywords
        .iter()
        .filter(|(_key, value)| matches!(value.category, KeywordCategory::Unreserved))
        .map(|(key, _value)| key.to_owned())
        .collect::<Vec<String>>();
    unreserved_keywords.sort();

    let mut reserved_keywords = keywords
        .iter()
        .filter(|(_key, value)| matches!(value.category, KeywordCategory::Reserved))
        .map(|(key, _value)| key.to_owned())
        .collect::<Vec<String>>();
    reserved_keywords.sort();

    let mut col_name_keywords = keywords
        .iter()
        .filter(|(_key, value)| matches!(value.category, KeywordCategory::ColName))
        .map(|(key, _value)| key.to_owned())
        .collect::<Vec<String>>();
    col_name_keywords.sort();

    let mut type_func_name_keywords = keywords
        .iter()
        .filter(|(_key, value)| matches!(value.category, KeywordCategory::TypeFuncName))
        .map(|(key, _value)| key.to_owned())
        .collect::<Vec<String>>();
    type_func_name_keywords.sort();

    let mut all_keywords = keywords
        .keys()
        .map(|key| key.to_owned())
        .collect::<Vec<String>>();
    all_keywords.sort();

    let mut col_table_tokens = FxHashSet::default();
    let mut type_tokens = FxHashSet::default();
    for (key, meta) in &keywords {
        for variant in all::<KWType>() {
            match variant {
                KWType::ColumnTable => {
                    if keyword_allowed(meta.category, variant) {
                        col_table_tokens.insert(key);
                    }
                }
                KWType::Type => {
                    if keyword_allowed(meta.category, variant) {
                        type_tokens.insert(key);
                    }
                }
            }
        }
    }

    let mut col_table_keywords = col_table_tokens
        .iter()
        .map(|x| (*x).clone())
        .collect::<Vec<String>>();
    col_table_keywords.sort();
    let mut type_keywords = type_tokens
        .iter()
        .map(|x| (*x).clone())
        .collect::<Vec<String>>();
    type_keywords.sort();

    let pl_reserved = parse_pl_header(PL_RESERVED_KWLIST)?;
    let mut plpgsql_reserved_keywords = pl_reserved
        .iter()
        .filter(|keyword| keywords.contains_key(*keyword))
        .map(|keyword| keyword.to_owned())
        .collect::<Vec<String>>();
    plpgsql_reserved_keywords.sort();
    let mut plpgsql_reserved_contextual_keywords = pl_reserved
        .iter()
        .filter(|keyword| !keywords.contains_key(*keyword))
        .map(|keyword| keyword.to_owned())
        .collect::<Vec<String>>();
    plpgsql_reserved_contextual_keywords.sort();
    let mut plpgsql_unreserved_keywords = parse_pl_header(PL_UNRESERVED_KWLIST)?;
    plpgsql_unreserved_keywords.sort();

    Ok(KeywordKinds {
        all: all_keywords,
        bare_label: bare_label_keywords,
        as_label: as_label_keywords,
        unreserved: unreserved_keywords,
        reserved: reserved_keywords,
        col_name: col_name_keywords,
        type_func_name: type_func_name_keywords,
        col_table: col_table_keywords,
        types: type_keywords,
        plpgsql_reserved: plpgsql_reserved_keywords,
        plpgsql_reserved_contextual: plpgsql_reserved_contextual_keywords,
        plpgsql_unreserved: plpgsql_unreserved_keywords,
    })
}

fn parse_pl_header(path: &str) -> Result<Vec<String>> {
    let file = project_root().join(path);
    let data = std::fs::read_to_string(file).with_context(|| format!("Failed to read {path}"))?;

    let mut keywords = vec![];
    for line in data.universal_newlines() {
        if !line.starts_with("PG_KEYWORD") {
            continue;
        }
        let row = line
            .split(&['(', ')'])
            .nth(1)
            .with_context(|| format!("Invalid {path} structure"))?;
        let name = row
            .split(',')
            .next()
            .with_context(|| format!("Invalid {path} row"))?;
        keywords.push(name.trim().replace('"', ""));
    }

    Ok(keywords)
}

// PL/pgSQL keywords that aren't SQL keywords
pub(crate) fn contextual_keywords() -> Result<Vec<String>> {
    let sql_keywords = parse_header()?;

    let mut keywords = parse_pl_header(PL_RESERVED_KWLIST)?
        .into_iter()
        .chain(parse_pl_header(PL_UNRESERVED_KWLIST)?)
        .filter(|keyword| !sql_keywords.contains_key(keyword))
        .collect::<Vec<_>>();
    keywords.sort();
    keywords.dedup();

    Ok(keywords)
}
