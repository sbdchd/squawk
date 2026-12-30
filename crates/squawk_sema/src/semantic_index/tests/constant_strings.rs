use insta::assert_snapshot;

use super::check;

#[test]
fn invalid_unistr_escape() {
    assert_snapshot!(check(r"
select unistr('\u');
select unistr('a\x');
select unistr('\0000');
select unistr('\d800');
select unistr('\dc00x');

select unistr('d\0061t\+000061');
select unistr('\d83d\de00');
select unistr('\\');
select unistr(null);
"), @r"
    error: invalid arguments to `unistr`: invalid Unicode escape
      ╭▸ 
    2 │ select unistr('\u');
      ╰╴              ━━━━
    error: invalid arguments to `unistr`: invalid Unicode escape
      ╭▸ 
    3 │ select unistr('a\x');
      ╰╴              ━━━━━
    error: invalid arguments to `unistr`: invalid Unicode code point
      ╭▸ 
    4 │ select unistr('\0000');
      ╰╴              ━━━━━━━
    error: invalid arguments to `unistr`: invalid Unicode surrogate pair
      ╭▸ 
    5 │ select unistr('\d800');
      ╰╴              ━━━━━━━
    error: invalid arguments to `unistr`: invalid Unicode surrogate pair
      ╭▸ 
    6 │ select unistr('\dc00x');
      ╰╴              ━━━━━━━━
    ");
}

#[test]
fn unsupported_encoding_name() {
    assert_snapshot!(check("
select encode('x'::bytea, 'nope');
select decode('x', 'nope');

select encode('x'::bytea, 'HEX');
select encode('x'::bytea, 'base64');
select encode('x'::bytea, 'base64url');
select encode('x'::bytea, 'escape');
select encode(null::bytea, 'nope');
select encode('x'::bytea, null::text);
"), @"
    error: invalid arguments to `encode`: unsupported binary encoding
      ╭▸ 
    2 │ select encode('x'::bytea, 'nope');
      ╰╴                          ━━━━━━
    error: invalid arguments to `decode`: unsupported binary encoding
      ╭▸ 
    3 │ select decode('x', 'nope');
      ╰╴                   ━━━━━━
    ");
}

#[test]
fn decode_invalid_base64() {
    assert_snapshot!(check("
select decode('a', 'base64');
select decode('YQ', 'base64');
select decode('=AAA', 'base64');

select decode('YQ==', 'base64');
select decode('YR==', 'base64');
select decode('YQ', 'base64url');
select decode('YWJj', 'BASE64');
select decode(null::text, 'base64');
"), @"
    error: invalid arguments to `decode`: input is not valid base64 text
      ╭▸ 
    2 │ select decode('a', 'base64');
      ╰╴              ━━━
    error: invalid arguments to `decode`: input is not valid base64 text
      ╭▸ 
    3 │ select decode('YQ', 'base64');
      ╰╴              ━━━━
    error: invalid arguments to `decode`: input is not valid base64 text
      ╭▸ 
    4 │ select decode('=AAA', 'base64');
      ╰╴              ━━━━━━
    ");
}

#[test]
fn decode_invalid_hex() {
    assert_snapshot!(check("
select decode('x', 'hex');
select decode('a', 'hex');
select decode('1 2', 'hex');

select decode('12 34', 'hex');
select decode('ab', 'HEX');
select decode('', 'hex');
select decode(null::text, 'hex');
select decode('x', null::text);
"), @"
    error: invalid arguments to `decode`: input is not valid hexadecimal text
      ╭▸ 
    2 │ select decode('x', 'hex');
      ╰╴              ━━━
    error: invalid arguments to `decode`: input is not valid hexadecimal text
      ╭▸ 
    3 │ select decode('a', 'hex');
      ╰╴              ━━━
    error: invalid arguments to `decode`: input is not valid hexadecimal text
      ╭▸ 
    4 │ select decode('1 2', 'hex');
      ╰╴              ━━━━━
    ");
}

#[test]
fn bitwise_operand_lengths() {
    assert_snapshot!(check("
select b'101' & b'1';
select b'1' | b'11';
select x'f' # b'1';

select b'101' & b'111';
select b'101'::bit(4) & b'1'::bit(4);
select null::bit & b'1';
"), @"
    error: bitwise operands have different lengths: 3 and 1 bits
      ╭▸ 
    2 │ select b'101' & b'1';
      ╰╴       ━━━━━━━━━━━━━
    error: bitwise operands have different lengths: 1 and 2 bits
      ╭▸ 
    3 │ select b'1' | b'11';
      ╰╴       ━━━━━━━━━━━━
    error: bitwise operands have different lengths: 4 and 1 bits
      ╭▸ 
    4 │ select x'f' # b'1';
      ╰╴       ━━━━━━━━━━━
    ");
}

#[test]
fn set_bit_value() {
    assert_snapshot!(check("
select set_bit(b'1', 0, 2);
select set_bit(b'1', 0, -1);
select set_bit('x'::bytea, 0, 2);

select set_bit(b'1', 0, 0);
select set_bit(b'1', 0, 1);
select set_byte('x'::bytea, 0, 2);
select set_bit(null::varbit, 0, 2);
select set_bit(b'1', null::int, 2);
"), @"
    error: invalid arguments to `set_bit`: bit value must be 0 or 1
      ╭▸ 
    2 │ select set_bit(b'1', 0, 2);
      ╰╴                        ━
    error: invalid arguments to `set_bit`: bit value must be 0 or 1
      ╭▸ 
    3 │ select set_bit(b'1', 0, -1);
      ╰╴                        ━━
    error: invalid arguments to `set_bit`: bit value must be 0 or 1
      ╭▸ 
    4 │ select set_bit('x'::bytea, 0, 2);
      ╰╴                              ━
    ");
}

#[test]
fn get_bit_index() {
    assert_snapshot!(check("
select get_bit(b'101', 5);
select get_bit(x'f', 4);
select get_bit(b'101'::bit(8), 8);
select get_bit(b'101'::varbit(2), 2);
select get_bit('x'::bytea, 8);

select get_bit(b'101', 2);
select get_bit(b'101'::bit(8), 7);
select get_bit('x'::bytea, 7);
select get_bit(null::varbit, 5);
"), @"
    error: invalid arguments to `get_bit`: bit index is outside the value
      ╭▸ 
    2 │ select get_bit(b'101', 5);
      ╰╴                       ━
    error: invalid arguments to `get_bit`: bit index is outside the value
      ╭▸ 
    3 │ select get_bit(x'f', 4);
      ╰╴                     ━
    error: invalid arguments to `get_bit`: bit index is outside the value
      ╭▸ 
    4 │ select get_bit(b'101'::bit(8), 8);
      ╰╴                               ━
    error: invalid arguments to `get_bit`: bit index is outside the value
      ╭▸ 
    5 │ select get_bit(b'101'::varbit(2), 2);
      ╰╴                                  ━
    error: invalid arguments to `get_bit`: bit index is outside the value
      ╭▸ 
    6 │ select get_bit('x'::bytea, 8);
      ╰╴                           ━
    ");
}

#[test]
fn set_bytea_bit_index() {
    assert_snapshot!(check("
select set_bit('x'::bytea, 100, 1);
select set_bit('x'::bytea, 8, 1);
select set_bit('x'::bytea, -1, 1);

select set_bit('x'::bytea, 7, 1);
select set_bit('x'::bytea, 0, 0);
select set_bit(null::bytea, 100, 1);
select set_bit('x'::bytea, 100, null::int);
"), @"
    error: invalid arguments to `set_bit`: bit index is outside the value
      ╭▸ 
    2 │ select set_bit('x'::bytea, 100, 1);
      ╰╴                           ━━━
    error: invalid arguments to `set_bit`: bit index is outside the value
      ╭▸ 
    3 │ select set_bit('x'::bytea, 8, 1);
      ╰╴                           ━
    error: invalid arguments to `set_bit`: bit index is outside the value
      ╭▸ 
    4 │ select set_bit('x'::bytea, -1, 1);
      ╰╴                           ━━
    ");
}

#[test]
fn set_byte_index() {
    assert_snapshot!(check("
select set_byte('x'::bytea, -1, 1);
select set_byte('x'::bytea, 1, 1);

select set_byte('x'::bytea, 0, 1);
select set_byte('x'::bytea, 0, 256);
select set_byte(null::bytea, -1, 1);
select set_byte('x'::bytea, -1, null::int);
"), @"
    error: invalid arguments to `set_byte`: byte index is outside the value
      ╭▸ 
    2 │ select set_byte('x'::bytea, -1, 1);
      ╰╴                            ━━
    error: invalid arguments to `set_byte`: byte index is outside the value
      ╭▸ 
    3 │ select set_byte('x'::bytea, 1, 1);
      ╰╴                            ━
    ");
}

#[test]
fn get_byte_index() {
    assert_snapshot!(check(r#"
select get_byte('x'::bytea, 5);
select get_byte('x'::bytea, -1);
select get_byte('\x1234'::bytea, 2);

select get_byte('\x1234'::bytea, 1);
select get_byte('\377'::bytea, 0);
select get_byte('é'::bytea, 1);
select get_byte(null::bytea, 5);
select get_byte('x'::bytea, null::int);
"#), @r"
    error: invalid arguments to `get_byte`: byte index is outside the value
      ╭▸ 
    2 │ select get_byte('x'::bytea, 5);
      ╰╴                            ━
    error: invalid arguments to `get_byte`: byte index is outside the value
      ╭▸ 
    3 │ select get_byte('x'::bytea, -1);
      ╰╴                            ━━
    error: invalid arguments to `get_byte`: byte index is outside the value
      ╭▸ 
    4 │ select get_byte('\x1234'::bytea, 2);
      ╰╴                                 ━
    ");
}

#[test]
fn padding_size_limit() {
    assert_snapshot!(check("
select lpad('x', 1000000000);
select lpad('x', 268435455);
select rpad('x', 1000000000, 'y');

select lpad('x', 268435454);
select lpad('x', 1000000000, '');
select lpad('x', -1);
select lpad(null::text, 1000000000);
select lpad('x', 1000000000, null::text);
"), @"
    error: requested text size exceeds the allocation limit
      ╭▸ 
    2 │ select lpad('x', 1000000000);
      ╰╴                 ━━━━━━━━━━
    error: requested text size exceeds the allocation limit
      ╭▸ 
    3 │ select lpad('x', 268435455);
      ╰╴                 ━━━━━━━━━
    error: requested text size exceeds the allocation limit
      ╭▸ 
    4 │ select rpad('x', 1000000000, 'y');
      ╰╴                 ━━━━━━━━━━
    ");
}

#[test]
fn repeat_size_limit() {
    assert_snapshot!(check("
select repeat('ab', 1073741824);
select repeat('ab', 536870910);
select repeat('é', 536870910);

select repeat('ab', 536870909);
select repeat('', 2147483647);
select repeat('ab', -1);
select repeat(null::text, 1073741824);
select repeat('ab', null::int);
"), @"
    error: requested text size exceeds the allocation limit
      ╭▸ 
    2 │ select repeat('ab', 1073741824);
      ╰╴                    ━━━━━━━━━━
    error: requested text size exceeds the allocation limit
      ╭▸ 
    3 │ select repeat('ab', 536870910);
      ╰╴                    ━━━━━━━━━
    error: requested text size exceeds the allocation limit
      ╭▸ 
    4 │ select repeat('é', 536870910);
      ╰╴                   ━━━━━━━━━
    ");
}

#[test]
fn split_part_zero_field() {
    assert_snapshot!(check("
select split_part('a,b', ',', 0);
select split_part('', '', 0);

select split_part('a,b', ',', 1);
select split_part('a,b', ',', -1);
select split_part(null::text, ',', 0);
select split_part('a,b', null::text, 0);
select split_part('a,b', ',', null::int);
"), @"
    error: invalid arguments to `split_part`: field position must not be zero
      ╭▸ 
    2 │ select split_part('a,b', ',', 0);
      ╰╴                              ━
    error: invalid arguments to `split_part`: field position must not be zero
      ╭▸ 
    3 │ select split_part('', '', 0);
      ╰╴                          ━
    ");
}

#[test]
fn negative_substring_length() {
    assert_snapshot!(check("
select substring('x' from 1 for -1);
select substring('x' for -1 from 1);
select substring('x' for -1);
select substring('x', 1, -1);

select substring('x' from 1 for 0);
select substring(null::text from 1 for -1);
select substring('x' from null::int for -1);
select coalesce('x', substring('x' from 1 for -1));
"), @"
    error: invalid arguments to `substring`: substring length must not be negative
      ╭▸ 
    2 │ select substring('x' from 1 for -1);
      ╰╴                                ━━
    error: invalid arguments to `substring`: substring length must not be negative
      ╭▸ 
    3 │ select substring('x' for -1 from 1);
      ╰╴                         ━━
    error: invalid arguments to `substring`: substring length must not be negative
      ╭▸ 
    4 │ select substring('x' for -1);
      ╰╴                         ━━
    error: invalid arguments to `substring`: substring length must not be negative
      ╭▸ 
    5 │ select substring('x', 1, -1);
      ╰╴                         ━━
    ");
}

#[test]
fn negative_substr_length() {
    assert_snapshot!(check("
select substr('x', 1, -1);
select substr('xyz'::text, 2, -2);

select substr('x', 1, 0);
select substr('xyz', -1, 2);
select substr(null::text, 1, -1);
select substr('x', null::int, -1);
select coalesce('x', substr('x', 1, -1));
"), @"
    error: invalid arguments to `substr`: substring length must not be negative
      ╭▸ 
    2 │ select substr('x', 1, -1);
      ╰╴                      ━━
    error: invalid arguments to `substr`: substring length must not be negative
      ╭▸ 
    3 │ select substr('xyz'::text, 2, -2);
      ╰╴                              ━━
    ");
}

#[test]
fn chr_unicode_scalar() {
    assert_snapshot!(check("
select chr(55296);
select chr(57343);
select chr(1114112);

select chr(55295);
select chr(57344);
select chr(65535);
select chr(1114111);
select chr(null::int);
"), @"
    error: invalid arguments to `chr`: character code must be a Unicode scalar value
      ╭▸ 
    2 │ select chr(55296);
      ╰╴           ━━━━━
    error: invalid arguments to `chr`: character code must be a Unicode scalar value
      ╭▸ 
    3 │ select chr(57343);
      ╰╴           ━━━━━
    error: invalid arguments to `chr`: character code must be a Unicode scalar value
      ╭▸ 
    4 │ select chr(1114112);
      ╰╴           ━━━━━━━
    ");
}

#[test]
fn chr_negative() {
    assert_snapshot!(check("
select chr(-1);
select chr(-2147483648);

select chr(1);
select chr(null::int);
select coalesce('x', chr(-1));
"), @"
    error: invalid arguments to `chr`: character code must be positive
      ╭▸ 
    2 │ select chr(-1);
      ╰╴           ━━
    error: invalid arguments to `chr`: character code must be positive
      ╭▸ 
    3 │ select chr(-2147483648);
      ╰╴           ━━━━━━━━━━━
    ");
}

#[test]
fn chr_nul() {
    assert_snapshot!(check("
select chr(0);
select chr(0::int);

select chr(1);
select chr(127);
select chr(128);
select chr(null::int);
select chr(a) from (values (0)) t (a);
"), @"
    error: invalid arguments to `chr`: NUL is not allowed in text
      ╭▸ 
    2 │ select chr(0);
      ╰╴           ━
    error: invalid arguments to `chr`: NUL is not allowed in text
      ╭▸ 
    3 │ select chr(0::int);
      ╰╴           ━━━━━━
    ");
}
