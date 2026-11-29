use insta::assert_snapshot;

use super::check;

#[test]
fn create_view_columns() {
    assert_snapshot!(check("
create table users (id int, name text);
create view v as select id, name as n from users;
select id, n, name from v;
"), @"
    error: column `name` does not exist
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
    error: column `a` does not exist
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
    error: relation `foo` does not exist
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
    error: column `email` does not exist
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
    error: column `id` does not exist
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
    help: use `drop view` to remove a view
       ╭╴
    10 - drop materialized view v;
    10 + drop view v;
       ╰╴
    error: `m` is not a view
       ╭▸ 
    11 │ drop view m;
       │           ━
       ╰╴
    help: use `drop materialized view` to remove a materialized view
       ╭╴
    11 │ drop materialized view m;
       ╰╴     ++++++++++++
    error: relation `nope` does not exist
       ╭▸ 
    12 │ drop materialized view m, nope;
       ╰╴                          ━━━━
    error: relation `m` does not exist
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
create extension e;
create materialized view v as select 1 a;
alter materialized view v depends on extension e;
alter materialized view v no depends on extension e;
alter materialized view v depends on extension nope;
alter materialized view v rename column a to b;
select a from v;
alter materialized view v rename to w;
select b from v;
"), @"
    error: extension `nope` does not exist
      ╭▸ 
    6 │ alter materialized view v depends on extension nope;
      ╰╴                                               ━━━━
    error: column `a` does not exist
      ╭▸ 
    8 │ select a from v;
      │        ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    8 - select a from v;
    8 + select b from v;
      ╰╴
    error: relation `v` does not exist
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
    error: relation `v` does not exist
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
    error: relation `nope` does not exist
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
    error: relation `v` does not exist
      ╭▸ 
    5 │ select a from v;
      ╰╴              ━
    error: schema `nope` does not exist
      ╭▸ 
    7 │ alter view s.v set schema nope;
      ╰╴                          ━━━━
    error: role `nope` does not exist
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
    error: column `a` does not exist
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
    error: column `nope` does not exist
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
    error: function `nope()` does not exist
      ╭▸ 
    3 │ alter view v alter column a set default nope();
      ╰╴                                        ━━━━
    error: column `nope` does not exist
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
    error: relation `w` does not exist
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
    error: `create view` specifies more column names than columns
      ╭▸ 
    2 │ create view v (a, b) as select 1;
      ╰╴                  ━
    error: too many column names were specified
      ╭▸ 
    3 │ create materialized view m (a, b) as select 1;
      ╰╴                               ━
    error: relation `missing` does not exist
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
      ╰ hint: create a unique index with no `where` clause on one or more columns of the materialized view
    error: cannot refresh materialized view `mv` concurrently
       ╭▸ 
    11 │ refresh materialized view concurrently mv;
       │                                        ━━
       │
       ╰ hint: create a unique index with no `where` clause on one or more columns of the materialized view
    error: cannot refresh materialized view `mv` concurrently
       ╭▸ 
    16 │ refresh materialized view concurrently mv;
       │                                        ━━
       │
       ╰ hint: create a unique index with no `where` clause on one or more columns of the materialized view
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
    error: cannot drop columns from view
      ╭▸ 
    4 │ create or replace view v as select a from t;
      ╰╴                            ━━━━━━━━━━━━━━━
    error: cannot change name of view column `a` to `b`
      ╭▸ 
    5 │ create or replace view v as select b, a from t;
      │                                    ━
      │
      ╰ hint: use `alter view ... rename column ...` to change the name of a view column instead
    error: cannot change name of view column `b` to `c`
      ╭▸ 
    6 │ create or replace view v as select a, b as c from t;
      │                                            ━
      ╰╴
    help: rename the view column with `alter view` first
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
fn create_or_replace_view_rename_qualified() {
    assert_snapshot!(check("
create schema s;
create table t (a int);
create view s.v as select a from t;
create or replace view s.v as select a as x from t;
"), @"
    error: cannot change name of view column `a` to `x`
      ╭▸ 
    5 │ create or replace view s.v as select a as x from t;
      │                                           ━
      ╰╴
    help: rename the view column with `alter view` first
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
    error: relation `v2` does not exist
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
    error: cannot alter type of a column used by a view or rule
      ╭▸ 
    4 │ alter table t alter column a type text;
      │                            ━
      │
      ╰ note: view `v` depends on column `a`
    error: cannot alter type of a column used by a view or rule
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
    error: cannot drop column `a` of table `t` because other objects depend on it
      ╭▸ 
    4 │ alter table t drop column a;
      │                           ━
      │
      ├ note: view `v` depends on column `a`
      ╰ hint: use `drop column ... cascade` to drop the dependent objects too
    error: cannot drop column `b` of table `t` because other objects depend on it
      ╭▸ 
    8 │ alter table t drop column b;
      │                           ━
      │
      ├ note: view `vs` depends on column `b`
      ╰ hint: use `drop column ... cascade` to drop the dependent objects too
    error: relation `vs` does not exist
       ╭▸ 
    14 │ select * from vs;
       │               ━━
       ╰╴
    help: a relation with a similar name exists
       ╭╴
    14 - select * from vs;
    14 + select * from v;
       ╰╴
    error: cannot drop column `a` of table `t` because other objects depend on it
       ╭▸ 
    17 │ alter table t drop column a;
       │                           ━
       │
       ├ note: view `mv` depends on column `a`
       ╰ hint: use `drop column ... cascade` to drop the dependent objects too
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
    error: cannot drop column `a` of table `t` because other objects depend on it
      ╭▸ 
    4 │ alter table t drop column a;
      │                           ━
      │
      ├ note: view `v` depends on column `a`
      ╰ hint: use `drop column ... cascade` to drop the dependent objects too
    error: cannot drop column `c` of table `t` because other objects depend on it
      ╭▸ 
    9 │ alter table t drop column c;
      │                           ━
      │
      ├ note: view `w` depends on column `c`
      ╰ hint: use `drop column ... cascade` to drop the dependent objects too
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
    error: cannot drop column `a` of table `u` because other objects depend on it
      ╭▸ 
    5 │ alter table u drop column a;
      │                           ━
      │
      ├ note: view `v` depends on column `a`
      ╰ hint: use `drop column ... cascade` to drop the dependent objects too
    error: cannot alter type of a column used by a view or rule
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
