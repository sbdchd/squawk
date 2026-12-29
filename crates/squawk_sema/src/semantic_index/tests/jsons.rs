use insta::assert_snapshot;

use super::check;

#[test]
fn json_returning_pseudo_type() {
    assert_snapshot!(check("
select json_value('{}'::jsonb, '$' returning anyelement);
select json_query('{}'::jsonb, '$' returning record);
select json_value('{}'::jsonb, '$' returning int);
"), @"
    error: SQL/JSON functions cannot return pseudo-type `anyelement`
      ╭▸ 
    2 │ select json_value('{}'::jsonb, '$' returning anyelement);
      ╰╴                                             ━━━━━━━━━━
    error: SQL/JSON functions cannot return pseudo-type `record`
      ╭▸ 
    3 │ select json_query('{}'::jsonb, '$' returning record);
      ╰╴                                             ━━━━━━
    ");
}

#[test]
fn json_table_format_json_type() {
    assert_snapshot!(check("
select * from json_table('{}', '$' columns (a int format json path '$'));
select *
from json_table(
  '{}',
  '$'
  columns (a text format json path '$', b jsonb format json path '$')
);
"), @"
    error: cannot use `format json` with column type `int4`
      ╭▸ 
    2 │ select * from json_table('{}', '$' columns (a int format json path '$'));
      │                                                   ━━━━━━━━━━━
      │
      ╰ help: `format json` columns must be a string, `json`, `jsonb`, or `bytea` type
    ");
}

#[test]
fn json_input_format_types() {
    assert_snapshot!(check("
select json_object('a': 1 format json);
select json_array(1 format json);
select json_arrayagg(1 format json);
select json_objectagg('a': 1 format json);
select json(1 with unique keys);
select json('{}'::json with unique keys);
select json('{}'::text format json encoding utf8);
select json_object('a': '{}'::text format json encoding utf8);
select
  json_array('{}'::jsonb format json),
  json('{}'::bytea format json encoding utf8),
  json('{}' with unique keys);
"), @"
    error: cannot use type `int4` with `format json`
      ╭▸ 
    2 │ select json_object('a': 1 format json);
      ╰╴                        ━
    error: cannot use type `int4` with `format json`
      ╭▸ 
    3 │ select json_array(1 format json);
      ╰╴                  ━
    error: cannot use type `int4` with `format json`
      ╭▸ 
    4 │ select json_arrayagg(1 format json);
      ╰╴                     ━
    error: cannot use type `int4` with `format json`
      ╭▸ 
    5 │ select json_objectagg('a': 1 format json);
      ╰╴                           ━
    error: cannot use type `int4` with `with unique keys`
      ╭▸ 
    6 │ select json(1 with unique keys);
      ╰╴            ━
    error: cannot use type `json` with `with unique keys`
      ╭▸ 
    7 │ select json('{}'::json with unique keys);
      ╰╴            ━━━━━━━━━━
    error: cannot use type `text` with a json `encoding` clause
      ╭▸ 
    8 │ select json('{}'::text format json encoding utf8);
      │             ━━━━━━━━━━
      │
      ╰ help: `encoding` is only allowed for `bytea` input
    error: cannot use type `text` with a json `encoding` clause
      ╭▸ 
    9 │ select json_object('a': '{}'::text format json encoding utf8);
      │                         ━━━━━━━━━━
      │
      ╰ help: `encoding` is only allowed for `bytea` input
    ");
}

#[test]
fn json_behavior_default_expression() {
    assert_snapshot!(check("
create table t (
  a int,
  j jsonb
);
select json_value('{}'::jsonb, '$' returning int default (select 1) on empty);
select json_value(j, '$' returning int default a on empty) from t;
select json_value(
  '{}'::jsonb,
  '$'
  returning int
  default generate_series(1, 2) on empty
);
select json_value(j, '$' returning int default a + 1 on empty) from t;
select json_value('{}'::jsonb, '$' returning int default count(*) on empty);
select json_value(
  '{}'::jsonb,
  '$'
  returning text
  default case when true then 'a' end on empty
);
select
  json_value('{}'::jsonb, '$' returning int default 1 + 2 on empty),
  json_value('{}'::jsonb, '$' returning int default (1)::int on empty);
"), @"
    error: `default` must be a constant, a non-aggregate function call, or an operator expression
      ╭▸ 
    6 │ select json_value('{}'::jsonb, '$' returning int default (select 1) on empty);
      ╰╴                                                         ━━━━━━━━━━
    error: `default` must be a constant, a non-aggregate function call, or an operator expression
      ╭▸ 
    7 │ select json_value(j, '$' returning int default a on empty) from t;
      ╰╴                                               ━
    error: `default` expression cannot return a set
       ╭▸ 
    12 │   default generate_series(1, 2) on empty
       ╰╴          ━━━━━━━━━━━━━━━━━━━━━
    error: `default` expression cannot reference columns
       ╭▸ 
    14 │ select json_value(j, '$' returning int default a + 1 on empty) from t;
       ╰╴                                               ━━━━━
    error: `default` must be a constant, a non-aggregate function call, or an operator expression
       ╭▸ 
    15 │ select json_value('{}'::jsonb, '$' returning int default count(*) on empty);
       ╰╴                                                         ━━━━━━━━
    error: `default` must be a constant, a non-aggregate function call, or an operator expression
       ╭▸ 
    20 │   default case when true then 'a' end on empty
       ╰╴          ━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn json_behavior_default_type() {
    assert_snapshot!(check("
select json_value('{}'::jsonb, '$' returning int default 'x' on empty);
select json_value('{}'::jsonb, '$' returning int default point(1, 1) on empty);
select json_query('{}'::jsonb, '$' returning int default 'y' on error);
select *
from json_table('{}', '$' columns (a int path '$' default 'z' on empty));
select
  json_value('{}'::jsonb, '$' returning int default '1' on empty),
  json_value('{}'::jsonb, '$' default 'x' on empty);
"), @"
    error: invalid input value `x` for type `int4`
      ╭▸ 
    2 │ select json_value('{}'::jsonb, '$' returning int default 'x' on empty);
      ╰╴                                                         ━━━
    error: cannot cast type `point` to type `int4`
      ╭▸ 
    3 │ select json_value('{}'::jsonb, '$' returning int default point(1, 1) on empty);
      ╰╴                                                         ━━━━━━━━━━━
    error: invalid input value `y` for type `int4`
      ╭▸ 
    4 │ select json_query('{}'::jsonb, '$' returning int default 'y' on error);
      ╰╴                                                         ━━━
    error: invalid input value `z` for type `int4`
      ╭▸ 
    6 │ from json_table('{}', '$' columns (a int path '$' default 'z' on empty));
      ╰╴                                                          ━━━
    ");
}

#[test]
fn is_json_input_type() {
    assert_snapshot!(check("
select 1 is json;
select 1 is not json object;
select
  '{}'::jsonb is json,
  '{}'::json is json,
  'x'::bytea is json,
  'a'::varchar is json,
  'x' is json,
  null is json;
"), @"
    error: cannot use type `int4` in an `is json` predicate
      ╭▸ 
    2 │ select 1 is json;
      ╰╴       ━
    error: cannot use type `int4` in an `is json` predicate
      ╭▸ 
    3 │ select 1 is not json object;
      ╰╴       ━
    ");
}

#[test]
fn json_constructor_returning_type() {
    assert_snapshot!(check("
select json_array(1 returning int);
select json_object('a': 1 returning point);
select
  json_array(1 returning text),
  json_array(1 returning jsonb),
  json_array(1 returning bytea);
"), @"
    error: cannot cast type `json` to type `int4`
      ╭▸ 
    2 │ select json_array(1 returning int);
      ╰╴                              ━━━
    error: cannot cast type `json` to type `point`
      ╭▸ 
    3 │ select json_object('a': 1 returning point);
      ╰╴                                    ━━━━━
    ");
}

#[test]
fn invalid_json_cast() {
    assert_snapshot!(check(r#"
select '{"a": 1,}'::json, ''::jsonb, '[1 2]'::json, '{"a": tru}'::jsonb;
"#), @r#"
    error: invalid JSON syntax for type `json`
      ╭▸ 
    2 │ select '{"a": 1,}'::json, ''::jsonb, '[1 2]'::json, '{"a": tru}'::jsonb;
      ╰╴                ━
    error: invalid JSON syntax for type `jsonb`
      ╭▸ 
    2 │ select '{"a": 1,}'::json, ''::jsonb, '[1 2]'::json, '{"a": tru}'::jsonb;
      ╰╴                          ━━
    error: invalid JSON syntax for type `json`
      ╭▸ 
    2 │ select '{"a": 1,}'::json, ''::jsonb, '[1 2]'::json, '{"a": tru}'::jsonb;
      ╰╴                                         ━
    error: invalid JSON syntax for type `jsonb`
      ╭▸ 
    2 │ select '{"a": 1,}'::json, ''::jsonb, '[1 2]'::json, '{"a": tru}'::jsonb;
      ╰╴                                                              ━
    "#);
}

#[test]
fn jsonb_only_errors() {
    assert_snapshot!(check(r#"
select
  '["a", "\u0000"]'::jsonb,
  '{"a": "\ud800"}'::jsonb,
  '[1, 1e99999999999999999999]'::jsonb,
  '{"a": "\u0000", "b": "\ud800", "c": 1e99999999999999999999}'::json;
"#), @r#"
    error: unsupported Unicode escape `\u0000` for type `jsonb`
      ╭▸ 
    3 │   '["a", "\u0000"]'::jsonb,
      ╰╴          ━━━━━━
    error: invalid Unicode surrogate `\ud800` for type `jsonb`
      ╭▸ 
    4 │   '{"a": "\ud800"}'::jsonb,
      ╰╴          ━━━━━━
    error: value `1e99999999999999999999` is out of range for type `numeric`
      ╭▸ 
    5 │   '[1, 1e99999999999999999999]'::jsonb,
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━
    "#);
}

#[test]
fn jsonb_error_range_in_escaped_literal() {
    assert_snapshot!(check(r#"
select
  e'{"a": "\\u0000"}'::jsonb,
  '{"a": "it''s \u0000"}'::jsonb,
  $$["\u0000"]$$::jsonb;
"#), @r#"
    error: unsupported Unicode escape `\u0000` for type `jsonb`
      ╭▸ 
    3 │   e'{"a": "\\u0000"}'::jsonb,
      ╰╴           ━━━━━━━
    error: unsupported Unicode escape `\u0000` for type `jsonb`
      ╭▸ 
    4 │   '{"a": "it''s \u0000"}'::jsonb,
      ╰╴                ━━━━━━
    error: unsupported Unicode escape `\u0000` for type `jsonb`
      ╭▸ 
    5 │   $$["\u0000"]$$::jsonb;
      ╰╴      ━━━━━━
    "#);
}

#[test]
fn valid_jsons() {
    assert_snapshot!(check(r#"
select
  '{"a": [1, -0, 1.5e-3, 1E+2, true, false, null]}'::jsonb,
  '{"a": 1, "a": 2}'::jsonb,
  '"\ud83d\ude00"'::jsonb,
  '"\ud800"'::json;
"#), @"no diagnostics");
}

#[test]
fn json_column_literals() {
    assert_snapshot!(check(r#"
create domain d as jsonb;
create table t (
  a json,
  b d
);
insert into t values ('{', '["\u0000"]');
select *
from t
where b = '[1,]' or b in ('{}', 'x');
"#), @r#"
    error: invalid JSON syntax for type `json`
      ╭▸ 
    7 │ insert into t values ('{', '["\u0000"]');
      ╰╴                       ━
    error: unsupported Unicode escape `\u0000` for type `jsonb`
      ╭▸ 
    7 │ insert into t values ('{', '["\u0000"]');
      ╰╴                              ━━━━━━
    error: invalid JSON syntax for type `jsonb`
       ╭▸ 
    10 │ where b = '[1,]' or b in ('{}', 'x');
       ╰╴              ━
    error: invalid JSON syntax for type `jsonb`
       ╭▸ 
    10 │ where b = '[1,]' or b in ('{}', 'x');
       ╰╴                                 ━
    "#);
}

#[test]
fn json_returning_restrictions() {
    assert_snapshot!(check(r#"
select json_serialize('{}' returning int);
select json_serialize('{}' returning "char");
select json_serialize('{}' returning varchar(3));
select json_serialize('{}' returning bytea format json encoding utf8);

select json_serialize('{}' returning bytea format json encoding utf16);
select json_serialize('{}' returning text format json encoding utf8);
select json_query('{}', '$' returning bytea format json encoding utf32);
select json_object('a': 1 returning bytea format json encoding utf16);
"#), @r#"
    error: cannot return type `int4` from `json_serialize`
      ╭▸ 
    2 │ select json_serialize('{}' returning int);
      │                                      ━━━
      │
      ╰ help: return a string type or `bytea`
    error: cannot return type `char` from `json_serialize`
      ╭▸ 
    3 │ select json_serialize('{}' returning "char");
      │                                      ━━━━━━
      │
      ╰ help: return a string type or `bytea`
    error: unsupported JSON encoding
      ╭▸ 
    7 │ select json_serialize('{}' returning bytea format json encoding utf16);
      │                                                                 ━━━━━
      │
      ╰ help: only `utf8` is supported
    error: cannot set a JSON encoding when returning type `text`
      ╭▸ 
    8 │ select json_serialize('{}' returning text format json encoding utf8);
      │                                                       ━━━━━━━━━━━━━
      │
      ╰ help: return `bytea` or remove the encoding
    error: unsupported JSON encoding
      ╭▸ 
    9 │ select json_query('{}', '$' returning bytea format json encoding utf32);
      │                                                                  ━━━━━
      │
      ╰ help: only `utf8` is supported
    error: unsupported JSON encoding
       ╭▸ 
    10 │ select json_object('a': 1 returning bytea format json encoding utf16);
       │                                                                ━━━━━
       │
       ╰ help: only `utf8` is supported
    "#);
}

#[test]
fn sqljson_query_input_types() {
    assert_snapshot!(check("
create table t (
  i int,
  b bytea,
  j jsonb,
  s text,
  p jsonpath
);

select json_value(1, '$');
select json_value(j, 1) from t;
select json_query(i, '$') from t;
select json_query(j, i) from t;
select json_exists(b, '$') from t;
select * from t, json_table(t.i, '$' columns (a int)) as jt;

select json_value('{}', '$');
select json_value(s, p) from t;
select json_query(j::json, s) from t;
select json_exists(j, '$.a') from t;
select * from t, json_table(t.s, '$' columns (a int)) as jt;
"), @"
    error: mismatched types for argument of `json_value`
       ╭▸ 
    10 │ select json_value(1, '$');
       │                   ━
       │
       ╰ note: expected `jsonb`, found `int4`
    error: mismatched types for argument of `json_value`
       ╭▸ 
    11 │ select json_value(j, 1) from t;
       │                      ━
       │
       ╰ note: expected `jsonpath`, found `int4`
    error: mismatched types for argument of `json_query`
       ╭▸ 
    12 │ select json_query(i, '$') from t;
       │                   ━
       │
       ╰ note: expected `jsonb`, found `int4`
    error: mismatched types for argument of `json_query`
       ╭▸ 
    13 │ select json_query(j, i) from t;
       │                      ━
       │
       ╰ note: expected `jsonpath`, found `int4`
    error: mismatched types for argument of `json_exists`
       ╭▸ 
    14 │ select json_exists(b, '$') from t;
       │                    ━
       │
       ╰ note: expected `jsonb`, found `bytea`
    error: mismatched types for argument of `json_table`
       ╭▸ 
    15 │ select * from t, json_table(t.i, '$' columns (a int)) as jt;
       │                             ━━━
       │
       ╰ note: expected `jsonb`, found `int4`
    ");
}

#[test]
fn populate_record_non_row_base() {
    assert_snapshot!(check("
select * from json_populate_record(1, '{}');

create table t (a int);
select * from jsonb_populate_record(null::t, '{}');
"), @"
    error: first argument of `json_populate_record` must be a row type
      ╭▸ 
    2 │ select * from json_populate_record(1, '{}');
      │                                    ━
      │
      ╰ note: expected a row type, found `int4`
    ");
}

#[test]
fn record_function_in_select_list() {
    assert_snapshot!(check(r#"
select json_to_record('{"a": 1}');

select * from json_to_record('{"a": 1}') as x (a int);

select * from rows from (json_to_record('{"a": 1}') as (a int));

select * from json_each(to_json(json_to_record('{"a": 1}')));

select (json_to_record('{"a": 1}')).a;
"#), @r#"
    error: cannot infer row type for result of `json_to_record`
      ╭▸ 
    2 │ select json_to_record('{"a": 1}');
      │        ━━━━━━━━━━━━━━
      │
      ╰ help: call it in `from` with a column definition list, like `as t(a int)`
    error: cannot infer row type for result of `json_to_record`
      ╭▸ 
    8 │ select * from json_each(to_json(json_to_record('{"a": 1}')));
      │                                 ━━━━━━━━━━━━━━
      │
      ╰ help: call it in `from` with a column definition list, like `as t(a int)`
    error: cannot infer row type for result of `json_to_record`
       ╭▸ 
    10 │ select (json_to_record('{"a": 1}')).a;
       │         ━━━━━━━━━━━━━━
       │
       ╰ help: call it in `from` with a column definition list, like `as t(a int)`
    error: no field `a` on type `record`
       ╭▸ 
    10 │ select (json_to_record('{"a": 1}')).a;
       ╰╴                                    ━
    "#);
}

#[test]
fn json_returning_setof() {
    assert_snapshot!(check("
select json_value('{}', '$' returning setof int);
select json_array(1 returning setof text);
"), @"
    error: SQL/JSON functions cannot return `setof` types
      ╭▸ 
    2 │ select json_value('{}', '$' returning setof int);
      ╰╴                                      ━━━━━━━━━
    error: SQL/JSON functions cannot return `setof` types
      ╭▸ 
    3 │ select json_array(1 returning setof text);
      ╰╴                              ━━━━━━━━━━
    ");
}

#[test]
fn json_table_exists_column_type() {
    assert_snapshot!(check("
create type pair as (
  a int
);
create domain small as int2;

select * from json_table('{}'::jsonb, '$' columns (a date exists)) t;
select *
from json_table('{}'::jsonb, '$' columns (a numeric exists true on error)) t;
select *
from json_table('{}'::jsonb, '$' columns (a bool[] exists error on error)) t;
select * from json_table('{}'::jsonb, '$' columns (a pair exists)) t;
select * from json_table('{}'::jsonb, '$' columns (a small exists)) t;

select *
from json_table('{}'::jsonb, '$' columns (a date exists unknown on error)) t;
select *
from json_table(
  '{}'::jsonb,
  '$'
  columns (
    a bool exists,
    b int exists,
    c text exists,
    d jsonb exists,
    e bytea exists
  )
) t;
"), @"
    error: cannot use type `date` for an `exists` column
      ╭▸ 
    7 │ select * from json_table('{}'::jsonb, '$' columns (a date exists)) t;
      │                                                      ━━━━
      │
      ├ note: `true` and `false` cannot be converted to `date`
      ╰ help: use `bool`, `int4`, or a string type, or add `unknown on error`
    error: cannot use type `numeric` for an `exists` column
      ╭▸ 
    9 │ from json_table('{}'::jsonb, '$' columns (a numeric exists true on error)) t;
      │                                             ━━━━━━━
      │
      ├ note: `true` and `false` cannot be converted to `numeric`
      ╰ help: use `bool`, `int4`, or a string type, or add `unknown on error`
    error: cannot use type `bool[]` for an `exists` column
       ╭▸ 
    11 │ from json_table('{}'::jsonb, '$' columns (a bool[] exists error on error)) t;
       │                                             ━━━━━━
       │
       ├ note: `true` and `false` cannot be converted to `bool[]`
       ╰ help: use `bool`, `int4`, or a string type, or add `unknown on error`
    error: cannot use type `pair` for an `exists` column
       ╭▸ 
    12 │ select * from json_table('{}'::jsonb, '$' columns (a pair exists)) t;
       │                                                      ━━━━
       │
       ├ note: `true` and `false` cannot be converted to `pair`
       ╰ help: use `bool`, `int4`, or a string type, or add `unknown on error`
    error: cannot use type `small` for an `exists` column
       ╭▸ 
    13 │ select * from json_table('{}'::jsonb, '$' columns (a small exists)) t;
       │                                                      ━━━━━
       │
       ├ note: `true` and `false` cannot be converted to `small`
       ╰ help: use `bool`, `int4`, or a string type, or add `unknown on error`
    ");
}

#[test]
fn json_serialize_input_type() {
    assert_snapshot!(check("
create table t (
  i int,
  d date,
  a text[],
  v varchar,
  b bytea,
  j json,
  jb jsonb
);

select json_serialize(1);
select json_serialize(d) from t;
select json_serialize(a) from t;
select json_serialize(i format json) from t;

select json_serialize('{}');
select json_serialize(v) from t;
select json_serialize(b) from t;
select json_serialize(j) from t;
select json_serialize(jb) from t;
select json_serialize(to_json(1));
"), @"
    error: mismatched types for argument of `json_serialize`
       ╭▸ 
    12 │ select json_serialize(1);
       │                       ━
       │
       ├ note: expected a string type, `bytea`, `json`, or `jsonb`, found `int4`
       ╰ help: convert it with `to_json` first
    error: mismatched types for argument of `json_serialize`
       ╭▸ 
    13 │ select json_serialize(d) from t;
       │                       ━
       │
       ├ note: expected a string type, `bytea`, `json`, or `jsonb`, found `date`
       ╰ help: convert it with `to_json` first
    error: mismatched types for argument of `json_serialize`
       ╭▸ 
    14 │ select json_serialize(a) from t;
       │                       ━
       │
       ├ note: expected a string type, `bytea`, `json`, or `jsonb`, found `text[]`
       ╰ help: convert it with `to_json` first
    error: mismatched types for argument of `json_serialize`
       ╭▸ 
    15 │ select json_serialize(i format json) from t;
       │                       ━
       │
       ├ note: expected a string type, `bytea`, `json`, or `jsonb`, found `int4`
       ╰ help: convert it with `to_json` first
    ");
}

#[test]
fn json_object_key_type() {
    assert_snapshot!(check("
create type pair as (
  a int
);
create table t (
  a int[],
  p pair,
  j json,
  jb jsonb,
  r int4range,
  d date
);

select json_object(array[1]: 1);
select json_object(row(1): 1);
select json_object(p: 1) from t;
select json_object(j: 1, jb: 2) from t;
select json_objectagg(a: 1) from t;

select json_object(1: 1);
select json_object(r: 1, d: 2) from t;
select json_object(a::text: 1) from t;
"), @"
    error: cannot use type `int4[]` as a JSON object key
       ╭▸ 
    14 │ select json_object(array[1]: 1);
       │                    ━━━━━━━━
       │
       ├ note: keys must be scalar, not arrays, composites, or JSON
       ╰ help: cast the key to `text`
    error: cannot use type `record` as a JSON object key
       ╭▸ 
    15 │ select json_object(row(1): 1);
       │                    ━━━━━━
       │
       ├ note: keys must be scalar, not arrays, composites, or JSON
       ╰ help: cast the key to `text`
    error: cannot use type `pair` as a JSON object key
       ╭▸ 
    16 │ select json_object(p: 1) from t;
       │                    ━
       │
       ├ note: keys must be scalar, not arrays, composites, or JSON
       ╰ help: cast the key to `text`
    error: cannot use type `json` as a JSON object key
       ╭▸ 
    17 │ select json_object(j: 1, jb: 2) from t;
       │                    ━
       │
       ├ note: keys must be scalar, not arrays, composites, or JSON
       ╰ help: cast the key to `text`
    error: cannot use type `jsonb` as a JSON object key
       ╭▸ 
    17 │ select json_object(j: 1, jb: 2) from t;
       │                          ━━
       │
       ├ note: keys must be scalar, not arrays, composites, or JSON
       ╰ help: cast the key to `text`
    error: cannot use type `int4[]` as a JSON object key
       ╭▸ 
    18 │ select json_objectagg(a: 1) from t;
       │                       ━
       │
       ├ note: keys must be scalar, not arrays, composites, or JSON
       ╰ help: cast the key to `text`
    ");
}

#[test]
fn json_object_function_arguments() {
    assert_snapshot!(check("
select json_object(1);
select json_object(1, 2);

select json_object('{a,b}');
select json_object('{a,b}'::text[]);
select json_object('{a,b}'::text[], '{c,d}'::text[]);
select json_object();
"), @"
    error: cannot find function `json_object`
      ╭▸ 
    2 │ select json_object(1);
      ╰╴       ━━━━━━━━━━━
    error: cannot find function `json_object`
      ╭▸ 
    3 │ select json_object(1, 2);
      ╰╴       ━━━━━━━━━━━
    ");
}

#[test]
fn json_table_path_literal() {
    assert_snapshot!(check("
select * from json_table('{}'::jsonb, '$' || '.a' columns (a int));
select * from json_table('{}'::jsonb, '$'::jsonpath columns (a int));

select * from json_table('{}'::jsonb, '$' columns (a int));
select * from json_table('{}'::jsonb, ('$') columns (a int));
select * from json_table('{}'::jsonb, e'$' columns (a int));
"), @"
    error: `json_table` path must be a string literal
      ╭▸ 
    2 │ select * from json_table('{}'::jsonb, '$' || '.a' columns (a int));
      ╰╴                                      ━━━━━━━━━━━
    error: `json_table` path must be a string literal
      ╭▸ 
    3 │ select * from json_table('{}'::jsonb, '$'::jsonpath columns (a int));
      ╰╴                                      ━━━━━━━━━━━━━
    ");
}

#[test]
fn duplicate_json_table_names() {
    assert_snapshot!(check("
select * from json_table('{}'::jsonb, '$' columns (a int, a int));
select * from json_table('{}'::jsonb, '$' as p columns (nested '$' as p columns (b int)));

select * from json_table('{}'::jsonb, '$' as p columns (a int, nested '$' as q columns (b int)));
"), @"
    error: duplicate `json_table` column or path name `a`
      ╭▸ 
    2 │ select * from json_table('{}'::jsonb, '$' columns (a int, a int));
      ╰╴                                                          ━
    error: duplicate `json_table` column or path name `p`
      ╭▸ 
    3 │ select * from json_table('{}'::jsonb, '$' as p columns (nested '$' as p columns (b int)));
      ╰╴                                                                      ━
    ");
}

#[test]
fn invalid_json_behavior() {
    assert_snapshot!(check("
select json_value('{}'::jsonb, '$' empty array on error);
select json_exists('{}'::jsonb, '$' default 1 on error);
select json_query('{}'::jsonb, '$' true on error);

select json_value('{}'::jsonb, '$' default 1 on empty null on error);
select json_exists('{}'::jsonb, '$' unknown on error);
select json_query('{}'::jsonb, '$' empty object on empty empty array on error);
"), @"
    error: invalid `on error` behavior for `json_value`
      ╭▸ 
    2 │ select json_value('{}'::jsonb, '$' empty array on error);
      ╰╴                                   ━━━━━━━━━━━
    error: invalid `on error` behavior for `json_exists`
      ╭▸ 
    3 │ select json_exists('{}'::jsonb, '$' default 1 on error);
      ╰╴                                    ━━━━━━━━━
    error: invalid `on error` behavior for `json_query`
      ╭▸ 
    4 │ select json_query('{}'::jsonb, '$' true on error);
      ╰╴                                   ━━━━
    ");
}

#[test]
fn json_query_quotes_with_wrapper() {
    assert_snapshot!(check(r#"
select json_query('"a"'::jsonb, '$' with wrapper omit quotes);

select json_query('"a"'::jsonb, '$' without wrapper omit quotes);
select json_query('"a"'::jsonb, '$' with wrapper);
"#), @r#"
    error: `quotes` behavior cannot be specified with `with wrapper`
      ╭▸ 
    2 │ select json_query('"a"'::jsonb, '$' with wrapper omit quotes);
      ╰╴                                                 ━━━━━━━━━━━
    "#);
}

#[test]
fn json_array_subquery_columns() {
    assert_snapshot!(check("
select json_array(select 1, 2);
select json_array(values (1, 2));

select json_array(select 1);
"), @"
    error: subquery has 2 columns but 1 was expected
      ╭▸ 
    2 │ select json_array(select 1, 2);
      ╰╴                  ━━━━━━━━━━━
    error: subquery has 2 columns but 1 was expected
      ╭▸ 
    3 │ select json_array(values (1, 2));
      ╰╴                  ━━━━━━━━━━━━━
    ");
}

#[test]
fn json_table_multiple_ordinality() {
    assert_snapshot!(check("
select * from json_table('[1]'::jsonb, '$[*]' columns (n for ordinality, m for ordinality));

select * from json_table('[1]'::jsonb, '$[*]' columns (n for ordinality, nested '$' columns (m for ordinality)));
"), @"
    error: only one `for ordinality` column is allowed
      ╭▸ 
    2 │ select * from json_table('[1]'::jsonb, '$[*]' columns (n for ordinality, m for ordinality));
      ╰╴                                                                         ━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn null_json_object_key() {
    assert_snapshot!(check("
select json_object(null : 2);

select json_object('a' : null);
"), @"
    error: `null` is not allowed as an object key
      ╭▸ 
    2 │ select json_object(null : 2);
      ╰╴                   ━━━━
    ");
}

#[test]
fn duplicate_json_keys_with_unique_keys() {
    assert_snapshot!(check(r#"
select json_object('a': 1, 'a': 2 with unique keys);
select json('{"a":1,"a":2}' with unique keys);
select json('{"b":{"a":1,"a":2}}' with unique keys);
select json(E'{\"\x62\":1,\n\"b\":2}' with unique keys);

select json_object('a': 1, 'a': 2);
select json('{"a":1,"a":2}');
select json('{"a":1,"b":{"a":2}}' with unique keys);
"#), @r#"
    error: duplicate json object key `a`
      ╭▸ 
    2 │ select json_object('a': 1, 'a': 2 with unique keys);
      │                            ━━━
      │
      ╰ help: remove the duplicate key or drop `with unique keys`
    error: duplicate json object key `a`
      ╭▸ 
    3 │ select json('{"a":1,"a":2}' with unique keys);
      │                     ━━━
      │
      ╰ help: remove the duplicate key or drop `with unique keys`
    error: duplicate json object key `a`
      ╭▸ 
    4 │ select json('{"b":{"a":1,"a":2}}' with unique keys);
      │                          ━━━
      │
      ╰ help: remove the duplicate key or drop `with unique keys`
    error: duplicate json object key `b`
      ╭▸ 
    5 │ select json(E'{\"\x62\":1,\n\"b\":2}' with unique keys);
      │                             ━━━━━
      │
      ╰ help: remove the duplicate key or drop `with unique keys`
    "#);
}

#[test]
fn json_value_returning_format() {
    assert_snapshot!(check("
select json_value('{}'::jsonb, '$' returning text format json);

select json_value('{}'::jsonb, '$' returning text);
"), @"
    error: cannot specify `format json` in the `returning` clause of `json_value`
      ╭▸ 
    2 │ select json_value('{}'::jsonb, '$' returning text format json);
      ╰╴                                                  ━━━━━━━━━━━
    ");
}
