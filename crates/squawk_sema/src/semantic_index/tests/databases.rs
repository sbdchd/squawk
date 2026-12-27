use insta::assert_snapshot;

use super::check;

#[test]
fn database_missing() {
    assert_snapshot!(check("
create database d1 template nope;
alter database d2 set tablespace pg_default;
reindex database d3;
reindex system d4;
drop database d5;
drop database if exists d6;
create table t (a int);
select nope.public.t.a from t;
"), @"
    error: cannot find database `nope`
      ╭▸ 
    2 │ create database d1 template nope;
      ╰╴                            ━━━━
    error: cannot find database `d2`
      ╭▸ 
    3 │ alter database d2 set tablespace pg_default;
      ╰╴               ━━
    error: cannot find database `d3`
      ╭▸ 
    4 │ reindex database d3;
      ╰╴                 ━━
    error: cannot find database `d4`
      ╭▸ 
    5 │ reindex system d4;
      ╰╴               ━━
    error: cannot find database `d5`
      ╭▸ 
    6 │ drop database d5;
      ╰╴              ━━
    error: cannot find database `nope`
      ╭▸ 
    9 │ select nope.public.t.a from t;
      ╰╴       ━━━━
    ");
}

#[test]
fn database_created_and_dropped() {
    assert_snapshot!(check("
create database d template template0 tablespace pg_default;
alter database d with connection limit 5;
alter database d set search_path = public;
reindex database d;
drop database d;
alter database d reset all;
"), @"
    error: cannot find database `d`
      ╭▸ 
    7 │ alter database d reset all;
      ╰╴               ━
    ");
}

#[test]
fn database_qualified_column() {
    assert_snapshot!(check("
create table t (a int);
select postgres.public.t.a, postgres.public.t.nope, a.b.c.d.e from t;
"), @"
    error: cannot find column `t.nope`
      ╭▸ 
    3 │ select postgres.public.t.a, postgres.public.t.nope, a.b.c.d.e from t;
      ╰╴                                              ━━━━
    error: qualified name has too many parts
      ╭▸ 
    3 │ select postgres.public.t.a, postgres.public.t.nope, a.b.c.d.e from t;
      │                                                     ━━━━━━━━━
      │
      ╰ note: names can have at most 4 dot-separated parts here
    ");
}

#[test]
fn alter_database_rename() {
    assert_snapshot!(check("
create database db;
create database other;
alter database db rename to db2;
alter database db owner to current_user;
alter database db2 owner to current_user;
alter database db2 rename to other;
alter database nope rename to x;
begin;
alter database db2 rename to db3;
rollback;
drop database db2;
drop database db3;
"), @"
    error: cannot find database `db`
      ╭▸ 
    5 │ alter database db owner to current_user;
      ╰╴               ━━
    error: database `other` already exists
      ╭▸ 
    7 │ alter database db2 rename to other;
      ╰╴                             ━━━━━
    error: cannot find database `nope`
      ╭▸ 
    8 │ alter database nope rename to x;
      ╰╴               ━━━━
    error: cannot find database `db3`
       ╭▸ 
    13 │ drop database db3;
       ╰╴              ━━━
    ");
}

#[test]
fn cross_database_name() {
    assert_snapshot!(check("
create table nope.public.t (a int);
create table postgres.public.u (a int);
select * from nope.public.u;
"), @"
    error: cross-database references are not supported
      ╭▸ 
    2 │ create table nope.public.t (a int);
      │              ━━━━
      │
      ╰ note: `nope` is not the current database
    error: cross-database references are not supported
      ╭▸ 
    4 │ select * from nope.public.u;
      │               ━━━━
      │
      ╰ note: `nope` is not the current database
    ");
}
