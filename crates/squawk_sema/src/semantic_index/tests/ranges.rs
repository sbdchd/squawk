use insta::assert_snapshot;

use super::check;

#[test]
fn range_multirange_name_taken() {
    assert_snapshot!(check("
create type r_multirange as enum (
  'a'
);
create type r as range (subtype = int);
create type taken as enum (
  'a'
);
create type r2 as range (subtype = int, multirange_type_name = taken);
create type r3 as range (subtype = int);
"), @"
    error: type `r_multirange` already exists
      ╭▸ 
    5 │ create type r as range (subtype = int);
      ╰╴            ━
    error: type `taken` already exists
      ╭▸ 
    9 │ create type r2 as range (subtype = int, multirange_type_name = taken);
      ╰╴            ━━
    ");
}

#[test]
fn range_subtype_diff_and_opclass() {
    assert_snapshot!(check("
create function diff(int, int) returns int
  language sql
  immutable
  as $$ select $1 - $2 $$;
create type r1 as range (subtype = int, subtype_diff = diff);
create type r2 as range (subtype = int, subtype_opclass = text_ops);
create function diff8(int, int) returns float8
  language sql
  immutable
  as $$ select ($1 - $2)::float8 $$;
create type r3 as range (
  subtype = int,
  subtype_diff = diff8,
  subtype_opclass = int4_ops
);
"), @"
    error: range subtype diff function `diff` must return `float8`, found `int4`
      ╭▸ 
    6 │ create type r1 as range (subtype = int, subtype_diff = diff);
      ╰╴                                                       ━━━━
    error: operator class `text_ops` does not accept type `int4`
      ╭▸ 
    7 │ create type r2 as range (subtype = int, subtype_opclass = text_ops);
      ╰╴                                   ━━━
    ");
}

#[test]
fn range_subtype_unusable() {
    assert_snapshot!(check(r#"
create type r1 as range (subtype = anyelement);
create type r2 as range (subtype = int, collation = "C");
create type r3 as range (subtype = text, collation = "C");
"#), @r#"
    error: range subtype cannot be pseudo-type `anyelement`
      ╭▸ 
    2 │ create type r1 as range (subtype = anyelement);
      ╰╴                                   ━━━━━━━━━━
    error: range collation specified, but subtype `int4` does not support collations
      ╭▸ 
    3 │ create type r2 as range (subtype = int, collation = "C");
      ╰╴                                        ━━━━━━━━━━━━━━━
    "#);
}

#[test]
fn range_subtype_btree() {
    assert_snapshot!(check("
create type r as range (subtype = point);
create type r2 as range (subtype = int);
"), @"
    error: type `point` has no default operator class for access method `btree`
      ╭▸ 
    2 │ create type r as range (subtype = point);
      │                                   ━━━━━
      │
      ╰ help: specify an operator class
    ");
}

#[test]
fn multirange_type_name_string() {
    assert_snapshot!(check(r#"
create type floatrange as range (subtype = float8, multirange_type_name = 'MyMulti');
select '{}'::"MyMulti";
select '{}'::mymulti;
select '{}'::floatmultirange;
"#), @r#"
    error: cannot find type `mymulti`
      ╭▸ 
    4 │ select '{}'::mymulti;
      │              ━━━━━━━
      ╰╴
    help: a type with a similar name exists
      ╭╴
    4 - select '{}'::mymulti;
    4 + select '{}'::"MyMulti";
      ╰╴
    error: cannot find type `floatmultirange`
      ╭▸ 
    5 │ select '{}'::floatmultirange;
      │              ━━━━━━━━━━━━━━━
      ╰╴
    help: a type with a similar name exists
      ╭╴
    5 - select '{}'::floatmultirange;
    5 + select '{}'::datemultirange;
      ╰╴
    "#);
}

#[test]
fn create_range_type_functions() {
    assert_snapshot!(check("
create function diff(int, int) returns float8 language sql as 'select 1';
create function diff(text, text) returns float8 language sql as 'select 1';
create type r as range (subtype_diff = diff, subtype = int, subtype_opclass = int4_ops);
create type r2 as range (subtype = int, subtype_diff = nope);
create type r3 as range (subtype = numeric, subtype_diff = diff);
create type r4 as range (subtype = int, subtype_opclass = nope_ops);
create type r5;
create function canon(r5) returns r5 language c as 'canon', 'canon';
create type r5 as range (subtype = int, canonical = canon);
create type r6 as range (subtype = int, canonical = canon);
"), @"
    error: cannot find function `nope`
      ╭▸ 
    5 │ create type r2 as range (subtype = int, subtype_diff = nope);
      ╰╴                                                       ━━━━
    error: cannot find function `diff`
      ╭▸ 
    6 │ create type r3 as range (subtype = numeric, subtype_diff = diff);
      ╰╴                                                           ━━━━
    error: cannot find operator class `nope_ops`
      ╭▸ 
    7 │ create type r4 as range (subtype = int, subtype_opclass = nope_ops);
      ╰╴                                                          ━━━━━━━━
    error: a `canonical` function requires a shell type
       ╭▸ 
    11 │ create type r6 as range (subtype = int, canonical = canon);
       │                                                     ━━━━━
       │
       ╰ help: create the type as a shell type, then create its canonicalization function, then do a full `create type`
    ");
}

#[test]
fn drop_renamed_range_type_drops_multirange() {
    assert_snapshot!(check("
create type r as range (subtype = int);
alter type r rename to s;
select '{}'::r_multirange;
drop type s;
select '{}'::r_multirange;
create type m as range (subtype = int);
drop type m_multirange;
select null::m;
"), @"
    error: cannot find type `r_multirange`
      ╭▸ 
    6 │ select '{}'::r_multirange;
      │              ━━━━━━━━━━━━
      ╰╴
    help: a type with a similar name exists
      ╭╴
    6 - select '{}'::r_multirange;
    6 + select '{}'::tsmultirange;
      ╰╴
    error: cannot find type `m`
      ╭▸ 
    9 │ select null::m;
      ╰╴             ━
    ");
}

#[test]
fn range_type_constructors() {
    assert_snapshot!(check(r#"
create type textrange_c as range (subtype = text, collation = "C");
select
  textrange_c('A', 'Z'),
  textrange_c('A', 'Z', '[]'),
  textmultirange_c(),
  textmultirange_c(textrange_c('a', 'b')),
  textmultirange_c(textrange_c('a', 'b'), textrange_c('c', 'd'));
select lower(textrange_c('A', 'Z')) || 'a';
select textrange_c(1, 2);
create type fr as range (subtype = float8, multirange_type_name = mfr);
select mfr(fr(1, 2)), fr(null, 2.5);
alter type fr rename to fr2;
select fr(1.0, 2);
create view fv as
  select upper(fr(1.0, 2));
drop type fr2;
drop view fv;
drop type fr2;
select fr(1.0, 2);
select mfr();
"#), @"
    error: cannot find function `textrange_c(int4, int4)`
       ╭▸ 
    10 │ select textrange_c(1, 2);
       │        ━━━━━━━━━━━
       │
       ├ note: `textrange_c(text, text)` expects `text` for argument `$1`, found `int4`
       ├ note: `textrange_c(text, text, text)` takes 3 arguments but 2 arguments were supplied
       ╰ help: consider adding explicit type casts
    error: cannot drop type `fr2` because other objects depend on it
       ╭▸ 
    17 │ drop type fr2;
       │           ━━━
       ╰╴
    help: use `cascade` to drop the dependent objects too
       ╭╴
    17 │ drop type fr2 cascade;
       ╰╴              +++++++
    error: cannot find function `fr(numeric, int4)`
       ╭▸ 
    20 │ select fr(1.0, 2);
       ╰╴       ━━
    error: cannot find function `mfr()`
       ╭▸ 
    21 │ select mfr();
       ╰╴       ━━━
    ");
}

#[test]
fn range_to_multirange_cast() {
    assert_snapshot!(check("
create type textrange2 as range (subtype = text);
select textrange2('a', 'c')::textmultirange2;
"), @"no diagnostics");
}

#[test]
fn valid_range_values() {
    assert_snapshot!(check(r#"
select
  '[1,4)'::int4range,
  '(,]'::int8range,
  ' empty '::int4range,
  '["1", 2)'::int4range;
select '[1.5,2]'::numrange, '[1,1)'::int4range;
"#), @"no diagnostics");
}

#[test]
fn invalid_range_syntax() {
    assert_snapshot!(check(r#"
select '1,4)'::int4range, '[1]'::int4range, '[1,2,3]'::int4range;

select
  'empty x'::int4range,
  '[1,2] x'::int4range,
  '[1,2'::int4range,
  '[1,"2)'::int4range;
"#), @r#"
    error: expected `[` or `(` at start of range value
      ╭▸ 
    2 │ select '1,4)'::int4range, '[1]'::int4range, '[1,2,3]'::int4range;
      ╰╴        ━
    error: expected `,` after range lower bound
      ╭▸ 
    2 │ select '1,4)'::int4range, '[1]'::int4range, '[1,2,3]'::int4range;
      ╰╴                             ━
    error: too many commas in range value
      ╭▸ 
    2 │ select '1,4)'::int4range, '[1]'::int4range, '[1,2,3]'::int4range;
      │                                                  ━━
      │
      ╰ help: quote a bound that contains a comma, like `["a,b",c)`
    error: unexpected text after `empty` in range value
      ╭▸ 
    5 │   'empty x'::int4range,
      ╰╴         ━
    error: unexpected text after end of range value
      ╭▸ 
    6 │   '[1,2] x'::int4range,
      ╰╴         ━
    error: unexpected end of range value
      ╭▸ 
    7 │   '[1,2'::int4range,
      ╰╴  ━━━━━━
    error: unexpected end of range value
      ╭▸ 
    8 │   '[1,"2)'::int4range;
      ╰╴  ━━━━━━━━
    "#);
}

#[test]
fn discrete_range_bound_overflow() {
    assert_snapshot!(check(r#"
select
  '[,2147483647]'::int4range,
  '(2147483647,]'::int4range,
  '[2147483647,2147483647]'::int4range,
  '[,9223372036854775807]'::int8range,
  '(9223372036854775807,]'::int8range;

select
  '[1,2147483647)'::int4range,
  '[2147483647,]'::int4range,
  '(2147483647,2147483647]'::int4range,
  '{[,2147483647)}'::int4multirange;

select '{[1,2147483647]}'::int4multirange;
"#), @"
    error: range bound `2147483647` overflows `int4`
      ╭▸ 
    3 │   '[,2147483647]'::int4range,
      │      ━━━━━━━━━━
      │
      ╰ note: integer ranges are stored as `[lower, upper)`, which adds 1 to an exclusive lower bound or an inclusive upper bound
    error: range bound `2147483647` overflows `int4`
      ╭▸ 
    4 │   '(2147483647,]'::int4range,
      │     ━━━━━━━━━━
      │
      ╰ note: integer ranges are stored as `[lower, upper)`, which adds 1 to an exclusive lower bound or an inclusive upper bound
    error: range bound `2147483647` overflows `int4`
      ╭▸ 
    5 │   '[2147483647,2147483647]'::int4range,
      │                ━━━━━━━━━━
      │
      ╰ note: integer ranges are stored as `[lower, upper)`, which adds 1 to an exclusive lower bound or an inclusive upper bound
    error: range bound `9223372036854775807` overflows `int8`
      ╭▸ 
    6 │   '[,9223372036854775807]'::int8range,
      │      ━━━━━━━━━━━━━━━━━━━
      │
      ╰ note: integer ranges are stored as `[lower, upper)`, which adds 1 to an exclusive lower bound or an inclusive upper bound
    error: range bound `9223372036854775807` overflows `int8`
      ╭▸ 
    7 │   '(9223372036854775807,]'::int8range;
      │     ━━━━━━━━━━━━━━━━━━━
      │
      ╰ note: integer ranges are stored as `[lower, upper)`, which adds 1 to an exclusive lower bound or an inclusive upper bound
    error: range bound `2147483647` overflows `int4`
       ╭▸ 
    15 │ select '{[1,2147483647]}'::int4multirange;
       │             ━━━━━━━━━━
       │
       ╰ note: integer ranges are stored as `[lower, upper)`, which adds 1 to an exclusive lower bound or an inclusive upper bound
    ");
}

#[test]
fn invalid_range_bounds() {
    assert_snapshot!(check(r#"
select '[1,x)'::int4range, '[1, 99999999999)'::int4range, '[a,2]'::numrange;

select '[5,1]'::int4range, '[x,y)'::int4range, '1,x)'::int4range;

create type floatrange as range (subtype = float8);
create table t (r floatrange);
insert into t values ('[1,nope]');

create type mood as enum (
  'happy',
  'sad'
);
create type moodrange as range (subtype = mood);
select '[happy,sda]'::moodrange;
"#), @"
    error: invalid input value `x` for type `int4`
      ╭▸ 
    2 │ select '[1,x)'::int4range, '[1, 99999999999)'::int4range, '[a,2]'::numrange;
      ╰╴           ━
    error: value ` 99999999999` is out of range for type `int4`
      ╭▸ 
    2 │ select '[1,x)'::int4range, '[1, 99999999999)'::int4range, '[a,2]'::numrange;
      │                                ━━━━━━━━━━━━
      │
      ╰ note: `int4` values range from -2147483648 to 2147483647
    error: invalid input value `a` for type `numeric`
      ╭▸ 
    2 │ select '[1,x)'::int4range, '[1, 99999999999)'::int4range, '[a,2]'::numrange;
      ╰╴                                                            ━
    error: range lower bound is greater than its upper bound
      ╭▸ 
    4 │ select '[5,1]'::int4range, '[x,y)'::int4range, '1,x)'::int4range;
      ╰╴        ━━━━━
    error: invalid input value `x` for type `int4`
      ╭▸ 
    4 │ select '[5,1]'::int4range, '[x,y)'::int4range, '1,x)'::int4range;
      ╰╴                             ━
    error: invalid input value `y` for type `int4`
      ╭▸ 
    4 │ select '[5,1]'::int4range, '[x,y)'::int4range, '1,x)'::int4range;
      ╰╴                               ━
    error: expected `[` or `(` at start of range value
      ╭▸ 
    4 │ select '[5,1]'::int4range, '[x,y)'::int4range, '1,x)'::int4range;
      ╰╴                                                ━
    error: invalid input value `x` for type `int4`
      ╭▸ 
    4 │ select '[5,1]'::int4range, '[x,y)'::int4range, '1,x)'::int4range;
      ╰╴                                                  ━
    error: invalid input value `nope` for type `float8`
      ╭▸ 
    8 │ insert into t values ('[1,nope]');
      ╰╴                          ━━━━
    error: invalid input value `sda` for enum `mood`
       ╭▸ 
    15 │ select '[happy,sda]'::moodrange;
       ╰╴               ━━━
    ");
}

#[test]
fn invalid_multirange_values() {
    assert_snapshot!(check(r#"
select
  '[1,2)'::int4multirange,
  '{1, [2,x)}'::int4multirange,
  '{[1,2) [3,4)}'::int4multirange;

select
  '{[1,2),}'::int4multirange,
  '{} x'::int4multirange,
  '{[1,2)'::int4multirange,
  '{[5,1)}'::int4multirange;
"#), @"
    error: expected `{` at start of multirange value
      ╭▸ 
    3 │   '[1,2)'::int4multirange,
      ╰╴   ━
    error: expected a range in multirange value
      ╭▸ 
    4 │   '{1, [2,x)}'::int4multirange,
      │     ━
      │
      ╰ note: a range starts with `[` or `(`, or is `empty`
    error: invalid input value `x` for type `int4`
      ╭▸ 
    4 │   '{1, [2,x)}'::int4multirange,
      ╰╴          ━
    error: expected `,` or `}` after range in multirange value
      ╭▸ 
    5 │   '{[1,2) [3,4)}'::int4multirange;
      ╰╴          ━
    error: expected a range in multirange value
      ╭▸ 
    8 │   '{[1,2),}'::int4multirange,
      │           ━
      │
      ╰ note: a range starts with `[` or `(`, or is `empty`
    error: unexpected text after end of multirange value
      ╭▸ 
    9 │   '{} x'::int4multirange,
      ╰╴      ━
    error: unexpected end of multirange value
       ╭▸ 
    10 │   '{[1,2)'::int4multirange,
       ╰╴  ━━━━━━━━
    error: range lower bound is greater than its upper bound
       ╭▸ 
    11 │   '{[5,1)}'::int4multirange;
       ╰╴    ━━━━━
    ");
}

#[test]
fn multiple_errors_in_one_literal() {
    assert_snapshot!(check(r#"
select '1,x] y'::int4range;

select '{x, [1,y), [5,1) [2,z)} junk'::int4multirange;
"#), @"
    error: expected `[` or `(` at start of range value
      ╭▸ 
    2 │ select '1,x] y'::int4range;
      ╰╴        ━
    error: invalid input value `x` for type `int4`
      ╭▸ 
    2 │ select '1,x] y'::int4range;
      ╰╴          ━
    error: unexpected text after end of range value
      ╭▸ 
    2 │ select '1,x] y'::int4range;
      ╰╴             ━
    error: expected a range in multirange value
      ╭▸ 
    4 │ select '{x, [1,y), [5,1) [2,z)} junk'::int4multirange;
      │          ━
      │
      ╰ note: a range starts with `[` or `(`, or is `empty`
    error: invalid input value `y` for type `int4`
      ╭▸ 
    4 │ select '{x, [1,y), [5,1) [2,z)} junk'::int4multirange;
      ╰╴               ━
    error: range lower bound is greater than its upper bound
      ╭▸ 
    4 │ select '{x, [1,y), [5,1) [2,z)} junk'::int4multirange;
      ╰╴                   ━━━━━
    error: expected `,` or `}` after range in multirange value
      ╭▸ 
    4 │ select '{x, [1,y), [5,1) [2,z)} junk'::int4multirange;
      ╰╴                         ━
    error: invalid input value `z` for type `int4`
      ╭▸ 
    4 │ select '{x, [1,y), [5,1) [2,z)} junk'::int4multirange;
      ╰╴                            ━
    error: unexpected text after end of multirange value
      ╭▸ 
    4 │ select '{x, [1,y), [5,1) [2,z)} junk'::int4multirange;
      ╰╴                                ━━━━
    ");
}

#[test]
fn unknown_range_type_attribute() {
    assert_snapshot!(check("
create type r as range (subtype = int4, nope = 1);

create type r2 as range (subtype = int8, multirange_type_name = r2_multi);
"), @"
    error: unknown option `nope`
      ╭▸ 
    2 │ create type r as range (subtype = int4, nope = 1);
      ╰╴                                        ━━━━━━━━
    ");
}

#[test]
fn range_constructor_bounds_out_of_order() {
    assert_snapshot!(check("
select int4range(2, 1);
select int8range(2, 1, '[]');

select int4range(1, 1);
select int4range(1, 2);
select int4range(null, 1);
select int4range(2, null);
"), @"
    error: range lower bound is greater than its upper bound
      ╭▸ 
    2 │ select int4range(2, 1);
      ╰╴                    ━
    error: range lower bound is greater than its upper bound
      ╭▸ 
    3 │ select int8range(2, 1, '[]');
      ╰╴                    ━
    ");
}

#[test]
fn multirange_constructor_bounds_out_of_order() {
    assert_snapshot!(check("
select int4multirange(int4range(2, 1));
select int8multirange(int8range(1, 2), int8range(4, 3));

select int4multirange(int4range(1, 2));
"), @"
    error: range lower bound is greater than its upper bound
      ╭▸ 
    2 │ select int4multirange(int4range(2, 1));
      ╰╴                                   ━
    error: range lower bound is greater than its upper bound
      ╭▸ 
    3 │ select int8multirange(int8range(1, 2), int8range(4, 3));
      ╰╴                                                    ━
    ");
}

#[test]
fn range_constructor_invalid_flags() {
    assert_snapshot!(check("
select int4range(1, 2, 'xx');
select numrange(1, 2, '[');
select daterange(null, null, '[)]');

select int4range(1, 2, '(]');
select tsrange(null, null, '()');
select int4range(1, 2, null);
"), @"
    error: invalid range bound flags
      ╭▸ 
    2 │ select int4range(1, 2, 'xx');
      │                        ━━━━
      │
      ╰ help: use one of `[]`, `[)`, `(]`, or `()`
    error: invalid range bound flags
      ╭▸ 
    3 │ select numrange(1, 2, '[');
      │                       ━━━
      │
      ╰ help: use one of `[]`, `[)`, `(]`, or `()`
    error: invalid range bound flags
      ╭▸ 
    4 │ select daterange(null, null, '[)]');
      │                              ━━━━━
      │
      ╰ help: use one of `[]`, `[)`, `(]`, or `()`
    ");
}

#[test]
fn range_constructor_canonical_overflow() {
    assert_snapshot!(check("
select int4range(2147483647, 2147483647, '[]');
select int4range(1, 2147483647, '[]');
select int4range(2147483647, null, '(]');
select int8range(9223372036854775807, null, '()');

select int4range(2147483647, 2147483647, '(]');
select int4range(1, 2147483647);
select int4range(null, 2147483647, '()');
"), @"
    error: range bound `2147483647` overflows `int4`
      ╭▸ 
    2 │ select int4range(2147483647, 2147483647, '[]');
      │                              ━━━━━━━━━━
      │
      ╰ note: integer ranges are stored as `[lower, upper)`, which adds 1 to an exclusive lower bound or an inclusive upper bound
    error: range bound `2147483647` overflows `int4`
      ╭▸ 
    3 │ select int4range(1, 2147483647, '[]');
      │                     ━━━━━━━━━━
      │
      ╰ note: integer ranges are stored as `[lower, upper)`, which adds 1 to an exclusive lower bound or an inclusive upper bound
    error: range bound `2147483647` overflows `int4`
      ╭▸ 
    4 │ select int4range(2147483647, null, '(]');
      │                  ━━━━━━━━━━
      │
      ╰ note: integer ranges are stored as `[lower, upper)`, which adds 1 to an exclusive lower bound or an inclusive upper bound
    error: range bound `9223372036854775807` overflows `int8`
      ╭▸ 
    5 │ select int8range(9223372036854775807, null, '()');
      │                  ━━━━━━━━━━━━━━━━━━━
      │
      ╰ note: integer ranges are stored as `[lower, upper)`, which adds 1 to an exclusive lower bound or an inclusive upper bound
    ");
}

#[test]
fn non_contiguous_range_difference() {
    assert_snapshot!(check("
select int4range(1, 5) - int4range(2, 3);
select int8range(null, null) - int8range(2, 3, '[]');
select int4range(1, 5, '[]') - int4range(1, 5, '()');
select int4range(1, 5, '[]') - int4range(2, 5);

select int4range(1, 5) - int4range(1, 3);
select int4range(1, 5) - int4range(3, 3);
select int4range(1, 5) - int4range(2, 5);
"), @"
    error: range difference would not be contiguous
      ╭▸ 
    2 │ select int4range(1, 5) - int4range(2, 3);
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: range difference would not be contiguous
      ╭▸ 
    3 │ select int8range(null, null) - int8range(2, 3, '[]');
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: range difference would not be contiguous
      ╭▸ 
    4 │ select int4range(1, 5, '[]') - int4range(1, 5, '()');
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: range difference would not be contiguous
      ╭▸ 
    5 │ select int4range(1, 5, '[]') - int4range(2, 5);
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn numeric_range_literal_bounds_out_of_order() {
    assert_snapshot!(check("
select '[1.5,1]'::numrange;
select '(-1,-2)'::numrange;
select '[1e3, 999.9]'::numrange;

select '[1,1.5]'::numrange;
select '[1.50,1.5]'::numrange;
select '[1,]'::numrange;
select '[1,NaN]'::numrange;
"), @"
    error: range lower bound is greater than its upper bound
      ╭▸ 
    2 │ select '[1.5,1]'::numrange;
      ╰╴        ━━━━━━━
    error: range lower bound is greater than its upper bound
      ╭▸ 
    3 │ select '(-1,-2)'::numrange;
      ╰╴        ━━━━━━━
    error: range lower bound is greater than its upper bound
      ╭▸ 
    4 │ select '[1e3, 999.9]'::numrange;
      ╰╴        ━━━━━━━━━━━━
    ");
}
