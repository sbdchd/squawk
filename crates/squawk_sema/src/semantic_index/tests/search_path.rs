use insta::assert_snapshot;
use squawk_rowan::{TextRange, TextSize};

use super::{build_index, check};
use crate::file::InFile;

#[test]
fn pg_catalog_before_public() {
    assert_snapshot!(check("
create table pg_class (x int);
select x from pg_class;
select x from public.pg_class;
"), @"
    error: cannot find column `x`
      ╭▸ 
    3 │ select x from pg_class;
      ╰╴       ━
    ");
}

#[test]
fn set_search_path() {
    assert_snapshot!(check("
create schema myschema;
set search_path to myschema;
create table t (a int);
select a from t;
select a from myschema.t;
select a from public.t;
"), @"
    error: cannot find relation `t`
      ╭▸ 
    7 │ select a from public.t;
      ╰╴                     ━
    ");
}

#[test]
fn set_search_path_order() {
    assert_snapshot!(check("
create schema b;
create schema a;
create table b.t (y int);
create table a.t (x int);
set search_path = b, a;
select y, x from t;
"), @"
    error: cannot find column `x`
      ╭▸ 
    7 │ select y, x from t;
      │           ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    7 - select y, x from t;
    7 + select y, y from t;
      ╰╴
    ");
}

#[test]
fn set_search_path_explicit_pg_catalog() {
    assert_snapshot!(check("
set search_path = public, pg_catalog;
create table pg_class (x int);
select x from pg_class;
"), @"no diagnostics");
}

#[test]
fn set_search_path_dollar_user() {
    assert_snapshot!(check(r#"
create schema app;
set search_path = "$user", app;
create table t (a int);
select a from app.t;
"#), @"no diagnostics");
}

#[test]
fn set_search_path_quoting() {
    assert_snapshot!(check(r#"
create schema "MySchema";
create table "MySchema".t (a int);
set search_path = MySchema;
select a from t;
set search_path = "MySchema";
select a from t;
set search_path = 'MySchema';
select a from t;
"#), @"
    error: cannot find relation `t`
      ╭▸ 
    5 │ select a from t;
      ╰╴              ━
    ");
}

#[test]
fn set_schema() {
    assert_snapshot!(check("
create schema app;
set schema 'app';
create table t (a int);
select a from app.t;
"), @"no diagnostics");
}

#[test]
fn reset_search_path() {
    assert_snapshot!(check("
create schema app;
create table app.t (a int);
set search_path = app;
select a from t;
reset search_path;
select a from t;
set search_path = app;
reset all;
select a from t;
set search_path = app;
set search_path to default;
select a from t;
"), @"
    error: cannot find relation `t`
      ╭▸ 
    7 │ select a from t;
      ╰╴              ━
    error: cannot find relation `t`
       ╭▸ 
    10 │ select a from t;
       ╰╴              ━
    error: cannot find relation `t`
       ╭▸ 
    13 │ select a from t;
       ╰╴              ━
    ");
}

#[test]
fn set_local_search_path() {
    assert_snapshot!(check("
create schema app;
create table app.t (a int);
set local search_path = app;
select a from t;
begin;
set local search_path = app;
select a from t;
commit;
select a from t;
"), @"
    error: cannot find relation `t`
      ╭▸ 
    5 │ select a from t;
      ╰╴              ━
    error: cannot find relation `t`
       ╭▸ 
    10 │ select a from t;
       ╰╴              ━
    ");
}

#[test]
fn rollback_search_path() {
    assert_snapshot!(check("
create schema app;
create table app.t (a int);
begin;
set search_path = app;
select a from t;
rollback;
select a from t;
begin;
set search_path = app;
commit;
select a from t;
"), @"
    error: cannot find relation `t`
      ╭▸ 
    8 │ select a from t;
      ╰╴              ━
    ");
}

#[test]
fn set_config_search_path() {
    assert_snapshot!(check(r#"
create schema app;
create schema "App";
create table app.t (a int);
create table "App".u (b int);
select pg_catalog.set_config('search_path', '', false);
select a from t;
select set_config('search_path', 'app, "App"', false);
select a from t;
select b from u;
"#), @"
    error: cannot find relation `t`
      ╭▸ 
    7 │ select a from t;
      ╰╴              ━
    ");
}

#[test]
fn create_function_search_path() {
    assert_snapshot!(check("
create schema app;
create table app.t (a int);
create function f() returns int language sql
  set search_path = app
  return (select a from t);
create function g() returns int language sql
  set search_path = app
  begin atomic
    select a from t;
  end;
select f(), g(), app.f();
select a from t;
"), @"
    error: cannot find relation `t`
      ╭▸ 
    6 │   return (select a from t);
      ╰╴                        ━
    error: cannot find relation `t`
       ╭▸ 
    10 │     select a from t;
       ╰╴                  ━
    error: cannot find function `app.f()`
       ╭▸ 
    12 │ select f(), g(), app.f();
       ╰╴                     ━
    error: cannot find relation `t`
       ╭▸ 
    13 │ select a from t;
       ╰╴              ━
    ");
}

#[test]
fn create_function_search_path_from_current() {
    assert_snapshot!(check("
create schema app;
create table app.t (a int);
set search_path = app;
create function f() returns int language sql
  set search_path from current
  return (select a from t);
select f(), a from t;
"), @"no diagnostics");
}

#[test]
fn temp_table_shadows_public() {
    assert_snapshot!(check("
create table t (a int);
create temp table t (b int);
select b from t;
select a from t;
select a from public.t;
select b from pg_temp.t;
"), @"
    error: cannot find column `a`
      ╭▸ 
    5 │ select a from t;
      │        ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    5 - select a from t;
    5 + select b from t;
      ╰╴
    ");
}

#[test]
fn temp_table_and_view_kinds() {
    assert_snapshot!(check("
create temporary table t (a int);
create local temp table u (b int);
create table pg_temp.v (c int);
create temp view w as select 1 d;
select a, b, c, d from t, u, v, w;
select a from public.t;
select d from public.w;
"), @"
    error: cannot find relation `t`
      ╭▸ 
    7 │ select a from public.t;
      ╰╴                     ━
    error: cannot find relation `w`
      ╭▸ 
    8 │ select d from public.w;
      ╰╴                     ━
    ");
}

#[test]
fn temp_schema_numbered_alias() {
    assert_snapshot!(check("
create table pg_temp_3.t (a int);
create table u (b int);
set search_path = public, pg_temp_7;
select a from pg_temp.t;
select a from pg_temp_1.t;
select b from u;
select a from t;
"), @"no diagnostics");
}

#[test]
fn temp_schema_explicit_position() {
    assert_snapshot!(check("
create table t (a int);
create temp table t (b int);
set search_path = public, pg_temp;
select a from t;
select b from t;
"), @"
    error: cannot find column `b`
      ╭▸ 
    6 │ select b from t;
      │        ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    6 - select b from t;
    6 + select a from t;
      ╰╴
    ");
}

#[test]
fn temp_functions_not_searched() {
    assert_snapshot!(check("
create function pg_temp.f() returns int language sql return 1;
set search_path = pg_temp, public;
select f(), pg_temp.f(), pg_temp_2.f();
"), @"
    error: cannot find function `f()`
      ╭▸ 
    4 │ select f(), pg_temp.f(), pg_temp_2.f();
      ╰╴       ━
    ");
}

#[test]
fn temp_table_not_created_via_search_path() {
    assert_snapshot!(check("
create schema app;
set search_path = pg_temp, app;
create table t (a int);
select a from app.t;
select a from pg_temp.t;
"), @"
    error: cannot find relation `t`
      ╭▸ 
    6 │ select a from pg_temp.t;
      ╰╴                      ━
    ");
}

#[test]
fn set_catalog() {
    assert_snapshot!(check("
set catalog 'db';
set local catalog 'db';
"), @"
    error: cannot change the current database
      ╭▸ 
    2 │ set catalog 'db';
      ╰╴    ━━━━━━━━━━━━
    error: cannot change the current database
      ╭▸ 
    3 │ set local catalog 'db';
      ╰╴          ━━━━━━━━━━━━
    ");
}

#[test]
fn search_path_missing_schema() {
    assert_snapshot!(check(r#"
set search_path to "$user", missing, 'also_missing';
alter role current_user set search_path = missing;
create function f() returns int language sql set search_path = missing as $$ select 1 $$;
"#), @"
    error: no schema has been selected to create in
      ╭▸ 
    4 │ create function f() returns int language sql set search_path = missing as $$ select 1 $$;
      │                 ━
      │
      ╰ help: set `search_path` or qualify the name with a schema
    ");
}

#[track_caller]
fn search_path_at(sql: &str) -> String {
    let offset = sql.find("$0").unwrap();
    let sql = sql.replacen("$0", "", 1);
    let (file, index) = build_index(&sql);
    let range = InFile::new(
        file,
        TextRange::empty(TextSize::new(u32::try_from(offset).unwrap())),
    );
    index
        .search_path_at(range)
        .unwrap()
        .iter()
        .map(|&schema| index.names.resolve(schema))
        .collect::<Vec<_>>()
        .join(", ")
}

#[test]
fn search_path_at_function_body() {
    assert_snapshot!(search_path_at("
create function f() returns int
  set search_path = other
  as $$ select $01 $$
  language sql;
"), @"other");
}

#[test]
fn search_path_at_after_function_body() {
    assert_snapshot!(search_path_at("
create function f() returns int
  set search_path = other
  as $$ select 1 $$
  language s$0ql;
"), @"$user, public");
}

#[test]
fn search_path_at_return_body() {
    assert_snapshot!(search_path_at("
create function f() returns int
  set search_path = other
  return $01;
"), @"$user, public");
}

#[test]
fn search_path_at_create_schema_element() {
    assert_snapshot!(search_path_at("
create schema s
  create table t (a int)
  create view v as select $01;
"), @"s, $user, public");
}

#[test]
fn search_path_at_after_create_schema() {
    assert_snapshot!(search_path_at("
create schema s
  create table t (a int);
select $01;
"), @"$user, public");
}

#[test]
fn search_path_at_atomic_body() {
    assert_snapshot!(search_path_at("
create function f() returns int
  set search_path = other
  begin atomic
    select $01;
  end;
"), @"$user, public");
}

#[test]
fn search_path_at_after_atomic_body() {
    assert_snapshot!(search_path_at("
create function f() returns int
  set search_path = other
  begin atomic
    select 1;
  end;
select $01;
"), @"$user, public");
}

#[test]
fn search_path_at_set_in_body() {
    assert_snapshot!(search_path_at("
create function f() returns void
  as $$ set search_path = other; select $01 $$
  language sql;
"), @"other");
}

#[test]
fn search_path_at_after_set_in_body() {
    assert_snapshot!(search_path_at("
create function f() returns void
  as $$ set search_path = other; select 1 $$
  language sql;
select $01;
"), @"$user, public");
}

#[test]
fn search_path_at_after_set_in_body_and_commit() {
    assert_snapshot!(search_path_at("
create function f() returns void
  as $$ set search_path = other; select 1 $$
  language sql;
begin;
commit;
select $01;
"), @"$user, public");
}

#[test]
fn function_outside_search_path() {
    assert_snapshot!(check(r#"
create schema app;
create schema other;
create function app.do_thing(int) returns int language sql return 1;
create function app.twice() returns int language sql return 1;
create function other.twice() returns int language sql return 1;
create procedure app.run() language sql as '';
select do_thing(1);
select do_thing('a'::text);
select twice();
call run();
select app.do_thnig(1);
select do_thing(1, 2);
create schema "My App";
create function "My App".quoted(int) returns int language sql return 1;
select quoted(1);
"#), @r#"
    error: cannot find function `do_thing(int4)`
      ╭▸ 
    8 │ select do_thing(1);
      │        ━━━━━━━━
      │
      ╰ note: a function named `do_thing` exists in schema `app`, which is not in the `search_path`
    help: qualify the call with schema `app`
      ╭╴
    8 │ select app.do_thing(1);
      ╰╴       ++++
    error: cannot find function `do_thing(text)`
      ╭▸ 
    9 │ select do_thing('a'::text);
      │        ━━━━━━━━
      │
      ╰ note: a function named `do_thing` exists in schema `app`, which is not in the `search_path`
    error: cannot find function `twice()`
       ╭▸ 
    10 │ select twice();
       │        ━━━━━
       │
       ╰ note: a function named `twice` exists in schema `app` and 1 other, none of which are in the `search_path`
    error: cannot find procedure `run()`
       ╭▸ 
    11 │ call run();
       │      ━━━
       │
       ╰ note: a procedure named `run` exists in schema `app`, which is not in the `search_path`
    help: qualify the call with schema `app`
       ╭╴
    11 │ call app.run();
       ╰╴     ++++
    error: cannot find function `app.do_thnig(int4)`
       ╭▸ 
    12 │ select app.do_thnig(1);
       │            ━━━━━━━━
       ╰╴
    help: a function with a similar name exists
       ╭╴
    12 - select app.do_thnig(1);
    12 + select app.do_thing(1);
       ╰╴
    error: cannot find function `do_thing(int4, int4)`
       ╭▸ 
    13 │ select do_thing(1, 2);
       │        ━━━━━━━━
       │
       ╰ note: a function named `do_thing` exists in schema `app`, which is not in the `search_path`
    error: cannot find function `quoted(int4)`
       ╭▸ 
    16 │ select quoted(1);
       │        ━━━━━━
       │
       ╰ note: a function named `quoted` exists in schema `My App`, which is not in the `search_path`
    help: qualify the call with schema `My App`
       ╭╴
    16 │ select "My App".quoted(1);
       ╰╴       +++++++++
    "#);
}

#[test]
fn set_search_path_quoted_mixed_case() {
    assert_snapshot!(check(r#"
create schema s;
create table s.t (a int);
create table public.u (b int);

set "SEARCH_PATH" = s;
select a from t;

set "Search_Path" = public;
select b from u;

set "SEARCH_PATH" = s;
reset "SEARCH_PATH";
select b from u;

create function f() returns int
  language sql
  set "SEARCH_PATH" = s
  as $$select a from t limit 1$$;
"#), @"no diagnostics");
}

#[test]
fn dollar_user_after_set_role() {
    assert_snapshot!(check("
create role r;
create schema authorization r;

set role r;
create table t (a int);
reset role;
select * from r.t;

set session authorization r;
create table t2 (a int);
reset session authorization;
select * from r.t2;

set role r;
select * from t;
"), @"no diagnostics");
}

#[test]
fn dollar_user_set_role_transaction_scope() {
    assert_snapshot!(check("
create role r;
create schema authorization r;
create schema other;
set search_path = '$user', other;

begin;
set local role r;
commit;
create table t (a int);
select * from other.t;

begin;
set role r;
rollback;
create table t2 (a int);
select * from other.t2;

begin;
savepoint s;
set role r;
rollback to s;
create table t3 (a int);
commit;
select * from other.t3;

begin;
set role r;
commit;
create table t4 (a int);
select * from r.t4;
"), @"no diagnostics");
}

#[test]
fn set_config_in_unexecuted_query() {
    assert_snapshot!(check("
create schema s;
create table t (a int);

select set_config('search_path', 's', false) where false;
select a from t;

explain select set_config('search_path', 's', false);
select a from t;

prepare q as select set_config('search_path', 's', false);
select a from t;

create view v as select set_config('search_path', 's', false);
select a from t;

select case when false then set_config('search_path', 's', false) end;
select a from t;

select set_config('search_path', 's', false), (select a from t);
"), @"no diagnostics");
}

#[test]
fn set_search_path_from_current() {
    assert_snapshot!(check("
create schema a;
create schema b;

set search_path = a;
begin;
set local search_path = b;
set search_path from current;
commit;

create table t (v int);
select v from b.t;
"), @"no diagnostics");
}

#[test]
fn atomic_body_ignores_function_search_path() {
    assert_snapshot!(check("
create schema s;
create table s.t (a int);
create table t (b int);

create function f() returns int
  language sql
  set search_path = s
  begin atomic
    select b from t;
  end;

create function f2() returns int
  language sql
  set search_path = s
  return (select b from t);

create procedure p()
  language sql
  set search_path = s
  begin atomic
    insert into t (b) values (1);
  end;

create function s.g() returns text language sql return 'x';
create function g() returns int language sql return 1;
create function h() returns int
  language sql
  set search_path = s
  return g() + 1;
"), @"no diagnostics");
}

#[test]
fn no_creation_schema() {
    assert_snapshot!(check("
set search_path = '';
create table t (a int);
create function f() returns int
  language sql
  return 1;

create table public.u (a int);
create temp table v (a int);
reset search_path;
create table w (a int);
"), @"
    error: no schema has been selected to create in
      ╭▸ 
    3 │ create table t (a int);
      │              ━
      │
      ╰ help: set `search_path` or qualify the name with a schema
    error: no schema has been selected to create in
      ╭▸ 
    4 │ create function f() returns int
      │                 ━
      │
      ╰ help: set `search_path` or qualify the name with a schema
    ");
}

#[test]
fn creation_schema_skips_missing_schemas() {
    assert_snapshot!(check("
set search_path to zz_nope, public;
create table t (a int);
select a from public.t;

create schema s;
set search_path to zz_nope, s;
create function f() returns int language sql as $$ select 1 $$;
select s.f();

set search_path to zz_nope, public;
create type e as enum ('a');
select 'a'::public.e;

set search_path to s2, public;
create table t2 (a int);
create schema s2;
create table u2 (a int);
select * from public.t2, s2.u2;

set search_path to zz_nope;
create table v (a int);
"), @"
    error: no schema has been selected to create in
       ╭▸ 
    22 │ create table v (a int);
       │              ━
       │
       ╰ help: set `search_path` or qualify the name with a schema
    ");
}
