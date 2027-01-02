use insta::assert_snapshot;

use super::check;

#[test]
fn refresh_concurrently_unpopulated() {
    assert_snapshot!(check("
create table t (a int);
create materialized view m as
  select a from t
  with no data;
create unique index on m (a);
refresh materialized view concurrently m;
refresh materialized view concurrently m with no data;
refresh materialized view m;
refresh materialized view concurrently m;
"), @"
    error: cannot refresh materialized view `m` concurrently because it is not populated
      ╭▸ 
    7 │ refresh materialized view concurrently m;
      │                           ━━━━━━━━━━━━
      │
      ╰ help: refresh it without `concurrently` first
    error: cannot use `concurrently` with `with no data`
      ╭▸ 
    8 │ refresh materialized view concurrently m with no data;
      ╰╴                                         ━━━━━━━━━━━━
    ");
}

#[test]
fn temp_view_in_permanent_schema() {
    assert_snapshot!(check("
create temp table t (a int);
create view public.v as
  select a from t;
create view pg_temp.v2 as
  select a from t;
create view v3 as
  select a from t;
create temp view public.v4 as
  select 1 a;
"), @"
    error: cannot create a temporary relation in a non-temporary schema
      ╭▸ 
    3 │ create view public.v as
      │             ━━━━━━
      │
      ╰ help: remove the schema qualifier
    error: cannot create a temporary relation in a non-temporary schema
      ╭▸ 
    9 │ create temp view public.v4 as
      │                  ━━━━━━
      │
      ╰ help: remove the schema qualifier
    ");
}

#[test]
fn view_base_column_updated_twice() {
    assert_snapshot!(check("
create table t (a int);
create view v as
  select a, a as b from t;
update v set a = 1, b = 2;
merge into v
using (select 1 x) s on true
when matched then
  update set a = 1, b = 2;
insert into v (a, b) values (1, 2);
"), @"
    error: base column `a` assigned more than once
      ╭▸ 
    5 │ update v set a = 1, b = 2;
      │                     ━
      │
      ╰ note: view columns `a` and `b` both refer to it
    error: base column `a` assigned more than once
      ╭▸ 
    9 │   update set a = 1, b = 2;
      │                     ━
      │
      ╰ note: view columns `a` and `b` both refer to it
    error: base column `a` assigned more than once
       ╭▸ 
    10 │ insert into v (a, b) values (1, 2);
       │               ━━━━━━
       │
       ╰ note: view columns `a` and `b` both refer to it
    ");
}

#[test]
fn identity_column_write_through_view() {
    assert_snapshot!(check("
create table t (
  a int generated always as identity,
  b int
);
create view v as
  select a, b from t;
insert into v (a, b) values (1, 2);
insert into v (a, b) overriding system value values (1, 2);
"), @"
    error: column `a` can only be set to `default`
      ╭▸ 
    8 │ insert into v (a, b) values (1, 2);
      │                ━
      │
      ├ note: `a` is an identity column defined as `generated always`
      ╰ help: use `overriding system value` to insert an explicit value
    help: use `default` to assign the generated value
      ╭╴
    8 - insert into v (a, b) values (1, 2);
    8 + insert into v (a, b) values (default, 2);
      ╰╴
    ");
}

#[test]
fn generated_column_write_through_view_and_merge() {
    assert_snapshot!(check("
create table t (
  a int,
  b int generated always as (a + 1) stored
);
create view v as
  select * from t;

merge into t
using (select 1 x) s on false
when not matched then
  insert values (1, 2);
insert into v values (1, 2);
update v set b = 2;
insert into t values (1, 2);

create view v2 as
  select t.* from t;
insert into v2 (a, b) values (1, 2);
create view v3 as
  select b as c, a from v;
update v3 set c = 1;
update v3 set a = 1;
"), @"
    error: column `b` can only be set to `default`
       ╭▸ 
    12 │   insert values (1, 2);
       │                     ━
       │
       ╰ note: `b` is a generated column
    help: use `default` to assign the generated value
       ╭╴
    12 -   insert values (1, 2);
    12 +   insert values (1, default);
       ╰╴
    error: column `b` can only be set to `default`
       ╭▸ 
    13 │ insert into v values (1, 2);
       │                          ━
       │
       ╰ note: `b` is a generated column
    help: use `default` to assign the generated value
       ╭╴
    13 - insert into v values (1, 2);
    13 + insert into v values (1, default);
       ╰╴
    error: column `b` can only be set to `default`
       ╭▸ 
    14 │ update v set b = 2;
       │              ━
       │
       ╰ note: `b` is a generated column
    help: use `default` to assign the generated value
       ╭╴
    14 - update v set b = 2;
    14 + update v set b = default;
       ╰╴
    error: column `b` can only be set to `default`
       ╭▸ 
    15 │ insert into t values (1, 2);
       │                          ━
       │
       ╰ note: `b` is a generated column
    help: use `default` to assign the generated value
       ╭╴
    15 - insert into t values (1, 2);
    15 + insert into t values (1, default);
       ╰╴
    error: column `b` can only be set to `default`
       ╭▸ 
    19 │ insert into v2 (a, b) values (1, 2);
       │                    ━
       │
       ╰ note: `b` is a generated column
    help: use `default` to assign the generated value
       ╭╴
    19 - insert into v2 (a, b) values (1, 2);
    19 + insert into v2 (a, b) values (1, default);
       ╰╴
    error: column `c` can only be set to `default`
       ╭▸ 
    22 │ update v3 set c = 1;
       │               ━
       │
       ╰ note: `c` is a generated column
    help: use `default` to assign the generated value
       ╭╴
    22 - update v3 set c = 1;
    22 + update v3 set c = default;
       ╰╴
    ");
}

#[test]
fn non_updatable_view_writes() {
    assert_snapshot!(check("
create table t (a int);
create view v as
  select count(*) as c from t;
insert into v values (1);

create view v2 as
  select distinct a from t;
delete from v2;

create view v3 as
  select a from t union all select a from t;
update v3 set a = 1;

create view v4 as
  select a, a + 1 as b from t;
update v4 set b = 1;
insert into v4 (a, b) values (1, 2);
update v4 set a = 1;

create view v5 as
  select distinct a from t;
create rule r as on delete
  to v5
  do instead nothing;
delete from v5;
create function f() returns trigger
  language plpgsql
  as $$ begin return null; end $$;
create trigger tr
  instead of update
  on v5
  for each row
  execute function f();
update v5 set a = 1;
"), @"
    error: cannot insert into view `v`
      ╭▸ 
    5 │ insert into v values (1);
      │             ━
      │
      ├ note: views that return aggregate functions are not automatically updatable
      ╰ help: add an `instead of` trigger or an unconditional `do instead` rule
    error: cannot delete from view `v2`
      ╭▸ 
    9 │ delete from v2;
      │             ━━
      │
      ├ note: views containing `distinct` are not automatically updatable
      ╰ help: add an `instead of` trigger or an unconditional `do instead` rule
    error: cannot update view `v3`
       ╭▸ 
    13 │ update v3 set a = 1;
       │        ━━
       │
       ├ note: views containing `union`, `intersect`, or `except` are not automatically updatable
       ╰ help: add an `instead of` trigger or an unconditional `do instead` rule
    error: cannot update column `b` of view `v4`
       ╭▸ 
    17 │ update v4 set b = 1;
       │               ━
       │
       ╰ note: view columns that are not columns of the base table are read-only
    error: cannot insert into column `b` of view `v4`
       ╭▸ 
    18 │ insert into v4 (a, b) values (1, 2);
       │                    ━
       │
       ╰ note: view columns that are not columns of the base table are read-only
    ");
}

#[test]
fn create_view_columns() {
    assert_snapshot!(check("
create table users (id int, name text);
create view v as select id, name as n from users;
select id, n, name from v;
"), @"
    error: cannot find column `name`
      ╭▸ 
    4 │ select id, n, name from v;
      ╰╴              ━━━━
    ");
}

#[test]
fn create_view_column_list() {
    assert_snapshot!(check("
create view v (x) as select 1 a, 2 b;
select x, b, a from v;
"), @"
    error: cannot find column `a`
      ╭▸ 
    3 │ select x, b, a from v;
      │              ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    3 - select x, b, a from v;
    3 + select x, b, x from v;
      ╰╴
    ");
}

#[test]
fn create_view_unknown_columns() {
    assert_snapshot!(check("
create view v as select * from foo;
select a from v;
"), @"
    error: cannot find relation `foo`
      ╭▸ 
    2 │ create view v as select * from foo;
      ╰╴                               ━━━
    ");
}

#[test]
fn create_view_query_errors() {
    assert_snapshot!(check("
create table users (id int);
create view v as select email from users;
"), @"
    error: cannot find column `email`
      ╭▸ 
    3 │ create view v as select email from users;
      ╰╴                        ━━━━━
    ");
}

#[test]
fn create_materialized_view() {
    assert_snapshot!(check("
create table users (id int, name text);
create materialized view m (x) as select id, name as n from users;
select x, n, id from m;
"), @"
    error: cannot find column `id`
      ╭▸ 
    4 │ select x, n, id from m;
      ╰╴             ━━
    ");
}

#[test]
fn duplicate_materialized_view() {
    assert_snapshot!(check("
create materialized view m as select 1;
create materialized view if not exists m as select 1;
create materialized view m as select 1;
"), @"
    error: relation `m` already exists
      ╭▸ 
    4 │ create materialized view m as select 1;
      ╰╴                         ━
    ");
}

#[test]
fn duplicate_materialized_view_after_view() {
    assert_snapshot!(check("
create view v as select 1;
create materialized view v as select 1;
"), @"
    error: relation `v` already exists
      ╭▸ 
    3 │ create materialized view v as select 1;
      ╰╴                         ━
    ");
}

#[test]
fn materialized_view_refs() {
    assert_snapshot!(check("
create table t (a int);
create view v as select 1 a;
create materialized view m as select 1 a;
refresh materialized view m;
refresh materialized view concurrently t;
alter materialized view m set (fillfactor = 70);
alter materialized view v set (fillfactor = 70);
alter materialized view if exists nope set (fillfactor = 70);
drop materialized view v;
drop view m;
drop materialized view m, nope;
drop materialized view if exists nope2;
select * from m;
"), @"
    error: `t` is not a materialized view
      ╭▸ 
    6 │ refresh materialized view concurrently t;
      ╰╴                                       ━
    error: `v` is not a materialized view
      ╭▸ 
    8 │ alter materialized view v set (fillfactor = 70);
      ╰╴                        ━
    error: `v` is not a materialized view
       ╭▸ 
    10 │ drop materialized view v;
       │                        ━
       ╰╴
    help: use `drop view` to drop a view
       ╭╴
    10 - drop materialized view v;
    10 + drop view v;
       ╰╴
    error: `m` is not a view
       ╭▸ 
    11 │ drop view m;
       │           ━
       ╰╴
    help: use `drop materialized view` to drop a materialized view
       ╭╴
    11 │ drop materialized view m;
       ╰╴     ++++++++++++
    error: cannot find relation `nope`
       ╭▸ 
    12 │ drop materialized view m, nope;
       ╰╴                          ━━━━
    error: cannot find relation `m`
       ╭▸ 
    14 │ select * from m;
       │               ━
       ╰╴
    help: a relation with a similar name exists
       ╭╴
    14 - select * from m;
    14 + select * from v;
       ╰╴
    ");
}

#[test]
fn materialized_view_alter_actions() {
    assert_snapshot!(check("
create extension citext;
create materialized view v as select 1 a;
alter materialized view v depends on extension citext;
alter materialized view v no depends on extension citext;
alter materialized view v depends on extension nope;
alter materialized view v rename column a to b;
select a from v;
alter materialized view v rename to w;
select b from v;
"), @"
    error: cannot find extension `nope`
      ╭▸ 
    6 │ alter materialized view v depends on extension nope;
      ╰╴                                               ━━━━
    error: cannot find column `a`
      ╭▸ 
    8 │ select a from v;
      │        ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    8 - select a from v;
    8 + select b from v;
      ╰╴
    error: cannot find relation `v`
       ╭▸ 
    10 │ select b from v;
       │               ━
       ╰╴
    help: a relation with a similar name exists
       ╭╴
    10 - select b from v;
    10 + select b from w;
       ╰╴
    ");
}

#[test]
fn create_or_replace_view() {
    assert_snapshot!(check("
create view v as select 1;
create or replace view v as select 2;
create table t (a int);
create or replace view t as select 1;
"), @"
    error: relation `t` already exists
      ╭▸ 
    5 │ create or replace view t as select 1;
      ╰╴                       ━
    ");
}

#[test]
fn alter_view_rename() {
    assert_snapshot!(check("
create table t (a int);
create view v as select a from t;
alter view v rename to w;
select a from v;
select a from w;
create view x as select 1 b;
alter view w rename to x;
alter view w rename to t;
alter view nope rename to y;
alter view if exists nope rename to y;
alter view t rename to z;
"), @"
    error: cannot find relation `v`
      ╭▸ 
    5 │ select a from v;
      │               ━
      ╰╴
    help: a relation with a similar name exists
      ╭╴
    5 - select a from v;
    5 + select a from w;
      ╰╴
    error: relation `x` already exists
      ╭▸ 
    8 │ alter view w rename to x;
      ╰╴                       ━
    error: relation `t` already exists
      ╭▸ 
    9 │ alter view w rename to t;
      ╰╴                       ━
    error: cannot find relation `nope`
       ╭▸ 
    10 │ alter view nope rename to y;
       ╰╴           ━━━━
    error: `t` is not a view
       ╭▸ 
    12 │ alter view t rename to z;
       ╰╴           ━
    ");
}

#[test]
fn alter_view_set_schema() {
    assert_snapshot!(check("
create schema s;
create view v as select 1 a;
alter view v set schema s;
select a from v;
select a from s.v;
alter view s.v set schema nope;
alter view s.v owner to nope;
"), @"
    error: cannot find relation `v`
      ╭▸ 
    5 │ select a from v;
      ╰╴              ━
    error: cannot find schema `nope`
      ╭▸ 
    7 │ alter view s.v set schema nope;
      ╰╴                          ━━━━
    error: cannot find role `nope`
      ╭▸ 
    8 │ alter view s.v owner to nope;
      ╰╴                        ━━━━
    ");
}

#[test]
fn alter_view_rename_column() {
    assert_snapshot!(check("
create view v as select 1 a, 2 b;
alter view v rename column a to c;
select c, b from v;
select a from v;
alter view v rename column c to b;
alter view v rename column nope to d;
"), @"
    error: cannot find column `a`
      ╭▸ 
    5 │ select a from v;
      │        ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    5 - select a from v;
    5 + select c from v;
      ╰╴
    error: column `v.b` already exists
      ╭▸ 
    6 │ alter view v rename column c to b;
      ╰╴                                ━
    error: cannot find column `nope`
      ╭▸ 
    7 │ alter view v rename column nope to d;
      ╰╴                           ━━━━
    ");
}

#[test]
fn alter_view_column_default() {
    assert_snapshot!(check("
create view v as select 1 a;
alter view v alter column a set default nope();
alter view v alter column nope drop default;
alter view v set (security_barrier = true);
alter view v reset (security_barrier);
"), @"
    error: cannot find function `nope()`
      ╭▸ 
    3 │ alter view v alter column a set default nope();
      ╰╴                                        ━━━━
    error: cannot find column `nope`
      ╭▸ 
    4 │ alter view v alter column nope drop default;
      ╰╴                          ━━━━
    ");
}

#[test]
fn alter_view_rename_rollback() {
    assert_snapshot!(check("
create view v as select 1 a;
begin;
alter view v rename to w;
alter view w rename column a to b;
rollback;
select a from v;
select b from w;
"), @"
    error: cannot find relation `w`
      ╭▸ 
    8 │ select b from w;
      │               ━
      ╰╴
    help: a relation with a similar name exists
      ╭╴
    8 - select b from w;
    8 + select b from v;
      ╰╴
    ");
}

#[test]
fn view_column_count_mismatch() {
    assert_snapshot!(check("
create view v (a, b) as select 1;
create materialized view m (a, b) as select 1;
create view w (a) as select 1, 2;
create view z (a, b) as select * from missing;
"), @"
    error: view `v` has 1 column but 2 column names were specified
      ╭▸ 
    2 │ create view v (a, b) as select 1;
      ╰╴                  ━
    error: materialized view `m` has 1 column but 2 column names were specified
      ╭▸ 
    3 │ create materialized view m (a, b) as select 1;
      ╰╴                               ━
    error: cannot find relation `missing`
      ╭▸ 
    5 │ create view z (a, b) as select * from missing;
      ╰╴                                      ━━━━━━━
    ");
}

#[test]
fn refresh_concurrently_without_unique_index() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
);
create materialized view mv as
  select a, b from t;
refresh materialized view concurrently mv;
create unique index mv_lower on mv (lower(b::text));
create unique index mv_partial on mv (a) where a > 0;
refresh materialized view concurrently mv;
refresh materialized view mv;
create unique index mv_a on mv ((a));
refresh materialized view concurrently mv;
drop index mv_a;
refresh materialized view concurrently mv;
create unique index on mv (a, b);
refresh materialized view concurrently mv;
"), @"
    error: cannot refresh materialized view `mv` concurrently
      ╭▸ 
    8 │ refresh materialized view concurrently mv;
      │                                        ━━
      │
      ╰ help: add a unique index without a `where` clause
    error: cannot refresh materialized view `mv` concurrently
       ╭▸ 
    11 │ refresh materialized view concurrently mv;
       │                                        ━━
       │
       ╰ help: add a unique index without a `where` clause
    error: cannot refresh materialized view `mv` concurrently
       ╭▸ 
    16 │ refresh materialized view concurrently mv;
       │                                        ━━
       │
       ╰ help: add a unique index without a `where` clause
    ");
}

#[test]
fn create_or_replace_view_column_changes() {
    assert_snapshot!(check("
create table t (a int, b int);
create view v as select a, b from t;
create or replace view v as select a from t;
create or replace view v as select b, a from t;
create or replace view v as select a, b as c from t;
create or replace view v as select a::text, b from t;
select b from v;
create or replace view v as select a, b, 'x' as c from t;
select c from v;
"), @"
    error: cannot drop columns from view `v`
      ╭▸ 
    4 │ create or replace view v as select a from t;
      ╰╴                            ━━━━━━━━━━━━━━━
    error: cannot rename view column `a` to `b`
      ╭▸ 
    5 │ create or replace view v as select b, a from t;
      │                                    ━
      │
      ╰ help: rename the view column with `alter view ... rename column` first
    error: cannot rename view column `b` to `c`
      ╭▸ 
    6 │ create or replace view v as select a, b as c from t;
      │                                            ━
      ╰╴
    help: rename the view column with `alter view ... rename column` first
      ╭╴
    6 + alter view v rename column b to c;
      ╰╴
    error: cannot change type of view column `a` from `int4` to `text`
      ╭▸ 
    7 │ create or replace view v as select a::text, b from t;
      ╰╴                                   ━
    ");
}

#[test]
fn create_or_replace_view_typmod_and_collation() {
    assert_snapshot!(check(r#"
create table t (
  a varchar(10),
  b text
);
create view v as
  select a, b from t;
create or replace view v as
  select a::varchar(20), b from t;
create or replace view v as
  select a, b collate "C" from t;
create or replace view v as
  select a::varchar, b from t;
create or replace view v as
  select t.a, b collate "default" from t;
create view w (x, y) as
  select a, b from t;
create or replace view w (x, y) as
  select a::varchar(20), b from t;
create or replace view w (x, y) as
  select a, b collate "C" from t;
create or replace view v as
  select q.a, q.b from (select * from t) as q;
"#), @r#"
    error: cannot change type of view column `a` from `varchar(10)` to `varchar(20)`
      ╭▸ 
    9 │   select a::varchar(20), b from t;
      ╰╴         ━
    error: cannot change collation of view column `b` from `default` to `C`
       ╭▸ 
    11 │   select a, b collate "C" from t;
       ╰╴            ━
    error: cannot change type of view column `a` from `varchar(10)` to `varchar`
       ╭▸ 
    13 │   select a::varchar, b from t;
       ╰╴         ━
    error: cannot change type of view column `x` from `varchar(10)` to `varchar(20)`
       ╭▸ 
    18 │ create or replace view w (x, y) as
       ╰╴                          ━
    error: cannot change collation of view column `y` from `default` to `C`
       ╭▸ 
    20 │ create or replace view w (x, y) as
       ╰╴                             ━
    "#);
}

#[test]
fn create_or_replace_view_typmods() {
    assert_snapshot!(check("
create type ct as (
  f varchar(4)
);
create table t (
  n numeric(5, 2),
  c char,
  b bit varying(4),
  ts timestamp(3) with time zone,
  i interval day to second(3),
  arr varchar(3)[],
  comp ct
);
create view v1 as
  select n from t;
create or replace view v1 as
  select n + 1 as n from t;
create or replace view v1 as
  select round(n) as n from t;
create or replace view v1 as
  select n::numeric(5, 2) from t;
create or replace view v1 as
  select n::decimal(5, 2) from t;
create view v2 as
  select c from t;
create or replace view v2 as
  select c::char(1) from t;
create or replace view v2 as
  select c::bpchar from t;
create view v3 as
  select b from t;
create or replace view v3 as
  select b::varbit(5) as b from t;
create view v4 as
  select ts from t;
create or replace view v4 as
  select ts::timestamptz(3) from t;
create or replace view v4 as
  select ts::timestamptz from t;
create view v5 as
  select i from t;
create or replace view v5 as
  select i::interval from t;
create or replace view v5 as
  select i::interval(3) from t;
create or replace view v5 as
  select i::interval day to second(3) from t;
create or replace view v5 as
  select interval '1' day as i from t;
create view v6 as
  select arr from t;
create or replace view v6 as
  select arr::varchar(4)[] from t;
create view v7 as
  select (comp).f from t;
create or replace view v7 as
  select (comp).f::varchar(5) as f from t;
"), @"
    error: cannot change type of view column `n` from `numeric(5, 2)` to `numeric`
       ╭▸ 
    17 │   select n + 1 as n from t;
       ╰╴                  ━
    error: cannot change type of view column `n` from `numeric(5, 2)` to `numeric`
       ╭▸ 
    19 │   select round(n) as n from t;
       ╰╴                     ━
    error: cannot change type of view column `c` from `bpchar(1)` to `bpchar`
       ╭▸ 
    29 │   select c::bpchar from t;
       ╰╴         ━
    error: cannot change type of view column `b` from `varbit(4)` to `varbit(5)`
       ╭▸ 
    33 │   select b::varbit(5) as b from t;
       ╰╴                         ━
    error: cannot change type of view column `ts` from `timestamptz(3)` to `timestamptz`
       ╭▸ 
    39 │   select ts::timestamptz from t;
       ╰╴         ━━
    error: cannot change type of view column `i` from `interval day to second(3)` to `interval`
       ╭▸ 
    43 │   select i::interval from t;
       ╰╴         ━
    error: cannot change type of view column `i` from `interval day to second(3)` to `interval(3)`
       ╭▸ 
    45 │   select i::interval(3) from t;
       ╰╴         ━
    error: cannot change type of view column `i` from `interval day to second(3)` to `interval day`
       ╭▸ 
    49 │   select interval '1' day as i from t;
       ╰╴                             ━
    error: cannot change type of view column `arr` from `varchar(3)[]` to `varchar(4)[]`
       ╭▸ 
    53 │   select arr::varchar(4)[] from t;
       ╰╴         ━━━
    error: cannot change type of view column `f` from `varchar(4)` to `varchar(5)`
       ╭▸ 
    57 │   select (comp).f::varchar(5) as f from t;
       ╰╴                                 ━
    ");
}

#[test]
fn create_or_replace_view_combined_typmods() {
    assert_snapshot!(check("
create table t (
  a varchar(10),
  n numeric(5, 2)
);
create table u (
  a varchar(20),
  n numeric(5, 2)
);
create view v1 as
  select a, n from t join u using (a, n);
create or replace view v1 as
  select a::varchar, n from t;
create or replace view v1 as
  select a, n from t;
create view v2 as
  select a from t union select a from u;
create or replace view v2 as
  select a::varchar from t;
create or replace view v2 as
  select a from t;
create view v3 as
  select coalesce(a, 'x') as a from t;
create or replace view v3 as
  select a from t;
create view v4 as
  select a from t;
alter table u alter column a type varchar(10);
create or replace view v4 as
  select a from u;
"), @"
    error: cannot change type of view column `a` from `varchar` to `varchar(10)`
       ╭▸ 
    15 │   select a, n from t;
       ╰╴         ━
    error: cannot change type of view column `a` from `varchar` to `varchar(10)`
       ╭▸ 
    21 │   select a from t;
       ╰╴         ━
    error: cannot change type of view column `a` from `varchar` to `varchar(10)`
       ╭▸ 
    25 │   select a from t;
       ╰╴         ━
    ");
}

#[test]
fn create_or_replace_view_expression_typmods() {
    assert_snapshot!(check("
create table t (
  v varchar(3),
  w varchar(3),
  x varchar(4)
);

create view v1 as
  select coalesce(v, w) as a, greatest(v, w) as b from t;
create or replace view v1 as
  select v as a, v as b from t;

create view v2 as
  select coalesce(v, x) as a from t;
create or replace view v2 as
  select v as a from t;

create view v3 as
  select case when true then v else 'x' end as a from t;
create or replace view v3 as
  select v as a from t;

create view v4 as
  select case when true then v end as a from t;
create or replace view v4 as
  select v as a from t;
"), @"
    error: cannot change type of view column `a` from `varchar` to `varchar(3)`
       ╭▸ 
    16 │   select v as a from t;
       ╰╴              ━
    error: cannot change type of view column `a` from `varchar` to `varchar(3)`
       ╭▸ 
    21 │   select v as a from t;
       ╰╴              ━
    error: cannot change type of view column `a` from `varchar` to `varchar(3)`
       ╭▸ 
    26 │   select v as a from t;
       ╰╴              ━
    ");
}

#[test]
fn create_or_replace_view_collations() {
    assert_snapshot!(check(r#"
create schema s;
create collation s.c1 (
  locale = 'C'
);
create domain d as text collate "C";
create table t (
  a text,
  b text collate "C",
  n name,
  d d,
  o text collate s.c1
);
create view v1 as
  select a, b, n, d, o from t;
create or replace view v1 as
  select a, b, n, d, o from t;
create or replace view v1 as
  select a, b::text, n, d, o from t;
create view v2 as
  select b::varchar as b from t;
create or replace view v2 as
  select (b collate "C")::varchar as b from t;
create or replace view v2 as
  select a::varchar as b from t;
create view v3 as
  select n from t;
create or replace view v3 as
  select n collate "C" from t;
create or replace view v3 as
  select n collate "default" from t;
create view v4 as
  select d::text as x from t;
create or replace view v4 as
  select 'x'::text as x;
create view v5 as
  select a || b as x from t;
create or replace view v5 as
  select b as x from t;
create view v6 as
  select o from t;
alter collation s.c1 rename to c2;
create or replace view v6 as
  select o collate s.c2 from t;
create view v7 as
  select 1::text as x;
create or replace view v7 as
  select a as x from t;
alter table t add column z text collate "POSIX";
create view v8 as
  select z from t;
create or replace view v8 as
  select a as z from t;
"#), @r#"
    error: cannot change collation of view column `b` from `C` to `default`
       ╭▸ 
    25 │   select a::varchar as b from t;
       ╰╴                       ━
    error: cannot change collation of view column `n` from `C` to `default`
       ╭▸ 
    31 │   select n collate "default" from t;
       ╰╴         ━
    error: cannot change collation of view column `x` from `C` to `default`
       ╭▸ 
    35 │   select 'x'::text as x;
       ╰╴                      ━
    error: cannot change collation of view column `z` from `POSIX` to `default`
       ╭▸ 
    53 │   select a as z from t;
       ╰╴              ━
    "#);
}

#[test]
fn create_or_replace_view_expression_collations() {
    assert_snapshot!(check(r#"
create table t (
  c text collate "C",
  d text,
  n int
);

create view v1 as
  select lower(c) as a from t;
create or replace view v1 as
  select lower('x') as a;

create view v2 as
  select c || 'x' as a, d || c as b, substr(c, 1, n) as f from t;
create or replace view v2 as
  select c as a, c as b, c as f from t;

create view v3 as
  select lower(d) as a, upper(d collate "C") as b from t;
create or replace view v3 as
  select d as a, c as b from t;
"#), @"
    error: cannot change collation of view column `a` from `C` to `default`
       ╭▸ 
    11 │   select lower('x') as a;
       ╰╴                       ━
    ");
}

#[test]
fn create_or_replace_view_rename_qualified() {
    assert_snapshot!(check("
create schema s;
create table t (a int);
create view s.v as select a from t;
create or replace view s.v as select a as x from t;
"), @"
    error: cannot rename view column `a` to `x`
      ╭▸ 
    5 │ create or replace view s.v as select a as x from t;
      │                                           ━
      ╰╴
    help: rename the view column with `alter view ... rename column` first
      ╭╴
    5 + alter view s.v rename column a to x;
      ╰╴
    ");
}

#[test]
fn view_cycle() {
    assert_snapshot!(check("
create view v as
  select 1 as a;
create or replace view v as
  select a from v;
select a from v;
create view v1 as
  select 1 as a;
create view v2 as
  select a from v1;
create or replace view v1 as
  select a from v2;
select a from v1;
drop view v1 cascade;
select a from v2;"), @"
    error: view `v` cannot read from itself
      ╭▸ 
    5 │   select a from v;
      │                 ━
      │
      ╰ help: use `with recursive` or `create recursive view` for a recursive query
    error: view `v1` cannot read from itself
       ╭▸ 
    12 │   select a from v2;
       │                 ━━
       │
       ╰ help: use `with recursive` or `create recursive view` for a recursive query
    error: cannot find relation `v2`
       ╭▸ 
    15 │ select a from v2;
       │               ━━
       ╰╴
    help: a relation with a similar name exists
       ╭╴
    15 - select a from v2;
    15 + select a from v;
       ╰╴
    ");
}

#[test]
fn alter_column_type_used_by_view() {
    assert_snapshot!(check("
create table t (a int, b int);
create view v as select a from t;
alter table t alter column a type text;
alter table t alter column b type bigint;
create view vq as select x.b from t as x where x.b is not null;
alter table t rename column b to bb;
alter table t alter column bb type int;
"), @"
    error: cannot alter type of column `a` because other objects depend on it
      ╭▸ 
    4 │ alter table t alter column a type text;
      │                            ━
      │
      ╰ note: view `v` depends on column `a`
    error: cannot alter type of column `bb` because other objects depend on it
      ╭▸ 
    8 │ alter table t alter column bb type int;
      │                            ━━
      │
      ╰ note: view `vq` depends on column `bb`
    ");
}

#[test]
fn drop_column_used_by_view() {
    assert_snapshot!(check("
create table t (a int, b int, c int);
create view v as select a from t;
alter table t drop column a;
select sum(a) from t;
alter table t drop column c;
create view vs as select * from t;
alter table t drop column b;
begin;
drop view vs;
alter table t drop column b;
rollback;
alter table t drop column b cascade;
select * from vs;
create materialized view mv as select a from t;
drop view v;
alter table t drop column a;
create table u (k int, j int);
create view vu as select u from u;
alter table u drop column j;
"), @"
    error: cannot drop column `t.a` because other objects depend on it
      ╭▸ 
    4 │ alter table t drop column a;
      │                           ━
      │
      ├ note: view `v` depends on column `a`
      ╰ help: use `drop column ... cascade` to drop the dependent objects too
    error: cannot drop column `t.b` because other objects depend on it
      ╭▸ 
    8 │ alter table t drop column b;
      │                           ━
      │
      ├ note: view `vs` depends on column `b`
      ╰ help: use `drop column ... cascade` to drop the dependent objects too
    error: cannot find relation `vs`
       ╭▸ 
    14 │ select * from vs;
       │               ━━
       ╰╴
    help: a relation with a similar name exists
       ╭╴
    14 - select * from vs;
    14 + select * from v;
       ╰╴
    error: cannot drop column `t.a` because other objects depend on it
       ╭▸ 
    17 │ alter table t drop column a;
       │                           ━
       │
       ├ note: view `mv` depends on column `a`
       ╰ help: use `drop column ... cascade` to drop the dependent objects too
    ");
}

#[test]
fn alter_table_on_view() {
    assert_snapshot!(check("
create table t (a int default 1);
create view v as
  select a from t;
alter table v alter a set default 2;
alter table v alter a drop default;
alter table v set (security_barrier = true);
alter table v rename to w;
alter table w rename column a to b;
select b from w;
create sequence q;
alter table q rename to q2;
select last_value from q2;
alter table w add column c int;
alter table w alter b set not null;
"), @"
    error: `w` is not a table or foreign table
       ╭▸ 
    14 │ alter table w add column c int;
       ╰╴            ━
    error: `w` is not a table or foreign table
       ╭▸ 
    15 │ alter table w alter b set not null;
       ╰╴            ━
    ");
}

#[test]
fn view_over_temp_table_is_temp() {
    assert_snapshot!(check("
create temp table w (a int);
create view v as
  select a from w;
create table v (b int);
select a from v;
select b from public.v;
create table w2 (a int);
create view v2 as
  select a from w2;
create table v2 (b int);
"), @"
    error: relation `v2` already exists
       ╭▸ 
    11 │ create table v2 (b int);
       ╰╴             ━━
    ");
}

#[test]
fn drop_column_used_through_column_aliases() {
    assert_snapshot!(check("
create table t (a int, b int, c int);
create view v as select x.a from t as x(a);
alter table t drop column a;
alter table t drop column a cascade;
create view v as select 1;

create view w as select z from t as x(y, z);
alter table t drop column c;
"), @"
    error: cannot drop column `t.a` because other objects depend on it
      ╭▸ 
    4 │ alter table t drop column a;
      │                           ━
      │
      ├ note: view `v` depends on column `a`
      ╰ help: use `drop column ... cascade` to drop the dependent objects too
    error: cannot drop column `t.c` because other objects depend on it
      ╭▸ 
    9 │ alter table t drop column c;
      │                           ━
      │
      ├ note: view `w` depends on column `c`
      ╰ help: use `drop column ... cascade` to drop the dependent objects too
    ");
}

#[test]
fn drop_column_used_by_join_using() {
    assert_snapshot!(check("
create table t (a int);
create table u (a int, b int);
create view v as select count(*) from t join u using (a);
alter table u drop column a;
alter table u alter column a type bigint;
alter table u drop column a cascade;
create view v as select 1;

create table t2 (a int);
create table u2 (a int);
create view v2 as select count(*) from t2 natural join u2;
alter table u2 drop column a cascade;
create view v2 as select 1;
"), @"
    error: cannot drop column `u.a` because other objects depend on it
      ╭▸ 
    5 │ alter table u drop column a;
      │                           ━
      │
      ├ note: view `v` depends on column `a`
      ╰ help: use `drop column ... cascade` to drop the dependent objects too
    error: cannot alter type of column `a` because other objects depend on it
      ╭▸ 
    6 │ alter table u alter column a type bigint;
      │                            ━
      │
      ╰ note: view `v` depends on column `a`
    ");
}

#[test]
fn recursive_view_self_reference() {
    assert_snapshot!(check("
create recursive view nums (n) as
  values (1)
  union all
  select n + 1 from nums where n < 5;
select n from nums;
"), @"no diagnostics");
}

#[test]
fn check_option_not_updatable() {
    assert_snapshot!(check(r#"
create table t (
  a int,
  b int
);
create materialized view mv as
  select a from t;

create view v1 as
  select a from t group by a
  with check option;
create view v2 as
  select distinct a from t
  with check option;
create view v3 as
  select count(*) from t having count(*) > 0
  with check option;
create view v4 as
  select a from t union select b from t
  with check option;
create view v5 as
  with c as (
    select 1
  )
  select a from t
  with check option;
create view v6 as
  select a from t limit 1
  with check option;
create view v7 as
  select count(*) from t
  with check option;
create view v8 as
  select a, row_number() over () from t
  with check option;
create view v9 as
  select a, generate_series(1, 2) from t
  with check option;
create view v10 as
  select t.a from t, t as u
  with check option;
create view v11 as
  select a from mv
  with check option;
create view v12 as
  select a from t tablesample system (1)
  with check option;
create view v13 as
  select 1 as x from t
  with check option;
create view v14 as
  values (1)
  with check option;
create view v15 as
  select 1
  with check option;
create view v16 as
  select a from (select a from t) s
  with check option;

create view ok1 as
  select a, b + 1 as c from t
  with local check option;
create view ok2 as
  select * from t where a > 0
  with cascaded check option;
create view ok3 as
  select a from t order by a
  with check option;
"#), @"
    error: `with check option` is only supported on automatically updatable views
       ╭▸ 
    11 │   with check option;
       │   ━━━━━━━━━━━━━━━━━
       │
       ╰ note: views containing `group by` are not automatically updatable
    error: `with check option` is only supported on automatically updatable views
       ╭▸ 
    14 │   with check option;
       │   ━━━━━━━━━━━━━━━━━
       │
       ╰ note: views containing `distinct` are not automatically updatable
    error: `with check option` is only supported on automatically updatable views
       ╭▸ 
    17 │   with check option;
       │   ━━━━━━━━━━━━━━━━━
       │
       ╰ note: views containing `having` are not automatically updatable
    error: `with check option` is only supported on automatically updatable views
       ╭▸ 
    20 │   with check option;
       │   ━━━━━━━━━━━━━━━━━
       │
       ╰ note: views containing `union`, `intersect`, or `except` are not automatically updatable
    error: `with check option` is only supported on automatically updatable views
       ╭▸ 
    26 │   with check option;
       │   ━━━━━━━━━━━━━━━━━
       │
       ╰ note: views containing `with` are not automatically updatable
    error: `with check option` is only supported on automatically updatable views
       ╭▸ 
    29 │   with check option;
       │   ━━━━━━━━━━━━━━━━━
       │
       ╰ note: views containing `limit` or `offset` are not automatically updatable
    error: `with check option` is only supported on automatically updatable views
       ╭▸ 
    32 │   with check option;
       │   ━━━━━━━━━━━━━━━━━
       │
       ╰ note: views that return aggregate functions are not automatically updatable
    error: `with check option` is only supported on automatically updatable views
       ╭▸ 
    35 │   with check option;
       │   ━━━━━━━━━━━━━━━━━
       │
       ╰ note: views that return window functions are not automatically updatable
    error: `with check option` is only supported on automatically updatable views
       ╭▸ 
    38 │   with check option;
       │   ━━━━━━━━━━━━━━━━━
       │
       ╰ note: views that return set-returning functions are not automatically updatable
    error: `with check option` is only supported on automatically updatable views
       ╭▸ 
    41 │   with check option;
       │   ━━━━━━━━━━━━━━━━━
       │
       ╰ note: views that do not select from a single table or view are not automatically updatable
    error: `with check option` is only supported on automatically updatable views
       ╭▸ 
    44 │   with check option;
       │   ━━━━━━━━━━━━━━━━━
       │
       ╰ note: views that do not select from a single table or view are not automatically updatable
    error: `with check option` is only supported on automatically updatable views
       ╭▸ 
    47 │   with check option;
       │   ━━━━━━━━━━━━━━━━━
       │
       ╰ note: views containing `tablesample` are not automatically updatable
    error: `with check option` is only supported on automatically updatable views
       ╭▸ 
    50 │   with check option;
       │   ━━━━━━━━━━━━━━━━━
       │
       ╰ note: views that have no updatable columns are not automatically updatable
    error: `with check option` is only supported on automatically updatable views
       ╭▸ 
    53 │   with check option;
       │   ━━━━━━━━━━━━━━━━━
       │
       ╰ note: views that do not select from a single table or view are not automatically updatable
    error: `with check option` is only supported on automatically updatable views
       ╭▸ 
    56 │   with check option;
       │   ━━━━━━━━━━━━━━━━━
       │
       ╰ note: views that do not select from a single table or view are not automatically updatable
    error: `with check option` is only supported on automatically updatable views
       ╭▸ 
    59 │   with check option;
       │   ━━━━━━━━━━━━━━━━━
       │
       ╰ note: views that do not select from a single table or view are not automatically updatable
    ");
}

#[test]
fn view_update_types() {
    assert_snapshot!(check("
create table t (
  a int,
  b text
);
create view v as
  select * from t;

update v set a = b;
update v set a = 'x';
merge into v
using t on true
when matched then
  update set a = t.b;
merge into v
using t on true
when not matched then
  insert values (t.b, t.b);
insert into v values ('x', 'y');

update v set a = 1;
"), @"
    error: mismatched types for column `a`
      ╭▸ 
    9 │ update v set a = b;
      │                  ━
      │
      ╰ note: expected `int4`, found `text`
    help: cast the expression to the column's type
      ╭╴
    9 │ update v set a = b::int4;
      ╰╴                  ++++++
    error: invalid input value `x` for type `int4`
       ╭▸ 
    10 │ update v set a = 'x';
       ╰╴                 ━━━
    error: mismatched types for column `a`
       ╭▸ 
    14 │   update set a = t.b;
       │                  ━━━
       │
       ╰ note: expected `int4`, found `text`
    help: cast the expression to the column's type
       ╭╴
    14 │   update set a = t.b::int4;
       ╰╴                    ++++++
    error: mismatched types for column `a`
       ╭▸ 
    18 │   insert values (t.b, t.b);
       │                  ━━━
       │
       ╰ note: expected `int4`, found `text`
    help: cast the expression to the column's type
       ╭╴
    18 │   insert values (t.b::int4, t.b);
       ╰╴                    ++++++
    error: invalid input value `x` for type `int4`
       ╭▸ 
    19 │ insert into v values ('x', 'y');
       ╰╴                      ━━━
    ");
}

#[test]
fn view_row_type_after_replace() {
    assert_snapshot!(check("
create view v as
  select 1 as a;
create table t (x v);
create or replace view v as
  select 1 as a, 2 as b;
insert into t values (row(1, 2));
select (x).b + 1 from t;
"), @"no diagnostics");
}

#[test]
fn stored_regrole_constant() {
    assert_snapshot!(check("
create view v as
  select 'pg_monitor'::regrole as r;
create view w as
  select regrole 'pg_monitor' as r;
create materialized view m as
  select 'pg_monitor'::pg_catalog.regrole as r;
create table x (r regrole default 'pg_monitor'::regrole);
create table y (r regrole check (r <> 'pg_monitor'::regrole));
create function f() returns regrole
  language sql
  return 'pg_monitor'::regrole;
create domain d as regrole;
create view u as
  select 'pg_monitor'::d as r;

create view z as
  select 'pg_monitor'::text::regrole as r;
select 'pg_monitor'::regrole;
"), @"
    error: `regrole` constants cannot be stored
      ╭▸ 
    3 │   select 'pg_monitor'::regrole as r;
      │          ━━━━━━━━━━━━━━━━━━━━━
      │
      ├ note: roles are shared between databases, so stored expressions cannot depend on them
      ╰ help: cast a `text` value to `regrole` instead
    error: `regrole` constants cannot be stored
      ╭▸ 
    5 │   select regrole 'pg_monitor' as r;
      │          ━━━━━━━━━━━━━━━━━━━━
      │
      ├ note: roles are shared between databases, so stored expressions cannot depend on them
      ╰ help: cast a `text` value to `regrole` instead
    error: `regrole` constants cannot be stored
      ╭▸ 
    7 │   select 'pg_monitor'::pg_catalog.regrole as r;
      │          ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ├ note: roles are shared between databases, so stored expressions cannot depend on them
      ╰ help: cast a `text` value to `regrole` instead
    error: `regrole` constants cannot be stored
      ╭▸ 
    8 │ create table x (r regrole default 'pg_monitor'::regrole);
      │                                   ━━━━━━━━━━━━━━━━━━━━━
      │
      ├ note: roles are shared between databases, so stored expressions cannot depend on them
      ╰ help: cast a `text` value to `regrole` instead
    error: `regrole` constants cannot be stored
      ╭▸ 
    9 │ create table y (r regrole check (r <> 'pg_monitor'::regrole));
      │                                       ━━━━━━━━━━━━━━━━━━━━━
      │
      ├ note: roles are shared between databases, so stored expressions cannot depend on them
      ╰ help: cast a `text` value to `regrole` instead
    error: `regrole` constants cannot be stored
       ╭▸ 
    12 │   return 'pg_monitor'::regrole;
       │          ━━━━━━━━━━━━━━━━━━━━━
       │
       ├ note: roles are shared between databases, so stored expressions cannot depend on them
       ╰ help: cast a `text` value to `regrole` instead
    error: `regrole` constants cannot be stored
       ╭▸ 
    15 │   select 'pg_monitor'::d as r;
       │          ━━━━━━━━━━━━━━━
       │
       ├ note: roles are shared between databases, so stored expressions cannot depend on them
       ╰ help: cast a `text` value to `regrole` instead
    ");
}

#[test]
fn stored_regdatabase_constant() {
    assert_snapshot!(check("
create view v as
  select 'postgres'::regdatabase as d;
create table x (d regdatabase default 'postgres'::regdatabase);
create domain dd as regdatabase;
create view w as
  select 'postgres'::dd as d;

create view z as
  select 'postgres'::text::regdatabase as d;
select 'postgres'::regdatabase;
"), @"
    error: `regdatabase` constants cannot be stored
      ╭▸ 
    3 │   select 'postgres'::regdatabase as d;
      │          ━━━━━━━━━━━━━━━━━━━━━━━
      │
      ├ note: databases are shared across the cluster, so stored expressions cannot depend on them
      ╰ help: cast a `text` value to `regdatabase` instead
    error: `regdatabase` constants cannot be stored
      ╭▸ 
    4 │ create table x (d regdatabase default 'postgres'::regdatabase);
      │                                       ━━━━━━━━━━━━━━━━━━━━━━━
      │
      ├ note: databases are shared across the cluster, so stored expressions cannot depend on them
      ╰ help: cast a `text` value to `regdatabase` instead
    error: `regdatabase` constants cannot be stored
      ╭▸ 
    7 │   select 'postgres'::dd as d;
      │          ━━━━━━━━━━━━━━
      │
      ├ note: databases are shared across the cluster, so stored expressions cannot depend on them
      ╰ help: cast a `text` value to `regdatabase` instead
    ");
}

#[test]
fn materialized_view_temporary_objects() {
    assert_snapshot!(check("
create temp table t (a int);
create materialized view m as
  select * from t;

create table u (a int);
create materialized view n as
  select * from u;
"), @"
    error: materialized views cannot use temporary tables
      ╭▸ 
    4 │   select * from t;
      ╰╴  ━━━━━━━━━━━━━━━
    ");
}

#[test]
fn unpopulated_materialized_view_read() {
    assert_snapshot!(check("
create materialized view m as
  select 1 as a
  with no data;
select * from m;
begin;
refresh materialized view m;
rollback;
select * from m;

create view v as
  select * from m;
explain
  select * from m;
refresh materialized view m;
select * from m;
refresh materialized view m with no data;
create materialized view n as
  select 1 as a;
select * from n;
"), @"
    error: materialized view `m` has not been populated
      ╭▸ 
    5 │ select * from m;
      │               ━
      │
      ╰ help: run `refresh materialized view` first
    error: materialized view `m` has not been populated
      ╭▸ 
    9 │ select * from m;
      │               ━
      │
      ╰ help: run `refresh materialized view` first
    ");
}

#[test]
fn materialized_view_unsupported_alter_actions() {
    assert_snapshot!(check("
create materialized view m as select 1 a;

alter materialized view m alter column a type int8;
alter materialized view m alter column a set default 1;
alter materialized view m alter column a set not null;

alter materialized view m alter column a set statistics 100;
alter materialized view m alter column a set storage plain;
alter materialized view m set (fillfactor = 50), set without cluster;
"), @"
    error: materialized views do not support `alter column ... type`
      ╭▸ 
    4 │ alter materialized view m alter column a type int8;
      ╰╴                          ━━━━━━━━━━━━━━━━━━━━━━━━
    error: materialized views do not support `alter column ... set default`
      ╭▸ 
    5 │ alter materialized view m alter column a set default 1;
      ╰╴                          ━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: materialized views do not support `alter column ... set not null`
      ╭▸ 
    6 │ alter materialized view m alter column a set not null;
      ╰╴                          ━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn duplicate_output_columns() {
    assert_snapshot!(check("
create view v1 as select 1 a, 2 a;
create materialized view m as select 1 a, 2 a;
create table t as select 1 a, 2 a;
create view v2 (b, b) as select 1, 2;
create view v3 as select 1, 2;

create view v4 as select 1 a, 2 b;
"), @"
    error: column `a` is specified more than once
      ╭▸ 
    2 │ create view v1 as select 1 a, 2 a;
      │                                 ━
      │
      ╰ help: give each output column a distinct name
    error: column `a` is specified more than once
      ╭▸ 
    3 │ create materialized view m as select 1 a, 2 a;
      │                                             ━
      │
      ╰ help: give each output column a distinct name
    error: column `a` is specified more than once
      ╭▸ 
    4 │ create table t as select 1 a, 2 a;
      │                                 ━
      │
      ╰ help: give each output column a distinct name
    error: column `b` is specified more than once
      ╭▸ 
    5 │ create view v2 (b, b) as select 1, 2;
      │                    ━
      │
      ╰ help: give each output column a distinct name
    error: column `?column?` is specified more than once
      ╭▸ 
    6 │ create view v3 as select 1, 2;
      │                             ━
      │
      ╰ help: give each output column a distinct name
    ");
}

#[test]
fn data_modifying_cte_in_view() {
    assert_snapshot!(check("
create table t (a int);

create view v as with d as (delete from t returning a) select * from d;
create materialized view m as with d as (delete from t returning a) select * from d;

create view w as with d as (select a from t) select * from d;
"), @"
    error: views cannot contain data-modifying `with` queries
      ╭▸ 
    4 │ create view v as with d as (delete from t returning a) select * from d;
      ╰╴                      ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: materialized views cannot contain data-modifying `with` queries
      ╭▸ 
    5 │ create materialized view m as with d as (delete from t returning a) select * from d;
      ╰╴                                   ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn check_option_on_non_updatable_view() {
    assert_snapshot!(check("
create table t (a int);
create view v as select a, count(*) from t group by a;
alter view v set (check_option = local);

create view w with (check_option = cascaded) as select a, count(*) from t group by a;

create view u as select a from t;
alter view u set (check_option = local);
"), @"
    error: `with check option` is only supported on automatically updatable views
      ╭▸ 
    4 │ alter view v set (check_option = local);
      │                   ━━━━━━━━━━━━━━━━━━━━
      │
      ╰ note: views containing `group by` are not automatically updatable
    error: `with check option` is only supported on automatically updatable views
      ╭▸ 
    6 │ create view w with (check_option = cascaded) as select a, count(*) from t group by a;
      │                     ━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ note: views containing `group by` are not automatically updatable
    ");
}

#[test]
fn pseudo_type_output_columns() {
    assert_snapshot!(check("
create view v1 as select row(1, 2);
create view v2 as select null::record;
create table t1 as select row(1, 2) as r;
create materialized view m1 as select row(1, 2) as r;
create function f() returns void language sql as 'select 1';
create table t2 as select f();

create view ok as select 'a' as a, 1 as b;
"), @"
    error: column `row` cannot have pseudo-type `record`
      ╭▸ 
    2 │ create view v1 as select row(1, 2);
      │                          ━━━━━━━━━
      │
      ╰ note: pseudo-types can only be used for function arguments and return types
    error: column `record` cannot have pseudo-type `record`
      ╭▸ 
    3 │ create view v2 as select null::record;
      │                                ━━━━━━
      │
      ╰ note: pseudo-types can only be used for function arguments and return types
    error: column `r` cannot have pseudo-type `record`
      ╭▸ 
    4 │ create table t1 as select row(1, 2) as r;
      │                                        ━
      │
      ╰ note: pseudo-types can only be used for function arguments and return types
    error: column `r` cannot have pseudo-type `record`
      ╭▸ 
    5 │ create materialized view m1 as select row(1, 2) as r;
      │                                                    ━
      │
      ╰ note: pseudo-types can only be used for function arguments and return types
    error: column `f` cannot have pseudo-type `void`
      ╭▸ 
    7 │ create table t2 as select f();
      │                           ━
      │
      ╰ note: pseudo-types can only be used for function arguments and return types
    ");
}
