use insta::assert_snapshot;

use super::check;

#[test]
fn invalid_int_cast() {
    assert_snapshot!(check("
select 'abc'::int, '1.5'::int4, ''::bigint, '_1'::smallint;
"), @"
    error: invalid input value `abc` for type `int4`
      ╭▸ 
    2 │ select 'abc'::int, '1.5'::int4, ''::bigint, '_1'::smallint;
      ╰╴       ━━━━━
    error: invalid input value `1.5` for type `int4`
      ╭▸ 
    2 │ select 'abc'::int, '1.5'::int4, ''::bigint, '_1'::smallint;
      ╰╴                   ━━━━━
    error: invalid input value `` for type `int8`
      ╭▸ 
    2 │ select 'abc'::int, '1.5'::int4, ''::bigint, '_1'::smallint;
      ╰╴                                ━━
    error: invalid input value `_1` for type `int2`
      ╭▸ 
    2 │ select 'abc'::int, '1.5'::int4, ''::bigint, '_1'::smallint;
      ╰╴                                            ━━━━
    ");
}

#[test]
fn int_out_of_range() {
    assert_snapshot!(check("
select '32768'::int2, '-2147483649'::int4, '9223372036854775808'::int8;
"), @"
    error: value `32768` is out of range for type `int2`
      ╭▸ 
    2 │ select '32768'::int2, '-2147483649'::int4, '9223372036854775808'::int8;
      │        ━━━━━━━
      │
      ╰ note: `int2` values range from -32768 to 32767
    error: value `-2147483649` is out of range for type `int4`
      ╭▸ 
    2 │ select '32768'::int2, '-2147483649'::int4, '9223372036854775808'::int8;
      │                       ━━━━━━━━━━━━━
      │
      ╰ note: `int4` values range from -2147483648 to 2147483647
    error: value `9223372036854775808` is out of range for type `int8`
      ╭▸ 
    2 │ select '32768'::int2, '-2147483649'::int4, '9223372036854775808'::int8;
      │                                            ━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ note: `int8` values range from -9223372036854775808 to 9223372036854775807
    ");
}

#[test]
fn int_comparison() {
    assert_snapshot!(check("
create table t (a int2);
select * from t where a = 'x' or a in ('0x10', '40000');
"), @"
    error: invalid input value `x` for type `int2`
      ╭▸ 
    3 │ select * from t where a = 'x' or a in ('0x10', '40000');
      ╰╴                          ━━━
    error: value `40000` is out of range for type `int2`
      ╭▸ 
    3 │ select * from t where a = 'x' or a in ('0x10', '40000');
      │                                                ━━━━━━━
      │
      ╰ note: `int2` values range from -32768 to 32767
    ");
}

#[test]
fn limit_offset_fetch_string_literals() {
    assert_snapshot!(check("
select 1 limit '1' offset '2';
select 1 limit 'a';
select 1 offset ('1.5');
select 1 fetch first '99999999999999999999' rows only;
"), @"
    error: invalid input value `a` for type `int8`
      ╭▸ 
    3 │ select 1 limit 'a';
      ╰╴               ━━━
    error: invalid input value `1.5` for type `int8`
      ╭▸ 
    4 │ select 1 offset ('1.5');
      ╰╴                 ━━━━━
    error: value `99999999999999999999` is out of range for type `int8`
      ╭▸ 
    5 │ select 1 fetch first '99999999999999999999' rows only;
      │                      ━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ note: `int8` values range from -9223372036854775808 to 9223372036854775807
    ");
}

#[test]
fn negated_int_literal_folds() {
    assert_snapshot!(check("
select '[]'::jsonb -> -2147483648;
select '[]'::jsonb -> (-2147483648);
select '[]'::jsonb -> -(2147483648);
select '[]'::jsonb -> 2147483648;
select pg_catalog.int8send(-9223372036854775808);
"), @"
    error: cannot find operator `jsonb -> int8`
      ╭▸ 
    5 │ select '[]'::jsonb -> 2147483648;
      │                    ━━
      │
      ╰ help: consider adding explicit type casts
    ");
}

#[test]
fn invalid_literal_operator_operand() {
    assert_snapshot!(check("
select 1 + 'x';
select 1 + '2';
select 2.5 ^ 'x';
select 'x' * 3;
select '{1}'::int[] || 'x';
select 1 << 'x';
"), @"
    error: invalid input value `x` for type `int4`
      ╭▸ 
    2 │ select 1 + 'x';
      ╰╴           ━━━
    error: invalid input value `x` for type `numeric`
      ╭▸ 
    4 │ select 2.5 ^ 'x';
      ╰╴             ━━━
    error: invalid input value `x` for type `int4`
      ╭▸ 
    5 │ select 'x' * 3;
      ╰╴       ━━━
    error: expected `{` or dimensions at start of array value
      ╭▸ 
    6 │ select '{1}'::int[] || 'x';
      ╰╴                        ━
    error: invalid input value `x` for type `int4`
      ╭▸ 
    7 │ select 1 << 'x';
      ╰╴            ━━━
    ");
}

#[test]
fn invalid_literal_common_type() {
    assert_snapshot!(check("
select case when true then 'abc' else 1 end;
select coalesce('abc', 1);
select greatest(1, 'x', '2');
select 'abc' union select 1;
select 1 union select 'abc';
values (1), ('x');
select 1 between 'x' and 3;
select array[1, 'x'];
"), @"
    error: invalid input value `abc` for type `int4`
      ╭▸ 
    2 │ select case when true then 'abc' else 1 end;
      ╰╴                           ━━━━━
    error: invalid input value `abc` for type `int4`
      ╭▸ 
    3 │ select coalesce('abc', 1);
      ╰╴                ━━━━━
    error: invalid input value `x` for type `int4`
      ╭▸ 
    4 │ select greatest(1, 'x', '2');
      ╰╴                   ━━━
    error: invalid input value `abc` for type `int4`
      ╭▸ 
    5 │ select 'abc' union select 1;
      ╰╴       ━━━━━
    error: invalid input value `abc` for type `int4`
      ╭▸ 
    6 │ select 1 union select 'abc';
      ╰╴                      ━━━━━
    error: invalid input value `x` for type `int4`
      ╭▸ 
    7 │ values (1), ('x');
      ╰╴             ━━━
    error: invalid input value `x` for type `int4`
      ╭▸ 
    8 │ select 1 between 'x' and 3;
      ╰╴                 ━━━
    error: invalid input value `x` for type `int4`
      ╭▸ 
    9 │ select array[1, 'x'];
      ╰╴                ━━━
    ");
}

#[test]
fn invalid_literal_nullif() {
    assert_snapshot!(check("
select nullif(1, 'x');
select nullif('x', 1);
select nullif(1.5, 'x');
select nullif(true, 'x');
select nullif(1::int8, 'x');

select nullif('x', 'y');
select nullif(1, '2');
"), @"
    error: invalid input value `x` for type `int4`
      ╭▸ 
    2 │ select nullif(1, 'x');
      ╰╴                 ━━━
    error: invalid input value `x` for type `int4`
      ╭▸ 
    3 │ select nullif('x', 1);
      ╰╴              ━━━
    error: invalid input value `x` for type `numeric`
      ╭▸ 
    4 │ select nullif(1.5, 'x');
      ╰╴                   ━━━
    error: invalid input value `x` for type `bool`
      ╭▸ 
    5 │ select nullif(true, 'x');
      │                     ━━━
      │
      ╰ note: expected one of `true`, `false`, `yes`, `no`, `on`, `off`, `1`, or `0`
    error: invalid input value `x` for type `int8`
      ╭▸ 
    6 │ select nullif(1::int8, 'x');
      ╰╴                       ━━━
    ");
}
