use insta::assert_snapshot;

use super::check;

#[test]
fn create_cast_definitions() {
    assert_snapshot!(check("
create type c as (
  x int
);
create function to_c(text) returns c
  language sql
  as $$ select row(1)::c $$;
create cast (int as c) with function to_c(text);

create function f4(int, int, bool, int) returns c
  language sql
  as 'select null::c';
create cast (int as c) with function f4(int, int, bool, int);
create function f2(int, text) returns c
  language sql
  as 'select null::c';
create cast (int as c) with function f2(int, text);
create function f_returns_int(int) returns int
  language sql
  as 'select 1';
create cast (int as c) with function f_returns_int(int);
create function f_returns_setof(int) returns setof c
  language sql
  as 'select null::c';
create cast (int as c) with function f_returns_setof(int);

create cast (int4 as oid) without function;
create cast (varchar as text) with inout;
create function g(int) returns point
  language sql
  as 'select null::point';
create cast (int as point) with function g(int);
create cast (int as point) with function g(int);

create cast (int as int) without function;
create cast (int as anyelement) without function;
create type c2 as (
  x int
);
create cast (c as c2) without function;
create type e1 as enum (
  'a'
);
create type e2 as enum (
  'a'
);
create cast (e1 as e2) without function;
"), @"
    error: cast function's first argument must match source type `int4`
      ╭▸ 
    8 │ create cast (int as c) with function to_c(text);
      ╰╴                       ━━━━━━━━━━━━━━━━━━━━━━━━
    error: cast function must take one to three arguments
       ╭▸ 
    13 │ create cast (int as c) with function f4(int, int, bool, int);
       ╰╴                       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cast function's second argument must be type `int4`
       ╭▸ 
    17 │ create cast (int as c) with function f2(int, text);
       ╰╴                       ━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cast function must return target type `c`
       ╭▸ 
    21 │ create cast (int as c) with function f_returns_int(int);
       ╰╴                       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cast function cannot return a set
       ╭▸ 
    25 │ create cast (int as c) with function f_returns_setof(int);
       ╰╴                       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cast from type `int4` to type `oid` already exists
       ╭▸ 
    27 │ create cast (int4 as oid) without function;
       ╰╴━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cast from type `varchar` to type `text` already exists
       ╭▸ 
    28 │ create cast (varchar as text) with inout;
       ╰╴━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cast from type `int4` to type `point` already exists
       ╭▸ 
    33 │ create cast (int as point) with function g(int);
       ╰╴━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cast source and target types are the same
       ╭▸ 
    35 │ create cast (int as int) without function;
       ╰╴━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cannot create a binary cast between `int4` and pseudo-type `anyelement`
       ╭▸ 
    36 │ create cast (int as anyelement) without function;
       ╰╴━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: composite types are not binary-compatible
       ╭▸ 
    40 │ create cast (c as c2) without function;
       ╰╴━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: enum types are not binary-compatible
       ╭▸ 
    47 │ create cast (e1 as e2) without function;
       ╰╴━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn function_style_cast_literals() {
    assert_snapshot!(check(r#"
select int4('x');
select pg_catalog.int4('x');
select float8('x');
select bool('maybe');
select uuid('\xz');
select int4('1');
"#), @r"
    error: invalid input value `x` for type `int4`
      ╭▸ 
    2 │ select int4('x');
      ╰╴            ━━━
    error: invalid input value `x` for type `int4`
      ╭▸ 
    3 │ select pg_catalog.int4('x');
      ╰╴                       ━━━
    error: invalid input value `x` for type `float8`
      ╭▸ 
    4 │ select float8('x');
      ╰╴              ━━━
    error: invalid input value `maybe` for type `bool`
      ╭▸ 
    5 │ select bool('maybe');
      │             ━━━━━━━
      │
      ╰ note: expected one of `true`, `false`, `yes`, `no`, `on`, `off`, `1`, or `0`
    error: invalid input value `\xz` for type `uuid`
      ╭▸ 
    6 │ select uuid('\xz');
      ╰╴            ━━━━━
    ");
}

#[test]
fn treat_set_returning_contexts() {
    assert_snapshot!(check("
select 1 where treat(array[1] as unnest) > 0;

select coalesce(treat(array[1] as unnest), 0);

select case when true then treat(array[1] as unnest) end;
"), @"
    error: set-returning functions are not allowed in `where`
      ╭▸ 
    2 │ select 1 where treat(array[1] as unnest) > 0;
      ╰╴               ━━━━━━━━━━━━━━━━━━━━━━━━━
    error: set-returning functions are not allowed in `coalesce`
      ╭▸ 
    4 │ select coalesce(treat(array[1] as unnest), 0);
      │                 ━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: move the set-returning function into a `lateral` `from` item
    error: set-returning functions are not allowed in `case`
      ╭▸ 
    6 │ select case when true then treat(array[1] as unnest) end;
      │                            ━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: move the set-returning function into a `lateral` `from` item
    ");
}

#[test]
fn treat_aggregate_contexts() {
    assert_snapshot!(check("
select 1 where treat(1 as sum) > 0;
"), @"
    error: aggregates are not allowed in `where`
      ╭▸ 
    2 │ select 1 where treat(1 as sum) > 0;
      ╰╴               ━━━━━━━━━━━━━━━
    ");
}

#[test]
fn treat_nested_aggregates() {
    assert_snapshot!(check("
select treat(treat(1 as sum) as sum);
"), @"
    error: aggregates cannot be nested
      ╭▸ 
    2 │ select treat(treat(1 as sum) as sum);
      ╰╴             ━━━━━━━━━━━━━━━
    ");
}

#[test]
fn treat_aggregate_contains_set_returning() {
    assert_snapshot!(check("
select treat(treat(array[1] as unnest) as sum);
"), @"
    error: aggregates cannot contain set-returning functions
      ╭▸ 
    2 │ select treat(treat(array[1] as unnest) as sum);
      │              ━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: move the set-returning function into a `lateral` `from` item
    ");
}

#[test]
fn treat_window_without_over() {
    assert_snapshot!(check("
select treat(1 as first_value);
"), @"
    error: window function `first_value` requires an `over` clause
      ╭▸ 
    2 │ select treat(1 as first_value);
      │        ━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: use function-call notation with an `over` clause
    ");
}

#[test]
fn treat_allowed_select_calls() {
    assert_snapshot!(check("
select treat(array[1] as unnest);

select treat(1 as sum);

select (treat(null::regclass as pg_partition_tree)).relid;
"), @"no diagnostics");
}

#[test]
fn builtin_implicit_casts() {
    assert_snapshot!(check("
create function f(x bigint) returns int language sql return 1;
select f(1), f(1.5);
"), @"
    error: mismatched types for argument `$1` of `f`
      ╭▸ 
    3 │ select f(1), f(1.5);
      │                ━━━
      │
      ╰ note: expected `int8`, found `numeric`
    ");
}

#[test]
fn user_defined_cast() {
    assert_snapshot!(check("
create type a as (x int);
create type b as (y int);
create function to_b(a) returns b language sql return null;
create function f(b) returns int language sql return 1;
create table t (x a);
select f(x) from t;
create cast (a as b) with function to_b(a) as assignment;
select f(x) from t;
drop cast (a as b);
create cast (a as b) with function to_b(a) as implicit;
select f(x) from t;
drop cast (a as b);
select f(x) from t;
"), @"
    error: mismatched types for argument `$1` of `f`
      ╭▸ 
    7 │ select f(x) from t;
      │          ━
      │
      ╰ note: expected `b`, found `a`
    error: mismatched types for argument `$1` of `f`
      ╭▸ 
    9 │ select f(x) from t;
      │          ━
      │
      ╰ note: expected `b`, found `a`
    error: mismatched types for argument `$1` of `f`
       ╭▸ 
    14 │ select f(x) from t;
       │          ━
       │
       ╰ note: expected `b`, found `a`
    ");
}

#[test]
fn rollback_cast() {
    assert_snapshot!(check("
create type a as (x int);
create type b as (y int);
create function to_b(a) returns b language sql return null;
create function f(b) returns int language sql return 1;
create table t (x a);
begin;
create cast (a as b) with function to_b(a) as implicit;
select f(x) from t;
rollback;
select f(x) from t;
create cast (a as b) with function to_b(a) as implicit;
begin;
drop cast (a as b);
select f(x) from t;
rollback;
select f(x) from t;
"), @"
    error: mismatched types for argument `$1` of `f`
       ╭▸ 
    11 │ select f(x) from t;
       │          ━
       │
       ╰ note: expected `b`, found `a`
    error: mismatched types for argument `$1` of `f`
       ╭▸ 
    15 │ select f(x) from t;
       │          ━
       │
       ╰ note: expected `b`, found `a`
    ");
}

#[test]
fn cast_missing() {
    assert_snapshot!(check("
create function f(x int) returns text language sql return 'a';
create cast (nope as text) with inout;
create cast (int as text) with function f(text);
create cast (int as text) with function g(int);
create cast (int as text) with function f(int, int);
create cast (int as text) with function f(int);
create cast (int as text) without function;
drop cast (int as nope);
drop cast if exists (int as nope);
"), @"
    error: cannot find type `nope`
      ╭▸ 
    3 │ create cast (nope as text) with inout;
      ╰╴             ━━━━
    error: cannot find function `f(text)`
      ╭▸ 
    4 │ create cast (int as text) with function f(text);
      ╰╴                                        ━
    error: cannot find function `g(int4)`
      ╭▸ 
    5 │ create cast (int as text) with function g(int);
      │                                         ━
      ╰╴
    help: a function with a similar name exists
      ╭╴
    5 - create cast (int as text) with function g(int);
    5 + create cast (int as text) with function f(int);
      ╰╴
    error: cannot find function `f(int4, int4)`
      ╭▸ 
    6 │ create cast (int as text) with function f(int, int);
      ╰╴                                        ━
    error: cast from type `int4` to type `text` already exists
      ╭▸ 
    8 │ create cast (int as text) without function;
      ╰╴━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cannot find type `nope`
      ╭▸ 
    9 │ drop cast (int as nope);
      ╰╴                  ━━━━
    ");
}

#[test]
fn drop_cast() {
    assert_snapshot!(check("
create domain d as int;
create function to_text(d) returns text language sql return 'x';
create cast (d as text) with function to_text(d);
drop cast (d as text);
drop cast (d as text);
drop cast if exists (d as text);
drop cast (int[] as text);
drop cast (int as bigint);
create cast (d as text) with function to_text(d);
begin;
drop cast (d as text);
rollback;
drop function to_text(d) cascade;
drop cast (d as text);
"), @"
    error: cannot find cast from type `d` to type `text`
      ╭▸ 
    6 │ drop cast (d as text);
      ╰╴          ━━━━━━━━━━━
    error: cannot find cast from type `int4[]` to type `text`
      ╭▸ 
    8 │ drop cast (int[] as text);
      ╰╴          ━━━━━━━━━━━━━━━
    error: cannot find cast from type `d` to type `text`
       ╭▸ 
    15 │ drop cast (d as text);
       ╰╴          ━━━━━━━━━━━
    ");
}

#[test]
fn empty_array_without_cast() {
    assert_snapshot!(check("
create table t (a int[]);
create domain ia as int[];
create function f(int[]) returns int[]
  language sql
  as 'select $1';

select array[];
insert into t values (array[]);
update t set a = array[];
select a = array[] from t;
select coalesce(a, array[]) from t;
select array_length(array[], 1);
select array[array[]];
select array[array[1], array[]];
select array[]::text;
select array[f(array[])]::int[][];
create table d (a int[] default array[]);
create table td (a ia default array[], b int);
insert into td values ((array[]), 1);
update td set (b, a) = (1, array[]);
insert into td (b) values (array[]);

select array[]::int[];
select cast(array[] as int[]);
select (array[])::int[];
select array[array[]]::int[];
select array[(array[])]::int[];
select array[]::ia;
select array[]::unknown_type[];
select array(select 1);
select '{}'::int[];
"), @"
    error: cannot infer type of empty array
      ╭▸ 
    8 │ select array[];
      │        ━━━━━━━
      │
      ╰ help: add a cast, like `array[]::int[]`
    error: cannot infer type of empty array
      ╭▸ 
    9 │ insert into t values (array[]);
      │                       ━━━━━━━
      ╰╴
    help: cast the empty array to the column's type
      ╭╴
    9 │ insert into t values (array[]::int4[]);
      ╰╴                             ++++++++
    error: cannot infer type of empty array
       ╭▸ 
    10 │ update t set a = array[];
       │                  ━━━━━━━
       ╰╴
    help: cast the empty array to the column's type
       ╭╴
    10 │ update t set a = array[]::int4[];
       ╰╴                        ++++++++
    error: cannot infer type of empty array
       ╭▸ 
    11 │ select a = array[] from t;
       │            ━━━━━━━
       │
       ╰ help: add a cast, like `array[]::int[]`
    error: cannot infer type of empty array
       ╭▸ 
    12 │ select coalesce(a, array[]) from t;
       │                    ━━━━━━━
       │
       ╰ help: add a cast, like `array[]::int[]`
    error: cannot infer type of empty array
       ╭▸ 
    13 │ select array_length(array[], 1);
       │                     ━━━━━━━
       │
       ╰ help: add a cast, like `array[]::int[]`
    error: cannot infer type of empty array
       ╭▸ 
    14 │ select array[array[]];
       │              ━━━━━━━
       │
       ╰ help: add a cast, like `array[]::int[]`
    error: cannot infer type of empty array
       ╭▸ 
    15 │ select array[array[1], array[]];
       │                        ━━━━━━━
       │
       ╰ help: add a cast, like `array[]::int[]`
    error: cannot infer type of empty array
       ╭▸ 
    16 │ select array[]::text;
       │        ━━━━━━━
       │
       ╰ help: add a cast, like `array[]::int[]`
    error: cannot infer type of empty array
       ╭▸ 
    17 │ select array[f(array[])]::int[][];
       │                ━━━━━━━
       │
       ╰ help: add a cast, like `array[]::int[]`
    error: cannot infer type of empty array
       ╭▸ 
    18 │ create table d (a int[] default array[]);
       │                                 ━━━━━━━
       ╰╴
    help: cast the empty array to the column's type
       ╭╴
    18 │ create table d (a int[] default array[]::int4[]);
       ╰╴                                       ++++++++
    error: cannot infer type of empty array
       ╭▸ 
    19 │ create table td (a ia default array[], b int);
       │                               ━━━━━━━
       ╰╴
    help: cast the empty array to the column's type
       ╭╴
    19 │ create table td (a ia default array[]::ia, b int);
       ╰╴                                     ++++
    error: cannot infer type of empty array
       ╭▸ 
    20 │ insert into td values ((array[]), 1);
       │                         ━━━━━━━
       ╰╴
    help: cast the empty array to the column's type
       ╭╴
    20 │ insert into td values ((array[]::ia), 1);
       ╰╴                               ++++
    error: cannot infer type of empty array
       ╭▸ 
    21 │ update td set (b, a) = (1, array[]);
       │                            ━━━━━━━
       ╰╴
    help: cast the empty array to the column's type
       ╭╴
    21 │ update td set (b, a) = (1, array[]::ia);
       ╰╴                                  ++++
    error: cannot infer type of empty array
       ╭▸ 
    22 │ insert into td (b) values (array[]);
       │                            ━━━━━━━
       │
       ╰ help: add a cast, like `array[]::int[]`
    error: cannot find type `unknown_type`
       ╭▸ 
    30 │ select array[]::unknown_type[];
       ╰╴                ━━━━━━━━━━━━
    ");
}

#[test]
fn invalid_cast() {
    assert_snapshot!(check("
create type mood as enum ('a');
create domain ints as int[];
create table t (a int, b text, c int[], d bool, m mood, j json);
select a::int[] from t;
select cast(a as int[]) from t;
select a::text, b::int, c::text[], c::bigint[], d::int, m::text, b::mood, j::jsonb from t;
select c::ints, a::ints from t;
select d::date from t;
select a::mood from t;
select '{1}'::int[], null::int[], array[1]::text[];
select row(1)::t from t;
select t::text from t;
"), @"
    error: cannot cast type `int4` to type `int4[]`
      ╭▸ 
    5 │ select a::int[] from t;
      ╰╴       ━━━━━━━━
    error: cannot cast type `int4` to type `int4[]`
      ╭▸ 
    6 │ select cast(a as int[]) from t;
      ╰╴       ━━━━━━━━━━━━━━━━
    error: cannot cast type `int4` to type `ints`
      ╭▸ 
    8 │ select c::ints, a::ints from t;
      ╰╴                ━━━━━━━
    error: cannot cast type `bool` to type `date`
      ╭▸ 
    9 │ select d::date from t;
      ╰╴       ━━━━━━━
    error: cannot cast type `int4` to type `mood`
       ╭▸ 
    10 │ select a::mood from t;
       ╰╴       ━━━━━━━
    error: row has 1 entry but 6 were expected
       ╭▸ 
    12 │ select row(1)::t from t;
       ╰╴       ━━━━━━
    ");
}

#[test]
fn function_style_cast() {
    assert_snapshot!(check("
create table c (a int);
select text(1);
select int4('1'::text);
select regclass(1::oid);
select int4('1');
select jsonb('{}'::json);
select int4(point(1, 1));
select text(c) from c;
"), @"
    error: cannot find function `int4(point)`
      ╭▸ 
    8 │ select int4(point(1, 1));
      │        ━━━━
      │
      ├ note: `int4(float8)` expects `float8` for argument `$1`, found `point`
      ├ note: `int4(jsonb)` expects `jsonb` for argument `$1`, found `point`
      ├ note: `int4(numeric)` expects `numeric` for argument `$1`, found `point`
      ├ note: `int4(float4)` expects `float4` for argument `$1`, found `point`
      ├ note: `int4(int2)` expects `int2` for argument `$1`, found `point`
      ├ note: and 5 other candidates
      ╰ help: consider adding explicit type casts
    error: cannot find function `text(c)`
      ╭▸ 
    9 │ select text(c) from c;
      │        ━━━━
      │
      ├ note: `text(bool)` expects `bool` for argument `$1`, found `c`
      ├ note: `text(bpchar)` expects `bpchar` for argument `$1`, found `c`
      ├ note: `text(inet)` expects `inet` for argument `$1`, found `c`
      ├ note: `text(name)` expects `name` for argument `$1`, found `c`
      ├ note: `text(xml)` expects `xml` for argument `$1`, found `c`
      ├ note: and 1 other candidate
      ╰ help: consider adding explicit type casts
    ");
}

#[test]
fn treat() {
    assert_snapshot!(check("
select treat(-5 as abs);
select treat(1 as int4[]);
select treat(1 as text);
select treat(point(1, 1) as int4);
select array_length(treat(1 as int4[]), 1);
"), @"
    error: cannot find function `pg_catalog.int4(point)`
      ╭▸ 
    5 │ select treat(point(1, 1) as int4);
      │                             ━━━━
      │
      ├ note: `pg_catalog.int4(float8)` expects `float8` for argument `$1`, found `point`
      ├ note: `pg_catalog.int4(jsonb)` expects `jsonb` for argument `$1`, found `point`
      ├ note: `pg_catalog.int4(numeric)` expects `numeric` for argument `$1`, found `point`
      ├ note: `pg_catalog.int4(float4)` expects `float4` for argument `$1`, found `point`
      ├ note: `pg_catalog.int4(int2)` expects `int2` for argument `$1`, found `point`
      ├ note: and 5 other candidates
      ╰ help: consider adding explicit type casts
    error: mismatched types for argument `$1` of `array_length`
      ╭▸ 
    6 │ select array_length(treat(1 as int4[]), 1);
      │                     ━━━━━━━━━━━━━━━━━━
      │
      ╰ note: expected `anyarray`, found `int4`
    ");
}

#[test]
fn array_literal_elements() {
    assert_snapshot!(check("
create table base (i int);
create table derived () inherits (base);
create table other (i int);
create domain bd as base[];
select array[derived]::base[] from derived;
select cast(array[array[derived]] as base[]) from derived;
select array[derived]::bd from derived;
select array[(array[derived])]::base[] from derived;
select array[1]::int2vector;
select array[]::int2vector;
select array[array[]]::int[];
select array[other]::base[] from other;
select array[array[1], null]::point[];
select array[(select array[1])]::point[];
select array(select derived from derived)::base[];
select array[]::point;
"), @"
    error: cannot cast type `other` to type `base`
       ╭▸ 
    13 │ select array[other]::base[] from other;
       ╰╴             ━━━━━
    error: cannot cast type `int4` to type `point`
       ╭▸ 
    14 │ select array[array[1], null]::point[];
       ╰╴                   ━
    error: cannot cast type `int4[]` to type `point[]`
       ╭▸ 
    15 │ select array[(select array[1])]::point[];
       ╰╴             ━━━━━━━━━━━━━━━━━
    error: cannot cast type `derived[]` to type `base[]`
       ╭▸ 
    16 │ select array(select derived from derived)::base[];
       ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cannot infer type of empty array
       ╭▸ 
    17 │ select array[]::point;
       │        ━━━━━━━
       │
       ╰ help: add a cast, like `array[]::int[]`
    ");
}

#[test]
fn internal_rejected_in_coercions_and_overloads() {
    assert_snapshot!(check("
select 'x'::text::internal;
select internal('x'::text);

create function f(x internal) returns int
  language internal
  as 'int4in';
create function f(x int) returns int
  language sql
  return 1;
select f('1');

create function g(x anyelement) returns int
  language sql
  return 1;
create function h(x internal) returns int
  language sql
  return g(x);
"), @"
    error: cannot cast type `text` to type `internal`
      ╭▸ 
    2 │ select 'x'::text::internal;
      ╰╴       ━━━━━━━━━━━━━━━━━━━
    error: cannot find function `internal(text)`
      ╭▸ 
    3 │ select internal('x'::text);
      │        ━━━━━━━━
      ╰╴
    help: a function with a similar name exists
      ╭╴
    3 - select internal('x'::text);
    3 + select interval('x'::text);
      ╰╴
    error: unquoted function bodies cannot have polymorphic parameters
       ╭▸ 
    15 │   return 1;
       ╰╴  ━━━━━━━━
    error: functions cannot have parameters of type `internal`
       ╭▸ 
    16 │ create function h(x internal) returns int
       ╰╴                  ━━━━━━━━━━
    error: mismatched types for argument `$1` of `g`
       ╭▸ 
    18 │   return g(x);
       │            ━
       │
       ╰ note: expected `anyelement`, found `internal`
    ");
}

#[test]
fn function_style_cast_record_complex_and_dot_notation() {
    assert_snapshot!(check("
create type pair as (
  a int,
  b text
);
create table t (a int);
create domain d_pair as pair;
create domain d_t as t;

select text(row(1)), int4(row(1)), date(row(1));
select record('1');

select t('(1)'), pair('(1, a)');
select ('(1)'::text).t, ('(1, a)'::text).pair;

select ((1, 'a')::pair).d_pair;
select t.d_t from t;
select t.text, t.t from t;

select ('abc').upper, ('1').int4, ('abc').nope;
"), @"
    error: cannot find function `text(record)`
       ╭▸ 
    10 │ select text(row(1)), int4(row(1)), date(row(1));
       │        ━━━━
       │
       ├ note: `text(bool)` expects `bool` for argument `$1`, found `record`
       ├ note: `text(bpchar)` expects `bpchar` for argument `$1`, found `record`
       ├ note: `text(inet)` expects `inet` for argument `$1`, found `record`
       ├ note: `text(name)` expects `name` for argument `$1`, found `record`
       ├ note: `text(xml)` expects `xml` for argument `$1`, found `record`
       ├ note: and 1 other candidate
       ╰ help: consider adding explicit type casts
    error: cannot find function `int4(record)`
       ╭▸ 
    10 │ select text(row(1)), int4(row(1)), date(row(1));
       │                      ━━━━
       │
       ├ note: `int4(float8)` expects `float8` for argument `$1`, found `record`
       ├ note: `int4(jsonb)` expects `jsonb` for argument `$1`, found `record`
       ├ note: `int4(numeric)` expects `numeric` for argument `$1`, found `record`
       ├ note: `int4(float4)` expects `float4` for argument `$1`, found `record`
       ├ note: `int4(int2)` expects `int2` for argument `$1`, found `record`
       ├ note: and 5 other candidates
       ╰ help: consider adding explicit type casts
    error: cannot find function `date(record)`
       ╭▸ 
    10 │ select text(row(1)), int4(row(1)), date(row(1));
       │                                    ━━━━
       │
       ├ note: `date(timestamptz)` expects `timestamptz` for argument `$1`, found `record`
       ├ note: `date(timestamp)` expects `timestamp` for argument `$1`, found `record`
       ╰ help: consider adding explicit type casts
    error: cannot find function `record(unknown)`
       ╭▸ 
    11 │ select record('1');
       ╰╴       ━━━━━━
    error: cannot find function `t(unknown)`
       ╭▸ 
    13 │ select t('(1)'), pair('(1, a)');
       ╰╴       ━
    error: cannot find function `pair(unknown)`
       ╭▸ 
    13 │ select t('(1)'), pair('(1, a)');
       ╰╴                 ━━━━
    error: no field `t` on type `text`
       ╭▸ 
    14 │ select ('(1)'::text).t, ('(1, a)'::text).pair;
       ╰╴                     ━
    error: no field `pair` on type `text`
       ╭▸ 
    14 │ select ('(1)'::text).t, ('(1, a)'::text).pair;
       ╰╴                                         ━━━━
    error: cannot find column `t.text`
       ╭▸ 
    18 │ select t.text, t.t from t;
       ╰╴         ━━━━
    error: cannot find column `t.t`
       ╭▸ 
    18 │ select t.text, t.t from t;
       │                  ━
       ╰╴
    help: a column with a similar name exists
       ╭╴
    18 - select t.text, t.t from t;
    18 + select t.text, t.a from t;
       ╰╴
    error: no field `nope` on type `unknown`
       ╭▸ 
    20 │ select ('abc').upper, ('1').int4, ('abc').nope;
       ╰╴                                          ━━━━
    ");
}

#[test]
fn row_cast_to_scalar() {
    assert_snapshot!(check("
select row(1, 2)::int;
select (1, 2)::int;
select cast(row(1) as bool);

select row(1, 2)::text;
select row(1, 2)::record;
"), @"
    error: cannot cast type `record` to type `int4`
      ╭▸ 
    2 │ select row(1, 2)::int;
      ╰╴       ━━━━━━━━━━━━━━
    error: cannot cast type `record` to type `int4`
      ╭▸ 
    3 │ select (1, 2)::int;
      ╰╴       ━━━━━━━━━━━
    error: cannot cast type `record` to type `bool`
      ╭▸ 
    4 │ select cast(row(1) as bool);
      ╰╴       ━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn row_cast_to_composite() {
    assert_snapshot!(check("
create type c as (
  a int,
  b text
);

select row(now(), 'a')::c;
select row(row(1), 'a')::c;
select row(1)::c;
select row(1, 'a', 3)::c;

select row(1, 'a')::c;
select row(1.5, true)::c;
select row(1, null)::c;
"), @"
    error: cannot cast type `timestamptz` to type `int4`
      ╭▸ 
    7 │ select row(now(), 'a')::c;
      ╰╴           ━━━━━
    error: cannot cast type `record` to type `int4`
      ╭▸ 
    8 │ select row(row(1), 'a')::c;
      ╰╴           ━━━━━━
    error: row has 1 entry but 2 were expected
      ╭▸ 
    9 │ select row(1)::c;
      ╰╴       ━━━━━━
    error: row has 3 entries but 2 were expected
       ╭▸ 
    10 │ select row(1, 'a', 3)::c;
       ╰╴       ━━━━━━━━━━━━━━
    ");
}

#[test]
fn pseudo_type_casts() {
    assert_snapshot!(check("
select 1::record;
select null::void[];
select 1::void;
select 1::cstring;
select null::trigger[];
select '(1)'::record;

select null::void;
select null::record;
select row(1)::record;
select 'x'::cstring;
select null::record[];
select null::cstring[];
select null::anyarray;
select 'x'::void;
select 1::int4::text::void;
"), @"
    error: cannot cast type `int4` to type `record`
      ╭▸ 
    2 │ select 1::record;
      ╰╴       ━━━━━━━━━
    error: type `void` has no array type
      ╭▸ 
    3 │ select null::void[];
      ╰╴             ━━━━━━
    error: cannot cast type `int4` to type `void`
      ╭▸ 
    4 │ select 1::void;
      ╰╴       ━━━━━━━
    error: cannot cast type `int4` to type `cstring`
      ╭▸ 
    5 │ select 1::cstring;
      ╰╴       ━━━━━━━━━━
    error: type `trigger` has no array type
      ╭▸ 
    6 │ select null::trigger[];
      ╰╴             ━━━━━━━━━
    error: cannot use an untyped literal as an anonymous `record`
      ╭▸ 
    7 │ select '(1)'::record;
      │        ━━━━━
      │
      ╰ help: cast the literal to the composite type
    ");
}

#[test]
fn pseudo_type_input() {
    assert_snapshot!(check("
select null::trigger;
select 'x'::event_trigger;
select null::language_handler;
select '{1}'::anyarray;
select 'x'::anyrange;
select '[1,2]'::anycompatiblerange;
select 'x'::pg_ddl_command;
select null::internal;
select 'x'::anyenum;
select 1::trigger;
select 1::anyarray;
select 1::anyenum;
select 1::pg_ddl_command;

select null::anyarray;
select null::anyelement;
select 'x'::anyelement;
select null::anyrange;
select 'x'::anycompatible;
select array[1]::anyarray;
select int4range(1, 2)::anyrange;
select 1::anyelement;
"), @"
    error: cannot accept a value of type `trigger`
      ╭▸ 
    2 │ select null::trigger;
      ╰╴       ━━━━
    error: cannot accept a value of type `event_trigger`
      ╭▸ 
    3 │ select 'x'::event_trigger;
      ╰╴       ━━━
    error: cannot accept a value of type `language_handler`
      ╭▸ 
    4 │ select null::language_handler;
      ╰╴       ━━━━
    error: cannot accept a value of type `anyarray`
      ╭▸ 
    5 │ select '{1}'::anyarray;
      ╰╴       ━━━━━
    error: cannot accept a value of type `anyrange`
      ╭▸ 
    6 │ select 'x'::anyrange;
      ╰╴       ━━━
    error: cannot accept a value of type `anycompatiblerange`
      ╭▸ 
    7 │ select '[1,2]'::anycompatiblerange;
      ╰╴       ━━━━━━━
    error: cannot accept a value of type `pg_ddl_command`
      ╭▸ 
    8 │ select 'x'::pg_ddl_command;
      ╰╴       ━━━
    error: cannot cast type `unknown` to type `internal`
      ╭▸ 
    9 │ select null::internal;
      ╰╴       ━━━━
    error: cannot cast type `unknown` to type `anyenum`
       ╭▸ 
    10 │ select 'x'::anyenum;
       ╰╴       ━━━
    error: cannot cast type `int4` to type `trigger`
       ╭▸ 
    11 │ select 1::trigger;
       ╰╴       ━━━━━━━━━━
    error: cannot cast type `int4` to type `anyarray`
       ╭▸ 
    12 │ select 1::anyarray;
       ╰╴       ━━━━━━━━━━━
    error: cannot cast type `int4` to type `anyenum`
       ╭▸ 
    13 │ select 1::anyenum;
       ╰╴       ━━━━━━━━━━
    error: cannot cast type `int4` to type `pg_ddl_command`
       ╭▸ 
    14 │ select 1::pg_ddl_command;
       ╰╴       ━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn cast_literal_to_unknown_stays_untyped() {
    assert_snapshot!(check("
select '1'::unknown + 1;
select cast('1' as pg_catalog.unknown) + 1;
select null::unknown + 1;
"), @"no diagnostics");
}

#[test]
fn anyarray_value_cast() {
    assert_snapshot!(check("
select most_common_vals::text[] from pg_stats;

select most_common_vals::text from pg_stats;
"), @"
    error: cannot cast type `anyarray` to type `text[]`
      ╭▸ 
    2 │ select most_common_vals::text[] from pg_stats;
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn drop_cast_used_by_view() {
    assert_snapshot!(check("
create function f(int) returns point language sql as 'select null::point';
create cast (int as point) with function f(int);
create view v as select 1::point as p;
drop cast (int as point);
drop function f(int);

create cast (int8 as point) with inout;
create view v2 as select 1::int8::point as p;
drop cast (int8 as point);
"), @"
    error: cannot drop function `f` because other objects depend on it
      ╭▸ 
    6 │ drop function f(int);
      │               ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    6 │ drop function f(int) cascade;
      ╰╴                     +++++++
    ");
}
