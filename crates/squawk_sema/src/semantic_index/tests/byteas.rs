use insta::assert_snapshot;

use super::check;

#[test]
fn invalid_bytea_values() {
    assert_snapshot!(check(r#"
create table t (y bytea);

select '\x123'::bytea, '\x12g4'::bytea, '\x 1 2'::bytea;

select 'abc\'::bytea, 'abc\400'::bytea, '\X12'::bytea, e'\\x1'::bytea;

insert into t values ('\x1');

select '\x12 34'::bytea, '\x'::bytea, 'abc\377\\'::bytea, e'\\x12'::bytea;
"#), @r"
    error: hexadecimal `bytea` value has an odd number of digits
      ╭▸ 
    4 │ select '\x123'::bytea, '\x12g4'::bytea, '\x 1 2'::bytea;
      ╰╴       ━━━━━━━
    error: invalid digit `g` in hexadecimal `bytea` value
      ╭▸ 
    4 │ select '\x123'::bytea, '\x12g4'::bytea, '\x 1 2'::bytea;
      ╰╴                            ━
    error: invalid digit ` ` in hexadecimal `bytea` value
      ╭▸ 
    4 │ select '\x123'::bytea, '\x12g4'::bytea, '\x 1 2'::bytea;
      ╰╴                                             ━
    error: invalid escape in `bytea` value
      ╭▸ 
    6 │ select 'abc\'::bytea, 'abc\400'::bytea, '\X12'::bytea, e'\\x1'::bytea;
      │            ━
      │
      ╰ help: write `\\` for a backslash, or `\` followed by three octal digits for a byte
    error: invalid escape in `bytea` value
      ╭▸ 
    6 │ select 'abc\'::bytea, 'abc\400'::bytea, '\X12'::bytea, e'\\x1'::bytea;
      │                           ━━
      │
      ╰ help: write `\\` for a backslash, or `\` followed by three octal digits for a byte
    error: invalid escape in `bytea` value
      ╭▸ 
    6 │ select 'abc\'::bytea, 'abc\400'::bytea, '\X12'::bytea, e'\\x1'::bytea;
      │                                          ━━
      │
      ╰ help: write `\\` for a backslash, or `\` followed by three octal digits for a byte
    error: hexadecimal `bytea` value has an odd number of digits
      ╭▸ 
    6 │ select 'abc\'::bytea, 'abc\400'::bytea, '\X12'::bytea, e'\\x1'::bytea;
      ╰╴                                                       ━━━━━━━
    error: hexadecimal `bytea` value has an odd number of digits
      ╭▸ 
    8 │ insert into t values ('\x1');
      ╰╴                      ━━━━━
    ");
}
