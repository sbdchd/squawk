use insta::assert_snapshot;

use super::check;

#[test]
fn untrusted_language_privileges() {
    assert_snapshot!(check("
grant usage on language internal to public;
revoke usage on language c from public;
grant usage on language sql to public;
create function h() returns language_handler
  language c
  as 'x';
create trusted language t handler h;
create language u handler h;
grant usage on language t to public;
grant usage on language u to public;
"), @"
    error: cannot grant or revoke privileges on untrusted language `internal`
      ╭▸ 
    2 │ grant usage on language internal to public;
      │                         ━━━━━━━━
      │
      ╰ help: only superusers can use untrusted languages
    error: cannot grant or revoke privileges on untrusted language `c`
      ╭▸ 
    3 │ revoke usage on language c from public;
      │                          ━
      │
      ╰ help: only superusers can use untrusted languages
    error: cannot grant or revoke privileges on untrusted language `u`
       ╭▸ 
    11 │ grant usage on language u to public;
       │                         ━
       │
       ╰ help: only superusers can use untrusted languages
    ");
}

#[test]
fn create_language() {
    assert_snapshot!(check("
create function h() returns language_handler language c as 'h';
create function i(internal) returns void language c as 'i';
create function v(oid) returns void language c as 'v';
create language l handler h inline i validator v;
create or replace procedural language l handler h;
create language l2 handler missing_h inline v validator i;
create language l;
create language sql;
"), @"
    error: cannot find function `missing_h`
      ╭▸ 
    7 │ create language l2 handler missing_h inline v validator i;
      ╰╴                           ━━━━━━━━━
    error: cannot find function `v`
      ╭▸ 
    7 │ create language l2 handler missing_h inline v validator i;
      ╰╴                                            ━
    error: cannot find function `i`
      ╭▸ 
    7 │ create language l2 handler missing_h inline v validator i;
      ╰╴                                                        ━
    error: language `l` already exists
      ╭▸ 
    8 │ create language l;
      ╰╴                ━
    error: language `sql` already exists
      ╭▸ 
    9 │ create language sql;
      ╰╴                ━━━
    ");
}

#[test]
fn function_language() {
    assert_snapshot!(check("
create function a() returns int language sql as 'select 1';
create function b() returns int language plpgsql as 'begin return 1; end';
create function c() returns int language 'sql' as 'select 1';
create function d() returns int language plpython3u as 'return 1';
create function e() returns int language 'SQL' as 'select 1';
create procedure p() language missing as '';
do $$ begin end $$;
do language plpgsql $$ begin end $$;
do language missing $$ begin end $$;
"), @"
    error: cannot find language `plpython3u`
      ╭▸ 
    5 │ create function d() returns int language plpython3u as 'return 1';
      ╰╴                                         ━━━━━━━━━━
    error: cannot find language `SQL`
      ╭▸ 
    6 │ create function e() returns int language 'SQL' as 'select 1';
      ╰╴                                         ━━━━━
    error: cannot find language `missing`
      ╭▸ 
    7 │ create procedure p() language missing as '';
      ╰╴                              ━━━━━━━
    error: cannot find language `missing`
       ╭▸ 
    10 │ do language missing $$ begin end $$;
       ╰╴            ━━━━━━━
    ");
}

#[test]
fn drop_language() {
    assert_snapshot!(check("
create language l;
drop language l;
drop language l;
drop procedural language if exists l;
create function f() returns int language l as '';
"), @"
    error: cannot find language `l`
      ╭▸ 
    4 │ drop language l;
      ╰╴              ━
    error: cannot find language `l`
      ╭▸ 
    6 │ create function f() returns int language l as '';
      ╰╴                                         ━
    ");
}

#[test]
fn language_rollback() {
    assert_snapshot!(check("
create language l;
begin;
drop language l;
create language l2;
rollback;
create function f() returns int language l as '';
create function g() returns int language l2 as '';
"), @"
    error: cannot find language `l2`
      ╭▸ 
    8 │ create function g() returns int language l2 as '';
      ╰╴                                         ━━
    ");
}

#[test]
fn alter_language() {
    assert_snapshot!(check("
create role r;
create language l;
create language l2;
alter language l owner to r;
alter language l owner to missing_role;
alter language missing owner to r;
alter language l rename to l2;
alter procedural language l rename to l3;
create function f() returns int language l3 as '';
create function g() returns int language l as '';
"), @"
    error: cannot find role `missing_role`
      ╭▸ 
    6 │ alter language l owner to missing_role;
      ╰╴                          ━━━━━━━━━━━━
    error: cannot find language `missing`
      ╭▸ 
    7 │ alter language missing owner to r;
      ╰╴               ━━━━━━━
    error: language `l2` already exists
      ╭▸ 
    8 │ alter language l rename to l2;
      ╰╴                           ━━
    error: cannot find language `l`
       ╭▸ 
    11 │ create function g() returns int language l as '';
       ╰╴                                         ━
    ");
}

#[test]
fn do_language_without_inline_handler() {
    assert_snapshot!(check("
do language c 'x';
do language 'internal' 'x';

do language plpgsql 'begin end';
do 'begin end';
create function h() returns language_handler
  language c
  as 'h';
create function i(internal) returns void
  language c
  as 'i';
create language l handler h inline i;
do language l 'x';
"), @"
    error: language `c` does not support `do` blocks
      ╭▸ 
    2 │ do language c 'x';
      │    ━━━━━━━━━━
      │
      ╰ help: use a language with an inline handler, like `plpgsql`
    error: language `internal` does not support `do` blocks
      ╭▸ 
    3 │ do language 'internal' 'x';
      │    ━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: use a language with an inline handler, like `plpgsql`
    ");
}
