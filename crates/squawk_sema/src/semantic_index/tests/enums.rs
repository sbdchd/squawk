use insta::assert_snapshot;

use super::check;

#[test]
fn enum_label_values() {
    assert_snapshot!(check("
create type mood as enum ('happy', 'sad');
create domain moody as mood;
create table t (m mood, d moody, s text);
select 'sad'::mood, cast('happy' as mood), mood 'sad', null::mood;
select 'nope'::mood;
select * from t where m = 'sad' or 'happy' <> m or d = 'sad';
select * from t where m = 'nope' or d in ('happy', 'nope');
select * from t where m in ('sad') and m is distinct from 'meh';
select * from t where s = 'nope';
alter type mood rename value 'sad' to 'blue';
select 'sad'::mood, 'blue'::mood;
"), @"
    error: invalid input value `nope` for enum `mood`
      ╭▸ 
    6 │ select 'nope'::mood;
      ╰╴       ━━━━━━
    error: cannot find operator `moody = unknown`
      ╭▸ 
    7 │ select * from t where m = 'sad' or 'happy' <> m or d = 'sad';
      │                                                      ━
      │
      ╰ help: consider adding explicit type casts
    error: invalid input value `nope` for enum `mood`
      ╭▸ 
    8 │ select * from t where m = 'nope' or d in ('happy', 'nope');
      ╰╴                          ━━━━━━
    error: cannot find operator `moody = mood`
      ╭▸ 
    8 │ select * from t where m = 'nope' or d in ('happy', 'nope');
      │                                       ━━
      │
      ╰ help: consider adding explicit type casts
    error: invalid input value `nope` for enum `mood`
      ╭▸ 
    8 │ select * from t where m = 'nope' or d in ('happy', 'nope');
      ╰╴                                                   ━━━━━━
    error: invalid input value `meh` for enum `mood`
      ╭▸ 
    9 │ select * from t where m in ('sad') and m is distinct from 'meh';
      ╰╴                                                          ━━━━━
    error: invalid input value `sad` for enum `mood`
       ╭▸ 
    12 │ select 'sad'::mood, 'blue'::mood;
       ╰╴       ━━━━━
    ");
}

#[test]
fn alter_type_enum_values() {
    assert_snapshot!(check("
create type e as enum ('a', 'b');
alter type e add value 'c' after 'b';
alter type e add value if not exists 'c';
alter type e rename value 'a' to 'z';
"), @"no diagnostics");
}

#[test]
fn enum_labels() {
    assert_snapshot!(check("
create type mood as enum ('sad', 'ok', 'sad');
alter type mood add value 'happy' after 'ok';
alter type mood add value 'meh' before 'nope';
alter type mood add value 'ok';
alter type mood add value if not exists 'ok';
alter type mood rename value 'sad' to 'blue';
alter type mood rename value 'sad' to 'grey';
alter type mood rename value 'blue' to 'ok';
alter type mood add value 'x' before 'blue';
create type c as (a int);
alter type c add value 'x';
alter type c rename value 'a' to 'b';
begin;
alter type mood add value 'temp';
alter type mood rename value 'ok' to 'fine';
rollback;
alter type mood add value 'a' after 'temp';
alter type mood add value 'b' after 'fine';
alter type mood add value 'c' after 'ok';
"), @"
    error: enum label `sad` already exists
      ╭▸ 
    2 │ create type mood as enum ('sad', 'ok', 'sad');
      ╰╴                                       ━━━━━
    error: cannot find enum label `nope`
      ╭▸ 
    4 │ alter type mood add value 'meh' before 'nope';
      ╰╴                                       ━━━━━━
    error: enum label `ok` already exists
      ╭▸ 
    5 │ alter type mood add value 'ok';
      ╰╴                          ━━━━
    error: cannot find enum label `sad`
      ╭▸ 
    8 │ alter type mood rename value 'sad' to 'grey';
      ╰╴                             ━━━━━
    error: enum label `ok` already exists
      ╭▸ 
    9 │ alter type mood rename value 'blue' to 'ok';
      ╰╴                                       ━━━━
    error: `c` is not an enum
       ╭▸ 
    12 │ alter type c add value 'x';
       ╰╴           ━
    error: `c` is not an enum
       ╭▸ 
    13 │ alter type c rename value 'a' to 'b';
       ╰╴           ━
    error: cannot find enum label `temp`
       ╭▸ 
    18 │ alter type mood add value 'a' after 'temp';
       ╰╴                                    ━━━━━━
    error: cannot find enum label `fine`
       ╭▸ 
    19 │ alter type mood add value 'b' after 'fine';
       ╰╴                                    ━━━━━━
    ");
}

#[test]
fn similar_enum_label() {
    assert_snapshot!(check("
create type status as enum ('active', 'inactive', 'it''s');
select 'actve'::status;
select 'ACTIVE'::status;
select 'its'::status;
select 'zzz'::status;
"), @"
    error: invalid input value `actve` for enum `status`
      ╭▸ 
    3 │ select 'actve'::status;
      │        ━━━━━━━
      ╰╴
    help: an enum label with a similar name exists
      ╭╴
    3 │ select 'active'::status;
      ╰╴           +
    error: invalid input value `ACTIVE` for enum `status`
      ╭▸ 
    4 │ select 'ACTIVE'::status;
      │        ━━━━━━━━
      ╰╴
    help: an enum label with a similar name exists
      ╭╴
    4 - select 'ACTIVE'::status;
    4 + select 'active'::status;
      ╰╴
    error: invalid input value `its` for enum `status`
      ╭▸ 
    5 │ select 'its'::status;
      │        ━━━━━
      ╰╴
    help: an enum label with a similar name exists
      ╭╴
    5 │ select 'it''s'::status;
      ╰╴          ++
    error: invalid input value `zzz` for enum `status`
      ╭▸ 
    6 │ select 'zzz'::status;
      ╰╴       ━━━━━
    ");
}

#[test]
fn similar_enum_label_in_alter_type() {
    assert_snapshot!(check("
create type status as enum ('active', 'inactive');
alter type status rename value 'actve' to 'live';
alter type status add value 'paused' before 'inactve';
alter type status add value 'done' after 'zzz';
"), @"
    error: cannot find enum label `actve`
      ╭▸ 
    3 │ alter type status rename value 'actve' to 'live';
      │                                ━━━━━━━
      ╰╴
    help: an enum label with a similar name exists
      ╭╴
    3 │ alter type status rename value 'active' to 'live';
      ╰╴                                   +
    error: cannot find enum label `inactve`
      ╭▸ 
    4 │ alter type status add value 'paused' before 'inactve';
      │                                             ━━━━━━━━━
      ╰╴
    help: an enum label with a similar name exists
      ╭╴
    4 │ alter type status add value 'paused' before 'inactive';
      ╰╴                                                  +
    error: cannot find enum label `zzz`
      ╭▸ 
    5 │ alter type status add value 'done' after 'zzz';
      ╰╴                                         ━━━━━
    ");
}

#[test]
fn foreign_key_on_domain_over_enum() {
    assert_snapshot!(check("
create type mood as enum (
  'a',
  'b'
);
create domain dm as mood;
create table p (m dm primary key);
create table p2 (m mood primary key);

create table c (m dm references p);
create table c2 (m dm references p2);
create table c3 (m mood references p);

create domain di as int;
create table p3 (x di primary key);
create table c4 (x di references p3);
create table c5 (m mood references p2);
"), @"
    error: mismatched types in foreign key constraint `c_m_fkey`
       ╭▸ 
    10 │ create table c (m dm references p);
       │                      ━━━━━━━━━━━━
       │
       ╰ note: column `m` has type `dm` but referenced column `m` has type `dm`
    error: mismatched types in foreign key constraint `c2_m_fkey`
       ╭▸ 
    11 │ create table c2 (m dm references p2);
       │                       ━━━━━━━━━━━━━
       │
       ╰ note: column `m` has type `dm` but referenced column `m` has type `mood`
    error: mismatched types in foreign key constraint `c3_m_fkey`
       ╭▸ 
    12 │ create table c3 (m mood references p);
       │                         ━━━━━━━━━━━━
       │
       ╰ note: column `m` has type `mood` but referenced column `m` has type `dm`
    ");
}

#[test]
fn literal_custom_comparison_operator() {
    assert_snapshot!(check("
create type e as enum (
  'a',
  'b'
);
create type er as range (subtype = e);
create function eqt(e, text) returns bool
  language sql
  return $1::text = $2;
create operator = (
  leftarg = e,
  rightarg = text,
  function = eqt
);
create function ltt(e, text) returns bool
  language sql
  return $1::text < $2;
create operator < (
  leftarg = e,
  rightarg = text,
  function = ltt
);
create function aeq(e[], text) returns bool
  language sql
  return $1::text = $2;
create operator = (
  leftarg = e[],
  rightarg = text,
  function = aeq
);
create function req(er, text) returns bool
  language sql
  return $1::text = $2;
create operator = (
  leftarg = er,
  rightarg = text,
  function = req
);
create table t (
  x e,
  xs e[],
  r er
);

select 'a'::e = 'zzz';
select x < 'zzz' from t;
select x = any('{zzz}') from t;
select x in ('zzz') from t;
select case x when 'zzz' then 1 end from t;
select nullif(x, 'zzz') from t;
select xs = '{zzz}' from t;
select r = '[zzz,zzz]' from t;

select 'zzz' = 'a'::e;
select x <> 'zzz' from t;
select x in ('zzz', 'yyy') from t;
select x not in ('zzz') from t;
select xs <> '{zzz}' from t;
"), @"
    error: invalid input value `zzz` for enum `e`
       ╭▸ 
    54 │ select 'zzz' = 'a'::e;
       ╰╴       ━━━━━
    error: invalid input value `zzz` for enum `e`
       ╭▸ 
    55 │ select x <> 'zzz' from t;
       ╰╴            ━━━━━
    error: invalid input value `zzz` for enum `e`
       ╭▸ 
    56 │ select x in ('zzz', 'yyy') from t;
       ╰╴             ━━━━━
    error: invalid input value `yyy` for enum `e`
       ╭▸ 
    56 │ select x in ('zzz', 'yyy') from t;
       ╰╴                    ━━━━━
    error: invalid input value `zzz` for enum `e`
       ╭▸ 
    57 │ select x not in ('zzz') from t;
       ╰╴                 ━━━━━
    error: invalid input value `zzz` for enum `e`
       ╭▸ 
    58 │ select xs <> '{zzz}' from t;
       ╰╴               ━━━
    ");
}

#[test]
fn uncommitted_enum_value() {
    assert_snapshot!(check("
create type e as enum (
  'a'
);
begin;
alter type e add value 'b';
select 'b'::e;
commit;

select 'b'::e;
begin;
select 'a'::e;
create type f as enum (
  'a'
);
alter type f add value 'b';
select 'b'::f;
commit;
"), @"
    error: cannot use new value `b` of enum `e` before it is committed
      ╭▸ 
    7 │ select 'b'::e;
      │        ━━━
      │
      ╰ help: commit the transaction that adds the value first
    ");
}

#[test]
fn enum_label_too_long() {
    assert_snapshot!(check("
create type e as enum ('aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa');
alter type e add value 'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb';

create type f as enum ('aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa');
"), @"
    error: enum label is 70 bytes long, but the limit is 63 bytes
      ╭▸ 
    2 │ create type e as enum ('aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa');
      ╰╴                       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: enum label is 70 bytes long, but the limit is 63 bytes
      ╭▸ 
    3 │ alter type e add value 'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb';
      ╰╴                       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}
