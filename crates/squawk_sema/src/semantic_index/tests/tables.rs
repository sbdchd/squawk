use insta::assert_snapshot;

use super::check;

#[test]
fn virtual_column_types() {
    assert_snapshot!(check("
create type e as enum (
  'a'
);
create table t (
  a int,
  b e generated always as ('a') virtual
);
create domain d as int;
create table u (
  a int,
  b d generated always as (a) virtual
);
create table v (
  a int,
  b d generated always as (a) stored
);
create table w (
  a int,
  b int generated always as (a) virtual
);
"), @"
    error: virtual generated column `b` cannot have a user-defined type
      ╭▸ 
    7 │   b e generated always as ('a') virtual
      │   ━
      │
      ╰ help: make the column `stored`
    error: virtual generated column `b` cannot have a domain type
       ╭▸ 
    12 │   b d generated always as (a) virtual
       │   ━
       │
       ╰ help: make the column `stored`
    ");
}

#[test]
fn virtual_column_user_function() {
    assert_snapshot!(check("
create function f(int) returns int
  language sql
  immutable
  as $$ select $1 $$;
create table t (
  a int,
  b int generated always as (f(a)) virtual
);
create table u (
  a int,
  b int generated always as (f(a)) stored
);
create table v (
  a int,
  b int generated always as (abs(a)) virtual
);
"), @"
    error: virtual generation expression cannot call user-defined function `f`
      ╭▸ 
    8 │   b int generated always as (f(a)) virtual
      │                              ━
      │
      ╰ help: make the column `stored`
    ");
}

#[test]
fn typed_table_of_invalid_type() {
    assert_snapshot!(check("
create table x (a int);
create table t
  of x;

create table t1
  of int4;
create table t2
  of text;
create type e as enum (
  'a'
);
create table t3
  of e;
create type c as (
  a int
);
create table t4
  of c;
"), @"
    error: cannot use the row type of table `x` as a table type
      ╭▸ 
    4 │   of x;
      │      ━
      │
      ╰ help: use `create type ... as (...)` to create a standalone composite type
    error: type `int4` is not a composite type
      ╭▸ 
    7 │   of int4;
      ╰╴     ━━━━
    error: type `text` is not a composite type
      ╭▸ 
    9 │   of text;
      ╰╴     ━━━━
    error: type `e` is not a composite type
       ╭▸ 
    14 │   of e;
       ╰╴     ━
    ");
}

#[test]
fn create_table_columns() {
    assert_snapshot!(check("
create table users (id int, name text);
select id, name, email from users;
"), @"
    error: cannot find column `email`
      ╭▸ 
    3 │ select id, name, email from users;
      ╰╴                 ━━━━━
    ");
}

#[test]
fn similar_table() {
    assert_snapshot!(check("
create schema app;
create table users (id int);
create table app.accounts (id int);
create view user_names as select 1 id;
select * from usres;
select * from app.acounts;
select * from acounts;
drop view usres;
with orders as (select 1 id)
select * from ordrs;
"), @"
    error: cannot find relation `usres`
      ╭▸ 
    6 │ select * from usres;
      │               ━━━━━
      ╰╴
    help: a relation with a similar name exists
      ╭╴
    6 - select * from usres;
    6 + select * from users;
      ╰╴
    error: cannot find relation `acounts`
      ╭▸ 
    7 │ select * from app.acounts;
      │                   ━━━━━━━
      ╰╴
    help: a relation with a similar name exists
      ╭╴
    7 │ select * from app.accounts;
      ╰╴                    +
    error: cannot find relation `acounts`
      ╭▸ 
    8 │ select * from acounts;
      ╰╴              ━━━━━━━
    error: cannot find relation `usres`
      ╭▸ 
    9 │ drop view usres;
      │           ━━━━━
      ╰╴
    help: a relation with a similar name exists
      ╭╴
    9 - drop view usres;
    9 + drop view user_names;
      ╰╴
    error: cannot find relation `ordrs`
       ╭▸ 
    11 │ select * from ordrs;
       │               ━━━━━
       ╰╴
    help: a relation with a similar name exists
       ╭╴
    11 │ select * from orders;
       ╰╴                 +
    ");
}

#[test]
fn similar_table_skips_dropped() {
    assert_snapshot!(check("
create table users (id int);
drop table users;
select * from usres;
"), @"
    error: cannot find relation `usres`
      ╭▸ 
    4 │ select * from usres;
      ╰╴              ━━━━━
    ");
}

#[test]
fn dropped_table() {
    assert_snapshot!(check("
create table t (a int);
create table u (a int);
create view v as select 1 a;
drop table t, nope;
drop table if exists nope2;
drop table v;
drop view v;
drop view u;
select * from t;
select * from v;
select 'x'::t;
"), @"
    error: cannot find relation `nope`
      ╭▸ 
    5 │ drop table t, nope;
      ╰╴              ━━━━
    error: `v` is not a table
      ╭▸ 
    7 │ drop table v;
      │            ━
      ╰╴
    help: use `drop view` to drop a view
      ╭╴
    7 - drop table v;
    7 + drop view v;
      ╰╴
    error: `u` is not a view
      ╭▸ 
    9 │ drop view u;
      │           ━
      ╰╴
    help: use `drop table` to drop a table
      ╭╴
    9 - drop view u;
    9 + drop table u;
      ╰╴
    error: cannot find relation `t`
       ╭▸ 
    10 │ select * from t;
       │               ━
       ╰╴
    help: a relation with a similar name exists
       ╭╴
    10 - select * from t;
    10 + select * from u;
       ╰╴
    error: cannot find relation `v`
       ╭▸ 
    11 │ select * from v;
       │               ━
       ╰╴
    help: a relation with a similar name exists
       ╭╴
    11 - select * from v;
    11 + select * from u;
       ╰╴
    error: cannot find type `t`
       ╭▸ 
    12 │ select 'x'::t;
       │             ━
       ╰╴
    help: a type with a similar name exists
       ╭╴
    12 - select 'x'::t;
    12 + select 'x'::u;
       ╰╴
    ");
}

#[test]
fn dropped_column() {
    assert_snapshot!(check("
create table t (a int, b int, c int);
select a from t;
alter table t drop column a, drop column nope, drop column if exists nope2;
alter table t drop column a;
alter table nope3 drop column x;
alter table if exists nope4 drop column x;
select a, b, c from t;
select t.a from t;
"), @"
    error: cannot find column `t.nope`
      ╭▸ 
    4 │ alter table t drop column a, drop column nope, drop column if exists nope2;
      ╰╴                                         ━━━━
    error: cannot find column `t.a`
      ╭▸ 
    5 │ alter table t drop column a;
      │                           ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    5 - alter table t drop column a;
    5 + alter table t drop column b;
      ╰╴
    error: cannot find relation `nope3`
      ╭▸ 
    6 │ alter table nope3 drop column x;
      ╰╴            ━━━━━
    error: cannot find column `a`
      ╭▸ 
    8 │ select a, b, c from t;
      │        ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    8 - select a, b, c from t;
    8 + select b, b, c from t;
      ╰╴
    error: cannot find column `t.a`
      ╭▸ 
    9 │ select t.a from t;
      │          ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    9 - select t.a from t;
    9 + select t.b from t;
      ╰╴
    ");
}

#[test]
fn drop_column_from_builtin_table() {
    assert_snapshot!(check("
alter table information_schema.sql_features drop column feature_name;
select feature_name from information_schema.sql_features;
"), @"no diagnostics");
}

#[test]
fn rollback_create_table() {
    assert_snapshot!(check("
begin;
create table t (a int);
select a from t;
rollback;
select a from t;
begin;
create table u (a int);
commit;
select a from u;
"), @"
    error: cannot find relation `t`
      ╭▸ 
    6 │ select a from t;
      ╰╴              ━
    ");
}

#[test]
fn rollback_drop_table() {
    assert_snapshot!(check("
create table t (a int);
begin;
drop table t;
select a from t;
rollback;
select a from t;
"), @"
    error: cannot find relation `t`
      ╭▸ 
    5 │ select a from t;
      ╰╴              ━
    ");
}

#[test]
fn rollback_drop_column() {
    assert_snapshot!(check("
create table t (a int, b int);
begin;
alter table t drop column a;
select a from t;
rollback;
select a, b from t;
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
fn long_column_name_truncated() {
    assert_snapshot!(check("
create table t(cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc_one int);
select cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc_two from t;
"), @"no diagnostics");
}

#[test]
fn duplicate_table_and_view() {
    assert_snapshot!(check("
create table t (a int);
create view t as select 1;
"), @"
    error: relation `t` already exists
      ╭▸ 
    3 │ create view t as select 1;
      ╰╴            ━
    ");
}

#[test]
fn duplicate_table() {
    assert_snapshot!(check("
create table t (a int);
create table t (b int);
create table public.t (c int);
create table t as select 1;
select 1 into t;
"), @"
    error: relation `t` already exists
      ╭▸ 
    3 │ create table t (b int);
      ╰╴             ━
    error: relation `t` already exists
      ╭▸ 
    4 │ create table public.t (c int);
      ╰╴                    ━
    error: relation `t` already exists
      ╭▸ 
    5 │ create table t as select 1;
      ╰╴             ━
    error: relation `t` already exists
      ╭▸ 
    6 │ select 1 into t;
      ╰╴              ━
    ");
}

#[test]
fn duplicate_table_in_other_schema() {
    assert_snapshot!(check("
create schema s;
create table t (a int);
create table s.t (a int);
create temp table t (a int);
"), @"no diagnostics");
}

#[test]
fn duplicate_table_if_not_exists() {
    assert_snapshot!(check("
create table t (a int);
create table if not exists t (a int);
create table if not exists t as select 1;
"), @"no diagnostics");
}

#[test]
fn create_table_if_not_exists_keeps_existing() {
    assert_snapshot!(check("
create table t (a int);
create table if not exists t (b int);
create table if not exists t as
  select 1 as c;
create sequence s;
create sequence if not exists s;
select a, b from t;
select c from t;
select last_value from s;
"), @"
    error: cannot find column `b`
      ╭▸ 
    8 │ select a, b from t;
      │           ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    8 - select a, b from t;
    8 + select a, a from t;
      ╰╴
    error: cannot find column `c`
      ╭▸ 
    9 │ select c from t;
      │        ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    9 - select c from t;
    9 + select a from t;
      ╰╴
    ");
}

#[test]
fn duplicate_table_after_drop() {
    assert_snapshot!(check("
create table t (a int);
drop table t;
create table t (a int);
"), @"no diagnostics");
}

#[test]
fn duplicate_table_after_rollback() {
    assert_snapshot!(check("
begin;
create table t (a int);
rollback;
create table t (a int);
"), @"no diagnostics");
}

#[test]
fn truncate() {
    assert_snapshot!(check("
create table t (a int);
create view v as select 1 a;
truncate t;
truncate table only t, nope;
truncate v restart identity cascade;
"), @"
    error: cannot find relation `nope`
      ╭▸ 
    5 │ truncate table only t, nope;
      ╰╴                       ━━━━
    error: `v` is not a table
      ╭▸ 
    6 │ truncate v restart identity cascade;
      ╰╴         ━
    ");
}

#[test]
fn truncate_referenced_table() {
    assert_snapshot!(check("
create table p (a int primary key);
create table c (a int references p);
create table s (
  a int primary key,
  b int references s
);

truncate p;
truncate table p restart identity;
truncate p restrict;
truncate p, c;
truncate c, p;
truncate p cascade;

truncate s;

create table pc () inherits (p);
truncate pc;

create table pp (a int primary key) partition by range (a);
create table pp1
  partition of pp
  for values from (0) to (10);
create table cp (a int references pp);
truncate pp1;
truncate pp, cp;

create table q (a int primary key);
create table rp (a int references q) partition by range (a);
create table rp1
  partition of rp
  for values from (0) to (10);
truncate q, rp1;
truncate q, rp;

create table d (a int);
alter table d add foreign key (a) references q;
truncate q, rp;

alter table d drop constraint d_a_fkey;
truncate q, rp;

drop table c;
truncate p;

begin;
create table e (a int references p);
rollback;
truncate p;
"), @"
    error: cannot truncate `p` because a foreign key references it
      ╭▸ 
    9 │ truncate p;
      │          ━
      │
      ╰ note: table `c` references `p`
    help: truncate `c` at the same time, or use `cascade`
      ╭╴
    9 │ truncate p cascade;
      ╰╴           +++++++
    error: cannot truncate `p` because a foreign key references it
       ╭▸ 
    10 │ truncate table p restart identity;
       │                ━
       │
       ╰ note: table `c` references `p`
    help: truncate `c` at the same time, or use `cascade`
       ╭╴
    10 │ truncate table p restart identity cascade;
       ╰╴                                  +++++++
    error: cannot truncate `p` because a foreign key references it
       ╭▸ 
    11 │ truncate p restrict;
       │          ━
       │
       ╰ note: table `c` references `p`
    help: truncate `c` at the same time, or use `cascade`
       ╭╴
    11 - truncate p restrict;
    11 + truncate p cascade;
       ╰╴
    error: cannot truncate `pp1` because a foreign key references it
       ╭▸ 
    26 │ truncate pp1;
       │          ━━━
       │
       ╰ note: table `cp` references `pp1`
    help: truncate `cp` at the same time, or use `cascade`
       ╭╴
    26 │ truncate pp1 cascade;
       ╰╴             +++++++
    error: cannot truncate `q` because a foreign key references it
       ╭▸ 
    34 │ truncate q, rp1;
       │          ━
       │
       ╰ note: table `rp` references `q`
    help: truncate `rp` at the same time, or use `cascade`
       ╭╴
    34 │ truncate q, rp1 cascade;
       ╰╴                +++++++
    error: cannot truncate `q` because a foreign key references it
       ╭▸ 
    39 │ truncate q, rp;
       │          ━
       │
       ╰ note: table `d` references `q`
    help: truncate `d` at the same time, or use `cascade`
       ╭╴
    39 │ truncate q, rp cascade;
       ╰╴               +++++++
    ");
}

#[test]
fn lock() {
    assert_snapshot!(check("
create table t (a int);
create view v as
  select 1 a;
create sequence s;
begin;
lock t;
lock table only t, v in access exclusive mode nowait;
lock nope;
lock s;
commit;
"), @"
    error: cannot find relation `nope`
      ╭▸ 
    9 │ lock nope;
      ╰╴     ━━━━
    error: `s` is not a table or view
       ╭▸ 
    10 │ lock s;
       ╰╴     ━
    ");
}

#[test]
fn analyze_and_vacuum() {
    assert_snapshot!(check("
create table t (a int, b int);
create view v as select 1 a;
analyze;
analyze t;
analyze verbose t (a, b), v;
analyze t (nope);
analyze nope;
vacuum;
vacuum full t;
vacuum (analyze, verbose) t (a), v;
vacuum t (nope), nope2;
"), @"
    error: cannot find column `nope`
      ╭▸ 
    7 │ analyze t (nope);
      ╰╴           ━━━━
    error: cannot find relation `nope`
      ╭▸ 
    8 │ analyze nope;
      ╰╴        ━━━━
    error: cannot find column `nope`
       ╭▸ 
    12 │ vacuum t (nope), nope2;
       ╰╴          ━━━━
    error: cannot find relation `nope2`
       ╭▸ 
    12 │ vacuum t (nope), nope2;
       ╰╴                 ━━━━━
    ");
}

#[test]
fn analyze_and_vacuum_skipped_relations() {
    assert_snapshot!(check("
create table t (a int);
create index i on t (a);
analyze i;
vacuum i;

create type c as (a int);
analyze c;
vacuum c;

create type e as enum ('a');
analyze e;
"), @"
    error: cannot find relation `e`
       ╭▸ 
    12 │ analyze e;
       │         ━
       ╰╴
    help: a relation with a similar name exists
       ╭╴
    12 - analyze e;
    12 + analyze t;
       ╰╴
    ");
}

#[test]
fn alter_table_rename() {
    assert_snapshot!(check("
create table t (a int);
create table u (a int);
alter table t rename to t2;
select a from t;
select a from t2;
create table x (r t2);
alter table t2 rename to u;
alter table nope rename to y;
alter table if exists nope rename to y;
begin;
alter table t2 rename to t3;
rollback;
select a from t3;
select a from t2;
"), @"
    error: cannot find relation `t`
      ╭▸ 
    5 │ select a from t;
      │               ━
      ╰╴
    help: a relation with a similar name exists
      ╭╴
    5 - select a from t;
    5 + select a from u;
      ╰╴
    error: relation `u` already exists
      ╭▸ 
    8 │ alter table t2 rename to u;
      ╰╴                         ━
    error: cannot find relation `nope`
      ╭▸ 
    9 │ alter table nope rename to y;
      ╰╴            ━━━━
    error: cannot find relation `t3`
       ╭▸ 
    14 │ select a from t3;
       │               ━━
       ╰╴
    help: a relation with a similar name exists
       ╭╴
    14 - select a from t3;
    14 + select a from t2;
       ╰╴
    ");
}

#[test]
fn alter_table_set_schema() {
    assert_snapshot!(check("
create schema s;
create table t (a int);
create table s.u (a int);
create table u (a int);
alter table t set schema s;
select a from t;
select a from s.t;
alter table u set schema s;
alter table s.t set schema nope;
"), @"
    error: cannot find relation `t`
      ╭▸ 
    7 │ select a from t;
      │               ━
      ╰╴
    help: a relation with a similar name exists
      ╭╴
    7 - select a from t;
    7 + select a from u;
      ╰╴
    error: relation `u` already exists
      ╭▸ 
    9 │ alter table u set schema s;
      ╰╴                         ━
    error: cannot find schema `nope`
       ╭▸ 
    10 │ alter table s.t set schema nope;
       ╰╴                           ━━━━
    ");
}

#[test]
fn alter_table_rename_column() {
    assert_snapshot!(check("
create table t (a int, b int);
alter table t rename column a to c;
select a from t;
select c from t;
alter table t rename c to b;
alter table t rename column nope to x;
create index i on t (c);
begin;
alter table t rename column c to d;
rollback;
select d from t;
select c from t;
"), @"
    error: cannot find column `a`
      ╭▸ 
    4 │ select a from t;
      │        ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    4 - select a from t;
    4 + select c from t;
      ╰╴
    error: column `t.b` already exists
      ╭▸ 
    6 │ alter table t rename c to b;
      ╰╴                          ━
    error: cannot find column `nope`
      ╭▸ 
    7 │ alter table t rename column nope to x;
      ╰╴                            ━━━━
    error: cannot find column `d`
       ╭▸ 
    12 │ select d from t;
       │        ━
       ╰╴
    help: a column with a similar name exists
       ╭╴
    12 - select d from t;
    12 + select c from t;
       ╰╴
    ");
}

#[test]
fn alter_table_add_column() {
    assert_snapshot!(check("
create table t (a int);
create table r (x int primary key);
alter table t add column b text;
select a, b from t;
alter table t add c int check (c > 0 and nope > 0), add column d int references r (x);
select c, d from t;
alter table t add column a int;
alter table t add column if not exists a int;
alter table t add column e nope_type;
alter table t add column f int collate nope_collation;
alter table t drop column b, add column b int;
select b from t;
alter table t add column g int constraint g_pk primary key;
drop index g_pk;
begin;
alter table t add column h int;
rollback;
select h from t;
"), @"
    error: cannot find column `nope`
      ╭▸ 
    6 │ alter table t add c int check (c > 0 and nope > 0), add column d int references r (x);
      ╰╴                                         ━━━━
    error: column `t.a` already exists
      ╭▸ 
    8 │ alter table t add column a int;
      ╰╴                         ━
    error: cannot find type `nope_type`
       ╭▸ 
    10 │ alter table t add column e nope_type;
       ╰╴                           ━━━━━━━━━
    error: type `int4` does not support collations
       ╭▸ 
    11 │ alter table t add column f int collate nope_collation;
       ╰╴                               ━━━━━━━━━━━━━━━━━━━━━━
    error: cannot find collation `nope_collation`
       ╭▸ 
    11 │ alter table t add column f int collate nope_collation;
       ╰╴                                       ━━━━━━━━━━━━━━
    error: cannot drop index `g_pk` because constraint `g_pk` on table `t` requires it
       ╭▸ 
    15 │ drop index g_pk;
       │            ━━━━
       │
       ╰ help: drop the constraint instead
    error: cannot find column `h`
       ╭▸ 
    19 │ select h from t;
       │        ━
       ╰╴
    help: a column with a similar name exists
       ╭╴
    19 - select h from t;
    19 + select a from t;
       ╰╴
    ");
}

#[test]
fn add_column_if_not_exists_skips_constraints() {
    assert_snapshot!(check("
create table t (c int);
alter table t
  add column if not exists c integer primary key,
  add primary key (c);
alter table t add column if not exists c int not null references nope;
"), @"no diagnostics");
}

#[test]
fn alter_table_alter_column() {
    assert_snapshot!(check("
create table t (a int, b text);
alter table t alter column a type bigint using a::bigint + length(b);
alter table t alter column a set data type nope_type;
alter table t alter column b type text collate nope_collation;
alter table t alter column a type int using nope;
alter table t alter column nope set default 1;
alter table t alter column a set default nope();
alter table t alter column a drop default, alter column b set storage plain;
alter table t alter column a set statistics 100;
alter table t add column c int, alter column c set default 1;
alter table t add column d int, add constraint d_check check (d > 0);
alter table t drop column c, alter column c set default 1;
"), @"
    error: cannot find type `nope_type`
      ╭▸ 
    4 │ alter table t alter column a set data type nope_type;
      ╰╴                                           ━━━━━━━━━
    error: cannot find collation `nope_collation`
      ╭▸ 
    5 │ alter table t alter column b type text collate nope_collation;
      ╰╴                                               ━━━━━━━━━━━━━━
    error: cannot find column `nope`
      ╭▸ 
    6 │ alter table t alter column a type int using nope;
      ╰╴                                            ━━━━
    error: cannot find column `nope`
      ╭▸ 
    7 │ alter table t alter column nope set default 1;
      ╰╴                           ━━━━
    error: cannot find function `nope()`
      ╭▸ 
    8 │ alter table t alter column a set default nope();
      ╰╴                                         ━━━━
    error: cannot find column `c`
       ╭▸ 
    13 │ alter table t drop column c, alter column c set default 1;
       ╰╴                                          ━
    ");
}

#[test]
fn alter_table_alter_column_not_null() {
    assert_snapshot!(check("
create table t (a int);
alter table t alter column a set not null;
alter table t drop constraint t_a_not_null;
alter table t alter column a set not null;
alter table t alter column a drop not null;
alter table t drop constraint t_a_not_null;
"), @"
    error: cannot find constraint `t_a_not_null`
      ╭▸ 
    7 │ alter table t drop constraint t_a_not_null;
      ╰╴                              ━━━━━━━━━━━━
    ");
}

#[test]
fn alter_table_alter_column_type_changes_column() {
    assert_snapshot!(check("
create table t (a int);
create function f(text) returns int language sql as 'select 1';
select f(a) from t;
alter table t alter column a type text;
select f(a) from t;
begin;
alter table t alter column a type int using a::int;
rollback;
select f(a) from t;
"), @"
    error: mismatched types for argument `$1` of `f`
      ╭▸ 
    4 │ select f(a) from t;
      │          ━
      │
      ╰ note: expected `text`, found `int4`
    ");
}

#[test]
fn alter_table_alter_type_before_add_column() {
    assert_snapshot!(check("
create table t (a int);
create table u (a int);
alter table t add column x int, alter column x type text;
alter table u drop column a, alter column a type text;
alter table t alter column a type text, add column b int, alter column b set default 1;
"), @"
    error: cannot find column `x`
      ╭▸ 
    4 │ alter table t add column x int, alter column x type text;
      ╰╴                                             ━
    error: cannot find column `a`
      ╭▸ 
    5 │ alter table u drop column a, alter column a type text;
      ╰╴                                          ━
    ");
}

#[test]
fn duplicate_column() {
    assert_snapshot!(check("
create table p (a int);
create table l (b int);
create table t (a int, a int);
create table c (a int, b int) inherits (p);
create table m (b int, like l);
create table n (like l, b int);
"), @"
    error: column `a` specified more than once
      ╭▸ 
    4 │ create table t (a int, a int);
      ╰╴                       ━
    error: column `b` specified more than once
      ╭▸ 
    6 │ create table m (b int, like l);
      ╰╴                       ━━━━━━
    error: column `b` specified more than once
      ╭▸ 
    7 │ create table n (like l, b int);
      ╰╴                        ━
    ");
}

#[test]
fn drop_table_wrong_kind_multiple_targets() {
    assert_snapshot!(check("
create table t (a int);
create view v as select 1;
drop table t, v;
"), @"
    error: `v` is not a table
      ╭▸ 
    4 │ drop table t, v;
      │               ━
      │
      ╰ help: use `drop view` to drop a view
    ");
}

#[test]
fn table_member_of_itself() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
);
alter table t add column c t;
alter table t add column d t[];
alter table t alter column b type t;
create table p (a int);
create table c () inherits (p);
alter table p add column e c;
create table ok (a int);
create table ok2 (b ok);
alter table ok add column c int;
select c, d, e from t, p;"), @"
    error: composite type `t` cannot be made a member of itself
      ╭▸ 
    6 │ alter table t add column c t;
      ╰╴                           ━
    error: composite type `t` cannot be made a member of itself
      ╭▸ 
    7 │ alter table t add column d t[];
      ╰╴                           ━━━
    error: composite type `t` cannot be made a member of itself
      ╭▸ 
    8 │ alter table t alter column b type t;
      ╰╴                                  ━
    error: composite type `c` cannot be made a member of itself
       ╭▸ 
    11 │ alter table p add column e c;
       ╰╴                           ━
    error: cannot find column `c`
       ╭▸ 
    15 │ select c, d, e from t, p;
       │        ━
       ╰╴
    help: a column with a similar name exists
       ╭╴
    15 - select c, d, e from t, p;
    15 + select t.a, d, e from t, p;
       ╰╴
    error: cannot find column `d`
       ╭▸ 
    15 │ select c, d, e from t, p;
       │           ━
       ╰╴
    help: a column with a similar name exists
       ╭╴
    15 - select c, d, e from t, p;
    15 + select c, t.a, e from t, p;
       ╰╴
    error: cannot find column `e`
       ╭▸ 
    15 │ select c, d, e from t, p;
       │              ━
       ╰╴
    help: a column with a similar name exists
       ╭╴
    15 - select c, d, e from t, p;
    15 + select c, d, t.a from t, p;
       ╰╴
    ");
}

#[test]
fn alter_column_type_without_using() {
    assert_snapshot!(check("
create table t (
  a text,
  b int,
  c int[],
  d date,
  e text[],
  f bool,
  g varchar(10),
  h numeric,
  i json,
  j point
);
alter table t alter column a type int;
alter table t alter column b type text;
alter table t alter column b type bigint;
alter table t alter column c type bigint[];
alter table t alter column c type text[];
alter table t alter column d type timestamp;
alter table t alter column e type int[];
alter table t alter column f type int;
alter table t alter column g type varchar(20);
alter table t alter column h type int;
alter table t alter column i type jsonb;
alter table t alter column a type int using a::int;
alter table t alter column j type int;
"), @"
    error: cannot automatically convert column `a` to type `int4`
       ╭▸ 
    14 │ alter table t alter column a type int;
       │                                   ━━━
       ╰╴
    help: convert the existing values with an explicit cast
       ╭╴
    14 │ alter table t alter column a type int using a::int4;
       ╰╴                                      +++++++++++++
    error: cannot automatically convert column `b` to type `int8`
       ╭▸ 
    16 │ alter table t alter column b type bigint;
       │                                   ━━━━━━
       ╰╴
    help: convert the existing values with an explicit cast
       ╭╴
    16 │ alter table t alter column b type bigint using b::int8;
       ╰╴                                         +++++++++++++
    error: cannot automatically convert column `e` to type `int4[]`
       ╭▸ 
    20 │ alter table t alter column e type int[];
       │                                   ━━━━━
       ╰╴
    help: convert the existing values with an explicit cast
       ╭╴
    20 │ alter table t alter column e type int[] using e::int4[];
       ╰╴                                        +++++++++++++++
    error: cannot automatically convert column `f` to type `int4`
       ╭▸ 
    21 │ alter table t alter column f type int;
       │                                   ━━━
       ╰╴
    help: convert the existing values with an explicit cast
       ╭╴
    21 │ alter table t alter column f type int using f::int4;
       ╰╴                                      +++++++++++++
    error: cannot automatically convert column `j` to type `int4`
       ╭▸ 
    26 │ alter table t alter column j type int;
       │                                   ━━━
       │
       ╰ help: add a `using` clause that converts the existing values
    ");
}

#[test]
fn drop_column_cascade_generated() {
    assert_snapshot!(check("
create table t (
  a int,
  g int generated always as (a * 2) stored
);
alter table t drop column a cascade;
alter table t add column g int;
create table u (
  a int,
  g int generated always as (a * 2) stored,
  h int
);
alter table u rename column a to b;
alter table u drop column b cascade;
select h from u;
select g from u;
"), @"
    error: cannot find column `g`
       ╭▸ 
    16 │ select g from u;
       │        ━
       ╰╴
    help: a column with a similar name exists
       ╭╴
    16 - select g from u;
    16 + select h from u;
       ╰╴
    ");
}

#[test]
fn alter_table_using_sees_original_table() {
    assert_snapshot!(check("
create table t (
  f1 int,
  f2 int,
  f3 text
);
alter table t alter f1 type text, alter f2 type bigint using f1 * 10;
create table u (
  f1 int,
  f2 int,
  f3 text
);
alter table u alter f1 type text using f2 || f3, drop column f3;
select f3 from u;
alter table u alter f2 type text using f1 * 10;
"), @"
    error: cannot find column `f3`
       ╭▸ 
    14 │ select f3 from u;
       │        ━━
       ╰╴
    help: a column with a similar name exists
       ╭╴
    14 - select f3 from u;
    14 + select f1 from u;
       ╰╴
    error: cannot find operator `text * int4`
       ╭▸ 
    15 │ alter table u alter f2 type text using f1 * 10;
       │                                           ━
       │
       ╰ help: consider adding explicit type casts
    ");
}

#[test]
fn if_not_exists_skips_references() {
    assert_snapshot!(check("
create table t (a int);
create table if not exists t (a int) tablespace nosuch;
create table if not exists t partition of nosuch for values in (1);
create table if not exists t as execute nosuch;
create foreign data wrapper w;
create server s foreign data wrapper w;
create server if not exists s foreign data wrapper nosuch;
create foreign table ft () server s;
create foreign table if not exists ft () server nosuch;
create materialized view mv as
  select 1;
create materialized view if not exists mv
  using nosuch
  as
  select 1;
"), @"no diagnostics");
}

#[test]
fn if_exists_skips_references() {
    assert_snapshot!(check("
alter table if exists nosuch detach partition other;
alter table if exists nosuch set schema nosuch_schema;
alter sequence if exists nosuch owned by nosuch.a;
alter view if exists nosuch set schema nosuch_schema;
alter foreign table if exists nosuch set schema nosuch_schema;
"), @"no diagnostics");
}

#[test]
fn rename_through_other_relation_kind() {
    assert_snapshot!(check("
create table t (a int);
alter index t rename to u;
alter view u rename a to b;
alter foreign table u rename b to c;
alter materialized view u rename c to d;
create sequence s;
alter table s rename last_value to x;
"), @"
    error: `s` is not a table, view, materialized view, or foreign table
      ╭▸ 
    8 │ alter table s rename last_value to x;
      ╰╴            ━
    ");
}

#[test]
fn typed_table_row_type() {
    assert_snapshot!(check("
create type person_type as (
  name text
);
create type other_type as (
  name text
);
create function namelen(person_type) returns int
  language sql
  as $$ select length($1.name) $$;
create function othlen(other_type) returns int
  language sql
  as $$ select length($1.name) $$;
create table persons
  of person_type;
select namelen(persons) from persons;
select othlen(persons) from persons;
"), @"
    error: mismatched types for argument `$1` of `othlen`
       ╭▸ 
    17 │ select othlen(persons) from persons;
       │               ━━━━━━━
       │
       ╰ note: expected `other_type`, found `persons`
    ");
}

#[test]
fn like_including_generated_and_identity() {
    assert_snapshot!(check("
create function f(int) returns int immutable language sql as $$select $1$$;
create table t (a int, b int generated always as (f(a)) stored);
create table u (like t including generated);
drop function f(int) cascade;
alter table u add column b int;

create table t2 (a int generated always as identity);
create table u2 (like t2 including identity);
select nextval('u2_a_seq');
alter sequence u2_a_seq restart;

create table u3 (like t2 including all);
select nextval('u3_a_seq');
"), @"no diagnostics");
}

#[test]
fn alter_table_on_matview_and_index() {
    assert_snapshot!(check("
create table t (f1 text);
create materialized view m as select f1 as x from t;

alter table only m alter column x set compression lz4;
alter table m alter column x set storage plain;
alter table m alter column x set statistics 100;
alter table m alter column x set (n_distinct = 10);
alter table m set (fillfactor = 50);

create index i on m (x);
alter table m cluster on i;
alter table i set (fillfactor = 50);
"), @"no diagnostics");
}

#[test]
fn truncate_not_enforced_foreign_key() {
    assert_snapshot!(check("
create table p1 (a int primary key);
create table c1 (
  a int,
  foreign key (a) references p1 not enforced
);
truncate p1;
truncate p1 restrict;

create table p2 (a int primary key);
create table c2 (
  a int,
  constraint fk foreign key (a) references p2
);
alter table c2 alter constraint fk not enforced;
truncate p2;

create table p3 (a int primary key);
create table c3 (
  a int,
  constraint fk foreign key (a) references p3 not enforced
);
begin;
alter table c3 alter constraint fk enforced;
rollback;
truncate p3;
alter table c3 alter constraint fk enforced;
truncate p3;

create table p4 (a int primary key);
create table c4 (a int references p4 not enforced);
create function tf() returns trigger
  language plpgsql
  as $$begin return null; end$$;
create trigger tr
  after insert
  on p4
  for each row
  execute function tf();
drop trigger tr on p4;
truncate p4;

create table p5 (a int primary key) partition by range (a);
create table c5 (a int references p5 not enforced);
truncate p5;
"), @"
    error: cannot truncate `p2` because a foreign key references it
       ╭▸ 
    16 │ truncate p2;
       │          ━━
       │
       ╰ note: table `c2` references `p2`
    help: truncate `c2` at the same time, or use `cascade`
       ╭╴
    16 │ truncate p2 cascade;
       ╰╴            +++++++
    error: cannot truncate `p3` because a foreign key references it
       ╭▸ 
    28 │ truncate p3;
       │          ━━
       │
       ╰ note: table `c3` references `p3`
    help: truncate `c3` at the same time, or use `cascade`
       ╭╴
    28 │ truncate p3 cascade;
       ╰╴            +++++++
    error: cannot truncate `p4` because a foreign key references it
       ╭▸ 
    41 │ truncate p4;
       │          ━━
       │
       ╰ note: table `c4` references `p4`
    help: truncate `c4` at the same time, or use `cascade`
       ╭╴
    41 │ truncate p4 cascade;
       ╰╴            +++++++
    error: cannot truncate `p5` because a foreign key references it
       ╭▸ 
    45 │ truncate p5;
       │          ━━
       │
       ╰ note: table `c5` references `p5`
    help: truncate `c5` at the same time, or use `cascade`
       ╭╴
    45 │ truncate p5 cascade;
       ╰╴            +++++++
    ");
}

#[test]
fn generated_column_type_mismatch() {
    assert_snapshot!(check("
create table g1 (
  a int,
  b int generated always as (a > 1) stored
);
create table g2 (
  a int,
  b int generated always as (a > 1) virtual
);
create table g3 (
  a int,
  b int generated always as ('1'::text) stored
);
create table g4 (
  a int,
  b bool generated always as ('x') stored
);

create table g5 (
  a int,
  b bigint generated always as (a * 2) stored
);
create table g6 (
  a int,
  b text generated always as (a > 1) stored
);
create table g7 (
  a int,
  b varchar(3) generated always as ('toolong') stored
);
"), @"
    error: mismatched types for generation expression of column `b`
      ╭▸ 
    4 │   b int generated always as (a > 1) stored
      │                              ━━━━━
      │
      ╰ note: expected `int4`, found `bool`
    help: cast the expression to the column's type
      ╭╴
    4 │   b int generated always as ((a > 1)::int4) stored
      ╰╴                             +     +++++++
    error: mismatched types for generation expression of column `b`
      ╭▸ 
    8 │   b int generated always as (a > 1) virtual
      │                              ━━━━━
      │
      ╰ note: expected `int4`, found `bool`
    help: cast the expression to the column's type
      ╭╴
    8 │   b int generated always as ((a > 1)::int4) virtual
      ╰╴                             +     +++++++
    error: mismatched types for generation expression of column `b`
       ╭▸ 
    12 │   b int generated always as ('1'::text) stored
       │                              ━━━━━━━━━
       │
       ╰ note: expected `int4`, found `text`
    help: cast the expression to the column's type
       ╭╴
    12 │   b int generated always as ('1'::text::int4) stored
       ╰╴                                      ++++++
    error: invalid input value `x` for type `bool`
       ╭▸ 
    16 │   b bool generated always as ('x') stored
       │                               ━━━
       │
       ╰ note: expected one of `true`, `false`, `yes`, `no`, `on`, `off`, `1`, or `0`
    ");
}

#[test]
fn alter_type_dependent_expressions() {
    assert_snapshot!(check("
create table t (
  a int check (a > 0),
  b int
);
alter table t alter a type text;

create table i (
  a int,
  b int
);
create index i_expr on i ((a + 1));
alter table i alter a type text;

create table p (a int);
create index p_pred on p (a) where a > 0;
alter table p alter a type text;

create table j (a int unique);
alter table j alter a type json using a::text::json;

create table h (a int);
create index h_hash
  on h using hash (a);
alter table h alter a type point using point(a, a);

create table o (a text);
create index o_pattern on o (a text_pattern_ops);
alter table o alter a type int using a::int;

create table s (
  a int,
  b int
);
create statistics s_expr on (a + 1) from s;
alter table s alter a type text;

create table m (
  a int,
  b int
);
create statistics m_cols (ndistinct) on a, b from m;
alter table m alter a type json using a::text::json;

create table r (a int check (a > 0));
alter table r rename a to c;
alter table r alter c type text;

create table ok1 (a int check (a > 0));
alter table ok1 alter a type bigint;

create table ok2 (
  a int,
  b int
);
create index ok2_idx on ok2 (a int4_ops);
alter table ok2 alter a type text;

create table ok3 (a text);
create index ok3_idx on ok3 (a text_pattern_ops);
alter table ok3 alter a type varchar;

create table ok4 (a int check (a > 0));
alter table ok4 drop constraint ok4_a_check;
alter table ok4 alter a type text;

create table ok6 (
  p point,
  exclude using gist (p with ~=)
);
alter table ok6 alter p type box using box(p, p);

create table ok5 (
  a int,
  b int
);
create index ok5_idx on ok5 ((a + 1));
drop index ok5_idx;
alter table ok5 alter a type text;
"), @"
    error: cannot change type of column `a` to `text`
      ╭▸ 
    6 │ alter table t alter a type text;
      │                            ━━━━
      │
      ╰ note: check constraint `t_a_check` would need operator `text > int4`, which does not exist
    error: cannot change type of column `a` to `text`
       ╭▸ 
    13 │ alter table i alter a type text;
       │                            ━━━━
       │
       ╰ note: index `i_expr` would need operator `text + int4`, which does not exist
    error: cannot change type of column `a` to `text`
       ╭▸ 
    17 │ alter table p alter a type text;
       │                            ━━━━
       │
       ╰ note: index `p_pred` would need operator `text > int4`, which does not exist
    error: cannot change type of column `a` to `json`
       ╭▸ 
    20 │ alter table j alter a type json using a::text::json;
       │                            ━━━━
       │
       ╰ note: index `j_a_key` needs a default `btree` operator class, but type `json` has none
    error: cannot change type of column `a` to `point`
       ╭▸ 
    25 │ alter table h alter a type point using point(a, a);
       │                            ━━━━━
       │
       ╰ note: index `h_hash` needs a default `hash` operator class, but type `point` has none
    error: cannot change type of column `a` to `int4`
       ╭▸ 
    29 │ alter table o alter a type int using a::int;
       │                            ━━━
       │
       ╰ note: operator class `text_pattern_ops` of index `o_pattern` does not accept type `int4`
    error: cannot change type of column `a` to `text`
       ╭▸ 
    36 │ alter table s alter a type text;
       │                            ━━━━
       │
       ╰ note: statistics object `s_expr` would need operator `text + int4`, which does not exist
    error: cannot change type of column `a` to `json`
       ╭▸ 
    43 │ alter table m alter a type json using a::text::json;
       │                            ━━━━
       │
       ╰ note: statistics object `m_cols` needs a default `btree` operator class, but type `json` has none
    error: cannot change type of column `c` to `text`
       ╭▸ 
    47 │ alter table r alter c type text;
       │                            ━━━━
       │
       ╰ note: check constraint `r_a_check` would need operator `text > int4`, which does not exist
    ");
}

#[test]
fn temporary_table_logged_status() {
    assert_snapshot!(check("
create temp table t (a int);
alter table t set unlogged;
alter table t set logged;

create table u (a int);
alter table u set unlogged;
"), @"
    error: cannot change the logged status of temporary table `t`
      ╭▸ 
    3 │ alter table t set unlogged;
      ╰╴              ━━━━━━━━━━━━
    error: cannot change the logged status of temporary table `t`
      ╭▸ 
    4 │ alter table t set logged;
      ╰╴              ━━━━━━━━━━
    ");
}

#[test]
fn generated_column_type_using() {
    assert_snapshot!(check("
create table t (
  a int,
  b int generated always as (a) stored,
  c int generated always as (a) virtual
);
alter table t alter b type bigint using a;
alter table t alter c type bigint using a;

alter table t alter b type bigint;
create table u (a int);
alter table u alter a type bigint using a;
"), @"
    error: cannot use `using` when changing the type of generated column `b`
      ╭▸ 
    7 │ alter table t alter b type bigint using a;
      ╰╴                                  ━━━━━━━
    error: cannot use `using` when changing the type of generated column `c`
      ╭▸ 
    8 │ alter table t alter c type bigint using a;
      ╰╴                                  ━━━━━━━
    ");
}

#[test]
fn drop_expression_virtual_column() {
    assert_snapshot!(check("
create table t (
  a int,
  b int generated always as (a) virtual,
  c int generated always as (a) stored
);
alter table t alter b drop expression;

alter table t alter c drop expression;
"), @"
    error: cannot drop the expression of virtual generated column `b`
      ╭▸ 
    7 │ alter table t alter b drop expression;
      │                       ━━━━━━━━━━━━━━━
      │
      ╰ help: use `set expression` to change it, or drop the column
    ");
}

#[test]
fn alter_column_type_twice() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
);
alter table t alter a type bigint, alter a type text;
alter table t alter b type bigint, alter b type bigint;

alter table t alter a type int, alter b type int;
"), @"
    error: cannot change the type of column `a` twice
      ╭▸ 
    6 │ alter table t alter a type bigint, alter a type text;
      ╰╴                                         ━
    error: cannot change the type of column `b` twice
      ╭▸ 
    7 │ alter table t alter b type bigint, alter b type bigint;
      ╰╴                                         ━
    ");
}

#[test]
fn reset_option_value() {
    assert_snapshot!(check("
create table t (a int);
create index i on t (a);
create view v as
  select 1;
alter table t reset (fillfactor = 12);
alter table t alter a reset (n_distinct = 1);
alter index i reset (fillfactor = 12);
alter view v reset (security_barrier = true);

alter table t reset (fillfactor);
"), @"
    error: `reset` options cannot have values
      ╭▸ 
    6 │ alter table t reset (fillfactor = 12);
      │                      ━━━━━━━━━━━━━━━
      │
      ╰ help: remove the value
    error: `reset` options cannot have values
      ╭▸ 
    7 │ alter table t alter a reset (n_distinct = 1);
      │                              ━━━━━━━━━━━━━━
      │
      ╰ help: remove the value
    error: `reset` options cannot have values
      ╭▸ 
    8 │ alter index i reset (fillfactor = 12);
      │                      ━━━━━━━━━━━━━━━
      │
      ╰ help: remove the value
    error: `reset` options cannot have values
      ╭▸ 
    9 │ alter view v reset (security_barrier = true);
      │                     ━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: remove the value
    ");
}

#[test]
fn replica_identity_column_nullable() {
    assert_snapshot!(check("
create table t (
  a int not null,
  b int not null
);
create unique index i on t (a);
alter table t replica identity using index i;
alter table t alter a drop not null;

alter table t alter b drop not null;
alter table t replica identity default;
alter table t alter a drop not null;
"), @"
    error: cannot drop `not null` from column `a` because replica identity index `i` uses it
      ╭▸ 
    8 │ alter table t alter a drop not null;
      ╰╴                      ━━━━━━━━━━━━━
    ");
}

#[test]
fn replica_identity_rollback() {
    assert_snapshot!(check("
create table t (
  a int not null,
  b int not null
);
create unique index i on t (a);
create unique index j on t (b);
alter table t replica identity using index i;
begin;
alter table t replica identity using index j;
rollback;
alter table t alter a drop not null;

begin;
alter table t replica identity default;
rollback;
alter table t alter a drop not null;

alter table t alter b drop not null;
"), @"
    error: cannot drop `not null` from column `a` because replica identity index `i` uses it
       ╭▸ 
    12 │ alter table t alter a drop not null;
       ╰╴                      ━━━━━━━━━━━━━
    error: cannot drop `not null` from column `a` because replica identity index `i` uses it
       ╭▸ 
    17 │ alter table t alter a drop not null;
       ╰╴                      ━━━━━━━━━━━━━
    ");
}

#[test]
fn alter_column_type_used_by_trigger() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
);
create trigger tr
  before update of a
  on t
  for each row
  execute function suppress_redundant_updates_trigger();
alter table t alter a type bigint;
create trigger tw
  before update
  on t
  for each row
  when (new.b > 0)
  execute function suppress_redundant_updates_trigger();
alter table t alter b type bigint;

create table p (a int);
create policy pp on p using (a > 0);
alter table p alter a type bigint;
create table f (a int);
create function g() returns int
  language sql
  begin atomic
    select a from f;
  end;
alter table f alter a type bigint;

create table u (a int);
create trigger tu
  before update
  on u
  for each row
  execute function suppress_redundant_updates_trigger();
alter table u alter a type bigint;
"), @"
    error: cannot alter type of column `a` because other objects depend on it
       ╭▸ 
    11 │ alter table t alter a type bigint;
       │                     ━
       │
       ╰ note: trigger `tr` depends on column `a`
    error: cannot alter type of column `b` because other objects depend on it
       ╭▸ 
    18 │ alter table t alter b type bigint;
       │                     ━
       │
       ╰ note: trigger `tw` depends on column `b`
    error: cannot alter type of column `a` because other objects depend on it
       ╭▸ 
    22 │ alter table p alter a type bigint;
       │                     ━
       │
       ╰ note: policy `pp` depends on column `a`
    error: cannot alter type of column `a` because other objects depend on it
       ╭▸ 
    29 │ alter table f alter a type bigint;
       │                     ━
       │
       ╰ note: function `g` depends on column `a`
    ");
}

#[test]
fn alter_column_type_rebuilds_exclusion_constraint() {
    assert_snapshot!(check("
create table t (
  a int4range,
  exclude using gist (a with &&)
);
alter table t alter a type int using lower(a);

create table u (
  a int4range,
  exclude using gist (a with &&)
);
alter table u alter a type int8range using int8range(lower(a), upper(a));
"), @"
    error: cannot change type of column `a` to `int4`
      ╭▸ 
    6 │ alter table t alter a type int using lower(a);
      │                            ━━━
      │
      ╰ note: exclusion constraint `t_a_excl` needs a default `gist` operator class, but type `int4` has none
    ");
}

#[test]
fn alter_table_row_type_used_by_column() {
    assert_snapshot!(check("
create table t (x int);
create table u (a t);
alter table t add z int default 1;
alter table t add z serial;
alter table t add z int generated always as identity;
alter table t alter x type bigint;
create table v (x int);
create table w (a v[]);
alter table v alter x type bigint;

alter table t add y int;
alter table t add y2 int default null;
alter table t add y3 int default (null);

create table p (x int) partition by list (x);
create table q (a p);
alter table p add z int default 1;
"), @"
    error: cannot alter table `t` because column `u.a` uses its row type
      ╭▸ 
    4 │ alter table t add z int default 1;
      ╰╴              ━━━━━━━━━━━━━━━━━━━
    error: cannot alter table `t` because column `u.a` uses its row type
      ╭▸ 
    5 │ alter table t add z serial;
      ╰╴              ━━━━━━━━━━━━
    error: cannot alter table `t` because column `u.a` uses its row type
      ╭▸ 
    6 │ alter table t add z int generated always as identity;
      ╰╴              ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cannot alter table `t` because column `u.a` uses its row type
      ╭▸ 
    7 │ alter table t alter x type bigint;
      ╰╴              ━━━━━━━━━━━━━━━━━━━
    error: cannot alter table `v` because column `w.a` uses its row type
       ╭▸ 
    10 │ alter table v alter x type bigint;
       ╰╴              ━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn alter_table_row_type_used_by_expression() {
    assert_snapshot!(check("
create table t (a int);
create table u (
  x int,
  check ((null::t).a is null)
);
alter table t alter a type int8;
create table v (a int);
create view w as
  select null::v as r;
alter table v add z int default 1;

create table p (a int);
create view q as
  select a from p;
alter table p add z int default 1;
"), @"
    error: cannot alter table `t` because constraint `u_check` uses its row type
      ╭▸ 
    7 │ alter table t alter a type int8;
      ╰╴              ━━━━━━━━━━━━━━━━━
    error: cannot alter table `v` because view `w` uses its row type
       ╭▸ 
    11 │ alter table v add z int default 1;
       ╰╴              ━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn system_catalog_modification() {
    assert_snapshot!(check("
create index on pg_class (oid);
alter table pg_class add column z int;
create trigger t
  before insert
  on pg_class
  for each row
  execute function suppress_redundant_updates_trigger();
create rule r as on insert
  to pg_class
  do nothing;
create policy p on pg_class using (true);
create statistics s on relname, relnamespace from pg_class;
truncate pg_class;
drop table pg_class;

select relname from pg_class;
comment on table pg_class is 'x';
create index on information_schema.sql_features (feature_id);
"), @"
    error: cannot modify system catalog `pg_class`
      ╭▸ 
    2 │ create index on pg_class (oid);
      ╰╴                ━━━━━━━━
    error: cannot modify system catalog `pg_class`
      ╭▸ 
    3 │ alter table pg_class add column z int;
      ╰╴            ━━━━━━━━
    error: cannot modify system catalog `pg_class`
      ╭▸ 
    6 │   on pg_class
      ╰╴  ━━━━━━━━━━━
    error: cannot modify system catalog `pg_class`
       ╭▸ 
    10 │   to pg_class
       ╰╴     ━━━━━━━━
    error: cannot modify system catalog `pg_class`
       ╭▸ 
    12 │ create policy p on pg_class using (true);
       ╰╴                ━━━━━━━━━━━
    error: cannot modify system catalog `pg_class`
       ╭▸ 
    13 │ create statistics s on relname, relnamespace from pg_class;
       ╰╴                                                  ━━━━━━━━
    error: cannot modify system catalog `pg_class`
       ╭▸ 
    14 │ truncate pg_class;
       ╰╴         ━━━━━━━━
    error: cannot modify system catalog `pg_class`
       ╭▸ 
    15 │ drop table pg_class;
       ╰╴           ━━━━━━━━
    ");
}

#[test]
fn create_relation_in_pg_catalog() {
    assert_snapshot!(check("
create table pg_catalog.t (a int);
create view pg_catalog.v as
  select 1;
create sequence pg_catalog.s;
create materialized view pg_catalog.m as
  select 1;
create type pg_catalog.c as (
  a int
);
create table pg_catalog.u as
  select 1;
set search_path = pg_catalog;
create table w (a int);
reset search_path;

create function pg_catalog.f() returns int
  language sql
  return 1;
create domain pg_catalog.d as int;
create type pg_catalog.e as enum (
  'a'
);
create temp table x (a int);
"), @"
    error: cannot create `pg_catalog.t`
      ╭▸ 
    2 │ create table pg_catalog.t (a int);
      ╰╴                        ━
    error: cannot create `pg_catalog.v`
      ╭▸ 
    3 │ create view pg_catalog.v as
      ╰╴                       ━
    error: cannot create `pg_catalog.s`
      ╭▸ 
    5 │ create sequence pg_catalog.s;
      ╰╴                           ━
    error: cannot create `pg_catalog.m`
      ╭▸ 
    6 │ create materialized view pg_catalog.m as
      ╰╴                                    ━
    error: cannot create `pg_catalog.c`
      ╭▸ 
    8 │ create type pg_catalog.c as (
      ╰╴                       ━
    error: cannot create `pg_catalog.u`
       ╭▸ 
    11 │ create table pg_catalog.u as
       ╰╴                        ━
    error: cannot create `pg_catalog.w`
       ╭▸ 
    14 │ create table w (a int);
       ╰╴             ━
    ");
}

#[test]
fn repack_column_list_without_analyze() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
);
repack (verbose) t (a);
repack t (a);
repack (analyze false) t (a);

repack (analyze) t (a);
repack (analyze true, verbose) t (a);
repack t;
"), @"
    error: a column list requires the `analyze` option
      ╭▸ 
    6 │ repack (verbose) t (a);
      │                    ━━━
      │
      ╰ help: add `analyze` to the options, like `repack (analyze) t (a)`
    error: a column list requires the `analyze` option
      ╭▸ 
    7 │ repack t (a);
      │          ━━━
      │
      ╰ help: add `analyze` to the options, like `repack (analyze) t (a)`
    error: a column list requires the `analyze` option
      ╭▸ 
    8 │ repack (analyze false) t (a);
      │                          ━━━
      │
      ╰ help: add `analyze` to the options, like `repack (analyze) t (a)`
    ");
}

#[test]
fn system_column_misuse() {
    assert_snapshot!(check("
create table t (a int);
create table p (a int primary key);

update t set ctid = null;
insert into p values (1) on conflict (a) do update set ctid = null;
insert into t (xmin) values (1);

alter table t rename column ctid to x;
alter table t drop column ctid;
alter table t alter column xmin type int;
alter table t alter column ctid set not null;
alter table t add foreign key (xmin) references p;

create publication pub for table t (ctid);
"), @"
    error: cannot assign to system column `ctid`
      ╭▸ 
    5 │ update t set ctid = null;
      ╰╴             ━━━━
    error: cannot assign to system column `ctid`
      ╭▸ 
    6 │ insert into p values (1) on conflict (a) do update set ctid = null;
      ╰╴                                                       ━━━━
    error: cannot assign to system column `xmin`
      ╭▸ 
    7 │ insert into t (xmin) values (1);
      ╰╴               ━━━━
    error: cannot rename system column `ctid`
      ╭▸ 
    9 │ alter table t rename column ctid to x;
      ╰╴                            ━━━━
    error: cannot drop system column `ctid`
       ╭▸ 
    10 │ alter table t drop column ctid;
       ╰╴                          ━━━━
    error: cannot alter system column `xmin`
       ╭▸ 
    11 │ alter table t alter column xmin type int;
       ╰╴                           ━━━━
    error: cannot alter system column `ctid`
       ╭▸ 
    12 │ alter table t alter column ctid set not null;
       ╰╴                           ━━━━
    error: cannot use system column `xmin` in a foreign key
       ╭▸ 
    13 │ alter table t add foreign key (xmin) references p;
       ╰╴                               ━━━━
    error: cannot use system column `ctid` in a publication column list
       ╭▸ 
    15 │ create publication pub for table t (ctid);
       ╰╴                                    ━━━━
    ");
}

#[test]
fn serial_array() {
    assert_snapshot!(check("
create table t (a serial[]);
create table u (a bigserial[][]);
"), @"
    error: arrays of `serial` are not supported
      ╭▸ 
    2 │ create table t (a serial[]);
      ╰╴                  ━━━━━━━━
    error: arrays of `bigserial` are not supported
      ╭▸ 
    3 │ create table u (a bigserial[][]);
      ╰╴                  ━━━━━━━━━━━━━
    ");
}

#[test]
fn compression_method_and_statistics_target() {
    assert_snapshot!(check(r#"
create table t (a text compression bogus, b text compression default, c text compression "pglz");
alter table t alter column a set compression nope;
alter table t add column d text compression nope;
alter table t alter column a set compression lz4;

alter table t alter column a set statistics -5;
alter table t alter column a set statistics -1;
alter table t alter column a set statistics 10000;
"#), @r#"
    error: unknown compression method `bogus`
      ╭▸ 
    2 │ create table t (a text compression bogus, b text compression default, c text compression "pglz");
      │                                    ━━━━━
      │
      ╰ help: valid compression methods are `pglz`, `lz4`, and `default`
    error: unknown compression method `nope`
      ╭▸ 
    3 │ alter table t alter column a set compression nope;
      │                                              ━━━━
      │
      ╰ help: valid compression methods are `pglz`, `lz4`, and `default`
    error: unknown compression method `nope`
      ╭▸ 
    4 │ alter table t add column d text compression nope;
      │                                             ━━━━
      │
      ╰ help: valid compression methods are `pglz`, `lz4`, and `default`
    error: statistics target `-5` is too low
      ╭▸ 
    7 │ alter table t alter column a set statistics -5;
      │                                             ━━
      │
      ╰ help: use a value of at least -1, where -1 means the default target
    "#);
}

#[test]
fn conflicting_column_clauses() {
    assert_snapshot!(check("
create table t1 (a int default 1 generated always as identity);
create table t2 (a serial generated always as identity);
create table t3 (a int);
alter table t3 add column b int default 1 generated by default as identity;
create table t5 (a int, b int default 1 generated always as (a) stored);
create table t6 (a int, b int default 1 generated always as (a) virtual);
create table t7 (a int generated always as identity generated always as (1) stored);
create table t8 (a int generated always as (1) stored generated by default as identity);

create table t4 (a bigserial, b int generated always as identity);
"), @"
    error: column `a` has both a default and an identity specification
      ╭▸ 
    2 │ create table t1 (a int default 1 generated always as identity);
      ╰╴                                 ━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: column `a` has both a default and an identity specification
      ╭▸ 
    3 │ create table t2 (a serial generated always as identity);
      ╰╴                          ━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: column `b` has both a default and an identity specification
      ╭▸ 
    5 │ alter table t3 add column b int default 1 generated by default as identity;
      ╰╴                                          ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: column `b` has both a default and a generation expression
      ╭▸ 
    6 │ create table t5 (a int, b int default 1 generated always as (a) stored);
      ╰╴                                        ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: column `b` has both a default and a generation expression
      ╭▸ 
    7 │ create table t6 (a int, b int default 1 generated always as (a) virtual);
      ╰╴                                        ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: column `a` has both an identity specification and a generation expression
      ╭▸ 
    8 │ create table t7 (a int generated always as identity generated always as (1) stored);
      ╰╴                                                    ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: column `a` has both an identity specification and a generation expression
      ╭▸ 
    9 │ create table t8 (a int generated always as (1) stored generated by default as identity);
      ╰╴                                                      ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn identity_column_type() {
    assert_snapshot!(check("
create domain d as int;

create table t1 (a text generated always as identity);
create table t2 (a d generated always as identity);
create table t3 (a numeric not null);
alter table t3 alter column a add generated always as identity;

create table t4 (a int8 generated always as identity, b int2 generated by default as identity, c int generated always as identity);
"), @"
    error: identity column `a` must have an integer type
      ╭▸ 
    4 │ create table t1 (a text generated always as identity);
      │                                   ━━━━━━━━━━━━━━━━━━
      │
      ╰ help: use `smallint`, `integer`, or `bigint`
    error: identity column `a` must have an integer type
      ╭▸ 
    5 │ create table t2 (a d generated always as identity);
      │                                ━━━━━━━━━━━━━━━━━━
      │
      ╰ help: use `smallint`, `integer`, or `bigint`
    error: identity column `a` must have an integer type
      ╭▸ 
    7 │ alter table t3 alter column a add generated always as identity;
      │                               ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: use `smallint`, `integer`, or `bigint`
    ");
}

#[test]
fn repeated_column_clauses() {
    assert_snapshot!(check("
create table t1 (a int default 1 default 2);
create table t2 (a int, b int generated always as (a) stored generated always as (a) stored);
create table t3 (a int generated always as identity generated by default as identity);
create table t4 (a serial default 1);
"), @"
    error: column `a` has multiple defaults
      ╭▸ 
    2 │ create table t1 (a int default 1 default 2);
      ╰╴                                 ━━━━━━━━━
    error: column `b` has multiple generation expressions
      ╭▸ 
    3 │ create table t2 (a int, b int generated always as (a) stored generated always as (a) stored);
      ╰╴                                                             ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: column `a` has multiple identity specifications
      ╭▸ 
    4 │ create table t3 (a int generated always as identity generated by default as identity);
      ╰╴                                                    ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: column `a` has multiple defaults
      ╭▸ 
    5 │ create table t4 (a serial default 1);
      ╰╴                          ━━━━━━━━━
    ");
}

#[test]
fn system_column_names() {
    assert_snapshot!(check("
create table t (tableoid int);
create table u (a int);
alter table u add column ctid int;
alter table u rename column a to xmin;

create view v as select 1 as cmin;
alter view v rename column cmin to cmax;
"), @"
    error: column name `tableoid` conflicts with a system column
      ╭▸ 
    2 │ create table t (tableoid int);
      ╰╴                ━━━━━━━━
    error: column name `ctid` conflicts with a system column
      ╭▸ 
    4 │ alter table u add column ctid int;
      ╰╴                         ━━━━
    error: column name `xmin` conflicts with a system column
      ╭▸ 
    5 │ alter table u rename column a to xmin;
      ╰╴                                 ━━━━
    ");
}

#[test]
fn positional_params_in_ddl() {
    assert_snapshot!(check("
create table t (a int, b int);

create table u1 (a int default $1);
create table u2 (a int, check ($1 is not null));
create index on t (a) where $1 is not null;
create domain d as int check ($1 is not null);
alter table t alter column a set default $1;
create function f(x int default $1) returns int language sql as 'select 1';
create view v as select $1;

create function g(int) returns int language sql begin atomic select $1; end;
prepare p(int) as select $1;
select $1;
"), @"
    error: cannot find parameter `$1`
      ╭▸ 
    4 │ create table u1 (a int default $1);
      ╰╴                               ━━
    error: cannot find parameter `$1`
      ╭▸ 
    5 │ create table u2 (a int, check ($1 is not null));
      ╰╴                               ━━
    error: cannot find parameter `$1`
      ╭▸ 
    6 │ create index on t (a) where $1 is not null;
      ╰╴                            ━━
    error: cannot find parameter `$1`
      ╭▸ 
    7 │ create domain d as int check ($1 is not null);
      ╰╴                              ━━
    error: cannot find parameter `$1`
      ╭▸ 
    8 │ alter table t alter column a set default $1;
      ╰╴                                         ━━
    error: cannot find parameter `$1`
      ╭▸ 
    9 │ create function f(x int default $1) returns int language sql as 'select 1';
      ╰╴                                ━━
    error: cannot find parameter `$1`
       ╭▸ 
    10 │ create view v as select $1;
       ╰╴                        ━━
    ");
}

#[test]
fn on_commit_permanent_table() {
    assert_snapshot!(check("
create table t (a int) on commit delete rows;

create temp table u (a int) on commit drop;
"), @"
    error: `on commit` can only be used on temporary tables
      ╭▸ 
    2 │ create table t (a int) on commit delete rows;
      ╰╴                       ━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn virtual_generated_constraints() {
    assert_snapshot!(check("
create table t1 (a int, b int generated always as (a * 2) virtual unique);
create table t2 (a int, b int generated always as (a * 2) virtual primary key);
create table t3 (a int, b int generated always as (a * 2) virtual, exclude (b with =));
create table t4 (a int, b int generated always as (a * 2), unique (b));
create table p (a int primary key);
create table t7 (a int, b int generated always as (a) virtual references p);
create table t8 (a int, b int generated always as (a) virtual, foreign key (b) references p (a));

create table t5 (a int, b int generated always as (a * 2) stored unique);
create table t6 (a int unique, b int generated always as (a * 2) virtual);
"), @"
    error: unique constraints on virtual generated columns are not supported
      ╭▸ 
    2 │ create table t1 (a int, b int generated always as (a * 2) virtual unique);
      ╰╴                                                                  ━━━━━━
    error: primary keys on virtual generated columns are not supported
      ╭▸ 
    3 │ create table t2 (a int, b int generated always as (a * 2) virtual primary key);
      ╰╴                                                                  ━━━━━━━━━━━
    error: exclusion constraints on virtual generated columns are not supported
      ╭▸ 
    4 │ create table t3 (a int, b int generated always as (a * 2) virtual, exclude (b with =));
      ╰╴                                                                   ━━━━━━━━━━━━━━━━━━
    error: unique constraints on virtual generated columns are not supported
      ╭▸ 
    5 │ create table t4 (a int, b int generated always as (a * 2), unique (b));
      ╰╴                                                           ━━━━━━━━━━
    error: foreign key constraints on virtual generated columns are not supported
      ╭▸ 
    7 │ create table t7 (a int, b int generated always as (a) virtual references p);
      ╰╴                                                              ━━━━━━━━━━━━
    error: foreign key constraints on virtual generated columns are not supported
      ╭▸ 
    8 │ create table t8 (a int, b int generated always as (a) virtual, foreign key (b) references p (a));
      ╰╴                                                               ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn alter_column_type_using_result() {
    assert_snapshot!(check("
create type e as enum ('x');
create domain dom as int;
create table t1 (a int, b text);
alter table t1 alter column a type int using b;
create table t2 (a int, d date);
alter table t2 alter column a type int8 using d;
create table t3 (c int[]);
alter table t3 alter column c type int using c;
create table t4 (b text);
alter table t4 alter column b type e using b;
create table t5 (a int, b text);
alter table t5 alter column a type dom using b;
create table t6 (b text);
alter table t6 alter column b type int using 'x';

create table t7 (a int, b text, d date);
alter table t7 alter column a type int8 using a;
alter table t7 alter column b type int using b::int;
alter table t7 alter column d type text using d;
"), @"
    error: result of `using` for column `a` cannot be cast automatically from `text` to `int4`
      ╭▸ 
    5 │ alter table t1 alter column a type int using b;
      ╰╴                                             ━
    error: result of `using` for column `a` cannot be cast automatically from `date` to `int8`
      ╭▸ 
    7 │ alter table t2 alter column a type int8 using d;
      ╰╴                                              ━
    error: result of `using` for column `c` cannot be cast automatically from `int4[]` to `int4`
      ╭▸ 
    9 │ alter table t3 alter column c type int using c;
      ╰╴                                             ━
    error: result of `using` for column `b` cannot be cast automatically from `text` to `e`
       ╭▸ 
    11 │ alter table t4 alter column b type e using b;
       ╰╴                                           ━
    error: result of `using` for column `a` cannot be cast automatically from `text` to `dom`
       ╭▸ 
    13 │ alter table t5 alter column a type dom using b;
       ╰╴                                             ━
    error: invalid input value `x` for type `int4`
       ╭▸ 
    15 │ alter table t6 alter column b type int using 'x';
       ╰╴                                             ━━━
    ");
}

#[test]
fn drop_not_null_required() {
    assert_snapshot!(check("
create table t (a int primary key);
alter table t alter column a drop not null;
create table u (a int generated always as identity);
alter table u alter column a drop not null;

create table v (a int not null);
alter table v alter column a drop not null;
"), @"
    error: cannot drop not null from column `a` because it is in a primary key
      ╭▸ 
    3 │ alter table t alter column a drop not null;
      ╰╴                             ━━━━━━━━━━━━━
    error: cannot drop not null from column `a` because it is an identity column
      ╭▸ 
    5 │ alter table u alter column a drop not null;
      ╰╴                             ━━━━━━━━━━━━━
    ");
}

#[test]
fn alter_type_of_generated_column_dependency() {
    assert_snapshot!(check("
create table t (a int, b int generated always as (a) stored);
alter table t alter column a type bigint;

alter table t alter column b type bigint;
"), @"
    error: cannot alter type of column `a` because other objects depend on it
      ╭▸ 
    3 │ alter table t alter column a type bigint;
      │                            ━
      │
      ╰ note: generated column `b` depends on column `a`
    ");
}

#[test]
fn alter_type_rechecks_dependent_expressions() {
    assert_snapshot!(check("
create table t1 (a text check (a ~ 'x'));
alter table t1 alter column a type int using 1;
create table t2 (a text check (length(a) > 0));
alter table t2 alter column a type int using 1;
create table t3 (a text);
create index on t3 (upper(a));
alter table t3 alter column a type int using 1;
create table t4 (a int, exclude using btree ((a + 1) with =));
alter table t4 alter column a type text;

create table t5 (a text check (length(a) > 0));
alter table t5 alter column a type varchar(10);
"), @"
    error: cannot change type of column `a` to `int4`
      ╭▸ 
    3 │ alter table t1 alter column a type int using 1;
      │                                    ━━━
      │
      ╰ note: check constraint `t1_a_check` would need operator `int4 ~ unknown`, which does not exist
    error: cannot change type of column `a` to `int4`
      ╭▸ 
    5 │ alter table t2 alter column a type int using 1;
      │                                    ━━━
      │
      ╰ note: check constraint `t2_a_check` would need a function `length` that accepts type `int4`, which does not exist
    error: cannot change type of column `a` to `int4`
      ╭▸ 
    8 │ alter table t3 alter column a type int using 1;
      │                                    ━━━
      │
      ╰ note: index `t3_upper_idx` would need a function `upper` that accepts type `int4`, which does not exist
    error: cannot change type of column `a` to `text`
       ╭▸ 
    10 │ alter table t4 alter column a type text;
       │                                    ━━━━
       │
       ╰ note: exclusion constraint `t4_expr_excl` would need operator `text + int4`, which does not exist
    ");
}

#[test]
fn alter_type_rechecks_calls_with_defaults_and_variadics() {
    assert_snapshot!(check("
create function f(a text, b int default 1) returns int
  language sql
  immutable
  as 'select 1';
create function g(variadic a text[]) returns int
  language sql
  immutable
  as 'select 1';

create table t1 (a text check (f(a) > 0));
alter table t1 alter column a type int using 1;

create table t2 (a text check (g(a) > 0));
alter table t2 alter column a type int using 1;

create table t3 (a text check (f(a) > 0));
alter table t3 alter column a type varchar(10);

create table t4 (a text check (g(a) > 0));
alter table t4 alter column a type varchar(10);
"), @"
    error: cannot change type of column `a` to `int4`
       ╭▸ 
    12 │ alter table t1 alter column a type int using 1;
       │                                    ━━━
       │
       ╰ note: check constraint `t1_a_check` would need a function `f` that accepts type `int4`, which does not exist
    error: cannot change type of column `a` to `int4`
       ╭▸ 
    15 │ alter table t2 alter column a type int using 1;
       │                                    ━━━
       │
       ╰ note: check constraint `t2_a_check` would need a function `g` that accepts type `int4`, which does not exist
    ");
}

#[test]
fn identity_subcommand_preconditions() {
    assert_snapshot!(check("
create table t1 (a int generated always as identity);
alter table t1 alter column a add generated always as identity;

create table t2 (a int not null default 1);
alter table t2 alter column a add generated always as identity;

create table t3 (a int);
alter table t3 alter column a set generated always;
alter table t3 alter column a set generated by default set increment by 2;

create table t4 (a int not null);
alter table t4 alter column a add generated always as identity;
alter table t4 alter column a set generated by default;
"), @"
    error: cannot add an identity to column `a` because it is already an identity column
      ╭▸ 
    3 │ alter table t1 alter column a add generated always as identity;
      ╰╴                              ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cannot add an identity to column `a` because it already has a default value
      ╭▸ 
    6 │ alter table t2 alter column a add generated always as identity;
      ╰╴                              ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: column `t3.a` is not an identity column
      ╭▸ 
    9 │ alter table t3 alter column a set generated always;
      ╰╴                            ━
    error: column `t3.a` is not an identity column
       ╭▸ 
    10 │ alter table t3 alter column a set generated by default set increment by 2;
       ╰╴                            ━
    ");
}

#[test]
fn generated_expression_on_non_generated_column() {
    assert_snapshot!(check("
create table t (a int, b int, c int generated always as (a + 1) stored);

alter table t alter column b set expression as (a + 1);
alter table t alter column b drop expression;
alter table t alter column b drop expression if exists;

alter table t alter column c set expression as (a + 2);
alter table t alter column c drop expression;
"), @"
    error: column `t.b` is not a generated column
      ╭▸ 
    4 │ alter table t alter column b set expression as (a + 1);
      ╰╴                           ━
    error: column `t.b` is not a generated column
      ╭▸ 
    5 │ alter table t alter column b drop expression;
      ╰╴                           ━
    ");
}

#[test]
fn storage_and_compression_on_untoastable_types() {
    assert_snapshot!(check("
create type e as enum ('a');
create domain d as int;
create table t (a int, b text, c e, d d, f int[]);

alter table t alter column a set storage extended;
alter table t alter column a set storage main;
alter table t alter column a set storage external;
alter table t alter column a set compression pglz;
alter table t alter column c set compression lz4;
alter table t alter column d set storage extended;

alter table t alter column a set storage plain;
alter table t alter column a set storage default;
alter table t alter column a set compression default;
alter table t alter column b set storage main;
alter table t alter column b set compression pglz;
alter table t alter column f set storage extended;
"), @"
    error: column `a` of type `int4` cannot use `extended` storage
      ╭▸ 
    6 │ alter table t alter column a set storage extended;
      │                                          ━━━━━━━━
      │
      ╰ help: only `plain` storage is supported for this type
    error: column `a` of type `int4` cannot use `main` storage
      ╭▸ 
    7 │ alter table t alter column a set storage main;
      │                                          ━━━━
      │
      ╰ help: only `plain` storage is supported for this type
    error: column `a` of type `int4` cannot use `external` storage
      ╭▸ 
    8 │ alter table t alter column a set storage external;
      │                                          ━━━━━━━━
      │
      ╰ help: only `plain` storage is supported for this type
    error: column `a` of type `int4` does not support compression
      ╭▸ 
    9 │ alter table t alter column a set compression pglz;
      ╰╴                                             ━━━━
    error: column `c` of type `e` does not support compression
       ╭▸ 
    10 │ alter table t alter column c set compression lz4;
       ╰╴                                             ━━━
    error: column `d` of type `d` cannot use `extended` storage
       ╭▸ 
    11 │ alter table t alter column d set storage extended;
       │                                          ━━━━━━━━
       │
       ╰ help: only `plain` storage is supported for this type
    ");
}

#[test]
fn set_logged_with_foreign_keys_across_persistence() {
    assert_snapshot!(check("
create unlogged table u1 (a int primary key);
create unlogged table t1 (a int references u1);
alter table t1 set logged;

create table l2 (a int primary key);
create table t2 (a int references l2);
alter table l2 set unlogged;

create unlogged table t3 (a int primary key, b int references t3);
alter table t3 set logged;

create unlogged table u4 (a int primary key);
create unlogged table t4 (a int references u4);
alter table u4 set logged;
alter table t4 set logged;
"), @"
    error: cannot change table `t1` to logged because it references unlogged table `u1`
      ╭▸ 
    4 │ alter table t1 set logged;
      ╰╴               ━━━━━━━━━━
    error: cannot change table `l2` to unlogged because logged table `t2` references it
      ╭▸ 
    8 │ alter table l2 set unlogged;
      ╰╴               ━━━━━━━━━━━━
    ");
}

#[test]
fn alter_column_type_used_by_publication_filter() {
    assert_snapshot!(check("
create table t (a int primary key, b int, c int);
create publication pub for table t (a, b) where (a > 0);
alter table t alter column a type bigint;
alter table t alter column b type bigint;
alter table t alter column c type bigint;

create table u (a int primary key, b int);
create publication pub2 for table u (a, b);
alter table u alter column b type bigint;
"), @"
    error: cannot alter type of column `a` because other objects depend on it
      ╭▸ 
    4 │ alter table t alter column a type bigint;
      │                            ━
      │
      ╰ note: publication `pub` depends on column `a`
    error: cannot alter type of column `b` because other objects depend on it
      ╭▸ 
    5 │ alter table t alter column b type bigint;
      │                            ━
      │
      ╰ note: publication `pub` depends on column `b`
    ");
}

#[test]
fn drop_expression_only_or_inherited() {
    assert_snapshot!(check("
create table p (a int, b int generated always as (a + 1) stored);
create table c () inherits (p);

alter table only p alter column b drop expression;
alter table c alter column b drop expression;

alter table p alter column b drop expression;
"), @"
    error: cannot drop the expression of column `b` from only the parent table
      ╭▸ 
    5 │ alter table only p alter column b drop expression;
      │                                   ━━━━━━━━━━━━━━━
      │
      ╰ help: remove `only` to drop the expression from the child tables too
    error: cannot drop the expression of inherited column `b`
      ╭▸ 
    6 │ alter table c alter column b drop expression;
      │                              ━━━━━━━━━━━━━━━
      │
      ╰ help: drop the expression from the parent table instead
    ");
}

#[test]
fn alter_table_of_type_and_not_of() {
    assert_snapshot!(check("
create type c as (a int);
create table t (a text);
alter table t of c;

create table u (a int);
alter table u not of;

create type c3 as (a int, b int);
create table t3 (a int);
alter table t3 of c3;

create type c4 as (a int);
create table t4 (a int, b int);
alter table t4 of c4;

create type c5 as (a int, b int);
create table t5 (b int, a int);
alter table t5 of c5;

create type c6 as (a varchar(10));
create table t6 (a varchar(20));
alter table t6 of c6;

create type c7 as (a int, b text);
create table t7 (a int, b text);
alter table t7 of c7;
alter table t7 not of;
"), @"
    error: column `a` has type `text` but the type requires `int4`
      ╭▸ 
    4 │ alter table t of c;
      ╰╴              ━━━━
    error: table `u` is not a typed table
      ╭▸ 
    7 │ alter table u not of;
      ╰╴              ━━━━━━
    error: table does not match the type because it is missing column `b`
       ╭▸ 
    11 │ alter table t3 of c3;
       ╰╴               ━━━━━
    error: table does not match the type because it has extra column `b`
       ╭▸ 
    15 │ alter table t4 of c4;
       ╰╴               ━━━━━
    error: table column `b` does not match type column `a`
       ╭▸ 
    19 │ alter table t5 of c5;
       ╰╴               ━━━━━
    error: column `a` has type `varchar(20)` but the type requires `varchar(10)`
       ╭▸ 
    23 │ alter table t6 of c6;
       ╰╴               ━━━━━
    ");
}

#[test]
fn change_columns_of_typed_table() {
    assert_snapshot!(check("
create type c as (a int, b int);
create table t of c;

alter table t add column x int;
alter table t alter column a type bigint;
alter table t drop column b;
alter table t rename column a to z;

alter table t alter column a set not null;
"), @"
    error: cannot add a column to typed table `t`
      ╭▸ 
    5 │ alter table t add column x int;
      │               ━━━━━━━━━━━━━━━━
      │
      ╰ help: typed tables take their columns from their type; alter the type instead
    error: cannot change a column type of typed table `t`
      ╭▸ 
    6 │ alter table t alter column a type bigint;
      │                              ━━━━━━━━━━━
      │
      ╰ help: typed tables take their columns from their type; alter the type instead
    error: cannot drop a column from typed table `t`
      ╭▸ 
    7 │ alter table t drop column b;
      │               ━━━━━━━━━━━━━
      │
      ╰ help: typed tables take their columns from their type; alter the type instead
    error: cannot rename a column of typed table `t`
      ╭▸ 
    8 │ alter table t rename column a to z;
      │               ━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: typed tables take their columns from their type; alter the type instead
    ");
}

#[test]
fn alter_column_type_default_cannot_be_cast() {
    assert_snapshot!(check("
create table t (a text default 'x');
alter table t alter column a type int using a::int;

create table u (a text default 'x');
alter table u alter column a drop default, alter column a type int using a::int;

create table v (a int default 1);
alter table v alter column a type bigint;
alter table v alter column a type text;
"), @"
    error: default of column `a` cannot be cast automatically to `int4`
      ╭▸ 
    3 │ alter table t alter column a type int using a::int;
      │                                   ━━━
      │
      ╰ help: drop the default first with `alter column ... drop default`
    ");
}

#[test]
fn mutable_generation_expression() {
    assert_snapshot!(check("
create table t1 (a float8 generated always as (random()) stored);
create table t2 (a timestamptz generated always as (now()) stored);
create table t3 (a text, b text generated always as (lower(a)) stored);
create table t4 (a timestamptz, b timestamptz generated always as (a + interval '1 day') stored);

create function f(int) returns int language sql as 'select $1';
create function g(int) returns int language sql immutable as 'select $1';
create table t5 (a int, b int generated always as (f(a)) stored);
create table t6 (a int, b int generated always as (g(a)) stored);
"), @"
    error: generation expression calls volatile function `random`
      ╭▸ 
    2 │ create table t1 (a float8 generated always as (random()) stored);
      │                                                ━━━━━━
      │
      ╰ help: generation expressions can only call immutable functions
    error: generation expression calls stable function `now`
      ╭▸ 
    3 │ create table t2 (a timestamptz generated always as (now()) stored);
      │                                                     ━━━
      │
      ╰ help: generation expressions can only call immutable functions
    error: generation expression uses stable operator `+`
      ╭▸ 
    5 │ create table t4 (a timestamptz, b timestamptz generated always as (a + interval '1 day') stored);
      │                                                                      ━
      │
      ╰ help: generation expressions can only call immutable functions
    error: generation expression calls volatile function `f`
      ╭▸ 
    9 │ create table t5 (a int, b int generated always as (f(a)) stored);
      │                                                    ━
      │
      ╰ help: generation expressions can only call immutable functions
    ");
}

#[test]
fn pseudo_type_columns() {
    assert_snapshot!(check("
create table t1 (a anyelement);
create table t2 (a void);
create table t3 (a record);
create table t4 (a unknown);
create table t5 (a cstring);
create table t6 (a record[]);
create type c as (a anyelement);

create table t (a int);
alter table t add column b record;
alter table t alter column a type void;

create type d as (a int);
alter type d add attribute b anyelement;
alter type d alter attribute a type record;

create table ok (a cstring[], b int);
"), @"
    error: column `a` cannot have pseudo-type `anyelement`
      ╭▸ 
    2 │ create table t1 (a anyelement);
      │                    ━━━━━━━━━━
      │
      ╰ note: pseudo-types can only be used for function arguments and return types
    error: column `a` cannot have pseudo-type `void`
      ╭▸ 
    3 │ create table t2 (a void);
      │                    ━━━━
      │
      ╰ note: pseudo-types can only be used for function arguments and return types
    error: column `a` cannot have pseudo-type `record`
      ╭▸ 
    4 │ create table t3 (a record);
      │                    ━━━━━━
      │
      ╰ note: pseudo-types can only be used for function arguments and return types
    error: column `a` cannot have pseudo-type `unknown`
      ╭▸ 
    5 │ create table t4 (a unknown);
      │                    ━━━━━━━
      │
      ╰ note: pseudo-types can only be used for function arguments and return types
    error: column `a` cannot have pseudo-type `cstring`
      ╭▸ 
    6 │ create table t5 (a cstring);
      │                    ━━━━━━━
      │
      ╰ note: pseudo-types can only be used for function arguments and return types
    error: column `a` cannot have pseudo-type `record[]`
      ╭▸ 
    7 │ create table t6 (a record[]);
      │                    ━━━━━━━━
      │
      ╰ note: pseudo-types can only be used for function arguments and return types
    error: column `a` cannot have pseudo-type `anyelement`
      ╭▸ 
    8 │ create type c as (a anyelement);
      │                     ━━━━━━━━━━
      │
      ╰ note: pseudo-types can only be used for function arguments and return types
    error: column `b` cannot have pseudo-type `record`
       ╭▸ 
    11 │ alter table t add column b record;
       │                            ━━━━━━
       │
       ╰ note: pseudo-types can only be used for function arguments and return types
    error: column `a` cannot have pseudo-type `void`
       ╭▸ 
    12 │ alter table t alter column a type void;
       │                                   ━━━━
       │
       ╰ note: pseudo-types can only be used for function arguments and return types
    error: column `b` cannot have pseudo-type `anyelement`
       ╭▸ 
    15 │ alter type d add attribute b anyelement;
       │                              ━━━━━━━━━━
       │
       ╰ note: pseudo-types can only be used for function arguments and return types
    error: column `a` cannot have pseudo-type `record`
       ╭▸ 
    16 │ alter type d alter attribute a type record;
       │                                     ━━━━━━
       │
       ╰ note: pseudo-types can only be used for function arguments and return types
    ");
}

#[test]
fn whole_row_generation_expression() {
    assert_snapshot!(check("
create table t (a int, b text generated always as (t::text) stored);
"), @"
    error: generation expressions cannot reference the whole row
      ╭▸ 
    2 │ create table t (a int, b text generated always as (t::text) stored);
      │                                                    ━
      │
      ╰ help: reference the individual columns instead
    ");
}

#[test]
fn insert_null_into_not_null_column() {
    assert_snapshot!(check("
create table t (a int not null, b int);
create table pk (a int primary key, b int);
create domain d as int not null;
create table td (a d, b int);

insert into t values (null, 1);
insert into t (b) values (1);
insert into t default values;
insert into t values (default, 1);
insert into t (a, b) values (1, 1), (null, 2);
insert into t select null, 1;
insert into pk (b) values (1);
insert into td values (null);
insert into td (b) values (1);
select null::d;
merge into t using (select 1 x) s on false when not matched then insert (b) values (1);
merge into t using (select 1 x) s on false when not matched then insert values (null, 1);

create table ok (a int not null default 1, b serial, c int generated always as identity, e int);
insert into ok (e) values (1);
insert into ok values (default, default, default, null);
insert into t (a) select null from ok;
create domain dd as int not null default 0;
create table tdd (a dd, b int);
insert into tdd (b) values (1);
"), @"
    error: `null` is always inserted into not-null column `a`
      ╭▸ 
    7 │ insert into t values (null, 1);
      ╰╴                      ━━━━
    error: null is always left in omitted not-null column `a`
      ╭▸ 
    8 │ insert into t (b) values (1);
      ╰╴            ━
    error: null is always left in omitted not-null column `a`
      ╭▸ 
    9 │ insert into t default values;
      ╰╴            ━
    error: a null default is always inserted into not-null column `a`
       ╭▸ 
    10 │ insert into t values (default, 1);
       ╰╴                      ━━━━━━━
    error: `null` is always inserted into not-null column `a`
       ╭▸ 
    11 │ insert into t (a, b) values (1, 1), (null, 2);
       ╰╴                                     ━━━━
    error: `null` is always inserted into not-null column `a`
       ╭▸ 
    12 │ insert into t select null, 1;
       ╰╴                     ━━━━
    error: null is always left in omitted not-null column `a`
       ╭▸ 
    13 │ insert into pk (b) values (1);
       ╰╴            ━━
    error: `null` is always inserted into column `a`, but domain `d` does not allow null
       ╭▸ 
    14 │ insert into td values (null);
       ╰╴                       ━━━━
    error: null is always left in omitted column `a`, but domain `d` does not allow null
       ╭▸ 
    15 │ insert into td (b) values (1);
       ╰╴            ━━
    error: domain `d` does not allow null
       ╭▸ 
    16 │ select null::d;
       ╰╴       ━━━━━━━
    error: null is always left in omitted not-null column `a`
       ╭▸ 
    17 │ merge into t using (select 1 x) s on false when not matched then insert (b) values (1);
       ╰╴                                                                 ━━━━━━━━━━━━━━━━━━━━━
    error: `null` is always inserted into not-null column `a`
       ╭▸ 
    18 │ merge into t using (select 1 x) s on false when not matched then insert values (null, 1);
       ╰╴                                                                                ━━━━
    ");
}
