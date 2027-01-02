use insta::assert_snapshot;

use super::check;

#[test]
fn transform_missing() {
    assert_snapshot!(check("
create language plpython3u;
create type t as (a int);
create function from_t(internal) returns internal language sql return null;
create function to_t(internal) returns t language sql return null;
create transform for t language plpython3u (
  from sql with function from_t(internal),
  to sql with function to_t(internal)
);
create transform for nope language plpython3u (
  from sql with function nope_from(internal),
  to sql with function to_t(int)
);
drop transform for t language plpython3u;
drop transform for nope language plpython3u;
drop transform if exists for nope language plpython3u;
"), @"
    error: functions cannot return type `internal`
      ╭▸ 
    4 │ create function from_t(internal) returns internal language sql return null;
      ╰╴                ━━━━━━
    error: functions cannot have parameters of type `internal`
      ╭▸ 
    4 │ create function from_t(internal) returns internal language sql return null;
      ╰╴                       ━━━━━━━━
    error: functions cannot have parameters of type `internal`
      ╭▸ 
    5 │ create function to_t(internal) returns t language sql return null;
      ╰╴                     ━━━━━━━━
    error: cannot find type `nope`
       ╭▸ 
    10 │ create transform for nope language plpython3u (
       ╰╴                     ━━━━
    error: cannot find function `nope_from(internal)`
       ╭▸ 
    11 │   from sql with function nope_from(internal),
       ╰╴                         ━━━━━━━━━
    error: cannot find function `to_t(int4)`
       ╭▸ 
    12 │   to sql with function to_t(int)
       ╰╴                       ━━━━
    error: cannot find type `nope`
       ╭▸ 
    15 │ drop transform for nope language plpython3u;
       ╰╴                   ━━━━
    ");
}

#[test]
fn transform_created_and_dropped() {
    assert_snapshot!(check("
create language plpython3u;
create type t as (a int);
create function from_t(internal) returns internal language sql return null;
create function to_t(internal) returns t language sql return null;
create transform for t language plpython3u (from sql with function from_t(internal));
create transform for t language plpython3u (from sql with function from_t(internal));
create or replace transform for t language plpython3u (to sql with function to_t(internal));
comment on transform for t language plpython3u is 'c';
drop transform for t language plpython3u;
drop transform for t language plpython3u;
comment on transform for t language plpython3u is 'c';
begin;
create transform for t language plpython3u (from sql with function from_t(internal));
rollback;
drop transform for t language plpython3u;
create transform for t language plpython3u (from sql with function from_t(internal));
drop function from_t(internal) cascade;
drop transform for t language plpython3u;
"), @"
    error: functions cannot return type `internal`
      ╭▸ 
    4 │ create function from_t(internal) returns internal language sql return null;
      ╰╴                ━━━━━━
    error: functions cannot have parameters of type `internal`
      ╭▸ 
    4 │ create function from_t(internal) returns internal language sql return null;
      ╰╴                       ━━━━━━━━
    error: functions cannot have parameters of type `internal`
      ╭▸ 
    5 │ create function to_t(internal) returns t language sql return null;
      ╰╴                     ━━━━━━━━
    error: transform for type `t` and language `plpython3u` already exists
      ╭▸ 
    7 │ create transform for t language plpython3u (from sql with function from_t(internal));
      ╰╴                     ━
    error: cannot find transform for type `t` and language `plpython3u`
       ╭▸ 
    11 │ drop transform for t language plpython3u;
       ╰╴                   ━
    error: cannot find transform for type `t` and language `plpython3u`
       ╭▸ 
    12 │ comment on transform for t language plpython3u is 'c';
       ╰╴           ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cannot find transform for type `t` and language `plpython3u`
       ╭▸ 
    16 │ drop transform for t language plpython3u;
       ╰╴                   ━
    error: cannot find transform for type `t` and language `plpython3u`
       ╭▸ 
    19 │ drop transform for t language plpython3u;
       ╰╴                   ━
    ");
}

#[test]
fn function_transform_missing() {
    assert_snapshot!(check("
create function f(int) returns int
  language sql
  transform for type int
  as 'select 1';
create function g(int) returns int
  transform for type int,
  for type text
  language sql
  as 'select 1';

create language plpython3u;
create function from_int(internal) returns internal
  language sql
  return null;
create transform for int language plpython3u (
  from sql with function from_int(internal)
);
create function h(int) returns int
  language plpython3u
  transform for type int
  as 'return 1';
"), @"
    error: cannot find transform for type `int4` and language `sql`
      ╭▸ 
    4 │   transform for type int
      ╰╴                     ━━━
    error: cannot find transform for type `int4` and language `sql`
      ╭▸ 
    7 │   transform for type int,
      ╰╴                     ━━━
    error: cannot find transform for type `text` and language `sql`
      ╭▸ 
    8 │   for type text
      ╰╴           ━━━━
    error: functions cannot return type `internal`
       ╭▸ 
    13 │ create function from_int(internal) returns internal
       ╰╴                ━━━━━━━━
    error: functions cannot have parameters of type `internal`
       ╭▸ 
    13 │ create function from_int(internal) returns internal
       ╰╴                         ━━━━━━━━
    ");
}
