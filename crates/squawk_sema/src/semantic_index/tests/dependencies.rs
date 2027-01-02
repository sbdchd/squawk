use insta::assert_snapshot;

use super::check;

#[test]
fn index_dropped_with_table() {
    assert_snapshot!(check("
create table t(a int);
create index idx on t(a);
drop table t;
reindex index idx;
"), @"
    error: cannot find index `idx`
      ╭▸ 
    5 │ reindex index idx;
      ╰╴              ━━━
    ");
}

#[test]
fn constraint_dropped_with_index_backed_index() {
    assert_snapshot!(check("
create table t(a int primary key);
alter table t drop constraint t_pkey;
reindex index t_pkey;
"), @"
    error: cannot find index `t_pkey`
      ╭▸ 
    4 │ reindex index t_pkey;
      ╰╴              ━━━━━━
    ");
}

#[test]
fn drop_extension_drops_members() {
    assert_snapshot!(check("
create extension e;
create table t (a int);
create function f() returns int language sql as 'select 1';
create type ty as enum ('a');
create table u (a int);
alter extension e add table t;
alter extension e add function f();
alter extension e add type ty;
alter extension e add table u;
alter extension e drop table u;
drop extension e;
select * from t;
select f();
select null::ty;
select * from u;
"), @"
    error: cannot find relation `t`
       ╭▸ 
    13 │ select * from t;
       │               ━
       ╰╴
    help: a relation with a similar name exists
       ╭╴
    13 - select * from t;
    13 + select * from u;
       ╰╴
    error: cannot find function `f()`
       ╭▸ 
    14 │ select f();
       ╰╴       ━
    error: cannot find type `ty`
       ╭▸ 
    15 │ select null::ty;
       ╰╴             ━━
    ");
}

#[test]
fn drop_extension_drops_schema_server_publication_members() {
    assert_snapshot!(check("
create extension e;
create schema s;
create table s.t (a int);
create foreign data wrapper w;
create server srv foreign data wrapper w;
create publication p;
alter extension e add schema s;
alter extension e add server srv;
alter extension e add publication p;
drop extension e;
select * from s.t;
drop schema s;
drop server srv;
drop publication p;
"), @"
    error: cannot find schema `s`
       ╭▸ 
    12 │ select * from s.t;
       ╰╴              ━
    error: cannot find relation `t`
       ╭▸ 
    12 │ select * from s.t;
       ╰╴                ━
    error: cannot find schema `s`
       ╭▸ 
    13 │ drop schema s;
       ╰╴            ━
    error: cannot find server `srv`
       ╭▸ 
    14 │ drop server srv;
       ╰╴            ━━━
    error: cannot find publication `p`
       ╭▸ 
    15 │ drop publication p;
       ╰╴                 ━
    ");
}

#[test]
fn drop_extension_drops_transform_member() {
    assert_snapshot!(check("
create language plpython3u;
create function from_int(internal) returns internal language sql return null;
create transform for int language plpython3u (from sql with function from_int(internal));
create extension e;
alter extension e add transform for int language plpython3u;
drop extension e;
drop transform for int language plpython3u;
alter extension nope add transform for int language plpython3u;
"), @"
    error: functions cannot return type `internal`
      ╭▸ 
    3 │ create function from_int(internal) returns internal language sql return null;
      ╰╴                ━━━━━━━━
    error: functions cannot have parameters of type `internal`
      ╭▸ 
    3 │ create function from_int(internal) returns internal language sql return null;
      ╰╴                         ━━━━━━━━
    error: cannot find transform for type `int4` and language `plpython3u`
      ╭▸ 
    8 │ drop transform for int language plpython3u;
      ╰╴                   ━━━
    error: cannot find extension `nope`
      ╭▸ 
    9 │ alter extension nope add transform for int language plpython3u;
      ╰╴                ━━━━
    error: cannot find transform for type `int4` and language `plpython3u`
      ╭▸ 
    9 │ alter extension nope add transform for int language plpython3u;
      ╰╴                         ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn set_schema_moves_owned_sequences() {
    assert_snapshot!(check("
create schema s;
create table t (id serial, b int generated always as identity, c int);
create sequence owned owned by t.c;
alter table t set schema s;
alter sequence s.t_id_seq restart;
alter sequence s.t_b_seq restart;
alter sequence s.owned restart;
alter sequence public.t_id_seq restart;
create schema s2;
create sequence s2.t_id_seq;
alter table s.t set schema s2;
select * from s.t;
"), @"
    error: cannot find relation `t_id_seq`
      ╭▸ 
    9 │ alter sequence public.t_id_seq restart;
      ╰╴                      ━━━━━━━━
    error: relation `t_id_seq` already exists
       ╭▸ 
    12 │ alter table s.t set schema s2;
       ╰╴                           ━━
    ");
}

#[test]
fn identity_sequence_dropped_with_table() {
    assert_snapshot!(check("
create table t (id int generated always as identity (sequence name s));
create sequence owned owned by t.id;
drop table t;
alter sequence t_id_seq restart;
alter sequence s restart;
alter sequence owned restart;
"), @"
    error: cannot find relation `t_id_seq`
      ╭▸ 
    5 │ alter sequence t_id_seq restart;
      ╰╴               ━━━━━━━━
    error: cannot find relation `s`
      ╭▸ 
    6 │ alter sequence s restart;
      ╰╴               ━
    error: cannot find relation `owned`
      ╭▸ 
    7 │ alter sequence owned restart;
      ╰╴               ━━━━━
    ");
}

#[test]
fn drop_function_restrict_with_dependents() {
    assert_snapshot!(check("
create table t (a int);
create function f() returns trigger language plpgsql as 'begin return new; end';
create trigger tr before insert on t for each row execute function f();
drop function f();
drop function f() restrict;
drop trigger tr on t;
"), @"
    error: cannot drop function `f` because other objects depend on it
      ╭▸ 
    5 │ drop function f();
      │               ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    5 │ drop function f() cascade;
      ╰╴                  +++++++
    error: cannot drop function `f` because other objects depend on it
      ╭▸ 
    6 │ drop function f() restrict;
      │               ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    6 - drop function f() restrict;
    6 + drop function f() cascade;
      ╰╴
    ");
}

#[test]
fn drop_function_cascade_trigger() {
    assert_snapshot!(check("
create table t (a int);
create function f() returns trigger language plpgsql as 'begin return new; end';
create trigger tr before insert on t for each row execute function f();
drop function f() cascade;
drop trigger tr on t;
"), @"
    error: cannot find trigger `tr`
      ╭▸ 
    6 │ drop trigger tr on t;
      ╰╴             ━━
    ");
}

#[test]
fn drop_function_cascade_view_and_function() {
    assert_snapshot!(check("
create function f() returns int language sql return 1;
create function g() returns int language sql begin atomic select f(); end;
create function h() returns int language sql return g();
create function k() returns int language sql as 'select f()';
create view v as select f() a;
create view w as select 1 a;
drop function f cascade;
select g();
select h();
select k();
select * from v;
select * from w;
"), @"
    error: cannot find function `g()`
      ╭▸ 
    9 │ select g();
      │        ━
      ╰╴
    help: a function with a similar name exists
      ╭╴
    9 - select g();
    9 + select k();
      ╰╴
    error: cannot find function `h()`
       ╭▸ 
    10 │ select h();
       │        ━
       ╰╴
    help: a function with a similar name exists
       ╭╴
    10 - select h();
    10 + select k();
       ╰╴
    error: cannot find relation `v`
       ╭▸ 
    12 │ select * from v;
       │               ━
       ╰╴
    help: a relation with a similar name exists
       ╭╴
    12 - select * from v;
    12 + select * from w;
       ╰╴
    ");
}

#[test]
fn drop_function_cascade_rollback() {
    assert_snapshot!(check("
create function f() returns int language sql return 1;
create view v as select f() a;
begin;
drop function f cascade;
rollback;
select f(), a from v;
"), @"no diagnostics");
}

#[test]
fn drop_function_cascade_follows_renames() {
    assert_snapshot!(check("
create table t (a int);
create function f() returns trigger language plpgsql as 'begin return new; end';
create trigger tr before insert on t for each row execute function f();
alter trigger tr on t rename to tr2;
alter function f() rename to g;
drop function g;
drop function g cascade;
drop trigger tr2 on t;
"), @"
    error: cannot drop function `g` because other objects depend on it
      ╭▸ 
    7 │ drop function g;
      │               ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    7 │ drop function g cascade;
      ╰╴                +++++++
    error: cannot find trigger `tr2`
      ╭▸ 
    9 │ drop trigger tr2 on t;
      ╰╴             ━━━
    ");
}

#[test]
fn drop_function_cascade_after_replace() {
    assert_snapshot!(check("
create function f() returns int language sql return 1;
create function g() returns int language sql return f();
create or replace function f() returns int language sql return 2;
drop function f;
create or replace function g() returns int language sql return 3;
drop function f;
select g();
"), @"
    error: cannot drop function `f` because other objects depend on it
      ╭▸ 
    5 │ drop function f;
      │               ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    5 │ drop function f cascade;
      ╰╴                +++++++
    ");
}

#[test]
fn drop_function_cascade_other_objects() {
    assert_snapshot!(check("
create table t (a int check (f(a) > 0));
create function f(int) returns int language sql immutable return 1;
create table u (a int, constraint c check (f(a) > 0));
create index i on u (f(a));
create policy p on u using (f(a) > 0);
create function eq(int, int) returns bool language sql return true;
create operator === (leftarg = int, rightarg = int, function = eq);
create function to_text(int) returns text language sql return 'x';
create domain d as int;
create cast (d as text) with function to_text(int);
drop function to_text;
drop function f(int) cascade;
drop function eq cascade;
drop function to_text cascade;
alter table u drop constraint c;
drop index i;
drop policy p on u;
drop operator === (int, int);
"), @"
    error: cannot find function `f(int4)`
      ╭▸ 
    2 │ create table t (a int check (f(a) > 0));
      ╰╴                             ━
    error: cannot drop function `to_text` because other objects depend on it
       ╭▸ 
    12 │ drop function to_text;
       │               ━━━━━━━
       ╰╴
    help: use `cascade` to drop the dependent objects too
       ╭╴
    12 │ drop function to_text cascade;
       ╰╴                      +++++++
    error: cannot find constraint `c`
       ╭▸ 
    16 │ alter table u drop constraint c;
       ╰╴                              ━
    error: cannot find index `i`
       ╭▸ 
    17 │ drop index i;
       ╰╴           ━
    error: cannot find policy `p`
       ╭▸ 
    18 │ drop policy p on u;
       ╰╴            ━
    error: cannot find operator `int4 === int4`
       ╭▸ 
    19 │ drop operator === (int, int);
       ╰╴              ━━━
    ");
}

#[test]
fn drop_function_cascade_column_default() {
    assert_snapshot!(check("
create function f() returns int language sql return 1;
create table t (a int default f(), b int);
alter table t alter column b set default f();
drop function f;
drop function f cascade;
select a, b from t;
"), @"
    error: cannot drop function `f` because other objects depend on it
      ╭▸ 
    5 │ drop function f;
      │               ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    5 │ drop function f cascade;
      ╰╴                +++++++
    ");
}

#[test]
fn drop_function_cascade_generated_column() {
    assert_snapshot!(check("
create function f(int) returns int language sql immutable return $1;
create table t (a int, b int generated always as (f(a)) stored, c int);
alter table t add column d int generated always as (f(c)) stored;
drop function f;
drop function f cascade;
select a, c from t;
select b from t;
select d from t;
"), @"
    error: cannot drop function `f` because other objects depend on it
      ╭▸ 
    5 │ drop function f;
      │               ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    5 │ drop function f cascade;
      ╰╴                +++++++
    error: cannot find column `b`
      ╭▸ 
    8 │ select b from t;
      │        ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    8 - select b from t;
    8 + select a from t;
      ╰╴
    error: cannot find column `d`
      ╭▸ 
    9 │ select d from t;
      │        ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    9 - select d from t;
    9 + select a from t;
      ╰╴
    ");
}

#[test]
fn drop_function_column_default_removed() {
    assert_snapshot!(check("
create function f() returns int language sql return 1;
create function g(int) returns int language sql immutable return $1;
create table t (a int default f(), b int generated always as (g(a)) stored);
create table u (a int default f());
create table w (a int default f());
create view v as select 1 a;
alter view v alter column a set default f();
alter table t alter column a drop default;
alter table t alter column b drop expression;
alter table u alter column a set default 1;
alter table w drop column a;
alter view v alter column a drop default;
drop function f;
drop function g;
select a, b from t;
"), @"no diagnostics");
}

#[test]
fn drop_function_cascade_column_default_follows_renames() {
    assert_snapshot!(check("
create function f(int) returns int language sql immutable return $1;
create table t (a int, b int generated always as (f(a)) stored);
alter table t rename column b to c;
alter table t rename to u;
drop function f;
drop function f cascade;
select a from u;
select c from u;
"), @"
    error: cannot drop function `f` because other objects depend on it
      ╭▸ 
    6 │ drop function f;
      │               ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    6 │ drop function f cascade;
      ╰╴                +++++++
    error: cannot find column `c`
      ╭▸ 
    9 │ select c from u;
      │        ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    9 - select c from u;
    9 + select a from u;
      ╰╴
    ");
}

#[test]
fn drop_function_cascade_generated_column_rollback() {
    assert_snapshot!(check("
create function f(int) returns int language sql immutable return $1;
create table t (a int, b int generated always as (f(a)) stored);
begin;
drop function f cascade;
rollback;
select b from t;
drop function f;
"), @"
    error: cannot drop function `f` because other objects depend on it
      ╭▸ 
    8 │ drop function f;
      │               ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    8 │ drop function f cascade;
      ╰╴                +++++++
    ");
}

#[test]
fn drop_function_after_dropping_table_with_default() {
    assert_snapshot!(check("
create function f() returns int language sql return 1;
create table t (a int default f());
drop table t;
drop function f;
"), @"no diagnostics");
}

#[test]
fn drop_table_restrict_with_dependent_views() {
    assert_snapshot!(check("
create table t (a int);
create view v as select a from t;
create view w as select a from v;
create materialized view m as select a from t;
drop table t;
drop table t restrict;
drop view v;
drop view v, w;
drop materialized view m;
drop table t;
"), @"
    error: cannot drop table `t` because other objects depend on it
      ╭▸ 
    6 │ drop table t;
      │            ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    6 │ drop table t cascade;
      ╰╴             +++++++
    error: cannot drop table `t` because other objects depend on it
      ╭▸ 
    7 │ drop table t restrict;
      │            ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    7 - drop table t restrict;
    7 + drop table t cascade;
      ╰╴
    error: cannot drop view `v` because other objects depend on it
      ╭▸ 
    8 │ drop view v;
      │           ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    8 │ drop view v cascade;
      ╰╴            +++++++
    ");
}

#[test]
fn drop_tables_referencing_each_other() {
    assert_snapshot!(check("
create table t (a int primary key);
create table u (a int references t);
drop table t, u;
create table n (a int primary key, parent int references n);
drop table n;
"), @"no diagnostics");
}

#[test]
fn drop_table_cascade_views() {
    assert_snapshot!(check("
create table t (a int);
create table u (a int);
create view v as select a from t;
create view w as select a from v;
create view x as select a from u;
drop table t cascade;
select * from v;
select * from w;
select * from x;
"), @"
    error: cannot find relation `v`
      ╭▸ 
    8 │ select * from v;
      │               ━
      ╰╴
    help: a relation with a similar name exists
      ╭╴
    8 - select * from v;
    8 + select * from x;
      ╰╴
    error: cannot find relation `w`
      ╭▸ 
    9 │ select * from w;
      │               ━
      ╰╴
    help: a relation with a similar name exists
      ╭╴
    9 - select * from w;
    9 + select * from x;
      ╰╴
    ");
}

#[test]
fn drop_table_drops_owned_objects() {
    assert_snapshot!(check("
create table t (a int, b int);
create function f() returns trigger language plpgsql as 'begin return new; end';
create function g(int) returns int language sql immutable return $1;
create trigger tr before insert on t for each row execute function f();
create index i on t (g(a));
create policy p on t using (g(a) > 0);
create sequence seq owned by t.a;
create statistics st on a, b from t;
drop table t;
drop function f;
drop function g;
drop index i;
drop sequence seq;
drop statistics st;
"), @"
    error: cannot find index `i`
       ╭▸ 
    13 │ drop index i;
       ╰╴           ━
    error: cannot find relation `seq`
       ╭▸ 
    14 │ drop sequence seq;
       ╰╴              ━━━
    error: cannot find statistics object `st`
       ╭▸ 
    15 │ drop statistics st;
       ╰╴                ━━
    ");
}

#[test]
fn drop_table_with_foreign_key() {
    assert_snapshot!(check("
create table t (a int primary key);
create table u (a int, constraint fk foreign key (a) references t);
drop table t;
drop table t cascade;
select a from u;
alter table u drop constraint fk;
"), @"
    error: cannot drop table `t` because other objects depend on it
      ╭▸ 
    4 │ drop table t;
      │            ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    4 │ drop table t cascade;
      ╰╴             +++++++
    error: cannot find constraint `fk`
      ╭▸ 
    7 │ alter table u drop constraint fk;
      ╰╴                              ━━
    ");
}

#[test]
fn drop_table_with_dependent_function() {
    assert_snapshot!(check("
create table t (a int);
create function f() returns setof t language sql begin atomic select * from t; end;
drop table t;
drop table t cascade;
select f();
"), @"
    error: cannot drop table `t` because other objects depend on it
      ╭▸ 
    4 │ drop table t;
      │            ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    4 │ drop table t cascade;
      ╰╴             +++++++
    error: cannot find function `f()`
      ╭▸ 
    6 │ select f();
      ╰╴       ━
    ");
}

#[test]
fn drop_view_after_replace() {
    assert_snapshot!(check("
create function f() returns int language sql return 1;
create view v as select f() a;
create view w as select a from v;
create or replace view v as select 1 a, 2 b;
drop function f;
drop view v;
drop view v cascade;
select * from w;
"), @"
    error: cannot drop function `f` because other objects depend on it
      ╭▸ 
    6 │ drop function f;
      │               ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    6 │ drop function f cascade;
      ╰╴                +++++++
    error: cannot drop view `v` because other objects depend on it
      ╭▸ 
    7 │ drop view v;
      │           ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    7 │ drop view v cascade;
      ╰╴            +++++++
    error: cannot find relation `w`
      ╭▸ 
    9 │ select * from w;
      ╰╴              ━
    ");
}

#[test]
fn drop_table_cascade_rollback() {
    assert_snapshot!(check("
create table t (a int);
create view v as select a from t;
begin;
drop table t cascade;
rollback;
select a from v;
drop table t;
"), @"
    error: cannot drop table `t` because other objects depend on it
      ╭▸ 
    8 │ drop table t;
      │            ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    8 │ drop table t cascade;
      ╰╴             +++++++
    ");
}

#[test]
fn drop_function_cascade_through_view() {
    assert_snapshot!(check("
create function f() returns int language sql return 1;
create view v as select f() a;
create view w as select a from v;
drop function f cascade;
select * from w;
"), @"
    error: cannot find relation `w`
      ╭▸ 
    6 │ select * from w;
      ╰╴              ━
    ");
}

#[test]
fn drop_schema_with_extension() {
    assert_snapshot!(check("
create schema s;
create extension hstore with schema s;
drop schema s;
drop schema s cascade;
drop extension hstore;
create extension pg_trgm;
begin;
drop schema public cascade;
rollback;
drop extension pg_trgm;
"), @"
    error: cannot drop schema `s` because other objects depend on it
      ╭▸ 
    4 │ drop schema s;
      │             ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    4 │ drop schema s cascade;
      ╰╴              +++++++
    error: cannot find extension `hstore`
      ╭▸ 
    6 │ drop extension hstore;
      ╰╴               ━━━━━━
    ");
}

#[test]
fn drop_schema_after_moving_extension() {
    assert_snapshot!(check("
create schema s2;
create schema s3;
create extension citext with schema s2;
alter extension citext set schema s3;
drop schema s2;
drop schema s3;
alter schema s3 rename to s4;
drop schema s4 cascade;
drop extension citext;
"), @"
    error: cannot drop schema `s3` because other objects depend on it
      ╭▸ 
    7 │ drop schema s3;
      │             ━━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    7 │ drop schema s3 cascade;
      ╰╴               +++++++
    error: cannot find extension `citext`
       ╭▸ 
    10 │ drop extension citext;
       ╰╴               ━━━━━━
    ");
}

#[test]
fn drop_schema_cascade_drops_dependent_views() {
    assert_snapshot!(check("
create schema s;
create table s.t (a int);
create view v as select a from s.t;
drop schema s cascade;
select * from v;
"), @"
    error: cannot find relation `v`
      ╭▸ 
    6 │ select * from v;
      ╰╴              ━
    ");
}

#[test]
fn drop_type_cascade_drops_columns() {
    assert_snapshot!(check("
create type mood as enum ('sad');
create type c as (x int, m mood);
create table t (a int, m mood, ms mood[]);
create table u (v c);
drop type mood;
drop type mood cascade;
select a from t;
select m from t;
select ms from t;
select (v).x from u;
select (v).m from u;
"), @"
    error: cannot drop type `mood` because other objects depend on it
      ╭▸ 
    6 │ drop type mood;
      │           ━━━━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    6 │ drop type mood cascade;
      ╰╴               +++++++
    error: cannot find column `m`
      ╭▸ 
    9 │ select m from t;
      │        ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    9 - select m from t;
    9 + select a from t;
      ╰╴
    error: cannot find column `ms`
       ╭▸ 
    10 │ select ms from t;
       ╰╴       ━━
    error: cannot find column `m`
       ╭▸ 
    12 │ select (v).m from u;
       ╰╴           ━
    ");
}

#[test]
fn drop_type_cascade_drops_dependent_objects() {
    assert_snapshot!(check("
create type mood as enum ('sad');
create function f(mood) returns int language sql return 1;
create domain d as mood;
create table t (a d, b int);
create function to_text(mood) returns text language sql return 'x';
create cast (mood as text) with function to_text(mood);
create type r as range (subtype = mood);
drop type mood;
drop type mood cascade;
select f(null);
select a from t;
select b from t;
select null::d;
select null::r;
select null::rmultirange;
select to_text(null);
"), @"
    error: cannot drop type `mood` because other objects depend on it
      ╭▸ 
    9 │ drop type mood;
      │           ━━━━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    9 │ drop type mood cascade;
      ╰╴               +++++++
    error: cannot find function `f(unknown)`
       ╭▸ 
    11 │ select f(null);
       ╰╴       ━
    error: cannot find column `a`
       ╭▸ 
    12 │ select a from t;
       │        ━
       ╰╴
    help: a column with a similar name exists
       ╭╴
    12 - select a from t;
    12 + select b from t;
       ╰╴
    error: cannot find type `d`
       ╭▸ 
    14 │ select null::d;
       │              ━
       ╰╴
    help: a type with a similar name exists
       ╭╴
    14 - select null::d;
    14 + select null::t;
       ╰╴
    error: cannot find type `r`
       ╭▸ 
    15 │ select null::r;
       │              ━
       ╰╴
    help: a type with a similar name exists
       ╭╴
    15 - select null::r;
    15 + select null::t;
       ╰╴
    error: cannot find type `rmultirange`
       ╭▸ 
    16 │ select null::rmultirange;
       │              ━━━━━━━━━━━
       ╰╴
    help: a type with a similar name exists
       ╭╴
    16 - select null::rmultirange;
    16 + select null::tsmultirange;
       ╰╴
    error: cannot find function `to_text(unknown)`
       ╭▸ 
    17 │ select to_text(null);
       │        ━━━━━━━
       ╰╴
    help: a function with a similar name exists
       ╭╴
    17 - select to_text(null);
    17 + select to_hex(null);
       ╰╴
    ");
}

#[test]
fn drop_domain_restrict() {
    assert_snapshot!(check("
create domain pos as int check (value > 0);
drop domain pos;
create domain pos2 as int;
create domain pos3 as pos2;
create table t (a pos2, b int);
drop domain pos2;
drop domain pos3;
drop domain pos2 cascade;
select a from t;
select b from t;
select null::pos3;
"), @"
    error: cannot drop type `pos2` because other objects depend on it
      ╭▸ 
    7 │ drop domain pos2;
      │             ━━━━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    7 │ drop domain pos2 cascade;
      ╰╴                 +++++++
    error: cannot find column `a`
       ╭▸ 
    10 │ select a from t;
       │        ━
       ╰╴
    help: a column with a similar name exists
       ╭╴
    10 - select a from t;
    10 + select b from t;
       ╰╴
    error: cannot find type `pos3`
       ╭▸ 
    12 │ select null::pos3;
       ╰╴             ━━━━
    ");
}

#[test]
fn drop_table_cascade_drops_rowtype_columns() {
    assert_snapshot!(check("
create table t (a int);
create table u (x t, xs t[], y int);
create type c as (z t, w int);
create table v (c c);
drop table t;
drop table t cascade;
select y from u;
select x from u;
select xs from u;
select (c).w from v;
select (c).z from v;
"), @"
    error: cannot drop table `t` because other objects depend on it
      ╭▸ 
    6 │ drop table t;
      │            ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    6 │ drop table t cascade;
      ╰╴             +++++++
    error: cannot find column `x`
      ╭▸ 
    9 │ select x from u;
      │        ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    9 - select x from u;
    9 + select y from u;
      ╰╴
    error: cannot find column `xs`
       ╭▸ 
    10 │ select xs from u;
       ╰╴       ━━
    error: cannot find column `z`
       ╭▸ 
    12 │ select (c).z from v;
       ╰╴           ━
    ");
}

#[test]
fn drop_type_cascade_rollback() {
    assert_snapshot!(check("
create type mood as enum ('sad');
create table t (m mood);
begin;
drop type mood cascade;
rollback;
select m from t;
drop type mood;
"), @"
    error: cannot drop type `mood` because other objects depend on it
      ╭▸ 
    8 │ drop type mood;
      │           ━━━━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    8 │ drop type mood cascade;
      ╰╴               +++++++
    ");
}

#[test]
fn drop_type_with_io_functions() {
    assert_snapshot!(check("
create type t;
create function t_in(cstring) returns t language c as 'x';
create function t_out(t) returns cstring language c as 'x';
create type t (input = t_in, output = t_out);
create table u (a t, b int);
drop type t;
drop function t_in;
drop function t_in cascade;
select null::t;
select b from u;
select a from u;
select t_out(null);
"), @"
    error: cannot drop type `t` because other objects depend on it
      ╭▸ 
    7 │ drop type t;
      │           ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    7 │ drop type t cascade;
      ╰╴            +++++++
    error: cannot drop function `t_in` because other objects depend on it
      ╭▸ 
    8 │ drop function t_in;
      │               ━━━━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    8 │ drop function t_in cascade;
      ╰╴                   +++++++
    error: cannot find type `t`
       ╭▸ 
    10 │ select null::t;
       │              ━
       ╰╴
    help: a type with a similar name exists
       ╭╴
    10 - select null::t;
    10 + select null::u;
       ╰╴
    error: cannot find column `a`
       ╭▸ 
    12 │ select a from u;
       │        ━
       ╰╴
    help: a column with a similar name exists
       ╭╴
    12 - select a from u;
    12 + select b from u;
       ╰╴
    error: cannot find function `t_out(unknown)`
       ╭▸ 
    13 │ select t_out(null);
       ╰╴       ━━━━━
    ");
}

#[test]
fn drop_type_cascade_views_and_altered_columns() {
    assert_snapshot!(check("
create type mood as enum ('sad');
create view v as select null::mood m;
create table t (a int);
alter table t add column m mood;
create type c as (x int);
alter type c add attribute m mood;
create table u (v c);
drop type mood cascade;
select * from v;
select m from t;
select (v).m from u;
"), @"
    error: cannot find relation `v`
       ╭▸ 
    10 │ select * from v;
       │               ━
       ╰╴
    help: a relation with a similar name exists
       ╭╴
    10 - select * from v;
    10 + select * from u;
       ╰╴
    error: cannot find column `m`
       ╭▸ 
    11 │ select m from t;
       │        ━
       ╰╴
    help: a column with a similar name exists
       ╭╴
    11 - select m from t;
    11 + select a from t;
       ╰╴
    error: cannot find column `m`
       ╭▸ 
    12 │ select (v).m from u;
       ╰╴           ━
    ");
}

#[test]
fn drop_type_with_typed_table() {
    assert_snapshot!(check("
create type t as (a int);
create table x of t;
drop type t;
drop type t cascade;
select * from x;
"), @"
    error: cannot drop type `t` because other objects depend on it
      ╭▸ 
    4 │ drop type t;
      │           ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    4 │ drop type t cascade;
      ╰╴            +++++++
    error: cannot find relation `x`
      ╭▸ 
    6 │ select * from x;
      ╰╴              ━
    ");
}

#[test]
fn drop_function_cascade_aggregate() {
    assert_snapshot!(check("
create function add(int, int) returns int language sql return $1 + $2;
create aggregate s(int) (sfunc = add, stype = int);
drop function add(int, int);
drop function add(int, int) cascade;
select s(1);
"), @"
    error: cannot drop function `add` because other objects depend on it
      ╭▸ 
    4 │ drop function add(int, int);
      │               ━━━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    4 │ drop function add(int, int) cascade;
      ╰╴                            +++++++
    error: cannot find function `s(int4)`
      ╭▸ 
    6 │ select s(1);
      ╰╴       ━
    ");
}

#[test]
fn drop_function_cascade_domain_constraint() {
    assert_snapshot!(check("
create function f(int) returns bool language sql return true;
create domain d as int constraint c check (f(value));
drop function f(int);
drop function f(int) cascade;
alter domain d drop constraint c;
"), @"
    error: cannot drop function `f` because other objects depend on it
      ╭▸ 
    4 │ drop function f(int);
      │               ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    4 │ drop function f(int) cascade;
      ╰╴                     +++++++
    error: cannot find constraint `c`
      ╭▸ 
    6 │ alter domain d drop constraint c;
      ╰╴                               ━
    ");
}

#[test]
fn drop_schema_restrict() {
    assert_snapshot!(check("
create schema s;
create table s.t (a int);
drop schema s;
drop schema s restrict;
select a from s.t;
create schema e;
drop schema e;
drop schema e;
drop schema if exists e;
"), @"
    error: cannot drop schema `s` because other objects depend on it
      ╭▸ 
    4 │ drop schema s;
      │             ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    4 │ drop schema s cascade;
      ╰╴              +++++++
    error: cannot drop schema `s` because other objects depend on it
      ╭▸ 
    5 │ drop schema s restrict;
      │             ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    5 - drop schema s restrict;
    5 + drop schema s cascade;
      ╰╴
    error: cannot find schema `e`
      ╭▸ 
    9 │ drop schema e;
      ╰╴            ━
    ");
}

#[test]
fn drop_schema_cascade() {
    assert_snapshot!(check("
create schema s;
create table s.t (a int);
create type s.ty as (a int);
create domain s.d as int;
create function s.f() returns int language sql return 1;
create collation s.c (provider = icu, locale = 'und');
create view v as select s.f() a;
drop schema s cascade;
select * from s.t;
select 1::s.ty, 1::s.d;
select s.f();
select * from v;
select 'a' collate s.c;
create schema s;
select * from s.t;
"), @"
    error: cannot find schema `s`
       ╭▸ 
    10 │ select * from s.t;
       ╰╴              ━
    error: cannot find relation `t`
       ╭▸ 
    10 │ select * from s.t;
       ╰╴                ━
    error: cannot find schema `s`
       ╭▸ 
    11 │ select 1::s.ty, 1::s.d;
       ╰╴          ━
    error: cannot find type `ty`
       ╭▸ 
    11 │ select 1::s.ty, 1::s.d;
       ╰╴            ━━
    error: cannot find schema `s`
       ╭▸ 
    11 │ select 1::s.ty, 1::s.d;
       ╰╴                   ━
    error: cannot find type `d`
       ╭▸ 
    11 │ select 1::s.ty, 1::s.d;
       ╰╴                     ━
    error: cannot find schema `s`
       ╭▸ 
    12 │ select s.f();
       ╰╴       ━
    error: cannot find function `s.f()`
       ╭▸ 
    12 │ select s.f();
       ╰╴         ━
    error: cannot find relation `v`
       ╭▸ 
    13 │ select * from v;
       ╰╴              ━
    error: cannot find schema `s`
       ╭▸ 
    14 │ select 'a' collate s.c;
       ╰╴                   ━
    error: cannot find collation `c`
       ╭▸ 
    14 │ select 'a' collate s.c;
       ╰╴                     ━
    error: cannot find relation `t`
       ╭▸ 
    16 │ select * from s.t;
       ╰╴                ━
    ");
}

#[test]
fn drop_schema_cascade_rollback() {
    assert_snapshot!(check("
create schema s;
create table s.t (a int);
begin;
drop schema s cascade;
rollback;
select a from s.t;
"), @"no diagnostics");
}

#[test]
fn alter_table_set_schema_moves_indexes() {
    assert_snapshot!(check("
create schema s;
create table t (a int primary key, b int);
create index i on t (b);
alter table t set schema s;
drop index i;
drop index s.i;
alter table s.t drop constraint t_pkey;
drop index s.t_pkey;
create index j on s.t (b);
begin;
alter table s.t set schema public;
rollback;
drop index public.j;
drop index s.j;
"), @"
    error: cannot find index `i`
      ╭▸ 
    6 │ drop index i;
      ╰╴           ━
    error: cannot find index `t_pkey`
      ╭▸ 
    9 │ drop index s.t_pkey;
      ╰╴             ━━━━━━
    error: cannot find index `j`
       ╭▸ 
    14 │ drop index public.j;
       ╰╴                  ━
    ");
}

#[test]
fn rename_column_updates_dependents() {
    assert_snapshot!(check("
create table t (a int generated always as identity, b int not null);
alter table t rename column a to x;
alter table t alter column x drop identity;
select last_value from t_a_seq;
alter table t rename column b to y;
alter table t add column b int not null;
alter table t drop constraint t_b_not_null;
alter table t drop constraint t_b_not_null1;
create table u (a int generated always as identity);
begin;
alter table u rename column a to x;
rollback;
alter table u alter column a drop identity;
"), @"
    error: cannot find relation `t_a_seq`
      ╭▸ 
    5 │ select last_value from t_a_seq;
      ╰╴                       ━━━━━━━
    ");
}

#[test]
fn drop_function_cascade_exclusion_constraint() {
    assert_snapshot!(check("
create function f(int) returns int language sql immutable return 1;
create table t (a int, constraint ex exclude ((f(a)) with =));
create table u (a int, constraint ex2 exclude (a with =) where (f(a) > 0));
drop function f(int);
drop function f(int) cascade;
alter table t drop constraint ex;
drop index ex;
alter table u drop constraint ex2;
"), @"
    error: cannot drop function `f` because other objects depend on it
      ╭▸ 
    5 │ drop function f(int);
      │               ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    5 │ drop function f(int) cascade;
      ╰╴                     +++++++
    error: cannot find constraint `ex`
      ╭▸ 
    7 │ alter table t drop constraint ex;
      ╰╴                              ━━
    error: cannot find index `ex`
      ╭▸ 
    8 │ drop index ex;
      ╰╴           ━━
    error: cannot find constraint `ex2`
      ╭▸ 
    9 │ alter table u drop constraint ex2;
      ╰╴                              ━━━
    ");
}

#[test]
fn drop_function_cascade_operator_class_support() {
    assert_snapshot!(check("
create function cmp(int, int) returns int language sql return 0;
create operator class c for type int using btree as operator 1 <, function 1 cmp(int, int);
drop function cmp(int, int);
drop function cmp(int, int) cascade;
drop operator class c using btree;
create function cmp2(int, int) returns int language sql return 0;
create operator family fam using btree;
alter operator family fam using btree add function 1 (int, int) cmp2(int, int);
drop function cmp2(int, int);
drop operator family fam using btree;
drop function cmp2(int, int);
"), @"
    error: cannot drop function `cmp` because other objects depend on it
      ╭▸ 
    4 │ drop function cmp(int, int);
      │               ━━━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    4 │ drop function cmp(int, int) cascade;
      ╰╴                            +++++++
    error: cannot drop function `cmp2` because other objects depend on it
       ╭▸ 
    10 │ drop function cmp2(int, int);
       │               ━━━━
       ╰╴
    help: use `cascade` to drop the dependent objects too
       ╭╴
    10 │ drop function cmp2(int, int) cascade;
       ╰╴                             +++++++
    ");
}

#[test]
fn drop_function_operator_class_support_follows_renames() {
    assert_snapshot!(check("
create schema s;
create function cmp(int, int) returns int language sql return 0;
create operator class c for type int using btree as function 1 cmp(int, int);
alter operator class c using btree rename to c2;
drop function cmp(int, int);
alter operator class c2 using btree set schema s;
drop function cmp(int, int);
create function cmp2(int, int) returns int language sql return 0;
create operator family fam using btree;
alter operator family fam using btree add function 1 (int, int) cmp2(int, int);
alter operator family fam using btree rename to fam2;
drop function cmp2(int, int);
alter operator family fam2 using btree set schema s;
drop function cmp2(int, int);
drop operator family s.fam2 using btree;
drop function cmp2(int, int);
"), @"
    error: cannot drop function `cmp` because other objects depend on it
      ╭▸ 
    6 │ drop function cmp(int, int);
      │               ━━━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    6 │ drop function cmp(int, int) cascade;
      ╰╴                            +++++++
    error: cannot drop function `cmp` because other objects depend on it
      ╭▸ 
    8 │ drop function cmp(int, int);
      │               ━━━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    8 │ drop function cmp(int, int) cascade;
      ╰╴                            +++++++
    error: cannot drop function `cmp2` because other objects depend on it
       ╭▸ 
    13 │ drop function cmp2(int, int);
       │               ━━━━
       ╰╴
    help: use `cascade` to drop the dependent objects too
       ╭╴
    13 │ drop function cmp2(int, int) cascade;
       ╰╴                             +++++++
    error: cannot drop function `cmp2` because other objects depend on it
       ╭▸ 
    15 │ drop function cmp2(int, int);
       │               ━━━━
       ╰╴
    help: use `cascade` to drop the dependent objects too
       ╭╴
    15 │ drop function cmp2(int, int) cascade;
       ╰╴                             +++++++
    ");
}

#[test]
fn drop_operator_with_operator_family_members() {
    assert_snapshot!(check("
create function eq(int, int) returns bool language sql return true;
create operator === (leftarg = int, rightarg = int, function = eq);
create operator family fam using btree;
alter operator family fam using btree add operator 1 === (int, int);
create operator class c for type int using btree as operator 1 ===;
drop operator === (int, int);
drop operator === (int, int) restrict;
alter operator family fam using btree drop operator 1 (int, int);
drop operator class c using btree;
drop operator === (int, int);
create operator ==== (leftarg = int, rightarg = int, function = eq);
create operator class c2 for type int using btree as operator 1 ====;
drop operator ==== (int, int) cascade;
drop function eq;
"), @"
    error: cannot drop operator `===` because other objects depend on it
      ╭▸ 
    7 │ drop operator === (int, int);
      │               ━━━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    7 │ drop operator === (int, int) cascade;
      ╰╴                             +++++++
    error: cannot drop operator `===` because other objects depend on it
      ╭▸ 
    8 │ drop operator === (int, int) restrict;
      │               ━━━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    8 - drop operator === (int, int) restrict;
    8 + drop operator === (int, int) cascade;
      ╰╴
    ");
}

#[test]
fn drop_function_cascade_through_operator_to_member() {
    assert_snapshot!(check("
create function eq(int, int) returns bool language sql return true;
create operator === (leftarg = int, rightarg = int, function = eq);
create operator class c for type int using btree as operator 1 ===;
drop function eq;
drop function eq cascade;
drop operator === (int, int);
drop operator class c using btree;
"), @"
    error: cannot drop function `eq` because other objects depend on it
      ╭▸ 
    5 │ drop function eq;
      │               ━━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    5 │ drop function eq cascade;
      ╰╴                 +++++++
    error: cannot find operator `int4 === int4`
      ╭▸ 
    7 │ drop operator === (int, int);
      ╰╴              ━━━
    ");
}

#[test]
fn drop_type_typed_columns_after_rollback_and_rename() {
    assert_snapshot!(check("
create type mood as enum (
  'sad'
);
create table t (a int);
begin;
alter table t add column m mood;
rollback;
drop type mood;
create type r as range (subtype = int);
alter type r rename to s;
create table u (m r_multirange);
drop type s;
"), @"
    error: cannot drop type `s` because other objects depend on it
       ╭▸ 
    13 │ drop type s;
       │           ━
       ╰╴
    help: use `cascade` to drop the dependent objects too
       ╭╴
    13 │ drop type s cascade;
       ╰╴            +++++++
    ");
}

#[test]
fn dependency_cycle() {
    assert_snapshot!(check("
create function f() returns int
  language sql
  return 1;
create table t (a int default f());
create or replace function f() returns int
  language sql
  begin atomic
    select count(*) from t;
  end;
create view v as
  select f() as a;
drop function f cascade;
select a from t;
select a from v;"), @"
    error: cannot find relation `v`
       ╭▸ 
    15 │ select a from v;
       │               ━
       ╰╴
    help: a relation with a similar name exists
       ╭╴
    15 - select a from v;
    15 + select a from t;
       ╰╴
    ");
}

#[test]
fn drop_column_drops_foreign_key() {
    assert_snapshot!(check("
create table p (a int primary key);
create table u (b int references p);
alter table u drop b;
truncate p;
drop table p;
"), @"no diagnostics");
}

#[test]
fn drop_column_drops_statistics_and_checks() {
    assert_snapshot!(check("
create table t (
  a int check (a > 0),
  b int,
  c int,
  check (a > c)
);
create statistics st on a, b from t;

alter table t drop column b;
create statistics st on a, c from t;

alter table t drop column c;
alter table t add constraint t_check check (a > 1);

alter table t drop column a;
alter table t add column a int constraint t_a_check check (a > 0);
"), @"no diagnostics");
}

#[test]
fn drop_column_with_policy() {
    assert_snapshot!(check("
create table t (a int, b int);
create policy p on t using (a > 0);
alter table t drop column a;
alter table t drop column a cascade;
create policy p on t using (b > 0);
"), @"
    error: cannot drop column `t.a` because other objects depend on it
      ╭▸ 
    4 │ alter table t drop column a;
      │                           ━
      │
      ├ note: policy `p` depends on column `a`
      ╰ help: use `drop column ... cascade` to drop the dependent objects too
    ");
}

#[test]
fn drop_column_with_triggers_and_rules() {
    assert_snapshot!(check("
create table log (b int);
create function f() returns trigger
  language plpgsql
  as $$begin return new; end$$;

create table t (a int, b int);
create trigger tr after update of b on t for each row execute function f();
alter table t drop column b;
alter table t drop column b cascade;
create trigger tr after update on t for each row execute function f();

create table u (a int, b int);
create trigger tr after update on u for each row when (new.b > 0) execute function f();
alter table u drop column b cascade;
create trigger tr after update on u for each row execute function f();

create table w (a int, b int);
create rule r as on update to w do also insert into log values (new.b);
alter table w drop column b;
alter table w drop column b cascade;
create rule r as on update to w do also insert into log values (new.a);
"), @"
    error: cannot drop column `t.b` because other objects depend on it
      ╭▸ 
    9 │ alter table t drop column b;
      │                           ━
      │
      ├ note: trigger `tr` depends on column `b`
      ╰ help: use `drop column ... cascade` to drop the dependent objects too
    error: cannot drop column `w.b` because other objects depend on it
       ╭▸ 
    20 │ alter table w drop column b;
       │                           ━
       │
       ├ note: rule `r` depends on column `b`
       ╰ help: use `drop column ... cascade` to drop the dependent objects too
    ");
}

#[test]
fn drop_column_cascade_sql_body_routines() {
    assert_snapshot!(check("
create table t (a int, b int);
create function f() returns int
  language sql
  begin atomic
    select b from t;
  end;
create function g() returns int language sql return (select b from t);
create procedure p()
  language sql
  begin atomic
    update t set b = 1;
  end;
create function h() returns int language sql as 'select b from t';

alter table t drop column b;
alter table t drop column b cascade;

create function f() returns int language sql return 1;
create function g() returns int language sql return 1;
create procedure p()
  language sql
  begin atomic
    select 1;
  end;
create function h() returns int language sql as 'select 1';
"), @"
    error: cannot drop column `t.b` because other objects depend on it
       ╭▸ 
    16 │ alter table t drop column b;
       │                           ━
       │
       ├ note: function `f` depends on column `b`
       ╰ help: use `drop column ... cascade` to drop the dependent objects too
    error: function `h` with the same argument types already exists
       ╭▸ 
    26 │ create function h() returns int language sql as 'select 1';
       ╰╴                ━
    ");
}

#[test]
fn drop_column_percent_type_routine() {
    assert_snapshot!(check("
create table t (a int, b int);
create function f(x t.a%type) returns t.b%type language sql return 1;

alter table t drop column a;
alter table t drop column b;
"), @"no diagnostics");
}

#[test]
fn drop_column_referenced_by_foreign_key() {
    assert_snapshot!(check("
create table p (a int primary key, b int references p (a));
alter table p drop column a;

create table q (a int primary key);
create table r (b int references q);
alter table q drop column a;
alter table r rename b to c;
alter table r drop column c;
alter table q drop column a;
"), @"
    error: cannot drop column `p.a` because other objects depend on it
      ╭▸ 
    3 │ alter table p drop column a;
      │                           ━
      │
      ├ note: constraint `p_b_fkey` depends on column `a`
      ╰ help: use `drop column ... cascade` to drop the dependent objects too
    error: cannot drop column `q.a` because other objects depend on it
      ╭▸ 
    7 │ alter table q drop column a;
      │                           ━
      │
      ├ note: constraint `r_b_fkey` depends on column `a`
      ╰ help: use `drop column ... cascade` to drop the dependent objects too
    ");
}

#[test]
fn drop_table_percent_type_routine() {
    assert_snapshot!(check("
create table t (a int);
create function f(x t.a%type) returns int language sql return 1;
drop table t;

create table u (a int);
create function g() returns u.a%type language sql return 1;
drop table u;
"), @"no diagnostics");
}

#[test]
fn drop_operator_and_access_method_cascade() {
    assert_snapshot!(check("
create function ff(int, int) returns int language sql return 1;
create operator ### (function = ff, leftarg = int, rightarg = int);
create view v as select 1 ### 2 as x;
drop operator ### (int, int) cascade;
create view v as select 1;

create access method am type table handler heap_tableam_handler;
create table t (a int) using am;
drop access method am cascade;
create table t (a int);
"), @"no diagnostics");
}

#[test]
fn reg_constant_dependencies() {
    assert_snapshot!(check("
create table t (a int);
create view v as select 't'::regclass as x;
drop table t cascade;
create view v as select 1;

create function f() returns int language sql return 1;
create view v2 as select 'f'::regproc as x;
drop function f cascade;
create view v2 as select 1;

create type e as enum ('a');
create view v3 as select 'e'::regtype as x;
drop type e cascade;
create view v3 as select 1;

create sequence s;
create view v4 as select nextval('s');
drop sequence s cascade;
create view v4 as select 1;

create text search configuration cfg (copy = simple);
create view v5 as select to_tsvector('cfg'::regconfig, 'x');
drop text search configuration cfg cascade;
create view v5 as select 1;

create table u (a int);
create view v6 as select 'u'::regclass as x;
drop table u;
"), @"
    error: cannot drop table `u` because other objects depend on it
       ╭▸ 
    29 │ drop table u;
       │            ━
       ╰╴
    help: use `cascade` to drop the dependent objects too
       ╭╴
    29 │ drop table u cascade;
       ╰╴             +++++++
    ");
}

#[test]
fn drop_operator_added_to_family() {
    assert_snapshot!(check("
create function lt(int, int) returns bool
  language sql
  immutable
  return true;
create operator <<< (
  leftarg = int,
  rightarg = int,
  function = lt
);
create operator family fam
  using btree;
alter operator family fam using btree add operator 1 <<< (int, int);
drop operator <<< (int, int);
create operator <<< (
  leftarg = int,
  rightarg = int,
  function = lt
);
create operator class oc
  for type int
  using btree as
    operator 1 <<<,
    operator 2 <=,
    operator 3 =,
    operator 4 >=,
    operator 5 >,
    function 1 btint4cmp(int, int);
drop operator <<< (int, int);
"), @"
    error: cannot drop operator `<<<` because other objects depend on it
       ╭▸ 
    29 │ drop operator <<< (int, int);
       │               ━━━
       ╰╴
    help: use `cascade` to drop the dependent objects too
       ╭╴
    29 │ drop operator <<< (int, int) cascade;
       ╰╴                             +++++++
    ");
}

#[test]
fn drop_type_stored_expression_dependents() {
    assert_snapshot!(check("
create domain d as int;
create table t (a text default (1::d)::text);
drop domain d;
create domain e as int;
create table u (
  a int,
  b int generated always as ((a::e)::int) stored
);
drop domain e;

drop domain d cascade;
insert into t default values;
"), @"
    error: cannot drop type `d` because other objects depend on it
      ╭▸ 
    4 │ drop domain d;
      │             ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    4 │ drop domain d cascade;
      ╰╴              +++++++
    error: cannot drop type `e` because other objects depend on it
       ╭▸ 
    10 │ drop domain e;
       │             ━
       ╰╴
    help: use `cascade` to drop the dependent objects too
       ╭╴
    10 │ drop domain e cascade;
       ╰╴              +++++++
    ");
}

#[test]
fn drop_function_stored_expression_dependents() {
    assert_snapshot!(check("
create function f(int) returns int
  language sql
  immutable
  return $1;
create domain y as int default f(1);
drop function f(int);
create function g(int) returns int
  language sql
  immutable
  return $1;
create domain z as int;
alter domain z set default g(1);
drop function g(int);

alter domain z drop default;
drop function g(int);
drop function f(int) cascade;
create table t (a y);
"), @"
    error: cannot drop function `f` because other objects depend on it
      ╭▸ 
    7 │ drop function f(int);
      │               ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    7 │ drop function f(int) cascade;
      ╰╴                     +++++++
    error: cannot drop function `g` because other objects depend on it
       ╭▸ 
    14 │ drop function g(int);
       │               ━
       ╰╴
    help: use `cascade` to drop the dependent objects too
       ╭╴
    14 │ drop function g(int) cascade;
       ╰╴                     +++++++
    ");
}

#[test]
fn drop_collation_dependents() {
    assert_snapshot!(check(r#"
create collation co from "C";
create table t (a text collate co);
drop collation co;

create collation unused from "C";
drop collation unused;
drop collation co cascade;
"#), @"
    error: cannot drop collation `co` because other objects depend on it
      ╭▸ 
    4 │ drop collation co;
      │                ━━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    4 │ drop collation co cascade;
      ╰╴                  +++++++
    ");
}

#[test]
fn drop_operator_class_dependents() {
    assert_snapshot!(check("
create operator class oc
  for type int
  using btree as
    operator 1 <,
    operator 2 <=,
    operator 3 =,
    operator 4 >=,
    operator 5 >,
    function 1 btint4cmp(int, int);
create table t (a int);
create index i on t (a oc);
drop operator class oc using btree;

drop index i;
drop operator class oc using btree;
"), @"
    error: cannot drop operator class `oc` because other objects depend on it
       ╭▸ 
    13 │ drop operator class oc using btree;
       │                     ━━
       ╰╴
    help: use `cascade` to drop the dependent objects too
       ╭╴
    13 │ drop operator class oc using btree cascade;
       ╰╴                                   +++++++
    ");
}

#[test]
fn drop_server_dependents() {
    assert_snapshot!(check("
create foreign data wrapper w;
create server s foreign data wrapper w;
create foreign table t (a int) server s;
drop server s;

drop foreign table t;
drop server s;
"), @"
    error: cannot drop server `s` because other objects depend on it
      ╭▸ 
    5 │ drop server s;
      │             ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    5 │ drop server s cascade;
      ╰╴              +++++++
    ");
}

#[test]
fn drop_text_search_dependents() {
    assert_snapshot!(check("
create text search dictionary d (
  template = simple
);
create text search configuration c (
  copy = simple
);
alter text search configuration c alter mapping for word with d;
drop text search dictionary d;

drop text search configuration c;
drop text search dictionary d;
"), @"
    error: cannot drop text search dictionary `d` because other objects depend on it
      ╭▸ 
    9 │ drop text search dictionary d;
      │                             ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    9 │ drop text search dictionary d cascade;
      ╰╴                              +++++++
    ");
}

#[test]
fn drop_column_publication() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
);
create publication p for table t (a);
alter table t drop a;

alter table t drop b;
"), @"
    error: cannot drop column `t.a` because other objects depend on it
      ╭▸ 
    7 │ alter table t drop a;
      │                    ━
      │
      ├ note: publication `p` depends on column `a`
      ╰ help: use `drop column ... cascade` to drop the dependent objects too
    ");
}

#[test]
fn drop_builtin_type() {
    assert_snapshot!(check("
drop type box;
drop type pg_catalog.int4 cascade;

create type t as (
  a int
);
drop type t;
"), @"
    error: cannot drop built-in type `box`
      ╭▸ 
    2 │ drop type box;
      ╰╴          ━━━
    error: cannot drop built-in type `int4`
      ╭▸ 
    3 │ drop type pg_catalog.int4 cascade;
      ╰╴          ━━━━━━━━━━━━━━━
    ");
}

#[test]
fn drop_array_type() {
    assert_snapshot!(check("
create type e as enum (
  'a'
);
drop type _e;
drop type _e cascade;
create table t (a int);
drop type _t;

drop type e;
"), @"
    error: cannot drop array type `e[]`
      ╭▸ 
    5 │ drop type _e;
      │           ━━
      │
      ╰ note: it is dropped together with type `e`
    error: cannot drop array type `e[]`
      ╭▸ 
    6 │ drop type _e cascade;
      │           ━━
      │
      ╰ note: it is dropped together with type `e`
    error: cannot drop array type `t[]`
      ╭▸ 
    8 │ drop type _t;
      │           ━━
      │
      ╰ note: it is dropped together with type `t`
    ");
}

#[test]
fn drop_referenced_partition() {
    assert_snapshot!(check("
create table t (a int primary key) partition by list (a);
create table t1
  partition of t default;
create table u (b int references t);
drop table t1;

alter table t detach partition t1;
drop table t1;
"), @"
    error: cannot drop table `t1` because other objects depend on it
      ╭▸ 
    6 │ drop table t1;
      │            ━━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    6 │ drop table t1 cascade;
      ╰╴              +++++++
    ");
}

#[test]
fn drop_attribute_dependents() {
    assert_snapshot!(check("
create type c as (
  x int,
  y int
);
create view v as
  select (null::c).x as a;
alter type c drop attribute x;

alter type c drop attribute y;
alter type c drop attribute x cascade;
select * from v;
"), @"
    error: cannot drop attribute `c.x` because other objects depend on it
      ╭▸ 
    8 │ alter type c drop attribute x;
      │                             ━
      │
      ├ note: view `v` depends on attribute `x`
      ╰ help: use `drop attribute ... cascade` to drop the dependent objects too
    error: cannot find relation `v`
       ╭▸ 
    12 │ select * from v;
       ╰╴              ━
    ");
}

#[test]
fn drop_cast_function_cascade() {
    assert_snapshot!(check("
create type e as enum (
  'a'
);
create function h(e) returns int
  language sql
  immutable
  return 1;
create cast (e as int) with function h(e) as assignment;
create view v as
  select 'a'::e::int as a;
drop function h(e);
drop cast (e as int);
drop function h(e) cascade;
select a from v;
"), @"
    error: cannot drop function `h` because other objects depend on it
       ╭▸ 
    12 │ drop function h(e);
       │               ━
       ╰╴
    help: use `cascade` to drop the dependent objects too
       ╭╴
    12 │ drop function h(e) cascade;
       ╰╴                   +++++++
    error: cannot find relation `v`
       ╭▸ 
    15 │ select a from v;
       ╰╴              ━
    ");
}

#[test]
fn drop_foreign_key_referencing_column() {
    assert_snapshot!(check("
create table b (
  id int,
  k int,
  primary key (id, k)
);

create table a (
  id int primary key,
  x int,
  y int
);
alter table a
  add constraint a_x_fkey
    foreign key (x, y) references b (id, k) on delete set null (y);
alter table a drop column y;
alter table a drop constraint a_x_fkey;

create table c (
  id int primary key,
  x int,
  constraint c_x_fkey foreign key (x) references c (id)
);
alter table c drop column x;
alter table c drop constraint c_x_fkey;

create table d (
  id int primary key,
  x int references d (id) on delete set null
);
alter table d drop column id;
"), @"
    error: cannot find constraint `a_x_fkey`
       ╭▸ 
    17 │ alter table a drop constraint a_x_fkey;
       ╰╴                              ━━━━━━━━
    error: cannot find constraint `c_x_fkey`
       ╭▸ 
    25 │ alter table c drop constraint c_x_fkey;
       ╰╴                              ━━━━━━━━
    error: cannot drop column `d.id` because other objects depend on it
       ╭▸ 
    31 │ alter table d drop column id;
       │                           ━━
       │
       ├ note: constraint `d_x_fkey` depends on column `id`
       ╰ help: use `drop column ... cascade` to drop the dependent objects too
    ");
}

#[test]
fn drop_column_referenced_by_generated_column() {
    assert_snapshot!(check("
create table t (
  a int,
  b int generated always as (a * 2) stored
);
alter table t drop column a;

create table u (
  a int,
  b int generated always as (a * 2) virtual
);
alter table u drop column a;

create table w (
  a int,
  b int generated always as (a * 2) stored
);
alter table w drop column b, drop column a;
"), @"
    error: cannot drop column `t.a` because other objects depend on it
      ╭▸ 
    6 │ alter table t drop column a;
      │                           ━
      │
      ├ note: generated column `b` depends on column `a`
      ╰ help: use `drop column ... cascade` to drop the dependent objects too
    error: cannot drop column `u.a` because other objects depend on it
       ╭▸ 
    12 │ alter table u drop column a;
       │                           ━
       │
       ├ note: generated column `b` depends on column `a`
       ╰ help: use `drop column ... cascade` to drop the dependent objects too
    ");
}

#[test]
fn drop_column_referenced_by_exclusion_expression() {
    assert_snapshot!(check("
create table t (
  a int,
  b int,
  exclude using btree (b with =) where (a > 0)
);
alter table t drop column a;

create table u (
  a int,
  b int,
  exclude using btree ((a + b) with =)
);
alter table u drop column a;

create table v (
  a int,
  b int,
  exclude using btree (b with =) where (a > 0)
);
alter table v drop column b;
alter table v drop constraint v_b_excl;

create table w (
  a int,
  b int,
  exclude using btree (b with =) where (b > 0)
);
alter table w drop column b;
alter table w drop constraint w_b_excl;

create table x (
  a int,
  b int,
  exclude using btree (b with =) include (a)
);
alter table x drop column a;
alter table x drop constraint x_b_excl;

create table y (
  a int,
  b int,
  exclude using btree (b with =) where (a > 0)
);
alter table y drop column a cascade;
alter table y drop constraint y_b_excl;
"), @"
    error: cannot drop column `t.a` because other objects depend on it
      ╭▸ 
    7 │ alter table t drop column a;
      │                           ━
      │
      ├ note: constraint `t_b_excl` depends on column `a`
      ╰ help: use `drop column ... cascade` to drop the dependent objects too
    error: cannot drop column `u.a` because other objects depend on it
       ╭▸ 
    14 │ alter table u drop column a;
       │                           ━
       │
       ├ note: constraint `u_expr_excl` depends on column `a`
       ╰ help: use `drop column ... cascade` to drop the dependent objects too
    error: cannot find constraint `v_b_excl`
       ╭▸ 
    22 │ alter table v drop constraint v_b_excl;
       ╰╴                              ━━━━━━━━
    error: cannot find constraint `w_b_excl`
       ╭▸ 
    30 │ alter table w drop constraint w_b_excl;
       ╰╴                              ━━━━━━━━
    error: cannot find constraint `x_b_excl`
       ╭▸ 
    38 │ alter table x drop constraint x_b_excl;
       ╰╴                              ━━━━━━━━
    error: cannot find constraint `y_b_excl`
       ╭▸ 
    46 │ alter table y drop constraint y_b_excl;
       ╰╴                              ━━━━━━━━
    ");
}

#[test]
fn drop_column_drops_not_null_constraint() {
    assert_snapshot!(check("
create table t (
  a int,
  b int,
  constraint nn not null a
);
alter table t drop column a;
alter table t drop constraint nn;

create table u (
  a int not null,
  b int
);
alter table u drop column a;
alter table u add column a int;
alter table u drop constraint u_a_not_null;
"), @"
    error: cannot find constraint `nn`
      ╭▸ 
    8 │ alter table t drop constraint nn;
      ╰╴                              ━━
    error: cannot find constraint `u_a_not_null`
       ╭▸ 
    16 │ alter table u drop constraint u_a_not_null;
       ╰╴                              ━━━━━━━━━━━━
    ");
}

#[test]
fn drop_repeated_name() {
    assert_snapshot!(check("
create function f() returns int
  language sql
  as 'select 1';
drop function f(), f();

create procedure p()
  language sql
  as 'select 1';
drop procedure p(), p();

create function r() returns int
  language sql
  as 'select 1';
drop routine r(), r();

create aggregate ag(int) (
  sfunc = int4pl,
  stype = int
);
drop aggregate ag(int), ag(int);

create function opf(int, int) returns bool
  language sql
  as 'select true';
create operator === (
  function = opf,
  leftarg = int,
  rightarg = int
);
drop operator === (int, int), === (int, int);

create schema s;
drop schema s, s;

create extension citext;
drop extension citext, citext;

create publication pb;
drop publication pb, pb;

create foreign data wrapper w;
drop foreign data wrapper w, w;

create table t (
  a int,
  b int
);
create statistics st on a, b from t;
drop statistics st, st;

create access method am
  type table
  handler heap_tableam_handler;
drop access method am, am;

create foreign data wrapper w2;
create server sv foreign data wrapper w2;
drop server sv, sv;

create function ef() returns event_trigger
  language plpgsql
  as 'begin end';
create event trigger et on ddl_command_start execute function ef();
drop event trigger et, et;

select f();
"), @"
    error: cannot find function `f()`
       ╭▸ 
    67 │ select f();
       │        ━
       ╰╴
    help: a function with a similar name exists
       ╭╴
    67 │ select ef();
       ╰╴       +
    ");
}
