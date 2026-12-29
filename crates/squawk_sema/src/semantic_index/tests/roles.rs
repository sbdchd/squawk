use insta::assert_snapshot;

use super::check;

#[test]
fn circular_role_membership() {
    assert_snapshot!(check("
create role r;
grant r to r;

create role a;
create role b;
create role c;
grant a to b;
grant b to a;
grant b to c;
grant c to a;

revoke a from b;
grant b to a;
"), @"
    error: cannot grant role `r` to itself
      ╭▸ 
    3 │ grant r to r;
      ╰╴           ━
    error: cannot grant role `b` to `a` because `b` is already a member of `a`
      ╭▸ 
    9 │ grant b to a;
      ╰╴           ━
    error: cannot grant role `c` to `a` because `c` is already a member of `a`
       ╭▸ 
    11 │ grant c to a;
       ╰╴           ━
    ");
}

#[test]
fn drop_role_owning_objects() {
    assert_snapshot!(check("
create role r;
create table t (a int);
alter table t owner to r;
drop role r;

create role r2;
create table t2 (a int);
alter table t2 owner to r2;
drop owned by r2;
drop role r2;

create role r3;
create table t3 (a int);
alter table t3 owner to r3;
drop table t3;
drop role r3;
"), @"
    error: cannot drop role `r` because it owns objects
      ╭▸ 
    5 │ drop role r;
      │           ━
      │
      ╰ help: use `reassign owned` or `drop owned` first
    ");
}

#[test]
fn create_role() {
    assert_snapshot!(check(r#"
create role a;
create user b in role a, missing1;
create group c with user b admin a role missing2;
create role "A" in group pg_monitor;
create role a;
create user a;
create group a;
"#), @"
    error: cannot find role `missing1`
      ╭▸ 
    3 │ create user b in role a, missing1;
      ╰╴                         ━━━━━━━━
    error: role option `role` is specified more than once
      ╭▸ 
    4 │ create group c with user b admin a role missing2;
      ╰╴                                   ━━━━━━━━━━━━━
    error: cannot find role `missing2`
      ╭▸ 
    4 │ create group c with user b admin a role missing2;
      ╰╴                                        ━━━━━━━━
    error: role `a` already exists
      ╭▸ 
    6 │ create role a;
      ╰╴            ━
    error: role `a` already exists
      ╭▸ 
    7 │ create user a;
      ╰╴            ━
    error: role `a` already exists
      ╭▸ 
    8 │ create group a;
      ╰╴             ━
    ");
}

#[test]
fn alter_role() {
    assert_snapshot!(check("
create role a;
create role b;
alter role a with nologin;
alter role a in database postgres set work_mem = '1MB';
alter role a in database missing_db reset all;
alter role missing set work_mem = '1MB';
alter role current_user set work_mem = '1MB';
alter role all set work_mem = '1MB';
alter user b valid until 'infinity';
alter user missing reset all;
alter group a add user b, missing;
alter group a drop user b;
"), @"
    error: cannot find database `missing_db`
      ╭▸ 
    6 │ alter role a in database missing_db reset all;
      ╰╴                         ━━━━━━━━━━
    error: cannot find role `missing`
      ╭▸ 
    7 │ alter role missing set work_mem = '1MB';
      ╰╴           ━━━━━━━
    error: cannot find role `missing`
       ╭▸ 
    11 │ alter user missing reset all;
       ╰╴           ━━━━━━━
    error: cannot find role `missing`
       ╭▸ 
    12 │ alter group a add user b, missing;
       ╰╴                          ━━━━━━━
    ");
}

#[test]
fn rename_role() {
    assert_snapshot!(check("
create role a;
create role b;
alter role a rename to b;
alter role a rename to c;
alter user c rename to d;
alter group d rename to e;
alter role a rename to f;
alter role e with login;
"), @"
    error: role `b` already exists
      ╭▸ 
    4 │ alter role a rename to b;
      ╰╴                       ━
    error: cannot find role `a`
      ╭▸ 
    8 │ alter role a rename to f;
      ╰╴           ━
    ");
}

#[test]
fn rename_role_to_keyword() {
    assert_snapshot!(check("
create role r;
alter role r rename to admin;
drop role admin;
"), @"no diagnostics");
}

#[test]
fn drop_role() {
    assert_snapshot!(check("
create role a;
create user b;
create group c;
drop role a, b;
drop user c;
drop group a;
drop role if exists a, missing;
create role a;
"), @"
    error: cannot find role `a`
      ╭▸ 
    7 │ drop group a;
      ╰╴           ━
    ");
}

#[test]
fn role_rollback() {
    assert_snapshot!(check("
create role a;
begin;
drop role a;
create role b;
rollback;
alter role a with login;
alter role b with login;
"), @"
    error: cannot find role `b`
      ╭▸ 
    8 │ alter role b with login;
      ╰╴           ━
    ");
}

#[test]
fn builtin_roles() {
    assert_snapshot!(check("
create role a in role pg_read_all_data, pg_write_all_data;
alter database postgres owner to pg_database_owner;
create role pg_monitor;
"), @"
    error: role name `pg_monitor` is reserved
      ╭▸ 
    4 │ create role pg_monitor;
      │             ━━━━━━━━━━
      │
      ╰ help: role names starting with `pg_` are reserved for system roles
    ");
}

#[test]
fn role_refs() {
    assert_snapshot!(check("
create role a;
create table t (a int);
create sequence s;
create collation c (locale = 'C');
set role a;
set role missing;
set role 'a';
set role none;
set session authorization a;
set session authorization 'missing';
set session authorization default;
reset role;
drop owned by a, missing;
reassign owned by a, missing to a;
reassign owned by current_user to missing;
alter table t owner to a;
alter table t owner to missing;
alter sequence s owner to a;
alter collation c owner to missing;
alter database postgres owner to missing;
create database d owner = missing;
alter tablespace pg_default owner to missing;
create tablespace ts owner missing location '/tmp';
alter table all in tablespace pg_default owned by missing set tablespace pg_default;
alter table t owner to current_user;
alter table t owner to session_user;
"), @"
    error: cannot find role `missing`
      ╭▸ 
    7 │ set role missing;
      ╰╴         ━━━━━━━
    error: cannot find role `missing`
       ╭▸ 
    11 │ set session authorization 'missing';
       ╰╴                          ━━━━━━━━━
    error: cannot find role `missing`
       ╭▸ 
    14 │ drop owned by a, missing;
       ╰╴                 ━━━━━━━
    error: cannot find role `missing`
       ╭▸ 
    15 │ reassign owned by a, missing to a;
       ╰╴                     ━━━━━━━
    error: cannot find role `missing`
       ╭▸ 
    16 │ reassign owned by current_user to missing;
       ╰╴                                  ━━━━━━━
    error: cannot find role `missing`
       ╭▸ 
    18 │ alter table t owner to missing;
       ╰╴                       ━━━━━━━
    error: cannot find role `missing`
       ╭▸ 
    20 │ alter collation c owner to missing;
       ╰╴                           ━━━━━━━
    error: cannot find role `missing`
       ╭▸ 
    21 │ alter database postgres owner to missing;
       ╰╴                                 ━━━━━━━
    error: cannot find role `missing`
       ╭▸ 
    22 │ create database d owner = missing;
       ╰╴                          ━━━━━━━
    error: cannot find role `missing`
       ╭▸ 
    23 │ alter tablespace pg_default owner to missing;
       ╰╴                                     ━━━━━━━
    error: cannot find role `missing`
       ╭▸ 
    24 │ create tablespace ts owner missing location '/tmp';
       ╰╴                           ━━━━━━━
    error: cannot find role `missing`
       ╭▸ 
    25 │ alter table all in tablespace pg_default owned by missing set tablespace pg_default;
       ╰╴                                                  ━━━━━━━
    ");
}

#[test]
fn grant_and_revoke() {
    assert_snapshot!(check("
create table t (a int, b int);
create view v as select 1 a;
create sequence s;
create schema sc;
create role r;
create role r2;
create function f(int) returns int language sql as 'select 1';
create procedure p() language sql as 'select 1';
create type ty as (x int);
create domain d as int;
grant select on t to r;
grant select, insert on table t, v, s to r, public, current_user;
grant select on nope to r;
grant select (a, b) on t to r;
grant update (nope) on t to r;
grant all privileges (a) on t to r;
grant all on nope to nope2;
grant usage on sequence s to r;
grant usage on sequence nope to r;
grant usage, create on schema sc to r;
grant usage on schema nope to r;
grant select on all tables in schema sc, nope to r;
grant execute on function f(int) to r;
grant execute on function f(text) to r;
grant execute on procedure p() to r;
grant execute on routine nope to r;
grant execute on all functions in schema sc to r;
grant usage on type ty to r;
grant usage on type nope to r;
grant usage on domain d to r;
grant usage on language sql to r;
grant usage on language nope to r;
grant set on parameter work_mem to r;
grant select on t to r with grant option granted by r2;
grant select on t to r granted by nope;
grant r to r2;
grant nope to r2 with admin option;
grant r to nope;
revoke select on t from r;
revoke grant option for select (a) on t from r cascade;
revoke select on nope from r;
revoke all on schema sc from nope;
revoke r from r2;
revoke admin option for nope from r2;
"), @"
    error: cannot find relation `nope`
       ╭▸ 
    14 │ grant select on nope to r;
       ╰╴                ━━━━
    error: cannot find column `nope`
       ╭▸ 
    16 │ grant update (nope) on t to r;
       ╰╴              ━━━━
    error: cannot find relation `nope`
       ╭▸ 
    18 │ grant all on nope to nope2;
       ╰╴             ━━━━
    error: cannot find role `nope2`
       ╭▸ 
    18 │ grant all on nope to nope2;
       ╰╴                     ━━━━━
    error: cannot find relation `nope`
       ╭▸ 
    20 │ grant usage on sequence nope to r;
       ╰╴                        ━━━━
    error: cannot find schema `nope`
       ╭▸ 
    22 │ grant usage on schema nope to r;
       ╰╴                      ━━━━
    error: cannot find schema `nope`
       ╭▸ 
    23 │ grant select on all tables in schema sc, nope to r;
       ╰╴                                         ━━━━
    error: cannot find function `f(text)`
       ╭▸ 
    25 │ grant execute on function f(text) to r;
       ╰╴                          ━
    error: cannot find routine `nope`
       ╭▸ 
    27 │ grant execute on routine nope to r;
       ╰╴                         ━━━━
    error: cannot find type `nope`
       ╭▸ 
    30 │ grant usage on type nope to r;
       ╰╴                    ━━━━
    error: cannot find language `nope`
       ╭▸ 
    33 │ grant usage on language nope to r;
       ╰╴                        ━━━━
    error: cannot find role `nope`
       ╭▸ 
    36 │ grant select on t to r granted by nope;
       ╰╴                                  ━━━━
    error: cannot find role `nope`
       ╭▸ 
    38 │ grant nope to r2 with admin option;
       ╰╴      ━━━━
    error: cannot find role `nope`
       ╭▸ 
    39 │ grant r to nope;
       ╰╴           ━━━━
    error: cannot find relation `nope`
       ╭▸ 
    42 │ revoke select on nope from r;
       ╰╴                 ━━━━
    error: cannot find role `nope`
       ╭▸ 
    43 │ revoke all on schema sc from nope;
       ╰╴                             ━━━━
    error: cannot find role `nope`
       ╭▸ 
    45 │ revoke admin option for nope from r2;
       ╰╴                        ━━━━
    ");
}

#[test]
fn alter_default_privileges() {
    assert_snapshot!(check("
create schema sc;
create role r;
create role r2;
alter default privileges grant select on tables to r;
alter default privileges for role r in schema sc grant all on functions to r2, public;
alter default privileges for user nope in schema sc, nope2 grant usage on types to r;
alter default privileges in schema sc revoke grant option for select on tables from nope3 cascade;
alter default privileges revoke usage, create on schemas from r;
"), @"
    error: cannot find role `nope`
      ╭▸ 
    7 │ alter default privileges for user nope in schema sc, nope2 grant usage on types to r;
      ╰╴                                  ━━━━
    error: cannot find schema `nope2`
      ╭▸ 
    7 │ alter default privileges for user nope in schema sc, nope2 grant usage on types to r;
      ╰╴                                                     ━━━━━
    error: cannot find role `nope3`
      ╭▸ 
    8 │ alter default privileges in schema sc revoke grant option for select on tables from nope3 cascade;
      ╰╴                                                                                    ━━━━━
    ");
}

#[test]
fn alter_large_object() {
    assert_snapshot!(check("
create role r;
alter large object 123 owner to r;
alter large object 123 owner to current_user;
alter large object 123 owner to nope;
comment on large object 123 is 'x';
security label on large object 123 is 'x';
grant select on large object 123, 456 to r;
revoke all on large object 123 from r;
"), @"
    error: cannot find role `nope`
      ╭▸ 
    5 │ alter large object 123 owner to nope;
      ╰╴                                ━━━━
    ");
}

#[test]
fn grant_to_quoted_public() {
    assert_snapshot!(check(r#"
create table t (a int);
grant select on t to "public";
"#), @"no diagnostics");
}

#[test]
fn drop_role_repeated() {
    assert_snapshot!(check("
create role zr1;
drop role zr1, zr1;
drop role zr1;
create role zr2;
drop user if exists zr2, zr2;
drop role zr2;
"), @"
    error: cannot find role `zr1`
      ╭▸ 
    4 │ drop role zr1;
      ╰╴          ━━━
    error: cannot find role `zr2`
      ╭▸ 
    7 │ drop role zr2;
      ╰╴          ━━━
    ");
}

#[test]
fn grant_on_table_row_type() {
    assert_snapshot!(check("
create table t (a int);
grant all on type t to public;
"), @"no diagnostics");
}

#[test]
fn grant_on_keyword_type_name() {
    assert_snapshot!(check("
grant all on type boolean to public;
alter type boolean owner to current_user;
"), @"
    error: cannot find type `boolean`
      ╭▸ 
    2 │ grant all on type boolean to public;
      ╰╴                  ━━━━━━━
    error: cannot find type `boolean`
      ╭▸ 
    3 │ alter type boolean owner to current_user;
      ╰╴           ━━━━━━━
    ");
}

#[test]
fn grant_and_comment_system_columns() {
    assert_snapshot!(check("
create table t (a int);
grant select (a, tableoid) on t to public;
comment on column t.ctid is 'x';
comment on column t.tableoid is 'x';
comment on column t.xmin is 'x';

create materialized view m as select 1 as x;
comment on column m.tableoid is 'x';
"), @"no diagnostics");
}

#[test]
fn drop_owned_by_role() {
    assert_snapshot!(check("
create role r;
create table t (a int);
alter table t owner to r;
create table u (a int);
create policy p on u to r using (true);
create policy q on u to r, public using (true);

drop owned by r;

create table t (b int);
create policy p on u using (true);
create policy q on u using (true);
"), @"
    error: policy `q` on `u` already exists
       ╭▸ 
    13 │ create policy q on u using (true);
       ╰╴              ━
    ");
}

#[test]
fn drop_owned_after_reassign() {
    assert_snapshot!(check("
create role bob;
create role alice;
create table t (a int);
alter table t owner to bob;
create view v as select 1 as x;
alter view v owner to bob;
create sequence s;
alter sequence s owner to bob;

reassign owned by bob to alice;
drop owned by bob;
select a from t;
select x from v;
select nextval('s');

create table u (a int);
alter view v owner to bob;
alter sequence s owner to bob;
drop owned by bob;
create view v as select 1 as x;
create sequence s;
"), @"no diagnostics");
}

#[test]
fn drop_owned_policy_with_missing_role() {
    assert_snapshot!(check("
create role bob;
create table t (a int);
create policy p on t to bob, missing_role using (true);
drop owned by bob;
create policy p on t using (true);
"), @"
    error: cannot find role `missing_role`
      ╭▸ 
    4 │ create policy p on t to bob, missing_role using (true);
      ╰╴                             ━━━━━━━━━━━━
    ");
}

#[test]
fn drop_user_mapping_if_exists_missing_role() {
    assert_snapshot!(check("
create foreign data wrapper w;
create server sv foreign data wrapper w;
drop user mapping if exists for nonexistent_role server sv;
drop user mapping if exists for nonexistent_role server nosv;
"), @"no diagnostics");
}

#[test]
fn revoke_dependent_privileges() {
    assert_snapshot!(check("
create role a;
create role b;
create table t (x int);
grant select on t to a with grant option;
set role a;
grant select on t to b;
reset role;
revoke select on t from a;

revoke insert on t from a;
revoke select on t from a cascade;
grant select on t to a with grant option;
revoke select on t from a;
"), @"
    error: cannot revoke the privilege from `a` because it was passed on
      ╭▸ 
    9 │ revoke select on t from a;
      │                         ━
      │
      ├ note: `a` granted the privilege to `b`
      ╰ help: use `cascade` to revoke the dependent privileges too
    ");
}

#[test]
fn array_type_privileges() {
    assert_snapshot!(check("
create type c as (
  x int
);
grant usage on type _c to public;
revoke usage on type _c from public;

grant usage on type c to public;
"), @"
    error: cannot set privileges of array type `c[]`
      ╭▸ 
    5 │ grant usage on type _c to public;
      │                     ━━
      │
      ╰ note: set the privileges of type `c` instead
    error: cannot set privileges of array type `c[]`
      ╭▸ 
    6 │ revoke usage on type _c from public;
      │                      ━━
      │
      ╰ note: set the privileges of type `c` instead
    ");
}

#[test]
fn reserved_role_names() {
    assert_snapshot!(check("
create role pg_zz;
create role r;
alter role r rename to pg_r;

create role pgx;
"), @"
    error: role name `pg_zz` is reserved
      ╭▸ 
    2 │ create role pg_zz;
      │             ━━━━━
      │
      ╰ help: role names starting with `pg_` are reserved for system roles
    error: role name `pg_r` is reserved
      ╭▸ 
    4 │ alter role r rename to pg_r;
      │                        ━━━━
      │
      ╰ help: role names starting with `pg_` are reserved for system roles
    ");
}

#[test]
fn conflicting_role_options() {
    assert_snapshot!(check("
create role r1 login nologin;
create role r2 superuser nosuperuser;
create role r3 inherit noinherit;
create role r4 password 'a' encrypted password 'b';

create role r5 login superuser createdb nobypassrls inherit;
"), @"
    error: role option `login` is specified more than once
      ╭▸ 
    2 │ create role r1 login nologin;
      ╰╴                     ━━━━━━━
    error: role option `superuser` is specified more than once
      ╭▸ 
    3 │ create role r2 superuser nosuperuser;
      ╰╴                         ━━━━━━━━━━━
    error: role option `inherit` is specified more than once
      ╭▸ 
    4 │ create role r3 inherit noinherit;
      ╰╴                       ━━━━━━━━━
    error: role option `password` is specified more than once
      ╭▸ 
    5 │ create role r4 password 'a' encrypted password 'b';
      ╰╴                            ━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn default_privileges_in_schema_on_schemas() {
    assert_snapshot!(check("
create schema s;
alter default privileges in schema s grant usage on schemas to public;

alter default privileges grant usage on schemas to public;
"), @"
    error: cannot use `in schema` with privileges on `schemas`
      ╭▸ 
    3 │ alter default privileges in schema s grant usage on schemas to public;
      ╰╴                         ━━━━━━━━━━━
    ");
}

#[test]
fn role_grant_to_public() {
    assert_snapshot!(check("
create role r;
create table t (a int);

grant r to public;

grant select on t to public;
"), @"
    error: cannot grant role membership to `public`
      ╭▸ 
    5 │ grant r to public;
      ╰╴           ━━━━━━
    ");
}

#[test]
fn grant_option_to_public() {
    assert_snapshot!(check("
create table t (a int);
create role r;

grant select on t to public with grant option;

grant select on t to r with grant option;
"), @"
    error: grant options can only be granted to roles, not `public`
      ╭▸ 
    5 │ grant select on t to public with grant option;
      ╰╴                     ━━━━━━
    ");
}

#[test]
fn role_grant_columns() {
    assert_snapshot!(check("
create role r;

grant r (a) to current_user;

grant r to current_user;
"), @"
    error: column names cannot be used when granting or revoking roles
      ╭▸ 
    4 │ grant r (a) to current_user;
      ╰╴        ━━━
    ");
}

#[test]
fn invalid_connection_limit() {
    assert_snapshot!(check("
create role r1 connection limit -5;

create role r2 connection limit -1;
create role r3 connection limit 10;
"), @"
    error: invalid connection limit `-5`
      ╭▸ 
    2 │ create role r1 connection limit -5;
      │                                 ━━
      │
      ╰ help: use -1 for no limit
    ");
}

#[test]
fn special_role_specifiers() {
    assert_snapshot!(check("
drop role current_user;
drop role session_user;
alter role current_user rename to x;

alter role current_user set work_mem = '1MB';
"), @"
    error: cannot use a special role specifier in `drop role`
      ╭▸ 
    2 │ drop role current_user;
      ╰╴          ━━━━━━━━━━━━
    error: cannot use a special role specifier in `drop role`
      ╭▸ 
    3 │ drop role session_user;
      ╰╴          ━━━━━━━━━━━━
    error: cannot use a special role specifier in `rename`
      ╭▸ 
    4 │ alter role current_user rename to x;
      ╰╴           ━━━━━━━━━━━━
    ");
}
