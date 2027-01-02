use insta::assert_snapshot;

use super::check;

#[test]
fn function_with_ordinality_columns_incomplete() {
    assert_snapshot!(check("
create function f() returns table (x int)
  language sql
  return null;
select x, ordinality from f() with ordinality;
"), @"no diagnostics");
}

#[test]
fn json_table_columns() {
    assert_snapshot!(check("
with data as (select '{}'::json as j, 1 as lim)
select id, n, e, o, nope, jt.n
  from data,
  json_table(
    data.j, '$ ? (@.n > $x)' passing data.lim as x, missing as y
    columns(
      id for ordinality,
      n int path '$.n',
      e bool exists path '$.e',
      nested path '$.xs[*]' columns(o text path '$')
    )
  ) as jt;
"), @"
    error: cannot find column `nope`
      ╭▸ 
    3 │ select id, n, e, o, nope, jt.n
      ╰╴                    ━━━━
    error: cannot find column `missing`
      ╭▸ 
    6 │     data.j, '$ ? (@.n > $x)' passing data.lim as x, missing as y
      ╰╴                                                    ━━━━━━━
    ");
}

#[test]
fn json_table_plan_unknown_path() {
    assert_snapshot!(check("
select *
from json_table(
  '{}'::jsonb,
  '$' as root
  columns (a int path '$')
  plan (root outer missing)
);
"), @"
    error: cannot find JSON path `missing`
      ╭▸ 
    7 │   plan (root outer missing)
      ╰╴                   ━━━━━━━
    ");
}

#[test]
fn unnest_multiple_args() {
    assert_snapshot!(check("
create table t (a int[], b text[]);
select x, y, nope
from t,
  unnest(a, b) as u (x, y)
where x > 0 and y = 'a';
"), @"
    error: cannot find column `nope`
      ╭▸ 
    3 │ select x, y, nope
      ╰╴             ━━━━
    ");
}

#[test]
fn unnest_multiple_args_rows_from() {
    assert_snapshot!(check("
create table t (a int[], b text[], c int[]);
select x, y, z
from t,
  rows from (unnest(a, b), unnest(c)) as u (x, y, z);
"), @"no diagnostics");
}

#[test]
fn unnest_multiple_args_with_ordinality() {
    assert_snapshot!(check("
select x, y, n
from unnest(array[1], array['a']) with ordinality as u (x, y, n);
"), @"no diagnostics");
}

#[test]
fn unnest_multiple_args_non_array() {
    assert_snapshot!(check("
select * from unnest(1, array[2]);
"), @"
    error: cannot find function `unnest`
      ╭▸ 
    2 │ select * from unnest(1, array[2]);
      ╰╴              ━━━━━━
    ");
}

#[test]
fn unnest_multiple_args_select_list() {
    assert_snapshot!(check("
select unnest(array[1], array[2]);
"), @"
    error: cannot find function `unnest(int4[], int4[])`
      ╭▸ 
    2 │ select unnest(array[1], array[2]);
      │        ━━━━━━
      │
      ├ note: `unnest(anymultirange)` takes 1 argument but 2 arguments were supplied
      ├ note: `unnest(tsvector)` takes 1 argument but 2 arguments were supplied
      ╰ note: `unnest(anyarray)` takes 1 argument but 2 arguments were supplied
    ");
}

#[test]
fn unnest_multiple_args_column_def_list() {
    assert_snapshot!(check("
create table t (a int[], b text[]);
select x, y
from t,
  unnest(a, b) as u (x int, y text);
"), @"
    error: `unnest` with multiple arguments cannot have a column definition list
      ╭▸ 
    5 │   unnest(a, b) as u (x int, y text);
      │                     ━━━━━━━━━━━━━━━
      │
      ╰ help: use one `unnest` per array inside `rows from`
    ");
}

#[test]
fn unnest_multiple_args_composite_array() {
    assert_snapshot!(check("
create type pair as (x int, y text);
create table t (ps pair[], b int[]);
select x, y, unnest from t, unnest(ps, b);
select x, y from t, unnest(ps);
"), @"no diagnostics");
}

#[test]
fn single_output_record_requires_column_def_list() {
    assert_snapshot!(check("
create function f(out y record)
  language sql
  as $$ select 1, null::text $$;

select a, b from f() as r (a int, b text);

select * from f();
"), @"
    error: a column definition list is required for functions returning `record`
      ╭▸ 
    8 │ select * from f();
      ╰╴              ━━━
    ");
}

#[test]
fn functional_projection_sources() {
    assert_snapshot!(check("
create type pair as (
  a int,
  b text
);
create function dup(x anyelement, out a anyelement, out b anyarray)
  language sql
  as $$ select $1, array[$1] $$;

select a from a(null::pair);
select a from a(dup(1));
select t.v from a(dup(1)) t (v);
select b from rows from (b(dup(1)));
"), @"no diagnostics");
}

#[test]
fn record_function_requires_column_def_list() {
    assert_snapshot!(check("
create function f() returns record language sql as 'select 1, null::text';
select * from f();
select * from f() as t(id, name);
select * from rows from (f());
select * from f() as t(id int, name text);
select * from rows from (f() as (id int, name text));
select f();
"), @"
    error: a column definition list is required for functions returning `record`
      ╭▸ 
    3 │ select * from f();
      ╰╴              ━━━
    error: a column definition list is required for functions returning `record`
      ╭▸ 
    4 │ select * from f() as t(id, name);
      ╰╴              ━━━
    error: a column definition list is required for functions returning `record`
      ╭▸ 
    5 │ select * from rows from (f());
      ╰╴                         ━━━
    ");
}

#[test]
fn record_function_with_known_columns() {
    assert_snapshot!(check("
create function f(out id int, out name text) language sql as 'select 1, null::text';
create function g() returns table (id int) language sql as 'select 1';
create function h() returns setof record language sql as 'select 1';
select * from f();
select * from g();
select * from h() as t(id int);
"), @"no diagnostics");
}

#[test]
fn column_def_list_not_allowed() {
    assert_snapshot!(check("
create type pair as (a int, b text);
create function out_params(out id int, out name text) language sql as 'select 1, null::text';
create function returns_table() returns table (id int, name text) language sql as 'select 1, null::text';
create function composite() returns pair language sql as 'select 1, null::text';
create function scalar() returns int language sql as 'select 1';
create function single_out(out id int) language sql as 'select 1';
select * from out_params() as t(id int, name text);
select * from returns_table() as t(id int, name text);
select * from composite() as t(a int, b text);
select * from scalar() as t(id int);
select * from single_out() as t(id int);
select * from rows from (scalar() as (id int), composite() as (a int, b text));
"), @"
    error: a column definition list is redundant for a function with `out` parameters
      ╭▸ 
    8 │ select * from out_params() as t(id int, name text);
      ╰╴                               ━━━━━━━━━━━━━━━━━━━
    error: a column definition list is redundant for a function with `out` parameters
      ╭▸ 
    9 │ select * from returns_table() as t(id int, name text);
      ╰╴                                  ━━━━━━━━━━━━━━━━━━━
    error: a column definition list is redundant for a function returning a named composite type
       ╭▸ 
    10 │ select * from composite() as t(a int, b text);
       ╰╴                              ━━━━━━━━━━━━━━━
    error: a column definition list is only allowed for functions returning `record`
       ╭▸ 
    11 │ select * from scalar() as t(id int);
       ╰╴                           ━━━━━━━━
    error: a column definition list is only allowed for functions returning `record`
       ╭▸ 
    12 │ select * from single_out() as t(id int);
       ╰╴                               ━━━━━━━━
    error: a column definition list is only allowed for functions returning `record`
       ╭▸ 
    13 │ select * from rows from (scalar() as (id int), composite() as (a int, b text));
       ╰╴                                     ━━━━━━━━
    error: a column definition list is redundant for a function returning a named composite type
       ╭▸ 
    13 │ select * from rows from (scalar() as (id int), composite() as (a int, b text));
       ╰╴                                                              ━━━━━━━━━━━━━━━
    ");
}

#[test]
fn rows_from_single_function_outer_column_def_list() {
    assert_snapshot!(check("
create function f() returns record language sql as 'select 1';
create function s() returns int language sql as 'select 1';
select x from rows from (f()) as r (x int);
select x from rows from (s()) as r (x int);
"), @"
    error: a column definition list is only allowed for functions returning `record`
      ╭▸ 
    5 │ select x from rows from (s()) as r (x int);
      ╰╴                                   ━━━━━━━
    ");
}

#[test]
fn rows_from_multiple_functions_outer_column_def_list() {
    assert_snapshot!(check("
create function f() returns record language sql as 'select 1';
create function g() returns record language sql as 'select 1';
select * from rows from (f(), g()) as r (x int, y text);
select * from rows from (unnest(array[1], array['a'])) as r (x int, y text);
"), @"
    error: `rows from` with multiple functions cannot have a column definition list
      ╭▸ 
    4 │ select * from rows from (f(), g()) as r (x int, y text);
      │                                         ━━━━━━━━━━━━━━━
      │
      ╰ help: put a separate column definition list for each function inside `rows from`
    error: `rows from` with multiple functions cannot have a column definition list
      ╭▸ 
    5 │ select * from rows from (unnest(array[1], array['a'])) as r (x int, y text);
      │                                                             ━━━━━━━━━━━━━━━
      │
      ╰ help: put a separate column definition list for each function inside `rows from`
    ");
}

#[test]
fn rows_from_duplicate_column_def_list() {
    assert_snapshot!(check("
create function f() returns record language sql as 'select 1';
select * from rows from (f() as (x int)) as r (x int);
"), @"
    error: multiple column definition lists are not allowed for the same function
      ╭▸ 
    3 │ select * from rows from (f() as (x int)) as r (x int);
      ╰╴                                              ━━━━━━━
    ");
}

#[test]
fn with_ordinality_column_def_list() {
    assert_snapshot!(check("
create function f() returns record language sql as 'select 1';
select * from f() with ordinality as r (x int);
select * from rows from (f()) with ordinality as r (x int);
select * from unnest(array[1], array['a']) with ordinality as u (x int, y text);
select * from rows from (f() as (x int)) with ordinality as r;
select * from generate_series(1, 2) with ordinality as r (x, n);
"), @"
    error: `with ordinality` cannot be used with a column definition list
      ╭▸ 
    3 │ select * from f() with ordinality as r (x int);
      │                                        ━━━━━━━
      ╰╴
    help: put the column definition list inside `rows from`
      ╭╴
    3 - select * from f() with ordinality as r (x int);
    3 + select * from rows from (f() as (x int)) with ordinality as r;
      ╰╴
    error: `with ordinality` cannot be used with a column definition list
      ╭▸ 
    4 │ select * from rows from (f()) with ordinality as r (x int);
      │                                                    ━━━━━━━
      │
      ╰ help: put the column definition list inside `rows from`
    error: `unnest` with multiple arguments cannot have a column definition list
      ╭▸ 
    5 │ select * from unnest(array[1], array['a']) with ordinality as u (x int, y text);
      │                                                                 ━━━━━━━━━━━━━━━
      │
      ╰ help: use one `unnest` per array inside `rows from`
    ");
}

#[test]
fn column_def_list_invalid_columns() {
    assert_snapshot!(check(r#"
create function f() returns record
  language c
  as 'f';
create domain name_text as text;
select * from f() as t (x int, y text, x int);
select * from f() as t (x trigger);
select * from f() as t (x anyelement);
select * from f() as t (x int collate "C");
select * from f() as t (x int[] collate "C");
select * from rows from (f() as (x int collate "C"));
select *
from f() as t (
  a text collate "C",
  b text[] collate "C",
  c name_text collate "C",
  r record,
  rs record[]
);
"#), @r#"
    error: column `x` specified more than once
      ╭▸ 
    6 │ select * from f() as t (x int, y text, x int);
      ╰╴                                       ━
    error: column `x` cannot have pseudo-type `trigger`
      ╭▸ 
    7 │ select * from f() as t (x trigger);
      │                         ━━━━━━━━━
      │
      ╰ note: pseudo-types can only be used for function arguments and return types
    error: column `x` cannot have pseudo-type `anyelement`
      ╭▸ 
    8 │ select * from f() as t (x anyelement);
      │                         ━━━━━━━━━━━━
      │
      ╰ note: pseudo-types can only be used for function arguments and return types
    error: type `int4` does not support collations
      ╭▸ 
    9 │ select * from f() as t (x int collate "C");
      ╰╴                              ━━━━━━━━━━━
    error: type `int4[]` does not support collations
       ╭▸ 
    10 │ select * from f() as t (x int[] collate "C");
       ╰╴                                ━━━━━━━━━━━
    error: type `int4` does not support collations
       ╭▸ 
    11 │ select * from rows from (f() as (x int collate "C"));
       ╰╴                                       ━━━━━━━━━━━
    "#);
}

#[test]
fn unsupported_return_type_in_from() {
    assert_snapshot!(check("
create function trg() returns trigger language plpgsql as 'begin return null; end';
create function v() returns void language sql as '';
select * from trg();
select * from rows from (trg());
select * from v();
select * from unnest(array[1]);
select trg();
"), @"
    error: function `trg` in `from` has unsupported return type `trigger`
      ╭▸ 
    4 │ select * from trg();
      ╰╴              ━━━━━
    error: trigger functions cannot be called directly
      ╭▸ 
    4 │ select * from trg();
      ╰╴              ━━━━━
    error: function `trg` in `from` has unsupported return type `trigger`
      ╭▸ 
    5 │ select * from rows from (trg());
      ╰╴                         ━━━━━
    error: trigger functions cannot be called directly
      ╭▸ 
    5 │ select * from rows from (trg());
      ╰╴                         ━━━━━
    error: trigger functions cannot be called directly
      ╭▸ 
    8 │ select trg();
      ╰╴       ━━━━━
    ");
}

#[test]
fn column_def_list_for_record_argument() {
    assert_snapshot!(check("
create function anyf(anyelement) returns anyelement
  language sql
  as 'select $1';
select * from unnest(array[(1, 2), (3, 4)]) as t (a int, b int);
select * from anyf(row(1)) as f (x int);
select * from anyf(1) as f (x);
select (x).f1 from unnest(array[row(1)]) as x;
select * from unnest(array[row(1)], array[1]);
select * from anyf(row(1));
select * from json_populate_record(null::record, '{}');
"), @"
    error: a column definition list is required for functions returning `record`
      ╭▸ 
    8 │ select (x).f1 from unnest(array[row(1)]) as x;
      ╰╴                   ━━━━━━━━━━━━━━━━━━━━━
    error: a column definition list is required for functions returning `record`
      ╭▸ 
    9 │ select * from unnest(array[row(1)], array[1]);
      ╰╴              ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: a column definition list is required for functions returning `record`
       ╭▸ 
    10 │ select * from anyf(row(1));
       ╰╴              ━━━━━━━━━━━━
    error: a column definition list is required for functions returning `record`
       ╭▸ 
    11 │ select * from json_populate_record(null::record, '{}');
       ╰╴              ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn keyword_function_column_def_list() {
    assert_snapshot!(check("
select * from coalesce(row(1)) as t (a int);
select * from greatest(row(1)) as t (a int);
select * from coalesce(1) as t (a);
select relname from coalesce(null::pg_class);
select * from coalesce(row(1));
select * from nullif(row(1), row(2));
select * from rows from (greatest(row(1), row(2)));
select * from coalesce(1) as t (a int);
select * from coalesce(null::pg_class) as t (a int);
"), @"
    error: a column definition list is required for functions returning `record`
      ╭▸ 
    6 │ select * from coalesce(row(1));
      ╰╴              ━━━━━━━━━━━━━━━━
    error: a column definition list is required for functions returning `record`
      ╭▸ 
    7 │ select * from nullif(row(1), row(2));
      ╰╴              ━━━━━━━━━━━━━━━━━━━━━━
    error: a column definition list is required for functions returning `record`
      ╭▸ 
    8 │ select * from rows from (greatest(row(1), row(2)));
      ╰╴                         ━━━━━━━━━━━━━━━━━━━━━━━━
    error: a column definition list is only allowed for functions returning `record`
      ╭▸ 
    9 │ select * from coalesce(1) as t (a int);
      ╰╴                               ━━━━━━━
    error: a column definition list is redundant for a function returning a named composite type
       ╭▸ 
    10 │ select * from coalesce(null::pg_class) as t (a int);
       ╰╴                                            ━━━━━━━
    ");
}

#[test]
fn value_from_items() {
    assert_snapshot!(check(r#"
select t.relname, relkind from coalesce(null::pg_class) as t;
select t.b + 1 from coalesce(1) as t (b);
select coalesce from coalesce(1);
select t + 1, int4 from cast(1 as int) as t, cast(2 as int);
select relname from cast(null as pg_class);
select t + 1, current_date from current_date as t;
select * from current_user, current_schema as s;
select * from cast(null as record) as t (a int);
select t.nope from coalesce(null::pg_class) as t;
select t.nope from coalesce(1) as t;
select t.nope from cast(1 as int) as t (a);
select t.nope from current_date as t (a);
select * from cast(1 as int) as t (a int);
select * from cast(row(1) as record) as t (a int);
select * from cast(null as record);
select * from current_date as t (a int);
select * from "current_date";
"#), @r#"
    error: cannot find column `t.nope`
       ╭▸ 
    10 │ select t.nope from coalesce(null::pg_class) as t;
       ╰╴         ━━━━
    error: cannot find column `t.nope`
       ╭▸ 
    11 │ select t.nope from coalesce(1) as t;
       ╰╴         ━━━━
    error: cannot find column `t.nope`
       ╭▸ 
    12 │ select t.nope from cast(1 as int) as t (a);
       ╰╴         ━━━━
    error: cannot find column `t.nope`
       ╭▸ 
    13 │ select t.nope from current_date as t (a);
       ╰╴         ━━━━
    error: a column definition list is only allowed for functions returning `record`
       ╭▸ 
    14 │ select * from cast(1 as int) as t (a int);
       ╰╴                                  ━━━━━━━
    error: a column definition list is redundant for a row constructor
       ╭▸ 
    15 │ select * from cast(row(1) as record) as t (a int);
       ╰╴                                          ━━━━━━━
    error: a column definition list is required for functions returning `record`
       ╭▸ 
    16 │ select * from cast(null as record);
       ╰╴              ━━━━━━━━━━━━━━━━━━━━
    error: a column definition list is only allowed for functions returning `record`
       ╭▸ 
    17 │ select * from current_date as t (a int);
       ╰╴                                ━━━━━━━
    error: cannot find relation `current_date`
       ╭▸ 
    18 │ select * from "current_date";
       ╰╴              ━━━━━━━━━━━━━━
    "#);
}

#[test]
fn value_from_item_ordinality() {
    assert_snapshot!(check("
select t.a, t.b + 1 from localtime with ordinality as t (a, b);
select t.ordinality, t.t from cast(1 as int) with ordinality as t;
select t + 1 from pg_class, lateral current_date as t;
select t.a, t.b + 1 from rows from (current_date, cast(1 as int)) as t (a, b);
select t.a from rows from (cast(null as record) as (a int)) as t;
select t.nope from localtime with ordinality as t (a, b);
select t.nope from rows from (current_date, cast(1 as int)) as t (a, b);
select * from rows from (cast(row(1) as record) as (a int));
select * from rows from (current_date as (a int));
"), @"
    error: cannot find column `t.nope`
      ╭▸ 
    7 │ select t.nope from localtime with ordinality as t (a, b);
      ╰╴         ━━━━
    error: cannot find column `t.nope`
      ╭▸ 
    8 │ select t.nope from rows from (current_date, cast(1 as int)) as t (a, b);
      ╰╴         ━━━━
    error: a column definition list is redundant for a row constructor
      ╭▸ 
    9 │ select * from rows from (cast(row(1) as record) as (a int));
      ╰╴                                                   ━━━━━━━
    error: a column definition list is only allowed for functions returning `record`
       ╭▸ 
    10 │ select * from rows from (current_date as (a int));
       ╰╴                                         ━━━━━━━
    ");
}

#[test]
fn special_function_column_def_list() {
    assert_snapshot!(check("
select t from json_object('a': 1) as t;
select t.a from json_object('a': 1) as t (a);
select t.nope from json_object('a': 1) as t (a);
select * from json_object('a': 1) as t (a int);
select * from xmlelement(name a) as t (a int);
select * from json_value('1', '$') as t (a int);
select * from rows from (json_array(1) as (a int));
"), @"
    error: cannot find column `t.nope`
      ╭▸ 
    4 │ select t.nope from json_object('a': 1) as t (a);
      ╰╴         ━━━━
    error: a column definition list is only allowed for functions returning `record`
      ╭▸ 
    5 │ select * from json_object('a': 1) as t (a int);
      ╰╴                                       ━━━━━━━
    error: a column definition list is only allowed for functions returning `record`
      ╭▸ 
    6 │ select * from xmlelement(name a) as t (a int);
      ╰╴                                      ━━━━━━━
    error: a column definition list is only allowed for functions returning `record`
      ╭▸ 
    7 │ select * from json_value('1', '$') as t (a int);
      ╰╴                                        ━━━━━━━
    error: a column definition list is only allowed for functions returning `record`
      ╭▸ 
    8 │ select * from rows from (json_array(1) as (a int));
      ╰╴                                          ━━━━━━━
    ");
}

#[test]
fn unaliased_table_functions() {
    assert_snapshot!(check("
select xmltable.*
from xmltable(
  '/r' passing '<r/>'
  columns
    x int
);
select xmltable.x
from xmltable(
  '/r' passing '<r/>'
  columns
    x int
);
select json_table.x from json_table('[1]', '$[*]' columns (x int path '$'));
select 1
from xmltable(
    '/r' passing '<r/>'
    columns
      x int
  ),
  xmltable(
    '/r' passing '<r/>'
    columns
      y int
  );
"), @"
    error: table `xmltable` specified more than once
       ╭▸ 
    21 │ ┏   xmltable(
    22 │ ┃     '/r' passing '<r/>'
    23 │ ┃     columns
    24 │ ┃       y int
    25 │ ┃   );
       ╰╴┗━━━┛
    ");
}

#[test]
fn rows_from_source_name() {
    assert_snapshot!(check("
create table u (c int);

select generate_series.generate_series from rows from (generate_series(1, 1));

select generate_series.unnest
from rows from (generate_series(1, 1), unnest(array[1]));

select c.c from rows from (cast((table u) as int));

select unnest.ordinality from rows from (unnest(array[1])) with ordinality;
"), @"no diagnostics");
}

#[test]
fn from_expr_rows_from_composite_and_record_array_casts() {
    assert_snapshot!(check("
create type pair as (
  a int,
  b text
);
create domain d_pair as pair;
create table ptab (p pair);
create function id(x anyelement) returns anyelement
  language sql
  return x;

select (t.id).a from cast(row(1, 'a') as pair) as t;
select (t.id).a from ptab, coalesce(p, p) as t;
select (t.id).a from ptab, d_pair(p) as t;
select (t.id).a from rows from (cast(row(1, 'a') as pair)) as t;
select (t.id).a from ptab, rows from (coalesce(p, p)) as t;

select relid from treat(null::regclass as pg_partition_tree);
select relid from rows from (treat(null::regclass as pg_partition_tree));
select * from treat(null::regclass as pg_partition_tree) as t (a int);

select t.f1, t.nope from cast(row(1, 'a') as record) as t;
select * from cast(generate_series(1, 2) as int);

select (a::record[])[1].a from (select array[(1, 'x')::pair] as a) s;
select * from (select array[(1, 'x')::pair] as a) s, unnest(a::record[]) as u;
"), @"
    error: unquoted function bodies cannot have polymorphic parameters
       ╭▸ 
    10 │   return x;
       ╰╴  ━━━━━━━━
    error: a column definition list is redundant for a function with `out` parameters
       ╭▸ 
    20 │ select * from treat(null::regclass as pg_partition_tree) as t (a int);
       ╰╴                                                              ━━━━━━━
    error: cannot find column `t.nope`
       ╭▸ 
    22 │ select t.f1, t.nope from cast(row(1, 'a') as record) as t;
       ╰╴               ━━━━
    error: set-returning functions must appear at the top level of `from`
       ╭▸ 
    23 │ select * from cast(generate_series(1, 2) as int);
       ╰╴                   ━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn xmltable_argument_types() {
    assert_snapshot!(check("
select *
from xmltable(
  '/a' passing (1)
  columns
    x int
);
select *
from xmltable(
  '/a' passing ('<a/>'::xml)
  columns
    x int default true
);
select *
from xmltable(
  '/a' passing ('<a/>')
  columns
    x date default 1,
    y text
);

select *
from xmltable(
  '/a' passing ('<a/>')
  columns
    x int default '1'
);
select *
from xmltable(
  '/a' passing ('<a/>'::xml)
  columns
    x int8 default 1,
    n for ordinality
);
select *
from xmltable(
  '/a' passing by ref ('<a/>'::xml) by value
  columns
    x text default 'a'
);
"), @"
    error: mismatched types for argument of `xmltable`
      ╭▸ 
    4 │   '/a' passing (1)
      │                ━━━
      │
      ╰ note: expected `xml`, found `int4`
    error: mismatched types for argument of `xmltable`
       ╭▸ 
    12 │     x int default true
       │                   ━━━━
       │
       ╰ note: expected `int4`, found `bool`
    error: mismatched types for argument of `xmltable`
       ╭▸ 
    18 │     x date default 1,
       │                    ━
       │
       ╰ note: expected `date`, found `int4`
    ");
}

#[test]
fn tablesample_constant_args() {
    assert_snapshot!(check("
create table t (a int);

select a from t tablesample bernoulli (101);
select a from t tablesample bernoulli (-1);
select a from t tablesample system (null);
select a from t tablesample system (10) repeatable (null);

select a from t tablesample system (100) repeatable (1);
select a from t tablesample bernoulli (0.5);
"), @"
    error: sample percentage must be between 0 and 100
      ╭▸ 
    4 │ select a from t tablesample bernoulli (101);
      ╰╴                                       ━━━
    error: sample percentage must be between 0 and 100
      ╭▸ 
    5 │ select a from t tablesample bernoulli (-1);
      ╰╴                                       ━━
    error: `tablesample` argument cannot be `null`
      ╭▸ 
    6 │ select a from t tablesample system (null);
      ╰╴                                    ━━━━
    error: `repeatable` argument cannot be `null`
      ╭▸ 
    7 │ select a from t tablesample system (10) repeatable (null);
      ╰╴                                                    ━━━━
    ");
}

#[test]
fn tablesample_arg_count() {
    assert_snapshot!(check("
create table t (a int);

select * from t tablesample system (10, 20);

select * from t tablesample bernoulli (10);
"), @"
    error: tablesample method `system` takes 1 argument but 2 arguments were supplied
      ╭▸ 
    4 │ select * from t tablesample system (10, 20);
      ╰╴                                   ━━━━━━━━
    ");
}

#[test]
fn xmltable_multiple_default_namespaces() {
    assert_snapshot!(check("
select * from xmltable(xmlnamespaces(default 'a', default 'b'), '/x' passing '<x/>' columns a int);

select * from xmltable(xmlnamespaces(default 'a', 'b' as b), '/x' passing '<x/>' columns a int);
"), @"
    error: only one default namespace is allowed
      ╭▸ 
    2 │ select * from xmltable(xmlnamespaces(default 'a', default 'b'), '/x' passing '<x/>' columns a int);
      ╰╴                                                  ━━━━━━━━━━━
    ");
}
