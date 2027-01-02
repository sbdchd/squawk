use insta::assert_snapshot;

use super::check;

#[test]
fn foreign_table_utility_without_handler() {
    assert_snapshot!(check("
create foreign data wrapper w;
create server srv foreign data wrapper w;
create foreign table ft (a int) server srv;
truncate ft;
analyze ft;
copy ft from stdin;
"), @"
    error: cannot use foreign table `ft` because foreign-data wrapper `w` has no handler
      ╭▸ 
    5 │ truncate ft;
      │          ━━
      │
      ╰ help: add one with `alter foreign data wrapper ... handler`
    error: cannot use foreign table `ft` because foreign-data wrapper `w` has no handler
      ╭▸ 
    6 │ analyze ft;
      │         ━━
      │
      ╰ help: add one with `alter foreign data wrapper ... handler`
    error: cannot use foreign table `ft` because foreign-data wrapper `w` has no handler
      ╭▸ 
    7 │ copy ft from stdin;
      │      ━━
      │
      ╰ help: add one with `alter foreign data wrapper ... handler`
    ");
}

#[test]
fn drop_wrapper_with_servers() {
    assert_snapshot!(check("
create foreign data wrapper w;
create server srv foreign data wrapper w;
drop foreign data wrapper w;
drop foreign data wrapper w cascade;
create foreign data wrapper w2;
drop foreign data wrapper w2;
"), @"
    error: cannot drop foreign-data wrapper `w` because other objects depend on it
      ╭▸ 
    4 │ drop foreign data wrapper w;
      │                           ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    4 │ drop foreign data wrapper w cascade;
      ╰╴                            +++++++
    ");
}

#[test]
fn drop_missing_user_mapping() {
    assert_snapshot!(check("
create foreign data wrapper w;
create server srv foreign data wrapper w;
drop user mapping for current_user server srv;
drop user mapping if exists for current_user server srv;
"), @"
    error: user mapping for `current_user` does not exist for server `srv`
      ╭▸ 
    4 │ drop user mapping for current_user server srv;
      ╰╴                      ━━━━━━━━━━━━
    ");
}

#[test]
fn duplicate_current_user_mapping() {
    assert_snapshot!(check("
create foreign data wrapper w;
create server srv foreign data wrapper w;
create user mapping for current_user server srv;
create user mapping for current_user server srv;
create user mapping for user server srv;
"), @"
    error: user mapping for `current_user` already exists for server `srv`
      ╭▸ 
    5 │ create user mapping for current_user server srv;
      ╰╴                        ━━━━━━━━━━━━
    error: user mapping for `current_user` already exists for server `srv`
      ╭▸ 
    6 │ create user mapping for user server srv;
      ╰╴                        ━━━━
    ");
}

#[test]
fn foreign_table_row_security() {
    assert_snapshot!(check("
create foreign data wrapper w;
create server srv foreign data wrapper w;
create foreign table ft (a int) server srv;
alter table ft enable row level security;
alter foreign table ft force row level security;
create table t (a int);
alter table t enable row level security;
"), @"
    error: cannot change row-level security of foreign table `ft`
      ╭▸ 
    5 │ alter table ft enable row level security;
      ╰╴               ━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cannot change row-level security of foreign table `ft`
      ╭▸ 
    6 │ alter foreign table ft force row level security;
      ╰╴                       ━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn foreign_table() {
    assert_snapshot!(check("
create function h() returns fdw_handler
  language c
  as 'h';
create foreign data wrapper w handler h;
create server s foreign data wrapper w;
create table p (a int);
create foreign table t (
  b int,
  like p
)
  inherits (p)
  server s;
select a, b, nope from t;
"), @"
    error: cannot find column `nope`
       ╭▸ 
    14 │ select a, b, nope from t;
       ╰╴             ━━━━
    ");
}

#[test]
fn create_foreign_data_wrapper() {
    assert_snapshot!(check("
create function h() returns fdw_handler language c as 'h';
create function v(text[], oid) returns void language c as 'v';
create foreign data wrapper w handler h validator v options (debug 'true');
create foreign data wrapper w2 no handler no validator;
create foreign data wrapper w3 handler v validator h;
create foreign data wrapper w;
"), @"
    error: cannot find function `v`
      ╭▸ 
    6 │ create foreign data wrapper w3 handler v validator h;
      ╰╴                                       ━
    error: cannot find function `h`
      ╭▸ 
    6 │ create foreign data wrapper w3 handler v validator h;
      ╰╴                                                   ━
    error: foreign-data wrapper `w` already exists
      ╭▸ 
    7 │ create foreign data wrapper w;
      ╰╴                            ━
    ");
}

#[test]
fn alter_foreign_data_wrapper() {
    assert_snapshot!(check("
create role r;
create function h() returns fdw_handler language c as 'h';
create foreign data wrapper w;
create foreign data wrapper w2;
alter foreign data wrapper w handler h no validator;
alter foreign data wrapper w handler missing;
alter foreign data wrapper w options (add debug 'true');
alter foreign data wrapper w owner to r;
alter foreign data wrapper w owner to missing_role;
alter foreign data wrapper missing owner to r;
alter foreign data wrapper w rename to w2;
alter foreign data wrapper w rename to w3;
create server s foreign data wrapper w3;
create server s2 foreign data wrapper w;
"), @"
    error: cannot find function `missing`
      ╭▸ 
    7 │ alter foreign data wrapper w handler missing;
      ╰╴                                     ━━━━━━━
    error: cannot find role `missing_role`
       ╭▸ 
    10 │ alter foreign data wrapper w owner to missing_role;
       ╰╴                                      ━━━━━━━━━━━━
    error: cannot find foreign-data wrapper `missing`
       ╭▸ 
    11 │ alter foreign data wrapper missing owner to r;
       ╰╴                           ━━━━━━━
    error: foreign-data wrapper `w2` already exists
       ╭▸ 
    12 │ alter foreign data wrapper w rename to w2;
       ╰╴                                       ━━
    error: cannot find foreign-data wrapper `w`
       ╭▸ 
    15 │ create server s2 foreign data wrapper w;
       ╰╴                                      ━
    ");
}

#[test]
fn drop_foreign_data_wrapper() {
    assert_snapshot!(check("
create foreign data wrapper w;
create foreign data wrapper w2;
drop foreign data wrapper w, w2;
drop foreign data wrapper w;
drop foreign data wrapper if exists w, missing;
create server s foreign data wrapper w;
"), @"
    error: cannot find foreign-data wrapper `w`
      ╭▸ 
    5 │ drop foreign data wrapper w;
      ╰╴                          ━
    error: cannot find foreign-data wrapper `w`
      ╭▸ 
    7 │ create server s foreign data wrapper w;
      ╰╴                                     ━
    ");
}

#[test]
fn builtin_foreign_data_wrapper_missing() {
    assert_snapshot!(check("
create server s foreign data wrapper postgres_fdw;
"), @"
    error: cannot find foreign-data wrapper `postgres_fdw`
      ╭▸ 
    2 │ create server s foreign data wrapper postgres_fdw;
      ╰╴                                     ━━━━━━━━━━━━
    ");
}

#[test]
fn create_server() {
    assert_snapshot!(check("
create foreign data wrapper w;
create server s type 'pg' version '16' foreign data wrapper w options (host 'localhost');
create server s2 foreign data wrapper missing;
create server s foreign data wrapper w;
create server if not exists s foreign data wrapper w;
"), @"
    error: cannot find foreign-data wrapper `missing`
      ╭▸ 
    4 │ create server s2 foreign data wrapper missing;
      ╰╴                                      ━━━━━━━
    error: server `s` already exists
      ╭▸ 
    5 │ create server s foreign data wrapper w;
      ╰╴              ━
    ");
}

#[test]
fn alter_server() {
    assert_snapshot!(check("
create role r;
create foreign data wrapper w;
create server s foreign data wrapper w;
create server s2 foreign data wrapper w;
alter server s version '17' options (set host 'x');
alter server s owner to r;
alter server s owner to missing_role;
alter server missing owner to r;
alter server s rename to s2;
alter server s rename to s3;
create foreign table t (a int) server s3;
create foreign table t2 (a int) server s;
"), @"
    error: cannot find role `missing_role`
      ╭▸ 
    8 │ alter server s owner to missing_role;
      ╰╴                        ━━━━━━━━━━━━
    error: cannot find server `missing`
      ╭▸ 
    9 │ alter server missing owner to r;
      ╰╴             ━━━━━━━
    error: server `s2` already exists
       ╭▸ 
    10 │ alter server s rename to s2;
       ╰╴                         ━━
    error: cannot find server `s`
       ╭▸ 
    13 │ create foreign table t2 (a int) server s;
       ╰╴                                       ━
    ");
}

#[test]
fn drop_server() {
    assert_snapshot!(check("
create foreign data wrapper w;
create server s foreign data wrapper w;
create server s2 foreign data wrapper w;
drop server s, s2;
drop server s;
drop server if exists s, missing;
"), @"
    error: cannot find server `s`
      ╭▸ 
    6 │ drop server s;
      ╰╴            ━
    ");
}

#[test]
fn server_rollback() {
    assert_snapshot!(check("
create foreign data wrapper w;
create server s foreign data wrapper w;
begin;
drop server s;
drop foreign data wrapper w;
create server s2 foreign data wrapper w;
rollback;
alter server s owner to current_user;
alter foreign data wrapper w owner to current_user;
alter server s2 owner to current_user;
"), @"
    error: cannot find foreign-data wrapper `w`
      ╭▸ 
    7 │ create server s2 foreign data wrapper w;
      ╰╴                                      ━
    error: cannot find server `s2`
       ╭▸ 
    11 │ alter server s2 owner to current_user;
       ╰╴             ━━
    ");
}

#[test]
fn user_mapping() {
    assert_snapshot!(check("
create role r;
create foreign data wrapper w;
create server s foreign data wrapper w;
create user mapping for r server s options (user 'x');
create user mapping if not exists for public server s;
create user mapping for current_user server s;
create user mapping for user server s;
create user mapping for missing_role server s;
create user mapping for r server missing;
alter user mapping for r server s options (set user 'y');
alter user mapping for missing_role server missing options (drop user);
drop user mapping for r server s;
drop user mapping if exists for public server missing;
drop user mapping for r server missing;
"), @"
    error: user mapping for `current_user` already exists for server `s`
      ╭▸ 
    8 │ create user mapping for user server s;
      ╰╴                        ━━━━
    error: cannot find role `missing_role`
      ╭▸ 
    9 │ create user mapping for missing_role server s;
      ╰╴                        ━━━━━━━━━━━━
    error: cannot find server `missing`
       ╭▸ 
    10 │ create user mapping for r server missing;
       ╰╴                                 ━━━━━━━
    error: cannot find role `missing_role`
       ╭▸ 
    12 │ alter user mapping for missing_role server missing options (drop user);
       ╰╴                       ━━━━━━━━━━━━
    error: cannot find server `missing`
       ╭▸ 
    12 │ alter user mapping for missing_role server missing options (drop user);
       ╰╴                                           ━━━━━━━
    error: cannot find server `missing`
       ╭▸ 
    15 │ drop user mapping for r server missing;
       ╰╴                               ━━━━━━━
    ");
}

#[test]
fn import_foreign_schema() {
    assert_snapshot!(check("
create foreign data wrapper w;
create server s foreign data wrapper w;
create schema local;
import foreign schema remote limit to (a, b) from server s into local;
import foreign schema remote from server missing into missing_schema;
"), @"
    error: cannot find server `missing`
      ╭▸ 
    6 │ import foreign schema remote from server missing into missing_schema;
      ╰╴                                         ━━━━━━━
    error: cannot find schema `missing_schema`
      ╭▸ 
    6 │ import foreign schema remote from server missing into missing_schema;
      ╰╴                                                      ━━━━━━━━━━━━━━
    ");
}

#[test]
fn drop_foreign_table() {
    assert_snapshot!(check("
create foreign data wrapper w;
create server s foreign data wrapper w;
create foreign table ft (a int) server s;
create table t (a int);
drop table ft;
drop foreign table t;
drop foreign table ft;
select a from ft;
drop foreign table ft;
drop foreign table if exists ft;
select a from t;
"), @"
    error: `ft` is not a table
      ╭▸ 
    6 │ drop table ft;
      │            ━━
      ╰╴
    help: use `drop foreign table` to drop a foreign table
      ╭╴
    6 │ drop foreign table ft;
      ╰╴     +++++++
    error: `t` is not a foreign table
      ╭▸ 
    7 │ drop foreign table t;
      │                    ━
      ╰╴
    help: use `drop table` to drop a table
      ╭╴
    7 - drop foreign table t;
    7 + drop table t;
      ╰╴
    error: cannot find relation `ft`
      ╭▸ 
    9 │ select a from ft;
      │               ━━
      ╰╴
    help: a relation with a similar name exists
      ╭╴
    9 - select a from ft;
    9 + select a from t;
      ╰╴
    error: cannot find relation `ft`
       ╭▸ 
    10 │ drop foreign table ft;
       ╰╴                   ━━
    ");
}

#[test]
fn alter_foreign_table() {
    assert_snapshot!(check("
create function h() returns fdw_handler
  language c
  as 'h';
create foreign data wrapper w handler h;
create server s foreign data wrapper w;
create foreign table ft (a int) server s;
create table t (a int);
alter table ft add constraint c check (a > 0);
alter foreign table ft drop constraint c;
alter foreign table ft drop constraint c;
alter foreign table ft drop column a;
select a from ft;
alter foreign table ft owner to nope;
alter foreign table t owner to nope2;
alter foreign table if exists nope
  options (
    add x 'y'
  );
"), @"
    error: cannot find constraint `c`
       ╭▸ 
    11 │ alter foreign table ft drop constraint c;
       ╰╴                                       ━
    error: cannot find column `a`
       ╭▸ 
    13 │ select a from ft;
       ╰╴       ━
    error: cannot find role `nope`
       ╭▸ 
    14 │ alter foreign table ft owner to nope;
       ╰╴                                ━━━━
    error: `t` is not a foreign table
       ╭▸ 
    15 │ alter foreign table t owner to nope2;
       ╰╴                    ━
    error: cannot find role `nope2`
       ╭▸ 
    15 │ alter foreign table t owner to nope2;
       ╰╴                               ━━━━━
    ");
}

#[test]
fn foreign_table_statistics_and_sequence() {
    assert_snapshot!(check("
create foreign data wrapper w;
create server s foreign data wrapper w;
create foreign table ft (a int, b int) server s;
create statistics st on a, b from ft;
create sequence seq owned by ft.a;
create index i on ft (a);
"), @"
    error: cannot create index on foreign table `ft`
      ╭▸ 
    7 │ create index i on ft (a);
      ╰╴                  ━━
    ");
}

#[test]
fn alter_foreign_table_columns() {
    assert_snapshot!(check("
create function h() returns fdw_handler
  language c
  as 'h';
create foreign data wrapper w handler h;
create server s foreign data wrapper w;
create foreign table ft (a int) server s;
alter foreign table ft add column b text, alter column a type bigint;
alter foreign table ft rename column a to c;
select b, c from ft;
alter foreign table ft rename to ft2;
select b from ft2;
"), @"no diagnostics");
}

#[test]
fn drop_fdw_cascade_drops_servers() {
    assert_snapshot!(check("
create foreign data wrapper foo;
create server s1 foreign data wrapper foo;
drop foreign data wrapper foo cascade;
create foreign data wrapper foo;
create server s1 foreign data wrapper foo;
alter foreign data wrapper foo rename to bar;
alter server s1 rename to s2;
drop foreign data wrapper bar cascade;
create server s2 foreign data wrapper nope;
"), @"
    error: cannot find foreign-data wrapper `nope`
       ╭▸ 
    10 │ create server s2 foreign data wrapper nope;
       ╰╴                                      ━━━━
    ");
}

#[test]
fn drop_server_and_wrapper_cascade_foreign_tables() {
    assert_snapshot!(check("
create foreign data wrapper w;
create server s foreign data wrapper w;
create foreign table ft (a int) server s;
drop server s cascade;
create table ft (a int);

create server s2 foreign data wrapper w;
create foreign table ft2 (a int) server s2;
drop foreign data wrapper w cascade;
create table ft2 (a int);
"), @"no diagnostics");
}

#[test]
fn alter_foreign_table_column_type_without_using() {
    assert_snapshot!(check("
create foreign data wrapper w;
create server sv foreign data wrapper w;
create foreign table ft (
  c text,
  d date,
  e text
)
  server sv;
alter foreign table ft alter column c set data type integer;
alter foreign table ft alter column d type boolean;
alter foreign table ft alter e type int[];

create table t (c text);
alter table t alter column c type integer;
"), @"
    error: cannot automatically convert column `c` to type `int4`
       ╭▸ 
    15 │ alter table t alter column c type integer;
       │                                   ━━━━━━━
       ╰╴
    help: convert the existing values with an explicit cast
       ╭╴
    15 │ alter table t alter column c type integer using c::int4;
       ╰╴                                          +++++++++++++
    ");
}

#[test]
fn foreign_table_without_handler() {
    assert_snapshot!(check("
create foreign data wrapper w;
create server s foreign data wrapper w;
create foreign table t (a int) server s;
select * from t;
insert into t values (1);
alter foreign data wrapper w rename to x;
update t set a = 2;

create view v as
  select * from t;
create index i on t (a);
create function h() returns fdw_handler
  language c
  as 'h';
alter foreign data wrapper x handler h;
select * from t;
"), @"
    error: cannot use foreign table `t` because foreign-data wrapper `w` has no handler
      ╭▸ 
    5 │ select * from t;
      │               ━
      │
      ╰ help: add one with `alter foreign data wrapper ... handler`
    error: cannot use foreign table `t` because foreign-data wrapper `w` has no handler
      ╭▸ 
    6 │ insert into t values (1);
      │             ━
      │
      ╰ help: add one with `alter foreign data wrapper ... handler`
    error: cannot use foreign table `t` because foreign-data wrapper `x` has no handler
      ╭▸ 
    8 │ update t set a = 2;
      │        ━
      │
      ╰ help: add one with `alter foreign data wrapper ... handler`
    error: cannot create index on foreign table `t`
       ╭▸ 
    12 │ create index i on t (a);
       ╰╴                  ━
    ");
}

#[test]
fn user_mapping_state() {
    assert_snapshot!(check("
create foreign data wrapper w;
create server s foreign data wrapper w;
drop user mapping for public server s;
create user mapping for public server s;
create user mapping for public server s;
alter user mapping for current_user
  server s
  options (
    add a '1'
  );
alter server s rename to t;
create role r;
alter user mapping for r
  server t
  options (
    add a '1'
  );

create user mapping if not exists for public server t;
drop user mapping if exists for current_user server t;
create user mapping for current_user server t;
drop user mapping for user server t;
drop user mapping for public server t;
"), @"
    error: user mapping for `public` does not exist for server `s`
      ╭▸ 
    4 │ drop user mapping for public server s;
      ╰╴                      ━━━━━━
    error: user mapping for `public` already exists for server `s`
      ╭▸ 
    6 │ create user mapping for public server s;
      ╰╴                        ━━━━━━
    error: user mapping for `current_user` does not exist for server `s`
      ╭▸ 
    7 │ alter user mapping for current_user
      ╰╴                       ━━━━━━━━━━━━
    error: user mapping for `r` does not exist for server `t`
       ╭▸ 
    14 │ alter user mapping for r
       ╰╴                       ━
    ");
}

#[test]
fn user_mapping_rollback() {
    assert_snapshot!(check("
create role r;
create role r2;
create foreign data wrapper w;
create server s foreign data wrapper w;
create user mapping for r server s;

begin;
drop user mapping for r server s;
rollback;

begin;
create user mapping for r2 server s;
rollback;

alter user mapping for r
  server s
  options (
    add user 'x'
  );
alter user mapping for r2
  server s
  options (
    add user 'x'
  );
"), @"
    error: user mapping for `r2` does not exist for server `s`
       ╭▸ 
    21 │ alter user mapping for r2
       ╰╴                       ━━
    ");
}

#[test]
fn foreign_table_constraints() {
    assert_snapshot!(check("
create foreign data wrapper w;
create server srv foreign data wrapper w;
create table p (a int primary key);

create foreign table ft1 (a int primary key) server srv;
create foreign table ft2 (a int unique) server srv;
create foreign table ft3 (a int, exclude (a with =)) server srv;
create foreign table ft4 (a int references p) server srv;

create foreign table ft5 (a int not null check (a > 0)) server srv;
"), @"
    error: primary keys are not supported on foreign tables
      ╭▸ 
    6 │ create foreign table ft1 (a int primary key) server srv;
      ╰╴                                ━━━━━━━━━━━
    error: unique constraints are not supported on foreign tables
      ╭▸ 
    7 │ create foreign table ft2 (a int unique) server srv;
      ╰╴                                ━━━━━━
    error: exclusion constraints are not supported on foreign tables
      ╭▸ 
    8 │ create foreign table ft3 (a int, exclude (a with =)) server srv;
      ╰╴                                 ━━━━━━━━━━━━━━━━━━
    error: foreign key constraints are not supported on foreign tables
      ╭▸ 
    9 │ create foreign table ft4 (a int references p) server srv;
      ╰╴                                ━━━━━━━━━━━━
    ");
}
