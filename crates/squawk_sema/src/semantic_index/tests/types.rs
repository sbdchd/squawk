use insta::assert_snapshot;

use super::{build_index, check};

#[test]
fn drop_relation_row_type() {
    assert_snapshot!(check("
create table t (a int);
drop type t;
create view v as
  select 1 a;
drop type v;
create materialized view m as
  select 1 a;
drop type public.m;
drop type if exists nope;
"), @"
    error: cannot drop type `t` because table `t` requires it
      ╭▸ 
    3 │ drop type t;
      │           ━
      │
      ╰ help: drop the relation instead
    error: cannot drop type `v` because view `v` requires it
      ╭▸ 
    6 │ drop type v;
      │           ━
      │
      ╰ help: drop the relation instead
    error: cannot drop type `m` because materialized view `m` requires it
      ╭▸ 
    9 │ drop type public.m;
      │           ━━━━━━━━
      │
      ╰ help: drop the relation instead
    ");
}

#[test]
fn unresolved_type() {
    assert_snapshot!(check("
create type mood as enum ('a');
select 'a'::mood, 'a'::nope, 1::int, '{}'::text[], now()::timestamptz, 1::double precision;
create table t (a nope2);
"), @"
    error: cannot find type `nope`
      ╭▸ 
    3 │ select 'a'::mood, 'a'::nope, 1::int, '{}'::text[], now()::timestamptz, 1::double precision;
      ╰╴                       ━━━━
    error: cannot find type `nope2`
      ╭▸ 
    4 │ create table t (a nope2);
      ╰╴                  ━━━━━
    ");
}

#[test]
fn dropped_type() {
    assert_snapshot!(check("
create type mood as enum ('a');
create domain posint as int;
create type floatrange as range (subtype = float8);
drop type mood, nope;
drop type if exists nope2;
drop domain mood;
drop domain posint;
drop type floatrange;
select 'a'::mood, 1::posint, '{}'::floatmultirange;
"), @"
    error: cannot find type `nope`
      ╭▸ 
    5 │ drop type mood, nope;
      ╰╴                ━━━━
    error: cannot find type `mood`
      ╭▸ 
    7 │ drop domain mood;
      ╰╴            ━━━━
    error: cannot find type `mood`
       ╭▸ 
    10 │ select 'a'::mood, 1::posint, '{}'::floatmultirange;
       ╰╴            ━━━━
    error: cannot find type `posint`
       ╭▸ 
    10 │ select 'a'::mood, 1::posint, '{}'::floatmultirange;
       │                      ━━━━━━
       ╰╴
    help: a type with a similar name exists
       ╭╴
    10 - select 'a'::mood, 1::posint, '{}'::floatmultirange;
    10 + select 'a'::mood, 1::point, '{}'::floatmultirange;
       ╰╴
    error: cannot find type `floatmultirange`
       ╭▸ 
    10 │ select 'a'::mood, 1::posint, '{}'::floatmultirange;
       │                                    ━━━━━━━━━━━━━━━
       ╰╴
    help: a type with a similar name exists
       ╭╴
    10 - select 'a'::mood, 1::posint, '{}'::floatmultirange;
    10 + select 'a'::mood, 1::posint, '{}'::datemultirange;
       ╰╴
    ");
}

#[test]
fn rollback_drop_type() {
    assert_snapshot!(check("
create type e as enum ('a');
begin;
drop type e;
rollback;
create table t (a e);
"), @"no diagnostics");
}

#[test]
fn duplicate_type() {
    assert_snapshot!(check("
create type e as enum ('a');
create type e as enum ('b');
create domain e as int;
create table e (a int);
create table t (a int);
create type t as (a int);
"), @"
    error: type `e` already exists
      ╭▸ 
    3 │ create type e as enum ('b');
      ╰╴            ━
    error: type `e` already exists
      ╭▸ 
    4 │ create domain e as int;
      ╰╴              ━
    error: type `e` already exists
      ╭▸ 
    5 │ create table e (a int);
      ╰╴             ━
    error: relation `t` already exists
      ╭▸ 
    7 │ create type t as (a int);
      ╰╴            ━
    ");
}

#[test]
fn shell_type_completed() {
    assert_snapshot!(check("
create type t;
create function t_in(cstring) returns t language internal as 'int4in';
create function t_out(t) returns cstring language internal as 'int4out';
create type t (input = t_in, output = t_out);
create type t (input = t_in, output = t_out);
"), @"
    error: type `t` already exists
      ╭▸ 
    6 │ create type t (input = t_in, output = t_out);
      ╰╴            ━
    ");
}

#[test]
fn shell_type_completion_rolled_back() {
    assert_snapshot!(check("
create type t;
begin;
create type t (input = int4in, output = int4out);
rollback;
create type t (input = int4in, output = int4out);
"), @"no diagnostics");
}

#[test]
fn implicit_shell_type_from_return_type() {
    assert_snapshot!(check("
create function t_in(cstring) returns t language internal as 'int4in';
create function t_out(t) returns cstring language internal as 'int4out';
create type t (input = t_in, output = t_out);
"), @"no diagnostics");
}

#[test]
fn base_type_unresolved_functions() {
    assert_snapshot!(check("
create type t (
  input = t_in,
  output = t_out,
  receive = t_recv,
  send = t_send,
  typmod_in = t_typmod_in,
  typmod_out = t_typmod_out,
  analyze = t_analyze,
  subscript = t_subscript,
  like = missing,
  element = missing_element
);
"), @"
    error: cannot find function `t_in`
      ╭▸ 
    3 │   input = t_in,
      ╰╴          ━━━━
    error: cannot find function `t_out`
      ╭▸ 
    4 │   output = t_out,
      ╰╴           ━━━━━
    error: cannot find function `t_recv`
      ╭▸ 
    5 │   receive = t_recv,
      ╰╴            ━━━━━━
    error: cannot find function `t_send`
      ╭▸ 
    6 │   send = t_send,
      ╰╴         ━━━━━━
    error: cannot find function `t_typmod_in`
      ╭▸ 
    7 │   typmod_in = t_typmod_in,
      ╰╴              ━━━━━━━━━━━
    error: cannot find function `t_typmod_out`
      ╭▸ 
    8 │   typmod_out = t_typmod_out,
      ╰╴               ━━━━━━━━━━━━
    error: cannot find function `t_analyze`
      ╭▸ 
    9 │   analyze = t_analyze,
      ╰╴            ━━━━━━━━━
    error: cannot find function `t_subscript`
       ╭▸ 
    10 │   subscript = t_subscript,
       ╰╴              ━━━━━━━━━━━
    error: cannot find type `missing`
       ╭▸ 
    11 │   like = missing,
       ╰╴         ━━━━━━━
    error: cannot find type `missing_element`
       ╭▸ 
    12 │   element = missing_element
       ╰╴            ━━━━━━━━━━━━━━━
    ");
}

#[test]
fn drop_types_together() {
    assert_snapshot!(check("
create type a as enum ('x');
create type b as (x a);
create domain d as a;
drop type a, b;
drop type a, b, d;
"), @"
    error: cannot drop type `a` because other objects depend on it
      ╭▸ 
    5 │ drop type a, b;
      │           ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    5 │ drop type a, b cascade;
      ╰╴               +++++++
    ");
}

#[test]
fn alter_type_rename_and_schema() {
    assert_snapshot!(check("
create schema s;
create type t as (a int);
create table u (c t);
alter type t rename to t2;
select 1::t;
select (c).a from u;
alter type t2 set schema s;
select null::s.t2;
alter type nope rename to x;
alter type s.t2 owner to nope;
"), @"
    error: cannot find type `t`
      ╭▸ 
    6 │ select 1::t;
      │           ━
      ╰╴
    help: a type with a similar name exists
      ╭╴
    6 │ select 1::t2;
      ╰╴           +
    error: cannot find type `nope`
       ╭▸ 
    10 │ alter type nope rename to x;
       ╰╴           ━━━━
    error: cannot find role `nope`
       ╭▸ 
    11 │ alter type s.t2 owner to nope;
       ╰╴                         ━━━━
    ");
}

#[test]
fn alter_type_set_options() {
    assert_snapshot!(check("
create type t;
create function t_in(cstring) returns t language c as 'x';
create function t_out(t) returns cstring language c as 'x';
create type t (input = t_in, output = t_out);
create function t_send(t) returns bytea language c as 'x';
alter type t set (send = t_send, receive = nope);
drop function t_send(t);
drop function t_send(t) cascade;
select null::t;
"), @"
    error: cannot find function `nope`
      ╭▸ 
    7 │ alter type t set (send = t_send, receive = nope);
      ╰╴                                           ━━━━
    error: cannot drop function `t_send` because other objects depend on it
      ╭▸ 
    8 │ drop function t_send(t);
      │               ━━━━━━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    8 │ drop function t_send(t) cascade;
      ╰╴                        +++++++
    error: cannot find type `t`
       ╭▸ 
    10 │ select null::t;
       ╰╴             ━
    ");
}

#[test]
fn similar_type() {
    assert_snapshot!(check("
create schema app;
create type app.status as enum ('a');
create table t (a intt, b integr, c bolean, d app.statuss, e txt);
"), @"
    error: cannot find type `intt`
      ╭▸ 
    4 │ create table t (a intt, b integr, c bolean, d app.statuss, e txt);
      │                   ━━━━
      ╰╴
    help: a type with a similar name exists
      ╭╴
    4 - create table t (a intt, b integr, c bolean, d app.statuss, e txt);
    4 + create table t (a int, b integr, c bolean, d app.statuss, e txt);
      ╰╴
    error: cannot find type `integr`
      ╭▸ 
    4 │ create table t (a intt, b integr, c bolean, d app.statuss, e txt);
      │                           ━━━━━━
      ╰╴
    help: a type with a similar name exists
      ╭╴
    4 │ create table t (a intt, b integer, c bolean, d app.statuss, e txt);
      ╰╴                               +
    error: cannot find type `bolean`
      ╭▸ 
    4 │ create table t (a intt, b integr, c bolean, d app.statuss, e txt);
      │                                     ━━━━━━
      ╰╴
    help: a type with a similar name exists
      ╭╴
    4 │ create table t (a intt, b integr, c boolean, d app.statuss, e txt);
      ╰╴                                      +
    error: cannot find type `statuss`
      ╭▸ 
    4 │ create table t (a intt, b integr, c bolean, d app.statuss, e txt);
      │                                                   ━━━━━━━
      ╰╴
    help: a type with a similar name exists
      ╭╴
    4 - create table t (a intt, b integr, c bolean, d app.statuss, e txt);
    4 + create table t (a intt, b integr, c bolean, d app.status, e txt);
      ╰╴
    error: cannot find type `txt`
      ╭▸ 
    4 │ create table t (a intt, b integr, c bolean, d app.statuss, e txt);
      │                                                              ━━━
      ╰╴
    help: a type with a similar name exists
      ╭╴
    4 │ create table t (a intt, b integr, c bolean, d app.statuss, e text);
      ╰╴                                                              +
    ");
}

#[test]
fn similar_type_respects_kind() {
    assert_snapshot!(check("
create type mood as enum ('a');
alter domain moood owner to current_user;
"), @"
    error: cannot find type `moood`
      ╭▸ 
    3 │ alter domain moood owner to current_user;
      ╰╴             ━━━━━
    ");
}

#[test]
fn similar_type_skips_dropped() {
    assert_snapshot!(check("
create type mood as enum ('a');
drop type mood;
select 'a'::moood;
"), @"
    error: cannot find type `moood`
      ╭▸ 
    4 │ select 'a'::moood;
      ╰╴            ━━━━━
    ");
}

#[test]
fn derived_array_type_names() {
    assert_snapshot!(check("
create type e as enum (
  'a'
);
create table t (a int);
create function f(e[]) returns int
  language sql
  return 1;
create table u (
  a _e,
  b _t
);
select '{a}'::_e, '{1}'::_int4, null::_t, f('{a}'::_e);
select f('a'::e);
"), @"
    error: mismatched types for argument `$1` of `f`
       ╭▸ 
    14 │ select f('a'::e);
       │          ━━━━━━
       │
       ╰ note: expected `e[]`, found `e`
    ");
}

#[test]
fn array_type_names_follow_creation_order() {
    assert_snapshot!(check("
create schema s;
create type _x as enum (
  'a'
);
create type x as enum (
  'b'
);
create function fx(x[]) returns int
  language sql
  return 1;
select fx(null::_x_1);
select fx(null::_x);
select '{a}'::__x;
create type y as enum (
  'a'
);
create type _y as enum (
  'b'
);
create function fy(y[]) returns int
  language sql
  return 1;
select fy(null::__y);
select '{b}'::__y_1;
select '{b}'::_y_1;
alter type y rename to w;
select fy(null::_w);
select '{a}'::__y;
create type aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa as enum (
  'a'
);
select '{a}'::_aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa;
create table _t (a int);
create table t (a int);
select null::_t_1;
create type s._q as enum (
  'a'
);
create type q as enum (
  'a'
);
alter type q set schema s;
create type z as enum (
  'a'
);
begin;
create type _z as enum (
  'a'
);
rollback;
select '{a}'::_z;
"), @"
    error: mismatched types for argument `$1` of `fx`
       ╭▸ 
    13 │ select fx(null::_x);
       │           ━━━━━━━━
       │
       ╰ note: expected `x[]`, found `_x`
    error: cannot find type `_y_1`
       ╭▸ 
    26 │ select '{b}'::_y_1;
       ╰╴              ━━━━
    error: cannot find type `__y`
       ╭▸ 
    29 │ select '{a}'::__y;
       │               ━━━
       ╰╴
    help: a type with a similar name exists
       ╭╴
    29 - select '{a}'::__y;
    29 + select '{a}'::_y;
       ╰╴
    error: type `_q` already exists in schema `s`
       ╭▸ 
    43 │ alter type q set schema s;
       ╰╴                        ━
    ");
}

#[test]
fn drop_type_full_type_name() {
    assert_snapshot!(check("
create domain d as int;
drop domain d, nosuch;
drop type if exists double precision, nosuch[];
"), @"
    error: cannot find type `nosuch`
      ╭▸ 
    3 │ drop domain d, nosuch;
      ╰╴               ━━━━━━
    ");
}

#[test]
fn type_delimiters() {
    let (_, index) = build_index(
        "
create type mytype;
create function mytype_in(cstring) returns mytype
  language c
  as 'mytype', 'mytype_in';
create function mytype_out(mytype) returns cstring
  language c
  as 'mytype', 'mytype_out';
create type mytype (
  input = mytype_in,
  output = mytype_out,
  delimiter = '|'
);
",
    );
    let delimiter = |schema: &str, name: &str| {
        let schema = index.names.lookup(schema).unwrap();
        let name = index.names.lookup(name).unwrap();
        let id = index.types.named(schema, name).next().unwrap();
        index.types[id].delimiter
    };
    assert_eq!(delimiter("pg_catalog", "box"), ';');
    assert_eq!(delimiter("pg_catalog", "int4"), ',');
    assert_eq!(delimiter("public", "mytype"), '|');
}

#[test]
fn type_modifier_not_allowed() {
    assert_snapshot!(check("
create domain d as varchar(3);
create type e as enum (
  'a'
);
create type c as (
  a int
);
create table t (a int);
create table u (
  a d(5),
  b e(1),
  c c(1),
  d t(1),
  e int4range(1),
  f int4(1),
  g pg_catalog.text(3)
);

create table v (
  a varchar(3),
  b numeric(5, 2),
  c pg_catalog.varchar(3),
  d timestamptz(3),
  e bpchar(2),
  f d[],
  g float(3),
  h decimal(3)
);
"), @"
    error: type `d` does not accept a type modifier
       ╭▸ 
    11 │   a d(5),
       ╰╴     ━━━
    error: type `e` does not accept a type modifier
       ╭▸ 
    12 │   b e(1),
       ╰╴     ━━━
    error: type `c` does not accept a type modifier
       ╭▸ 
    13 │   c c(1),
       ╰╴     ━━━
    error: type `t` does not accept a type modifier
       ╭▸ 
    14 │   d t(1),
       ╰╴     ━━━
    error: type `int4range` does not accept a type modifier
       ╭▸ 
    15 │   e int4range(1),
       ╰╴             ━━━
    error: type `int4` does not accept a type modifier
       ╭▸ 
    16 │   f int4(1),
       ╰╴        ━━━
    error: type `text` does not accept a type modifier
       ╭▸ 
    17 │   g pg_catalog.text(3)
       ╰╴                   ━━━
    ");
}

#[test]
fn shell_type_modifier() {
    assert_snapshot!(check("
create type s;
create function f(cstring) returns s(3)
  language internal
  immutable
  strict
  as 'textin';
"), @"
    error: cannot specify a type modifier for shell type `s`
      ╭▸ 
    3 │ create function f(cstring) returns s(3)
      ╰╴                                    ━━━
    ");
}

#[test]
fn type_modifier_typmod_in() {
    assert_snapshot!(check("
create extension vector;
create type b;
create function b_in(cstring) returns b
  language internal
  immutable
  strict
  as 'textin';
create function b_out(b) returns cstring
  language internal
  immutable
  strict
  as 'textout';
create function b_typmod_in(cstring[]) returns int
  language internal
  immutable
  strict
  as 'varchartypmodin';
create type b (
  input = b_in,
  output = b_out,
  typmod_in = b_typmod_in
);
create type c (
  input = b_in,
  output = b_out
);
create table t (
  a b(3),
  v vector(3)
);

create table u (a c(3));

alter type b set (typmod_in = none);
create table w (a b(3));
"), @"
    error: type `c` does not accept a type modifier
       ╭▸ 
    33 │ create table u (a c(3));
       ╰╴                   ━━━
    error: type `b` does not accept a type modifier
       ╭▸ 
    36 │ create table w (a b(3));
       ╰╴                   ━━━
    ");
}

#[test]
fn shell_type_replaced_by_relation() {
    assert_snapshot!(check("
create type x;
create table x (a int);
select (row(1)::x).a;
create type y;
create view y as
  select 1 as a;

create type z as (
  a int
);
create table z (a int);
"), @"
    error: type `z` already exists
       ╭▸ 
    12 │ create table z (a int);
       ╰╴             ━
    ");
}

#[test]
fn alter_array_type() {
    assert_snapshot!(check("
create type c as (
  x int
);
alter type _c rename to d;
alter type _c owner to current_user;

alter type c rename to e;
"), @"
    error: cannot alter array type `c[]`
      ╭▸ 
    5 │ alter type _c rename to d;
      │            ━━
      │
      ╰ note: altering type `c` alters its array type too
    error: cannot alter array type `c[]`
      ╭▸ 
    6 │ alter type _c owner to current_user;
      │            ━━
      │
      ╰ note: altering type `c` alters its array type too
    ");
}

#[test]
fn type_modifier_ranges() {
    assert_snapshot!(check("
create table t1 (a varchar(0));
create table t2 (a bit(0));
create table t3 (a char(10485761));
create table t4 (a numeric(1001));
create table t5 (a numeric(2, -1001));
select 1::numeric(0);

create table t6 (a varchar(10485760), b numeric(1000, -1000), c bit varying(5));
"), @"
    error: length for type `varchar` must be between 1 and 10485760
      ╭▸ 
    2 │ create table t1 (a varchar(0));
      ╰╴                           ━
    error: length for type `bit` must be between 1 and 83886080
      ╭▸ 
    3 │ create table t2 (a bit(0));
      ╰╴                       ━
    error: length for type `bpchar` must be between 1 and 10485760
      ╭▸ 
    4 │ create table t3 (a char(10485761));
      ╰╴                        ━━━━━━━━
    error: precision for type `numeric` must be between 1 and 1000
      ╭▸ 
    5 │ create table t4 (a numeric(1001));
      ╰╴                           ━━━━
    error: scale for type `numeric` must be between -1000 and 1000
      ╭▸ 
    6 │ create table t5 (a numeric(2, -1001));
      ╰╴                              ━━━━━
    error: precision for type `numeric` must be between 1 and 1000
      ╭▸ 
    7 │ select 1::numeric(0);
      ╰╴                  ━
    ");
}
