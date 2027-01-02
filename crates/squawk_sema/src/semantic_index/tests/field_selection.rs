use insta::assert_snapshot;

use super::check;

#[test]
fn field_function_set_returning_contexts() {
    assert_snapshot!(check("
select 1 where (array[1]).unnest > 0;

select coalesce((array[1]).unnest, 0);

select case when true then (array[1]).unnest end;
"), @"
    error: set-returning functions are not allowed in `where`
      ╭▸ 
    2 │ select 1 where (array[1]).unnest > 0;
      ╰╴               ━━━━━━━━━━━━━━━━━
    error: set-returning functions are not allowed in `coalesce`
      ╭▸ 
    4 │ select coalesce((array[1]).unnest, 0);
      │                 ━━━━━━━━━━━━━━━━━
      │
      ╰ help: move the set-returning function into a `lateral` `from` item
    error: set-returning functions are not allowed in `case`
      ╭▸ 
    6 │ select case when true then (array[1]).unnest end;
      │                            ━━━━━━━━━━━━━━━━━
      │
      ╰ help: move the set-returning function into a `lateral` `from` item
    ");
}

#[test]
fn field_function_aggregate_contexts() {
    assert_snapshot!(check("
select 1 where (1).sum > 0;

select 1 from generate_series(1, 1) r where r.sum > 0;
"), @"
    error: aggregates are not allowed in `where`
      ╭▸ 
    2 │ select 1 where (1).sum > 0;
      ╰╴               ━━━━━━━
    error: aggregates are not allowed in `where`
      ╭▸ 
    4 │ select 1 from generate_series(1, 1) r where r.sum > 0;
      ╰╴                                            ━━━━━
    ");
}

#[test]
fn field_function_nested_aggregates() {
    assert_snapshot!(check("
select ((1).sum).sum;

select sum((1).sum);
select (sum(1)).sum;
"), @"
    error: aggregates cannot be nested
      ╭▸ 
    2 │ select ((1).sum).sum;
      ╰╴        ━━━━━━━
    error: aggregates cannot be nested
      ╭▸ 
    4 │ select sum((1).sum);
      ╰╴           ━━━━━━━
    error: aggregates cannot be nested
      ╭▸ 
    5 │ select (sum(1)).sum;
      ╰╴        ━━━━━━
    ");
}

#[test]
fn field_function_aggregate_contains_set_returning() {
    assert_snapshot!(check("
select ((array[1]).unnest).sum;

select sum((array[1]).unnest);
select (unnest(array[1])).sum;
"), @"
    error: aggregates cannot contain set-returning functions
      ╭▸ 
    2 │ select ((array[1]).unnest).sum;
      │         ━━━━━━━━━━━━━━━━━
      │
      ╰ help: move the set-returning function into a `lateral` `from` item
    error: aggregates cannot contain set-returning functions
      ╭▸ 
    4 │ select sum((array[1]).unnest);
      │            ━━━━━━━━━━━━━━━━━
      │
      ╰ help: move the set-returning function into a `lateral` `from` item
    error: aggregates cannot contain set-returning functions
      ╭▸ 
    5 │ select (unnest(array[1])).sum;
      │         ━━━━━━━━━━━━━━━━
      │
      ╰ help: move the set-returning function into a `lateral` `from` item
    ");
}

#[test]
fn field_function_window_without_over() {
    assert_snapshot!(check("
select (1).first_value;
"), @"
    error: window function `first_value` requires an `over` clause
      ╭▸ 
    2 │ select (1).first_value;
      │        ━━━━━━━━━━━━━━━
      │
      ╰ help: use function-call notation with an `over` clause
    ");
}

#[test]
fn field_function_allowed_select_calls() {
    assert_snapshot!(check("
select (array[1]).unnest;
select abs((array[1]).unnest);

select (1).sum;
select (1).sum + sum(2);

select r.array_agg from generate_series(1, 1) r;
"), @"no diagnostics");
}

#[test]
fn column_and_function_notation() {
    assert_snapshot!(check("
create table t (a text);
create function d(t) returns text as 'select 1' language sql;
select a, t.a, a(t), t.d, d(t) from t;
select t.nope, nope(t), t from t;
"), @"
    error: cannot find column `t.nope`
      ╭▸ 
    5 │ select t.nope, nope(t), t from t;
      ╰╴         ━━━━
    error: cannot find function `nope(t)`
      ╭▸ 
    5 │ select t.nope, nope(t), t from t;
      ╰╴               ━━━━
    ");
}

#[test]
fn row_function_requires_matching_type() {
    assert_snapshot!(check("
create table t (a text);
create table u (b text);
create function d(u) returns text as 'select 1' language sql;
select t.d, u.d from t, u;
"), @"
    error: cannot find column `t.d`
      ╭▸ 
    5 │ select t.d, u.d from t, u;
      │          ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    5 - select t.d, u.d from t, u;
    5 + select t.a, u.d from t, u;
      ╰╴
    ");
}

#[test]
fn field_access_on_expressions() {
    assert_snapshot!(check(r#"
create type pair as (x int, y int);
create table t (p pair, ps pair[]);
select
  (p).x,
  (p).nope,
  (t).p,
  (t.p).y,
  (ps[1]).x,
  (ps[1:2]).x,
  (p::pair).y,
  ((p)).x,
  (row(1, 2)::pair).x,
  (case when true then p end).x,
  (p collate "C").x,
  (array[p]).x,
  (1 + 1).x,
  (f()).x,
  (-p).x,
  ((p).x).y
from t;
"#), @r#"
    error: cannot find column `nope`
      ╭▸ 
    6 │   (p).nope,
      ╰╴      ━━━━
    error: no field `x` on type `pair[]`
       ╭▸ 
    10 │   (ps[1:2]).x,
       ╰╴            ━
    error: type `pair` does not support collations
       ╭▸ 
    15 │   (p collate "C").x,
       ╰╴     ━━━━━━━━━━━
    error: no field `x` on type `pair[]`
       ╭▸ 
    16 │   (array[p]).x,
       ╰╴             ━
    error: no field `x` on type `int4`
       ╭▸ 
    17 │   (1 + 1).x,
       ╰╴          ━
    error: cannot find function `f()`
       ╭▸ 
    18 │   (f()).x,
       ╰╴   ━
    error: cannot find operator `- pair`
       ╭▸ 
    19 │   (-p).x,
       │    ━
       │
       ╰ help: consider adding explicit type casts
    error: no field `y` on type `int4`
       ╭▸ 
    20 │   ((p).x).y
       ╰╴          ━
    "#);
}

#[test]
fn field_access_star_on_expressions() {
    assert_snapshot!(check("
create type pair as (x int, y int);
create table t (p pair);
select x, y, nope from (select (p).* from t) s;
"), @"
    error: cannot find column `nope`
      ╭▸ 
    4 │ select x, y, nope from (select (p).* from t) s;
      ╰╴             ━━━━
    ");
}

#[test]
fn paren_source_uses_column_aliases() {
    assert_snapshot!(check("
create table t (a int, b int);
select (t).x, (t).* from t as t(x, y);
select (t).a from t as t(x, y);
"), @"
    error: cannot find column `t.a`
      ╭▸ 
    4 │ select (t).a from t as t(x, y);
      │            ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    4 - select (t).a from t as t(x, y);
    4 + select (t).x from t as t(x, y);
      ╰╴
    ");
}

#[test]
fn paren_star_source_uses_column_aliases() {
    assert_snapshot!(check("
create table t (a int, b int);
select (t.*).x, ((t.*)).* from t as t(x, y);
select (t.*).a from t as t(x, y);
"), @"
    error: cannot find column `t.a`
      ╭▸ 
    4 │ select (t.*).a from t as t(x, y);
      │              ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    4 - select (t.*).a from t as t(x, y);
    4 + select (t.*).x from t as t(x, y);
      ╰╴
    ");
}

#[test]
fn paren_scalar_function_source_is_not_composite() {
    assert_snapshot!(check("
select f.x, (f).x, (f).* from generate_series(1, 2) as f(x);
select (f).f from generate_series(1, 2) as f;
select (f).x from unnest(array[1]) as f(x);
select (f).x from unnest(array[1], array[2]) as f(x, y);
select (f).x from generate_series(1, 2) with ordinality as f(x, n);
select (f).x from rows from (generate_series(1, 2)) as f(x);
"), @"
    error: no field `x` on type `int4`
      ╭▸ 
    2 │ select f.x, (f).x, (f).* from generate_series(1, 2) as f(x);
      ╰╴                ━
    error: type `int4` is not a composite type
      ╭▸ 
    2 │ select f.x, (f).x, (f).* from generate_series(1, 2) as f(x);
      ╰╴                       ━
    error: no field `f` on type `int4`
      ╭▸ 
    3 │ select (f).f from generate_series(1, 2) as f;
      ╰╴           ━
    error: no field `x` on type `int4`
      ╭▸ 
    4 │ select (f).x from unnest(array[1]) as f(x);
      ╰╴           ━
    error: no field `x` on type `int4`
      ╭▸ 
    7 │ select (f).x from rows from (generate_series(1, 2)) as f(x);
      ╰╴           ━
    ");
}

#[test]
fn record_field_selection_is_unchecked() {
    assert_snapshot!(check("
select (row(1, 2)).f1, ((1, 2)).f2;
"), @"no diagnostics");
}

#[test]
fn domain_over_composite_field_selection() {
    assert_snapshot!(check("
create type c as (x int);
create domain d as c;
create table u (dc d);
select (dc).x, (dc).*, (dc).zz from u;
"), @"
    error: cannot find column `zz`
      ╭▸ 
    5 │ select (dc).x, (dc).*, (dc).zz from u;
      ╰╴                            ━━
    ");
}

#[test]
fn array_field_selection_is_not_composite() {
    assert_snapshot!(check("
create table u (arr int[]);
select (arr).zz, (arr).* from u;
"), @"
    error: no field `zz` on type `int4[]`
      ╭▸ 
    3 │ select (arr).zz, (arr).* from u;
      ╰╴             ━━
    error: type `int4[]` is not a composite type
      ╭▸ 
    3 │ select (arr).zz, (arr).* from u;
      ╰╴                       ━
    ");
}

#[test]
fn cte_scalar_column_is_not_composite() {
    assert_snapshot!(check("
with t as (select 1 a)
select (a).f, (a).* from t;
"), @"
    error: no field `f` on type `int4`
      ╭▸ 
    3 │ select (a).f, (a).* from t;
      ╰╴           ━
    error: type `int4` is not a composite type
      ╭▸ 
    3 │ select (a).f, (a).* from t;
      ╰╴                  ━
    ");
}

#[test]
fn unknown_field_selection_is_not_composite() {
    assert_snapshot!(check("
select (null).zz;
"), @"
    error: no field `zz` on type `unknown`
      ╭▸ 
    2 │ select (null).zz;
      ╰╴              ━━
    ");
}

#[test]
fn untyped_composite_field_selection() {
    assert_snapshot!(check("
create table t (a int, b int);
prepare p(t) as select ($1).zz;
select (coalesce(t, t)).zz, (case when true then t end).zz from t;
"), @"
    error: cannot find column `zz`
      ╭▸ 
    3 │ prepare p(t) as select ($1).zz;
      ╰╴                            ━━
    error: cannot find column `zz`
      ╭▸ 
    4 │ select (coalesce(t, t)).zz, (case when true then t end).zz from t;
      ╰╴                        ━━
    error: cannot find column `zz`
      ╭▸ 
    4 │ select (coalesce(t, t)).zz, (case when true then t end).zz from t;
      ╰╴                                                        ━━
    ");
}

#[test]
fn greatest_least_field_selection() {
    assert_snapshot!(check("
create table t (a int, b int);
select (greatest(1, 2)).x, (least(1, 2)).x;
select (greatest(t, t)).zz, (least(t, t)).zz from t;
"), @"
    error: no field `x` on type `int4`
      ╭▸ 
    3 │ select (greatest(1, 2)).x, (least(1, 2)).x;
      ╰╴                        ━
    error: no field `x` on type `int4`
      ╭▸ 
    3 │ select (greatest(1, 2)).x, (least(1, 2)).x;
      ╰╴                                         ━
    error: cannot find column `zz`
      ╭▸ 
    4 │ select (greatest(t, t)).zz, (least(t, t)).zz from t;
      ╰╴                        ━━
    error: cannot find column `zz`
      ╭▸ 
    4 │ select (greatest(t, t)).zz, (least(t, t)).zz from t;
      ╰╴                                          ━━
    ");
}

#[test]
fn nullif_field_selection() {
    assert_snapshot!(check("
create table t (a int, b int);
select (nullif(1, 2)).x, (nullif(t, t)).zz from t;
"), @"
    error: no field `x` on type `int4`
      ╭▸ 
    3 │ select (nullif(1, 2)).x, (nullif(t, t)).zz from t;
      ╰╴                      ━
    error: cannot find column `zz`
      ╭▸ 
    3 │ select (nullif(1, 2)).x, (nullif(t, t)).zz from t;
      ╰╴                                        ━━
    ");
}

#[test]
fn unknown_literal_branches_resolve_to_text() {
    assert_snapshot!(check("
select (coalesce('a', 'b')).x, (coalesce(null, null)).x;
select (case when true then 'a' end).x, (case when true then null end).*;
"), @"
    error: no field `x` on type `text`
      ╭▸ 
    2 │ select (coalesce('a', 'b')).x, (coalesce(null, null)).x;
      ╰╴                            ━
    error: no field `x` on type `text`
      ╭▸ 
    2 │ select (coalesce('a', 'b')).x, (coalesce(null, null)).x;
      ╰╴                                                      ━
    error: no field `x` on type `text`
      ╭▸ 
    3 │ select (case when true then 'a' end).x, (case when true then null end).*;
      ╰╴                                     ━
    error: type `text` is not a composite type
      ╭▸ 
    3 │ select (case when true then 'a' end).x, (case when true then null end).*;
      ╰╴                                                                       ━
    ");
}

#[test]
fn nullif_unknown_first_arg_uses_other_type() {
    assert_snapshot!(check("
select (nullif(null, 1)).x, (nullif('1', 1)).x;
"), @"
    error: no field `x` on type `int4`
      ╭▸ 
    2 │ select (nullif(null, 1)).x, (nullif('1', 1)).x;
      ╰╴                         ━
    error: no field `x` on type `int4`
      ╭▸ 
    2 │ select (nullif(null, 1)).x, (nullif('1', 1)).x;
      ╰╴                                             ━
    ");
}

#[test]
fn row_field_selection() {
    assert_snapshot!(check("
create function f() returns record
  language sql
  as 'select 1, 2';
create function g(out a int, out b int)
  language sql
  as 'select 1, 2';
select
  (row(1, 2)).f2,
  ((1, 2)).f1,
  (row(1)).x,
  ((1, 2)).*,
  (f()).x,
  (g()).a,
  (g()).zz;
"), @"
    error: no field `x` on type `record`
       ╭▸ 
    11 │   (row(1)).x,
       ╰╴           ━
    error: no field `x` on type `record`
       ╭▸ 
    13 │   (f()).x,
       ╰╴        ━
    error: no field `zz` on type `record`
       ╭▸ 
    15 │   (g()).zz;
       ╰╴        ━━
    ");
}

#[test]
fn boolean_expr_field_selection() {
    assert_snapshot!(check("
select (exists(select 1)).x, (1 between 0 and 2).x, (1 not between 0 and 2).x;
select
  (1 is null).x,
  (1 isnull).x,
  (1 notnull).x,
  (true is true).x,
  (true is not false).x;
select (not true).x, (true and false).x, (true or false).x, ('1' is json).x;
"), @"
    error: no field `x` on type `bool`
      ╭▸ 
    2 │ select (exists(select 1)).x, (1 between 0 and 2).x, (1 not between 0 and 2).x;
      ╰╴                          ━
    error: no field `x` on type `bool`
      ╭▸ 
    2 │ select (exists(select 1)).x, (1 between 0 and 2).x, (1 not between 0 and 2).x;
      ╰╴                                                 ━
    error: no field `x` on type `bool`
      ╭▸ 
    2 │ select (exists(select 1)).x, (1 between 0 and 2).x, (1 not between 0 and 2).x;
      ╰╴                                                                            ━
    error: no field `x` on type `bool`
      ╭▸ 
    4 │   (1 is null).x,
      ╰╴              ━
    error: no field `x` on type `bool`
      ╭▸ 
    5 │   (1 isnull).x,
      ╰╴             ━
    error: no field `x` on type `bool`
      ╭▸ 
    6 │   (1 notnull).x,
      ╰╴              ━
    error: no field `x` on type `bool`
      ╭▸ 
    7 │   (true is true).x,
      ╰╴                 ━
    error: no field `x` on type `bool`
      ╭▸ 
    8 │   (true is not false).x;
      ╰╴                      ━
    error: no field `x` on type `bool`
      ╭▸ 
    9 │ select (not true).x, (true and false).x, (true or false).x, ('1' is json).x;
      ╰╴                  ━
    error: no field `x` on type `bool`
      ╭▸ 
    9 │ select (not true).x, (true and false).x, (true or false).x, ('1' is json).x;
      ╰╴                                      ━
    error: no field `x` on type `bool`
      ╭▸ 
    9 │ select (not true).x, (true and false).x, (true or false).x, ('1' is json).x;
      ╰╴                                                         ━
    error: no field `x` on type `bool`
      ╭▸ 
    9 │ select (not true).x, (true and false).x, (true or false).x, ('1' is json).x;
      ╰╴                                                                          ━
    ");
}

#[test]
fn date_time_keyword_field_selection() {
    assert_snapshot!(check("
select
  (current_date).x,
  (current_time).x,
  (current_time(1)).x,
  (current_timestamp(3)).x;
select
  (localtime).x,
  (localtime(1)).x,
  (localtimestamp).x,
  (localtimestamp(1)).x;
"), @"
    error: no field `x` on type `date`
      ╭▸ 
    3 │   (current_date).x,
      ╰╴                 ━
    error: no field `x` on type `timetz`
      ╭▸ 
    4 │   (current_time).x,
      ╰╴                 ━
    error: no field `x` on type `timetz`
      ╭▸ 
    5 │   (current_time(1)).x,
      ╰╴                    ━
    error: no field `x` on type `timestamptz`
      ╭▸ 
    6 │   (current_timestamp(3)).x;
      ╰╴                         ━
    error: no field `x` on type `time`
      ╭▸ 
    8 │   (localtime).x,
      ╰╴              ━
    error: no field `x` on type `time`
      ╭▸ 
    9 │   (localtime(1)).x,
      ╰╴                 ━
    error: no field `x` on type `timestamp`
       ╭▸ 
    10 │   (localtimestamp).x,
       ╰╴                   ━
    error: no field `x` on type `timestamp`
       ╭▸ 
    11 │   (localtimestamp(1)).x;
       ╰╴                      ━
    ");
}

#[test]
fn json_field_selection() {
    assert_snapshot!(check("
select
  (json_object()).x,
  (json_object(returning jsonb)).x,
  (json_array()).x,
  (json_array(returning jsonb)).x,
  (json('1')).x,
  (json_scalar(1)).x,
  (json_serialize('1'::json)).x,
  (json_serialize('1'::json returning bytea)).x;
select
  (json_query('1'::jsonb, '$')).x,
  (json_query('1'::jsonb, '$' returning text)).x,
  (json_value('1'::jsonb, '$')).x,
  (json_value('1'::jsonb, '$' returning int)).x,
  (json_exists('1'::jsonb, '$')).x;
select (json_objectagg(k: v)).x, (json_arrayagg(v returning jsonb)).x
from (values ('a', 1)) as t (k, v);
"), @"
    error: no field `x` on type `json`
      ╭▸ 
    3 │   (json_object()).x,
      ╰╴                  ━
    error: no field `x` on type `jsonb`
      ╭▸ 
    4 │   (json_object(returning jsonb)).x,
      ╰╴                                 ━
    error: no field `x` on type `json`
      ╭▸ 
    5 │   (json_array()).x,
      ╰╴                 ━
    error: no field `x` on type `jsonb`
      ╭▸ 
    6 │   (json_array(returning jsonb)).x,
      ╰╴                                ━
    error: no field `x` on type `json`
      ╭▸ 
    7 │   (json('1')).x,
      ╰╴              ━
    error: no field `x` on type `json`
      ╭▸ 
    8 │   (json_scalar(1)).x,
      ╰╴                   ━
    error: no field `x` on type `text`
      ╭▸ 
    9 │   (json_serialize('1'::json)).x,
      ╰╴                              ━
    error: no field `x` on type `bytea`
       ╭▸ 
    10 │   (json_serialize('1'::json returning bytea)).x;
       ╰╴                                              ━
    error: no field `x` on type `jsonb`
       ╭▸ 
    12 │   (json_query('1'::jsonb, '$')).x,
       ╰╴                                ━
    error: no field `x` on type `text`
       ╭▸ 
    13 │   (json_query('1'::jsonb, '$' returning text)).x,
       ╰╴                                               ━
    error: no field `x` on type `text`
       ╭▸ 
    14 │   (json_value('1'::jsonb, '$')).x,
       ╰╴                                ━
    error: no field `x` on type `int4`
       ╭▸ 
    15 │   (json_value('1'::jsonb, '$' returning int)).x,
       ╰╴                                              ━
    error: no field `x` on type `bool`
       ╭▸ 
    16 │   (json_exists('1'::jsonb, '$')).x;
       ╰╴                                 ━
    error: no field `x` on type `json`
       ╭▸ 
    17 │ select (json_objectagg(k: v)).x, (json_arrayagg(v returning jsonb)).x
       ╰╴                              ━
    error: no field `x` on type `jsonb`
       ╭▸ 
    17 │ select (json_objectagg(k: v)).x, (json_arrayagg(v returning jsonb)).x
       ╰╴                                                                    ━
    ");
}

#[test]
fn xml_field_selection() {
    assert_snapshot!(check("
select
  (xmlconcat('<a/>'::xml, '<b/>')).x,
  (xmlelement(name a)).x,
  (xmlforest(1 as a)).x,
  (xmlparse(document '<a/>')).x,
  (xmlpi(name a)).x,
  (xmlroot('<a/>'::xml, version no value)).x,
  (xmlserialize(document '<a/>'::xml as text)).x,
  (xmlserialize(document '<a/>'::xml as varchar(10))).x;
"), @"
    error: no field `x` on type `xml`
      ╭▸ 
    3 │   (xmlconcat('<a/>'::xml, '<b/>')).x,
      ╰╴                                   ━
    error: no field `x` on type `xml`
      ╭▸ 
    4 │   (xmlelement(name a)).x,
      ╰╴                       ━
    error: no field `x` on type `xml`
      ╭▸ 
    5 │   (xmlforest(1 as a)).x,
      ╰╴                      ━
    error: no field `x` on type `xml`
      ╭▸ 
    6 │   (xmlparse(document '<a/>')).x,
      ╰╴                              ━
    error: no field `x` on type `xml`
      ╭▸ 
    7 │   (xmlpi(name a)).x,
      ╰╴                  ━
    error: no field `x` on type `xml`
      ╭▸ 
    8 │   (xmlroot('<a/>'::xml, version no value)).x,
      ╰╴                                           ━
    error: no field `x` on type `text`
      ╭▸ 
    9 │   (xmlserialize(document '<a/>'::xml as text)).x,
      ╰╴                                               ━
    error: no field `x` on type `varchar`
       ╭▸ 
    10 │   (xmlserialize(document '<a/>'::xml as varchar(10))).x;
       ╰╴                                                      ━
    ");
}

#[test]
fn grouping_field_selection() {
    assert_snapshot!(check("
create table t (a int, b int);
select (grouping(a)).x from t group by a;
"), @"
    error: no field `x` on type `int4`
      ╭▸ 
    3 │ select (grouping(a)).x from t group by a;
      ╰╴                     ━
    ");
}

#[test]
fn merge_action_field_selection() {
    assert_snapshot!(check("
create table t (a int, b int);
merge into t
using t as s on t.a = s.a
when matched then
  delete
returning (merge_action()).x;
"), @"
    error: no field `x` on type `text`
      ╭▸ 
    7 │ returning (merge_action()).x;
      ╰╴                           ━
    ");
}

#[test]
fn functional_notation() {
    assert_snapshot!(check("
create table t (a int);
select x.count, x.a from t x;
select ('{}'::jsonb).jsonb_typeof;
select x.nope from t x;
select ('{}'::jsonb).nope;
"), @"
    error: cannot find column `x.nope`
      ╭▸ 
    5 │ select x.nope from t x;
      ╰╴         ━━━━
    error: no field `nope` on type `jsonb`
      ╭▸ 
    6 │ select ('{}'::jsonb).nope;
      ╰╴                     ━━━━
    ");
}

#[test]
fn single_output_function_fields() {
    assert_snapshot!(check("
create type pair as (
  a int,
  b text
);
create function f(x anyelement, out y anyelement)
  language sql
  as $$ select $1 $$;
create function g(out y int)
  language sql
  as $$ select 1 $$;

select (f(null::pair)).a;
select a from f(null::pair);
select (f(null::pair)).y;

select (f(1)).y;
select (g()).y;
"), @"
    error: cannot find column `y`
       ╭▸ 
    15 │ select (f(null::pair)).y;
       ╰╴                       ━
    error: no field `y` on type `int4`
       ╭▸ 
    17 │ select (f(1)).y;
       ╰╴              ━
    error: no field `y` on type `int4`
       ╭▸ 
    18 │ select (g()).y;
       ╰╴             ━
    ");
}

#[test]
fn functional_record_projection() {
    assert_snapshot!(check("
create function g(x anyelement) returns table (a anyelement, b anyarray)
  language sql
  as $$ select $1, array[$1] $$;

select a(g(1)), b(g(1));
select a((g(1)));

select a(r), b(s.r) from (select g(1) r) s;

with t as (
  select g(1) r
)
select a(r) from t;
"), @"no diagnostics");
}

#[test]
fn record_cast_preserves_columns() {
    assert_snapshot!(check("
create function g(x anyelement) returns table (a anyelement, b anyarray)
  language sql
  as $$ select $1, array[$1] $$;

select (cast(g(1) as record)).a;
select a from (select (g(1)::record).*) s;
select (r).a from (select cast(g(1) as record) r) s;
select b((g(1)::record)::record);

select (cast(r as record)).a from (select g(1) r) s;
select (cast(s as record)).a from (select 1 a) s;
"), @"no diagnostics");
}

#[test]
fn record_cast_field_errors() {
    assert_snapshot!(check("
create function g(x anyelement) returns table (a anyelement, b anyelement)
  language sql
  as $$ select $1, $1 $$;

select (g(1)::record).nope;

select (cast(null as record)).a;
select ((select row(1))::record).f1;
select (cast(case when true then row(1) end as record)).f1;
"), @"
    error: no field `nope` on type `record`
      ╭▸ 
    6 │ select (g(1)::record).nope;
      ╰╴                      ━━━━
    error: no field `a` on type `record`
      ╭▸ 
    8 │ select (cast(null as record)).a;
      ╰╴                              ━
    error: no field `f1` on type `record`
      ╭▸ 
    9 │ select ((select row(1))::record).f1;
      ╰╴                                 ━━
    error: no field `f1` on type `record`
       ╭▸ 
    10 │ select (cast(case when true then row(1) end as record)).f1;
       ╰╴                                                        ━━
    ");
}

#[test]
fn dotted_record_function_fields() {
    assert_snapshot!(check("
create function dup(x anyelement, out a anyelement, out b anyarray)
  language sql
  as $$ select $1, array[$1] $$;

select ((1).dup).a, ((1).dup).b;
select ((1).dup).*;
select (((1).dup)::record).a;
select (r).b from (select (1).dup r) s;

select (treat(null::regclass as pg_partition_tree)).relid;
select (r).relid from (select treat(null::regclass as pg_partition_tree) r) s;
"), @"no diagnostics");
}

#[test]
fn field_function_scalar_source_type() {
    assert_snapshot!(check("
select r.abs from generate_series(-1, -1) r;
select r.array_agg from generate_series(1, 1) r;

create function f(x anyelement, out y anyelement)
  language sql
  as $$ select $1 $$;

select r.abs from f(-1) r;
"), @"no diagnostics");
}

#[test]
fn row_constructor_projection_and_cast() {
    assert_snapshot!(check("
select f1(row(1));
select f2(row(1, 'x'::text));
select (row(1)::record).f1;
select ((row(1)::record)::record).f1;
select (row(1)::record).*;

select (r).f1 from (select row(1)::record r) s;
select f1(r) from (select row(1)::record r) s;

select f1(row(s.*)) from (select 1 a, 2 b) s;
"), @"no diagnostics");
}

#[test]
fn row_cast_missing_and_opaque_fields() {
    assert_snapshot!(check("
select (row(1)::record).f2;
select ((row(row(1))::record).f1).f1;
"), @"
    error: no field `f2` on type `record`
      ╭▸ 
    2 │ select (row(1)::record).f2;
      ╰╴                        ━━
    error: no field `f1` on type `record`
      ╭▸ 
    3 │ select ((row(row(1))::record).f1).f1;
      ╰╴                                  ━━
    ");
}

#[test]
fn record_field_through_cte() {
    assert_snapshot!(check("
with cte as (select pg_get_keywords() k) select (k).word from cte;
"), @"no diagnostics");
}

#[test]
fn anonymous_record_functions() {
    assert_snapshot!(check("
create type ct as (
  a int
);
create function g(ct) returns int
  language sql
  as 'select 1';
create function h(text) returns int
  language sql
  as 'select 1';
create function h(anyelement) returns int
  language sql
  as 'select 1';
create function rr() returns record
  language sql
  as 'select 1, 2';
select (row(1)).pg_typeof, (row(1, 'a')).to_json, (row(1)).count, (row(1)).g;
select (row(1)).h + 1, (rr()).pg_typeof, (row(1)).f1;
select (row(1)).nope;
select (row(1)).ascii;
select (row(1)).array_ndims;
"), @"
    error: no field `nope` on type `record`
       ╭▸ 
    19 │ select (row(1)).nope;
       ╰╴                ━━━━
    error: no field `ascii` on type `record`
       ╭▸ 
    20 │ select (row(1)).ascii;
       ╰╴                ━━━━━
    error: no field `array_ndims` on type `record`
       ╭▸ 
    21 │ select (row(1)).array_ndims;
       ╰╴                ━━━━━━━━━━━
    ");
}

#[test]
fn missing_record_fields() {
    assert_snapshot!(check("
create function o(out a int, out b int)
  language sql
  as 'select 1, 2';
select (s.x).f1 + 1, (s.x).f2 || 'b' from (select row(1, 'a') as x) s;
with c as (
  select row(1) as x
)
select (x).f1 from c;
select (s.x).a from (select o() as x) s;
select (o.y).f1 from (select s.x as y from (select row(1) as x) s) o;
select (row(1)::record).f1;
select (row(1, s.*)).f3 from (select 1 as a, 2 as b) s;
select (null::record).nope;
select (case when true then row(1) end).f1;
select ((select row(1))).f1;
select (array[row(1)])[1].f1;
select (coalesce(row(1), row(2))).f1;
select (s.x).nope from (select row(1) as x) s;
select (s.x).nope from (select o() as x) s;
select (o.y).nope from (select s.x as y from (select row(1) as x) s) o;
select (row(s.*)).f3 from (select 1 as a, 2 as b) s;
"), @"
    error: no field `nope` on type `record`
       ╭▸ 
    14 │ select (null::record).nope;
       ╰╴                      ━━━━
    error: no field `f1` on type `record`
       ╭▸ 
    15 │ select (case when true then row(1) end).f1;
       ╰╴                                        ━━
    error: no field `f1` on type `record`
       ╭▸ 
    16 │ select ((select row(1))).f1;
       ╰╴                         ━━
    error: no field `f1` on type `record`
       ╭▸ 
    17 │ select (array[row(1)])[1].f1;
       ╰╴                          ━━
    error: no field `f1` on type `record`
       ╭▸ 
    18 │ select (coalesce(row(1), row(2))).f1;
       ╰╴                                  ━━
    error: no field `nope` on type `record`
       ╭▸ 
    19 │ select (s.x).nope from (select row(1) as x) s;
       ╰╴             ━━━━
    error: no field `nope` on type `record`
       ╭▸ 
    20 │ select (s.x).nope from (select o() as x) s;
       ╰╴             ━━━━
    error: no field `nope` on type `record`
       ╭▸ 
    21 │ select (o.y).nope from (select s.x as y from (select row(1) as x) s) o;
       ╰╴             ━━━━
    error: no field `f3` on type `record`
       ╭▸ 
    22 │ select (row(s.*)).f3 from (select 1 as a, 2 as b) s;
       ╰╴                  ━━
    ");
}

#[test]
fn opaque_record_fields() {
    assert_snapshot!(check("
create function rr() returns record
  language sql
  as 'select 1, 2';
select (x).f1 from (select row(1)) s (x);
with c(x) as (
  select row(1)
)
select (y).f1 from c as d (y);
select (o.y).a from (select s as y from (select 1 as a) s) o;
select (x).f1
from (select row(1) as x) s right join (select row(1) as x) t using (x);
select (s.x).* from (select row(1) as x) s;
select (s.x).f1 from (values (row(1))) s (x);
select (x).nope from (select row(1)) s (x);
with c(x) as (
  select row(1)
)
select (y).nope from c as d (y);
select (o.y).nope from (select s as y from (select 1 as a) s) o;
select (o.y).nope from (select j as y from json_to_record('{}') as j (a int)) o;
select (s.x).column1 from (select rr() as x) s;
select (x).f1
from (select row(1) as x) s full join (select row(1) as x) t using (x);
select (lag(x) over ()).f1 from (select row(1) as x) s;
select (s.y).f1 from (select lag(x) over () as y from (select row(1) as x) t) s;
select (null::record).*;
select (rr()).*;
select row((s.x).*) from (values (row(1))) s (x);
"), @"
    error: no field `f1` on type `record`
       ╭▸ 
    14 │ select (s.x).f1 from (values (row(1))) s (x);
       ╰╴             ━━
    error: no field `nope` on type `record`
       ╭▸ 
    15 │ select (x).nope from (select row(1)) s (x);
       ╰╴           ━━━━
    error: no field `nope` on type `record`
       ╭▸ 
    19 │ select (y).nope from c as d (y);
       ╰╴           ━━━━
    error: no field `nope` on type `record`
       ╭▸ 
    20 │ select (o.y).nope from (select s as y from (select 1 as a) s) o;
       ╰╴             ━━━━
    error: no field `nope` on type `record`
       ╭▸ 
    21 │ select (o.y).nope from (select j as y from json_to_record('{}') as j (a int)) o;
       ╰╴             ━━━━
    error: no field `column1` on type `record`
       ╭▸ 
    22 │ select (s.x).column1 from (select rr() as x) s;
       ╰╴             ━━━━━━━
    error: no field `f1` on type `record`
       ╭▸ 
    23 │ select (x).f1
       ╰╴           ━━
    error: no field `f1` on type `record`
       ╭▸ 
    25 │ select (lag(x) over ()).f1 from (select row(1) as x) s;
       ╰╴                        ━━
    error: no field `f1` on type `record`
       ╭▸ 
    26 │ select (s.y).f1 from (select lag(x) over () as y from (select row(1) as x) t) s;
       ╰╴             ━━
    error: cannot expand `.*` on a `record` with unknown columns
       ╭▸ 
    27 │ select (null::record).*;
       ╰╴                      ━
    error: cannot expand `.*` on a `record` with unknown columns
       ╭▸ 
    28 │ select (rr()).*;
       ╰╴              ━
    error: cannot expand `.*` on a `record` with unknown columns
       ╭▸ 
    29 │ select row((s.x).*) from (values (row(1))) s (x);
       ╰╴                 ━
    ");
}

#[test]
fn function_source_rows() {
    assert_snapshot!(check("
select (o.y) + 1, (o.y).pg_typeof
from (select j as y from generate_series(1, 2) as j (b)) o;
select (o.y).a, (o.y).b
from (select u as y from unnest(array[1], array[2]) as u (a, b)) o;
select * from unnest(array[(1, 2), (3, 4)]) as t (a int, b int);
select * from pg_class c, unnest(array[c]) as u where u.relname = 'a';
select (o.y).b from (select j as y from generate_series(1, 2) as j (b)) o;
select (o.y).nope
from (select j as y from generate_series(1, 2) with ordinality as j (b, c)) o;
select (o.y).nope
from (
  select j as y
  from rows from (generate_series(1, 2), generate_series(1, 3)) as j (b, c)
) o;
"), @"
    error: no field `b` on type `int4`
      ╭▸ 
    8 │ select (o.y).b from (select j as y from generate_series(1, 2) as j (b)) o;
      ╰╴             ━
    error: no field `nope` on type `record`
      ╭▸ 
    9 │ select (o.y).nope
      ╰╴             ━━━━
    error: no field `nope` on type `record`
       ╭▸ 
    11 │ select (o.y).nope
       ╰╴             ━━━━
    ");
}

#[test]
fn field_function_style_cast() {
    assert_snapshot!(check(r#"
select ('{"name": "alice"}'::jsonb).name, ('{}'::jsonb).text, ('1'::text).int4;
select ('{}'::jsonb).nope;
"#), @"
    error: no field `nope` on type `jsonb`
      ╭▸ 
    3 │ select ('{}'::jsonb).nope;
      ╰╴                     ━━━━
    ");
}

#[test]
fn whole_row_star_paren_fields_and_record_projections() {
    assert_snapshot!(check("
select ((s.*)::record).a from (select 1 as a) s;
select ((s.*)::record).* from (select 1 as a) s;
select (o.r).a, (o.r).nope from (select (s.*) as r from (select 1 as a) s) o;

create type pair as (
  a int,
  b text
);
create function mk() returns pair
  language sql
  as $$ select (1, 'x')::pair $$;
select (p.*), (p.*)::int from mk() as p;
select (g.*), (g.*)::int[] from generate_series(1, 2) as g;

select ((s).x).f1 from (select row(1, 'a') as x) s;
select ((s.*).x).f1 from (select row(1, 'a') as x) s;
select (o.y).f1 from (select (s).x as y from (select row(1, 'a') as x) s) o;
select f1((s).x) from (select row(1, 'a') as x) s;

select (x(s)).f1, (x(s)).nope from (select row(1, 'a') as x) s;
select (o.y).f1, (o.y).nope
from (select x(s) as y from (select row(1, 'a') as x) s) o;
select (f1(row(row(1)))).f1;
select (f1(row(row(1)))).*;

select (o.y).a, (o.y).nope
from (
  select u as y
  from (select 1 as a, 2 as b) s join (select 1 as a, 3 as c) t using (a) as u
) o;
select (o.y).a, (o.y).nope
from (select j as y from rows from (json_to_record('{}') as (a int)) as j) o;
select (o.y).a, (o.y).nope
from (select u as y from unnest(array[row(1)]) as u (a int)) o;
"), @"
    error: cannot find column `o.r`
      ╭▸ 
    4 │ select (o.r).a, (o.r).nope from (select (s.*) as r from (select 1 as a) s) o;
      │           ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    4 - select (o.r).a, (o.r).nope from (select (s.*) as r from (select 1 as a) s) o;
    4 + select (o.a).a, (o.r).nope from (select (s.*) as r from (select 1 as a) s) o;
      ╰╴
    error: cannot find column `o.r`
      ╭▸ 
    4 │ select (o.r).a, (o.r).nope from (select (s.*) as r from (select 1 as a) s) o;
      │                    ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    4 - select (o.r).a, (o.r).nope from (select (s.*) as r from (select 1 as a) s) o;
    4 + select (o.r).a, (o.a).nope from (select (s.*) as r from (select 1 as a) s) o;
      ╰╴
    error: cannot cast type `pair` to type `int4`
       ╭▸ 
    13 │ select (p.*), (p.*)::int from mk() as p;
       ╰╴              ━━━━━━━━━━
    error: cannot cast type `int4` to type `int4[]`
       ╭▸ 
    14 │ select (g.*), (g.*)::int[] from generate_series(1, 2) as g;
       ╰╴              ━━━━━━━━━━━━
    error: no field `nope` on type `record`
       ╭▸ 
    21 │ select (x(s)).f1, (x(s)).nope from (select row(1, 'a') as x) s;
       ╰╴                         ━━━━
    error: no field `nope` on type `record`
       ╭▸ 
    22 │ select (o.y).f1, (o.y).nope
       ╰╴                       ━━━━
    error: no field `f1` on type `record`
       ╭▸ 
    24 │ select (f1(row(row(1)))).f1;
       ╰╴                         ━━
    error: cannot expand `.*` on a `record` with unknown columns
       ╭▸ 
    25 │ select (f1(row(row(1)))).*;
       ╰╴                         ━
    error: no field `nope` on type `record`
       ╭▸ 
    27 │ select (o.y).a, (o.y).nope
       ╰╴                      ━━━━
    error: no field `nope` on type `record`
       ╭▸ 
    32 │ select (o.y).a, (o.y).nope
       ╰╴                      ━━━━
    error: no field `nope` on type `record`
       ╭▸ 
    34 │ select (o.y).a, (o.y).nope
       ╰╴                      ━━━━
    ");
}

#[test]
fn opaque_record_params_null_unions_and_recursive_refs() {
    assert_snapshot!(check("
create function f(x record) returns int
  language sql
  as $$ select x.a $$;
create function f2(x record) returns int
  language sql
  as $$ select (x).a $$;
create function f3(x record) returns record
  language sql
  as $$ select x.* $$;
create function f4(x record) returns int
  language sql
  as $$ select f4.x.a $$;
create function f5(record) returns int
  language sql
  as $$ select ($1).a $$;
create function f6(record) returns record
  language sql
  as $$ select ($1).* $$;

select (t.r).a, (t.r).* from json_to_record('{}') as t (r record);

create function g(out a record, out b int)
  language sql
  as $$ select row(1), 2 $$;
select (a).x, (a).* from g();

select (s.x).f1, (s.x).* from (select null as x union all select row(1)) s;
select (s.x).f1, (s.x).nope from (select row(1) as x union all select null) s;

with recursive r as (
  select row(1) as x
  union all
  select row((r.x).f1 + 1) from r where (r.x).f1 < 3
)
select (r.x).f1, (r.x).nope from r;

with recursive r(x) as (
  select row(1) union all select row((r.x).f1 + 1) from r
)
select (r.x).f1, (r.x).nope from r;
"), @"
    error: functions cannot have parameters of type `record`
      ╭▸ 
    2 │ create function f(x record) returns int
      ╰╴                  ━━━━━━━━
    error: no field `a` on type `record`
      ╭▸ 
    4 │   as $$ select x.a $$;
      ╰╴                 ━
    error: functions cannot have parameters of type `record`
      ╭▸ 
    5 │ create function f2(x record) returns int
      ╰╴                   ━━━━━━━━
    error: no field `a` on type `record`
      ╭▸ 
    7 │   as $$ select (x).a $$;
      ╰╴                   ━
    error: functions cannot have parameters of type `record`
      ╭▸ 
    8 │ create function f3(x record) returns record
      ╰╴                   ━━━━━━━━
    error: cannot expand `.*` on a `record` with unknown columns
       ╭▸ 
    10 │   as $$ select x.* $$;
       ╰╴                 ━
    error: functions cannot have parameters of type `record`
       ╭▸ 
    11 │ create function f4(x record) returns int
       ╰╴                   ━━━━━━━━
    error: no field `a` on type `record`
       ╭▸ 
    13 │   as $$ select f4.x.a $$;
       ╰╴                    ━
    error: functions cannot have parameters of type `record`
       ╭▸ 
    14 │ create function f5(record) returns int
       ╰╴                   ━━━━━━
    error: no field `a` on type `record`
       ╭▸ 
    16 │   as $$ select ($1).a $$;
       ╰╴                    ━
    error: functions cannot have parameters of type `record`
       ╭▸ 
    17 │ create function f6(record) returns record
       ╰╴                   ━━━━━━
    error: cannot expand `.*` on a `record` with unknown columns
       ╭▸ 
    19 │   as $$ select ($1).* $$;
       ╰╴                    ━
    error: no field `a` on type `record`
       ╭▸ 
    21 │ select (t.r).a, (t.r).* from json_to_record('{}') as t (r record);
       ╰╴             ━
    error: cannot expand `.*` on a `record` with unknown columns
       ╭▸ 
    21 │ select (t.r).a, (t.r).* from json_to_record('{}') as t (r record);
       ╰╴                      ━
    error: no field `x` on type `record`
       ╭▸ 
    26 │ select (a).x, (a).* from g();
       ╰╴           ━
    error: cannot expand `.*` on a `record` with unknown columns
       ╭▸ 
    26 │ select (a).x, (a).* from g();
       ╰╴                  ━
    error: no field `f1` on type `record`
       ╭▸ 
    28 │ select (s.x).f1, (s.x).* from (select null as x union all select row(1)) s;
       ╰╴             ━━
    error: cannot expand `.*` on a `record` with unknown columns
       ╭▸ 
    28 │ select (s.x).f1, (s.x).* from (select null as x union all select row(1)) s;
       ╰╴                       ━
    error: no field `nope` on type `record`
       ╭▸ 
    29 │ select (s.x).f1, (s.x).nope from (select row(1) as x union all select null) s;
       ╰╴                       ━━━━
    error: no field `f1` on type `record`
       ╭▸ 
    34 │   select row((r.x).f1 + 1) from r where (r.x).f1 < 3
       ╰╴                   ━━
    error: no field `f1` on type `record`
       ╭▸ 
    34 │   select row((r.x).f1 + 1) from r where (r.x).f1 < 3
       ╰╴                                              ━━
    error: no field `nope` on type `record`
       ╭▸ 
    36 │ select (r.x).f1, (r.x).nope from r;
       ╰╴                       ━━━━
    error: no field `f1` on type `record`
       ╭▸ 
    39 │   select row(1) union all select row((r.x).f1 + 1) from r
       ╰╴                                           ━━
    error: no field `nope` on type `record`
       ╭▸ 
    41 │ select (r.x).f1, (r.x).nope from r;
       ╰╴                       ━━━━
    ");
}

#[test]
fn field_calls_on_returning_excluded_rule_and_ordered_set_aggregates() {
    assert_snapshot!(check("
create table t (a int primary key);
create function f(t) returns int
  language sql
  as $$ select $1.a $$;
create function id(t) returns t
  language sql
  as $$ select $1 $$;

insert into t values (1) on conflict (a) do update set a = excluded.f;
update t set a = 2 returning old.f, new.f, (new.id).a, new.nope;
create rule r as on insert
  to t
  do also select new.f, new.nope;

select (1).mode;
select (1).rank;
select treat(1 as mode);
"), @"
    error: cannot find column `new.nope`
       ╭▸ 
    11 │ update t set a = 2 returning old.f, new.f, (new.id).a, new.nope;
       ╰╴                                                           ━━━━
    error: cannot find column `new.nope`
       ╭▸ 
    14 │   do also select new.f, new.nope;
       ╰╴                            ━━━━
    error: ordered-set aggregate `mode` requires a `within group` clause
       ╭▸ 
    16 │ select (1).mode;
       │        ━━━━━━━━
       │
       ╰ help: move the aggregated arguments into `within group (order by ...)`
    error: no field `rank` on type `int4`
       ╭▸ 
    17 │ select (1).rank;
       ╰╴           ━━━━
    error: ordered-set aggregate `mode` requires a `within group` clause
       ╭▸ 
    18 │ select treat(1 as mode);
       │        ━━━━━━━━━━━━━━━━
       │
       ╰ help: move the aggregated arguments into `within group (order by ...)`
    ");
}

#[test]
fn functional_projection_precedence_scalar_sources_ambiguity_and_decorations() {
    assert_snapshot!(check("
create table t (
  count int,
  pg_typeof int,
  to_json int
);
select count(t), pg_typeof(t), to_json(t) from t where count(t) > 0;

create table parent (a int);
create table child (f int) inherits (parent);
create function f(parent) returns text
  language sql
  as $$ select 'ok' $$;
select f(c) + 1, c.f + 1 from child c;

select b(g) from generate_series(1, 2) as g (b);
select abs(g) from generate_series(-1, -1) as g (abs);

create table u (a int);
create function amb(u, int default 1) returns int
  language sql
  as $$ select 1 $$;
create function amb(u, text default 'x') returns int
  language sql
  as $$ select 2 $$;
select u.amb from u;
select amb(u) from u;

create type pair as (
  a int,
  b text
);
create function a(pair, int default 1) returns int
  language sql
  as $$ select 1 $$;
create function a(pair, text default 'x') returns int
  language sql
  as $$ select 2 $$;
select ((1, 'x')::pair).a;
select a((1, 'x')::pair);

select
  a(u) over (),
  a(u) filter (where true),
  a(distinct u),
  a(all u),
  a(u order by 1),
  a(variadic u)
from u;
select
  b((1, 'x')::pair) over (),
  b((1, 'x')::pair) filter (where true),
  b(distinct (1, 'x')::pair),
  b((1, 'x')::pair order by 1),
  b(variadic (1, 'x')::pair);
"), @"
    error: aggregates are not allowed in `where`
      ╭▸ 
    7 │ select count(t), pg_typeof(t), to_json(t) from t where count(t) > 0;
      ╰╴                                                       ━━━━━━━━
    error: cannot find operator `text + int4`
       ╭▸ 
    14 │ select f(c) + 1, c.f + 1 from child c;
       │             ━
       ╰╴
    help: use `||` to concatenate strings
       ╭╴
    14 - select f(c) + 1, c.f + 1 from child c;
    14 + select f(c) || 1, c.f + 1 from child c;
       ╰╴
    error: cannot find function `b(int4)`
       ╭▸ 
    16 │ select b(g) from generate_series(1, 2) as g (b);
       │        ━
       ╰╴
    help: a function with a similar name exists
       ╭╴
    16 - select b(g) from generate_series(1, 2) as g (b);
    16 + select f(g) from generate_series(1, 2) as g (b);
       ╰╴
    error: cannot find column `u.amb`
       ╭▸ 
    26 │ select u.amb from u;
       ╰╴         ━━━
    error: function `amb` is ambiguous
       ╭▸ 
    27 │ select amb(u) from u;
       │        ━━━
       │
       ├ note: candidate `amb(u, int4)`
       ╰ note: candidate `amb(u, text)`
    error: function `a` is ambiguous
       ╭▸ 
    40 │ select a((1, 'x')::pair);
       │        ━
       │
       ├ note: candidate `a(pair, int4)`
       ╰ note: candidate `a(pair, text)`
    error: cannot find function `a(u)`
       ╭▸ 
    43 │   a(u) over (),
       │   ━
       │
       ├ note: `a(pair, int4)` expects `pair` for argument `$1`, found `u`
       ├ note: `a(pair, text)` expects `pair` for argument `$1`, found `u`
       ╰ help: consider adding explicit type casts
    error: cannot find function `a(u)`
       ╭▸ 
    44 │   a(u) filter (where true),
       │   ━
       │
       ├ note: `a(pair, int4)` expects `pair` for argument `$1`, found `u`
       ├ note: `a(pair, text)` expects `pair` for argument `$1`, found `u`
       ╰ help: consider adding explicit type casts
    error: cannot find function `a(u)`
       ╭▸ 
    45 │   a(distinct u),
       │   ━
       │
       ├ note: `a(pair, int4)` expects `pair` for argument `$1`, found `u`
       ├ note: `a(pair, text)` expects `pair` for argument `$1`, found `u`
       ╰ help: consider adding explicit type casts
    error: cannot find function `a(u)`
       ╭▸ 
    46 │   a(all u),
       │   ━
       │
       ├ note: `a(pair, int4)` expects `pair` for argument `$1`, found `u`
       ├ note: `a(pair, text)` expects `pair` for argument `$1`, found `u`
       ╰ help: consider adding explicit type casts
    error: cannot find function `a(u)`
       ╭▸ 
    47 │   a(u order by 1),
       │   ━
       │
       ├ note: `a(pair, int4)` expects `pair` for argument `$1`, found `u`
       ├ note: `a(pair, text)` expects `pair` for argument `$1`, found `u`
       ╰ help: consider adding explicit type casts
    error: cannot find function `a(variadic u)`
       ╭▸ 
    48 │   a(variadic u)
       │   ━
       │
       ├ note: candidate `a(pair, int4)`
       ├ note: candidate `a(pair, text)`
       ╰ help: consider adding explicit type casts
    error: cannot find function `b(pair)`
       ╭▸ 
    51 │   b((1, 'x')::pair) over (),
       │   ━
       ╰╴
    help: a function with a similar name exists
       ╭╴
    51 -   b((1, 'x')::pair) over (),
    51 +   a((1, 'x')::pair) over (),
       ╰╴
    error: cannot find function `b(pair)`
       ╭▸ 
    52 │   b((1, 'x')::pair) filter (where true),
       │   ━
       ╰╴
    help: a function with a similar name exists
       ╭╴
    52 -   b((1, 'x')::pair) filter (where true),
    52 +   a((1, 'x')::pair) filter (where true),
       ╰╴
    error: cannot find function `b(pair)`
       ╭▸ 
    53 │   b(distinct (1, 'x')::pair),
       │   ━
       ╰╴
    help: a function with a similar name exists
       ╭╴
    53 -   b(distinct (1, 'x')::pair),
    53 +   a(distinct (1, 'x')::pair),
       ╰╴
    error: cannot find function `b(pair)`
       ╭▸ 
    54 │   b((1, 'x')::pair order by 1),
       │   ━
       ╰╴
    help: a function with a similar name exists
       ╭╴
    54 -   b((1, 'x')::pair order by 1),
    54 +   a((1, 'x')::pair order by 1),
       ╰╴
    error: cannot find function `b(variadic pair)`
       ╭▸ 
    55 │   b(variadic (1, 'x')::pair);
       │   ━
       ╰╴
    help: a function with a similar name exists
       ╭╴
    55 -   b(variadic (1, 'x')::pair);
    55 +   a(variadic (1, 'x')::pair);
       ╰╴
    ");
}
