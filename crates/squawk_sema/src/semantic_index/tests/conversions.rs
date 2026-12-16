use insta::assert_snapshot;

use super::check;

#[test]
fn create_conversion_function_without_bool_arg() {
    assert_snapshot!(check("
create function f(int, int, cstring, internal, int) returns void language c as 'f';
create conversion c for 'LATIN1' to 'UTF8' from f;
"), @"
    error: cannot find function `f`
      ╭▸ 
    3 │ create conversion c for 'LATIN1' to 'UTF8' from f;
      ╰╴                                                ━
    ");
}

#[test]
fn create_conversion() {
    assert_snapshot!(check("
create function f(int, int, cstring, internal, int, bool) returns int language c as 'f';
create function g(int) returns int language c as 'g';
create conversion c for 'LATIN1' to 'UTF8' from f;
create default conversion s.c2 for 'LATIN1' to 'UTF8' from f;
create conversion c3 for 'LATIN1' to 'UTF8' from g;
create conversion c for 'LATIN1' to 'UTF8' from f;
create conversion public.c for 'LATIN1' to 'UTF8' from f;
create conversion utf8_to_iso_8859_1 for 'UTF8' to 'LATIN1' from utf8_to_iso8859_1;
"), @"
    error: cannot find schema `s`
      ╭▸ 
    5 │ create default conversion s.c2 for 'LATIN1' to 'UTF8' from f;
      ╰╴                          ━
    error: cannot find function `g`
      ╭▸ 
    6 │ create conversion c3 for 'LATIN1' to 'UTF8' from g;
      ╰╴                                                 ━
    error: conversion `c` already exists
      ╭▸ 
    7 │ create conversion c for 'LATIN1' to 'UTF8' from f;
      ╰╴                  ━
    error: conversion `c` already exists
      ╭▸ 
    8 │ create conversion public.c for 'LATIN1' to 'UTF8' from f;
      ╰╴                         ━
    ");
}

#[test]
fn alter_conversion() {
    assert_snapshot!(check("
create role r;
create schema s;
create function f(int, int, cstring, internal, int, bool) returns int language c as 'f';
create conversion c for 'LATIN1' to 'UTF8' from f;
create conversion c2 for 'LATIN1' to 'UTF8' from f;
create conversion s.c4 for 'LATIN1' to 'UTF8' from f;
alter conversion c owner to r;
alter conversion c owner to missing_role;
alter conversion missing owner to r;
alter conversion c rename to c2;
alter conversion c rename to c3;
alter conversion c3 set schema s;
alter conversion s.c3 owner to r;
alter conversion c3 owner to r;
alter conversion c2 rename to c4;
alter conversion c4 set schema s;
alter conversion c2 set schema missing_schema;
"), @"
    error: cannot find role `missing_role`
      ╭▸ 
    9 │ alter conversion c owner to missing_role;
      ╰╴                            ━━━━━━━━━━━━
    error: cannot find conversion `missing`
       ╭▸ 
    10 │ alter conversion missing owner to r;
       ╰╴                 ━━━━━━━
    error: conversion `c2` already exists
       ╭▸ 
    11 │ alter conversion c rename to c2;
       ╰╴                             ━━
    error: cannot find conversion `c3`
       ╭▸ 
    15 │ alter conversion c3 owner to r;
       ╰╴                 ━━
    error: conversion `c4` already exists in schema `s`
       ╭▸ 
    17 │ alter conversion c4 set schema s;
       ╰╴                               ━
    error: cannot find conversion `c2`
       ╭▸ 
    18 │ alter conversion c2 set schema missing_schema;
       ╰╴                 ━━
    error: cannot find schema `missing_schema`
       ╭▸ 
    18 │ alter conversion c2 set schema missing_schema;
       ╰╴                               ━━━━━━━━━━━━━━
    ");
}

#[test]
fn drop_conversion() {
    assert_snapshot!(check("
create function f(int, int, cstring, internal, int, bool) returns int language c as 'f';
create conversion c for 'LATIN1' to 'UTF8' from f;
drop conversion c;
drop conversion c;
drop conversion if exists c;
drop conversion pg_catalog.utf8_to_iso_8859_1;
drop conversion utf8_to_iso_8859_1;
create conversion c for 'LATIN1' to 'UTF8' from f;
"), @"
    error: cannot find conversion `c`
      ╭▸ 
    5 │ drop conversion c;
      ╰╴                ━
    error: cannot find conversion `utf8_to_iso_8859_1`
      ╭▸ 
    8 │ drop conversion utf8_to_iso_8859_1;
      ╰╴                ━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn conversion_rollback() {
    assert_snapshot!(check("
create function f(int, int, cstring, internal, int, bool) returns int language c as 'f';
create conversion c for 'LATIN1' to 'UTF8' from f;
begin;
drop conversion c;
create conversion c2 for 'LATIN1' to 'UTF8' from f;
rollback;
drop conversion c;
drop conversion c2;
"), @"
    error: cannot find conversion `c2`
      ╭▸ 
    9 │ drop conversion c2;
      ╰╴                ━━
    ");
}

#[test]
fn drop_conversion_duplicate_names() {
    assert_snapshot!(check("
create function f(int, int, cstring, internal, int, bool) returns int language c as 'f';
create conversion c for 'LATIN1' to 'UTF8' from f;
drop conversion c, c;
drop conversion c;
"), @"
    error: cannot find conversion `c`
      ╭▸ 
    5 │ drop conversion c;
      ╰╴                ━
    ");
}
