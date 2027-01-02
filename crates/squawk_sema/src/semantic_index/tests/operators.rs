use insta::assert_snapshot;

use super::check;

#[test]
fn create_operator_qualified_negator() {
    assert_snapshot!(check("
create schema other;
create function e(int, int) returns bool
  language sql
  as 'select true';

create operator === (
  function = e,
  leftarg = int,
  rightarg = int,
  negator = operator(public.===)
);

create operator ==== (
  function = e,
  leftarg = int,
  rightarg = int,
  negator = operator(other.====)
);
"), @"
    error: operator cannot be its own negator
       ╭▸ 
    11 │   negator = operator(public.===)
       ╰╴  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn create_operator_options() {
    assert_snapshot!(check("
create function e(int, int) returns bool
  language sql
  as 'select true';
create function i(int, int) returns int
  language sql
  as 'select 1';
create function u(int) returns int
  language sql
  as 'select 1';
create operator === (
  function = e,
  leftarg = int,
  rightarg = int,
  negator = ===
);
create operator ==== (
  function = i,
  leftarg = int,
  rightarg = int,
  negator = !==
);
create operator ##### (
  function = i,
  leftarg = int,
  rightarg = int,
  hashes
);
create operator ###### (
  function = i,
  leftarg = int,
  rightarg = int,
  merges
);
create operator #### (
  function = i,
  leftarg = int,
  rightarg = int,
  restrict = eqsel
);
create operator ### (
  function = i,
  leftarg = int,
  rightarg = int,
  join = eqjoinsel
);
create operator @@@ (
  function = u,
  rightarg = int,
  commutator = @@@
);
create operator @@@@ (
  function = u,
  rightarg = int,
  hashes
);
create operator &&& (
  function = e,
  leftarg = int,
  rightarg = int,
  restrict = int4eq
);
create operator &&&& (
  function = e,
  leftarg = int,
  rightarg = int,
  join = eqsel
);
create operator <<<< (
  function = e,
  leftarg = int,
  rightarg = int,
  restrict = eqsel,
  join = eqjoinsel,
  hashes,
  merges
);
"), @"
    error: operator cannot be its own negator
       ╭▸ 
    15 │   negator = ===
       ╰╴  ━━━━━━━━━━━━━
    error: only boolean operators can use `negator`
       ╭▸ 
    21 │   negator = !==
       ╰╴  ━━━━━━━━━━━━━
    error: only boolean operators can use `hashes`
       ╭▸ 
    27 │   hashes
       ╰╴  ━━━━━━
    error: only boolean operators can use `merges`
       ╭▸ 
    33 │   merges
       ╰╴  ━━━━━━
    error: only boolean operators can use `restrict`
       ╭▸ 
    39 │   restrict = eqsel
       ╰╴  ━━━━━━━━━━━━━━━━
    error: only boolean operators can use `join`
       ╭▸ 
    45 │   join = eqjoinsel
       ╰╴  ━━━━━━━━━━━━━━━━
    error: only binary operators can use `commutator`
       ╭▸ 
    50 │   commutator = @@@
       ╰╴  ━━━━━━━━━━━━━━━━
    error: only binary operators can use `hashes`
       ╭▸ 
    55 │   hashes
       ╰╴  ━━━━━━
    error: cannot find function `int4eq`
       ╭▸ 
    61 │   restrict = int4eq
       ╰╴             ━━━━━━
    error: cannot find function `eqsel`
       ╭▸ 
    67 │   join = eqsel
       ╰╴         ━━━━━
    ");
}

#[test]
fn operator_created_and_dropped() {
    assert_snapshot!(check("
create function f(int, int) returns bool as 'select true' language sql;
create function neg(int) returns int as 'select 1' language sql;
create operator === (leftarg = int, rightarg = int, function = f, commutator = ===, negator = !==, restrict = eqsel, join = eqjoinsel);
create operator - (rightarg = int, procedure = neg);
alter operator === (int, int) set (restrict = eqsel, join = eqjoinsel);
drop operator ===(int, int), -(none, int);
drop operator ===(int, int);
drop operator if exists ===(int, int);
"), @"
    error: cannot find operator `int4 === int4`
      ╭▸ 
    8 │ drop operator ===(int, int);
      ╰╴              ━━━
    ");
}

#[test]
fn prefix_operator() {
    assert_snapshot!(check("
create function neg(int) returns int as 'select 1' language sql;
create function sub(int, int) returns int as 'select 1' language sql;
create operator ~~~ (rightarg = int, function = neg);
create operator ~~~ (rightarg = int, function = sub);
create operator ~~~ (leftarg = int, rightarg = int, function = neg);
drop operator ~~~ (int, int);
drop operator ~~~ (none, int);
drop operator ~~~ (none, int);
"), @"
    error: operator `~~~` already exists
      ╭▸ 
    5 │ create operator ~~~ (rightarg = int, function = sub);
      ╰╴                ━━━
    error: cannot find function `sub`
      ╭▸ 
    5 │ create operator ~~~ (rightarg = int, function = sub);
      ╰╴                                                ━━━
    error: cannot find function `neg`
      ╭▸ 
    6 │ create operator ~~~ (leftarg = int, rightarg = int, function = neg);
      ╰╴                                                               ━━━
    ");
}

#[test]
fn prefix_and_infix_operator() {
    assert_snapshot!(check("
create operator ~~~ (leftarg = int, rightarg = int, function = int4mi);
drop operator ~~~ (none, int);
create operator ~~~ (rightarg = int, function = int4um);
drop operator ~~~ (int, int);
drop operator ~~~ (int, int);
drop operator ~~~ (none, int);
"), @"
    error: cannot find operator `~~~ int4`
      ╭▸ 
    3 │ drop operator ~~~ (none, int);
      ╰╴              ━━━
    error: cannot find operator `int4 ~~~ int4`
      ╭▸ 
    6 │ drop operator ~~~ (int, int);
      ╰╴              ━━━
    ");
}

#[test]
fn operator_missing() {
    assert_snapshot!(check("
create operator === (leftarg = nope, rightarg = int, function = f, restrict = nope_sel);
create operator s.=== (leftarg = int, rightarg = int, function = int4eq);
alter operator !== (int, int) set (restrict = eqsel);
drop operator === (int, text);
"), @"
    error: cannot find type `nope`
      ╭▸ 
    2 │ create operator === (leftarg = nope, rightarg = int, function = f, restrict = nope_sel);
      ╰╴                               ━━━━
    error: cannot find function `f`
      ╭▸ 
    2 │ create operator === (leftarg = nope, rightarg = int, function = f, restrict = nope_sel);
      ╰╴                                                                ━
    error: cannot find function `nope_sel`
      ╭▸ 
    2 │ create operator === (leftarg = nope, rightarg = int, function = f, restrict = nope_sel);
      ╰╴                                                                              ━━━━━━━━
    error: cannot find schema `s`
      ╭▸ 
    3 │ create operator s.=== (leftarg = int, rightarg = int, function = int4eq);
      ╰╴                ━
    error: cannot find operator `int4 !== int4`
      ╭▸ 
    4 │ alter operator !== (int, int) set (restrict = eqsel);
      ╰╴               ━━━
    error: cannot find operator `int4 === text`
      ╭▸ 
    5 │ drop operator === (int, text);
      ╰╴              ━━━
    ");
}

#[test]
fn operator_schema() {
    assert_snapshot!(check("
create schema s;
create function s.f(int, int) returns bool as 'select true' language sql;
create operator s.=== (leftarg = int, rightarg = int, function = s.f, negator = operator(s.!==));
drop operator === (int, int);
drop operator s.=== (int, int);
"), @"
    error: cannot find operator `int4 === int4`
      ╭▸ 
    5 │ drop operator === (int, int);
      ╰╴              ━━━
    ");
}

#[test]
fn operator_rollback() {
    assert_snapshot!(check("
create operator === (leftarg = int, rightarg = int, function = int4eq);
begin;
create operator !== (leftarg = int, rightarg = int, function = int4ne);
drop operator === (int, int);
rollback;
drop operator === (int, int);
drop operator !== (int, int);
"), @"
    error: cannot find operator `int4 !== int4`
      ╭▸ 
    8 │ drop operator !== (int, int);
      ╰╴              ━━━
    ");
}

#[test]
fn duplicate_operator() {
    assert_snapshot!(check("
create operator === (leftarg = int, rightarg = int, function = int4eq);
create operator === (leftarg = int, rightarg = text, function = int4eq);
create operator === (leftarg = int, rightarg = int, function = int4eq);
"), @"
    error: cannot find function `int4eq`
      ╭▸ 
    3 │ create operator === (leftarg = int, rightarg = text, function = int4eq);
      ╰╴                                                                ━━━━━━
    error: operator `===` already exists
      ╭▸ 
    4 │ create operator === (leftarg = int, rightarg = int, function = int4eq);
      ╰╴                ━━━
    ");
}

#[test]
fn builtin_operator() {
    assert_snapshot!(check("
alter operator = (int, int) set (restrict = eqsel);
drop operator if exists pg_catalog.!= (int, int);
"), @"no diagnostics");
}

#[test]
fn alter_operator_set_schema() {
    assert_snapshot!(check("
create schema s;
create schema s2;
create operator === (leftarg = int, rightarg = int, function = int4eq);
create operator s2.=== (leftarg = int, rightarg = int, function = int4eq);
alter operator === (int, int) set schema s;
alter operator public.=== (int, int) owner to current_user;
alter operator s.=== (int, int) owner to current_user;
alter operator s.=== (int, int) set schema s2;
alter operator s.=== (int, int) set schema nope;
begin;
alter operator s.=== (int, int) set schema public;
rollback;
drop operator public.=== (int, int);
drop operator s.=== (int, int);
"), @"
    error: cannot find operator `int4 public.=== int4`
      ╭▸ 
    7 │ alter operator public.=== (int, int) owner to current_user;
      ╰╴                      ━━━
    error: operator `===` already exists in schema `s2`
      ╭▸ 
    9 │ alter operator s.=== (int, int) set schema s2;
      ╰╴                                           ━━
    error: cannot find schema `nope`
       ╭▸ 
    10 │ alter operator s.=== (int, int) set schema nope;
       ╰╴                                           ━━━━
    error: cannot find operator `int4 public.=== int4`
       ╭▸ 
    14 │ drop operator public.=== (int, int);
       ╰╴                     ━━━
    ");
}

#[test]
fn operator_bin_expr_unresolved() {
    assert_snapshot!(check("
create operator === (leftarg = int, rightarg = int, function = int4eq);
select 1 === 2, 'a'::text === 'b'::text, 1 operator(===) 2;
"), @"
    error: cannot find operator `text === text`
      ╭▸ 
    3 │ select 1 === 2, 'a'::text === 'b'::text, 1 operator(===) 2;
      │                           ━━━
      │
      ╰ help: consider adding explicit type casts
    ");
}

#[test]
fn operator_prefix_expr_unknown_literal() {
    assert_snapshot!(check("
select @ '-4.5', -'1';
"), @"
    error: operator `- unknown` is ambiguous
      ╭▸ 
    2 │ select @ '-4.5', -'1';
      │                  ━
      │
      ╰ help: consider adding explicit type casts
    ");
}

#[test]
fn operator_call_unknown_schema() {
    assert_snapshot!(check("
select 1 operator(nope.+) 2, nope.f(1);
"), @"
    error: cannot find schema `nope`
      ╭▸ 
    2 │ select 1 operator(nope.+) 2, nope.f(1);
      ╰╴                  ━━━━
    error: cannot find operator `int4 nope.+ int4`
      ╭▸ 
    2 │ select 1 operator(nope.+) 2, nope.f(1);
      ╰╴                       ━
    error: cannot find schema `nope`
      ╭▸ 
    2 │ select 1 operator(nope.+) 2, nope.f(1);
      ╰╴                             ━━━━
    error: cannot find function `nope.f(int4)`
      ╭▸ 
    2 │ select 1 operator(nope.+) 2, nope.f(1);
      ╰╴                                  ━
    ");
}

#[test]
fn custom_operator_chain_is_left_associative() {
    assert_eq!(
        check(
            "
create table t (j jsonb);
select j -> 'a' ->> 'b' from t;
"
        ),
        "no diagnostics"
    );
}

#[test]
fn keyword_operator_unresolved() {
    assert_snapshot!(check("
create type mood as enum ('happy', 'sad');
create table t (i int, s text, m mood);
select i like 'a%', i similar to 'a', i not ilike 'a', m is distinct from 1, i in (s), s not in (select i from t) from t;
"), @"
    error: cannot find operator `int4 ~~ unknown`
      ╭▸ 
    4 │ select i like 'a%', i similar to 'a', i not ilike 'a', m is distinct from 1, i in (s), s not in (select i from t) from t;
      │          ━━━━
      │
      ╰ help: consider adding explicit type casts
    error: cannot find operator `int4 ~ text`
      ╭▸ 
    4 │ select i like 'a%', i similar to 'a', i not ilike 'a', m is distinct from 1, i in (s), s not in (select i from t) from t;
      │                       ━━━━━━━━━━
      │
      ╰ help: consider adding explicit type casts
    error: cannot find operator `int4 !~~* unknown`
      ╭▸ 
    4 │ select i like 'a%', i similar to 'a', i not ilike 'a', m is distinct from 1, i in (s), s not in (select i from t) from t;
      │                                         ━━━━━━━━━
      │
      ╰ help: consider adding explicit type casts
    error: cannot find operator `mood = int4`
      ╭▸ 
    4 │ select i like 'a%', i similar to 'a', i not ilike 'a', m is distinct from 1, i in (s), s not in (select i from t) from t;
      │                                                          ━━━━━━━━━━━━━━━━
      │
      ╰ help: consider adding explicit type casts
    error: cannot find operator `int4 = text`
      ╭▸ 
    4 │ select i like 'a%', i similar to 'a', i not ilike 'a', m is distinct from 1, i in (s), s not in (select i from t) from t;
      │                                                                                    ━
      │
      ╰ help: consider adding explicit type casts
    error: cannot find operator `text <> int4`
      ╭▸ 
    4 │ select i like 'a%', i similar to 'a', i not ilike 'a', m is distinct from 1, i in (s), s not in (select i from t) from t;
      │                                                                                          ━━━━━━
      │
      ╰ help: consider adding explicit type casts
    ");
}

#[test]
fn row_length_mismatch() {
    assert_snapshot!(check("
select row(1, 2) = row(1);
select (1, 2) < (1, 2, 3);
select (1, 2) is distinct from (1, 2, 3);
select (1, 2) in ((1, 2), (1, 2, 3));
select (1, 2) between (1, 2) and (1, 2, 3);
select row(1) = row(1), (1, 2) = (1, 2), (1, 2) in ((1, 2), (3, 4));
"), @"
    error: row has 1 entry but 2 were expected
      ╭▸ 
    2 │ select row(1, 2) = row(1);
      ╰╴                   ━━━━━━
    error: row has 3 entries but 2 were expected
      ╭▸ 
    3 │ select (1, 2) < (1, 2, 3);
      ╰╴                ━━━━━━━━━
    error: row has 3 entries but 2 were expected
      ╭▸ 
    4 │ select (1, 2) is distinct from (1, 2, 3);
      ╰╴                               ━━━━━━━━━
    error: row has 3 entries but 2 were expected
      ╭▸ 
    5 │ select (1, 2) in ((1, 2), (1, 2, 3));
      ╰╴                          ━━━━━━━━━
    error: row has 3 entries but 2 were expected
      ╭▸ 
    6 │ select (1, 2) between (1, 2) and (1, 2, 3);
      ╰╴                                 ━━━━━━━━━
    ");
}

#[test]
fn unresolved_operator_types() {
    assert_snapshot!(check("
create table t (a int, b text[]);
select 1 = true;
select a + b from t;
select - true;
select a === 1 from t;
"), @"
    error: cannot find operator `int4 = bool`
      ╭▸ 
    3 │ select 1 = true;
      │          ━
      │
      ╰ help: consider adding explicit type casts
    error: cannot find operator `int4 + text[]`
      ╭▸ 
    4 │ select a + b from t;
      │          ━
      │
      ╰ help: consider adding explicit type casts
    error: cannot find operator `- bool`
      ╭▸ 
    5 │ select - true;
      │        ━
      │
      ╰ help: consider adding explicit type casts
    error: cannot find operator `int4 === int4`
      ╭▸ 
    6 │ select a === 1 from t;
      ╰╴         ━━━
    ");
}

#[test]
fn string_plus_suggests_concat() {
    assert_snapshot!(check("
create table t (s text, v varchar, i int);
select '1' + 'foo';
select s + i, i + s, v + 'x' from t;
select 1 + true, s - 'a' from t;
"), @"
    error: operator `unknown + unknown` is ambiguous
      ╭▸ 
    3 │ select '1' + 'foo';
      │            ━
      ╰╴
    help: use `||` to concatenate strings
      ╭╴
    3 - select '1' + 'foo';
    3 + select '1' || 'foo';
      ╰╴
    error: cannot find operator `text + int4`
      ╭▸ 
    4 │ select s + i, i + s, v + 'x' from t;
      │          ━
      ╰╴
    help: use `||` to concatenate strings
      ╭╴
    4 - select s + i, i + s, v + 'x' from t;
    4 + select s || i, i + s, v + 'x' from t;
      ╰╴
    error: cannot find operator `int4 + text`
      ╭▸ 
    4 │ select s + i, i + s, v + 'x' from t;
      │                 ━
      ╰╴
    help: use `||` to concatenate strings
      ╭╴
    4 - select s + i, i + s, v + 'x' from t;
    4 + select s + i, i || s, v + 'x' from t;
      ╰╴
    error: cannot find operator `varchar + unknown`
      ╭▸ 
    4 │ select s + i, i + s, v + 'x' from t;
      │                        ━
      ╰╴
    help: use `||` to concatenate strings
      ╭╴
    4 - select s + i, i + s, v + 'x' from t;
    4 + select s + i, i + s, v || 'x' from t;
      ╰╴
    error: cannot find operator `int4 + bool`
      ╭▸ 
    5 │ select 1 + true, s - 'a' from t;
      │          ━
      │
      ╰ help: consider adding explicit type casts
    error: cannot find operator `text - unknown`
      ╭▸ 
    5 │ select 1 + true, s - 'a' from t;
      │                    ━
      │
      ╰ help: consider adding explicit type casts
    ");
}

#[test]
fn double_equals_suggests_equals() {
    assert_snapshot!(check("
create table t (s text, i int);
select 1 == 2, s == 'a', i == s from t;
"), @"
    error: cannot find operator `int4 == int4`
      ╭▸ 
    3 │ select 1 == 2, s == 'a', i == s from t;
      │          ━━
      ╰╴
    help: use `=` to compare for equality
      ╭╴
    3 - select 1 == 2, s == 'a', i == s from t;
    3 + select 1 = 2, s == 'a', i == s from t;
      ╰╴
    error: cannot find operator `text == unknown`
      ╭▸ 
    3 │ select 1 == 2, s == 'a', i == s from t;
      │                  ━━
      ╰╴
    help: use `=` to compare for equality
      ╭╴
    3 - select 1 == 2, s == 'a', i == s from t;
    3 + select 1 == 2, s = 'a', i == s from t;
      ╰╴
    error: cannot find operator `int4 == text`
      ╭▸ 
    3 │ select 1 == 2, s == 'a', i == s from t;
      ╰╴                           ━━
    ");
}

#[test]
fn setof_operator_arg() {
    assert_snapshot!(check("
create table t (c int8);
create function f(int8, int8) returns bool
  language sql
  return true;
create operator #*# (
  leftarg = setof int8,
  rightarg = int8,
  function = f
);
create operator #**# (
  leftarg = int8,
  rightarg = setof int8,
  function = f
);
create operator ### (
  leftarg = setof t.c%type,
  rightarg = int8,
  function = f
);
"), @"
    error: `setof` is not allowed for operator arguments
      ╭▸ 
    7 │   leftarg = setof int8,
      ╰╴            ━━━━━━━━━━
    error: `setof` is not allowed for operator arguments
       ╭▸ 
    13 │   rightarg = setof int8,
       ╰╴             ━━━━━━━━━━
    error: `setof` is not allowed for operator arguments
       ╭▸ 
    17 │   leftarg = setof t.c%type,
       ╰╴            ━━━━━━━━━━━━━━
    ");
}

#[test]
fn row_comparison_custom_operator() {
    assert_snapshot!(check("
select row('ABC', 'DEF') ~<=~ row('DEF', 'ABC');
select row('a', 'b') ~>~ row('a', 'c');
select (1, 2) operator(pg_catalog.<) (1, 3);
select ('a', 'b') ~<~ ('x', 'y') as x;
select row(1, 2) ~<=~ row(1, 2, 3);
"), @"
    error: row has 3 entries but 2 were expected
      ╭▸ 
    6 │ select row(1, 2) ~<=~ row(1, 2, 3);
      ╰╴                      ━━━━━━━━━━━━
    ");
}

#[test]
fn ambiguous_operator_candidates() {
    assert_snapshot!(check("
create function f(int, bigint) returns int
  as 'select 1'
  language sql;
create function g(bigint, int) returns int
  as 'select 1'
  language sql;
create operator ### (
  leftarg = int,
  rightarg = bigint,
  function = f
);
create operator ### (
  leftarg = bigint,
  rightarg = int,
  function = g
);

select 1::int2 ### 1::int2;
"), @"
    error: operator `int2 ### int2` is ambiguous
       ╭▸ 
    19 │ select 1::int2 ### 1::int2;
       │                ━━━
       │
       ├ note: candidate `int4 ### int8`
       ├ note: candidate `int8 ### int4`
       ╰ help: consider adding explicit type casts
    ");
}

#[test]
fn distinct_from_null_without_equality_operator() {
    assert_snapshot!(check("
select
  '{}'::json is distinct from null,
  null is not distinct from point '(1,1)',
  '{}'::json is distinct from (null);

select '{}'::json is distinct from '{}'::json;
"), @"
    error: cannot find operator `json = json`
      ╭▸ 
    7 │ select '{}'::json is distinct from '{}'::json;
      │                   ━━━━━━━━━━━━━━━━
      │
      ╰ help: consider adding explicit type casts
    ");
}

#[test]
fn similar_to_pattern_type() {
    assert_snapshot!(check("
create table t (
  a text,
  b int
);

select a similar to b from t;
select a not similar to b from t;
select a similar to b escape '#' from t;
select a similar to 'x%' escape b from t;

select a similar to 'x%' from t;
select a similar to a from t;
"), @"
    error: mismatched types for argument of `similar to`
      ╭▸ 
    7 │ select a similar to b from t;
      │                     ━
      │
      ╰ note: expected `text`, found `int4`
    error: mismatched types for argument of `similar to`
      ╭▸ 
    8 │ select a not similar to b from t;
      │                         ━
      │
      ╰ note: expected `text`, found `int4`
    error: mismatched types for argument of `similar to`
      ╭▸ 
    9 │ select a similar to b escape '#' from t;
      │                     ━
      │
      ╰ note: expected `text`, found `int4`
    error: mismatched types for argument of `escape`
       ╭▸ 
    10 │ select a similar to 'x%' escape b from t;
       │                                 ━
       │
       ╰ note: expected `text`, found `int4`
    ");
}

#[test]
fn nullif_equality_operator_result_type() {
    assert_snapshot!(check("
create function f(json, json) returns int
  language sql
  as 'select 1';
create operator = (
  leftarg = json,
  rightarg = json,
  function = f
);
select nullif('1'::json, '1'::json);
"), @"
    error: mismatched types for result of operator `json = json`
       ╭▸ 
    10 │ select nullif('1'::json, '1'::json);
       │        ━━━━━━━━━━━━━━━━━━━━━━━━━━━━
       │
       ├ note: expected `bool`, found `int4`
       ╰ note: `nullif` compares its arguments using `=`
    ");
}

#[test]
fn anycompatible_operand_literal() {
    assert_snapshot!(check("
create type e as enum (
  'a'
);
create function eq(e, anycompatible) returns bool
  language sql
  as 'select true';
create operator = (
  leftarg = e,
  rightarg = anycompatible,
  function = eq
);
select 'a'::e = 'zz';
"), @"no diagnostics");
}

#[test]
fn nullif_row_and_scalar() {
    assert_snapshot!(check("
select nullif(row(1, 2), 3);
select nullif(1, 'a'::text);
"), @"
    error: cannot find operator `record = int4`
      ╭▸ 
    2 │ select nullif(row(1, 2), 3);
      │        ━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: consider adding explicit type casts
    error: cannot find operator `int4 = text`
      ╭▸ 
    3 │ select nullif(1, 'a'::text);
      │        ━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: consider adding explicit type casts
    ");
}

#[test]
fn row_comparison_result_type() {
    assert_snapshot!(check("
create function f(json, json) returns int
  language sql
  as 'select 1';
create operator = (
  leftarg = json,
  rightarg = json,
  function = f
);
select row('1'::json) = row('1'::json);
"), @"
    error: mismatched result type for row comparison operator
       ╭▸ 
    10 │ select row('1'::json) = row('1'::json);
       │        ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ note: expected `bool`, found `int4`
    ");
}

#[test]
fn row_comparison_interpretation() {
    assert_snapshot!(check("
select row(array[1], array[1]) && row(array[1], array[1]);

select row(array[1]) && row(array[1]);

select (1, 'a') < (2, 'b'), (1, 2) <> (3, 4), (1, 2) = (3, 4);
"), @"
    error: cannot determine interpretation of row comparison operator `&&`
      ╭▸ 
    2 │ select row(array[1], array[1]) && row(array[1], array[1]);
      │        ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: rows with more than one column can only be compared with btree operators like `=` or `<`
    ");
}

#[test]
fn row_comparison_not_equal_needs_btree_negator() {
    assert_snapshot!(check("
create function ne(json, json) returns bool
  language sql
  as 'select true';
create operator <> (
  leftarg = json,
  rightarg = json,
  function = ne
);

select (1, '1'::json) <> (2, '2'::json);

select (1, 'a'::text) <> (2, 'b'::text);
"), @"
    error: cannot determine interpretation of row comparison operator `<>`
       ╭▸ 
    11 │ select (1, '1'::json) <> (2, '2'::json);
       │        ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ help: rows with more than one column can only be compared with btree operators like `=` or `<`
    ");
}

#[test]
fn create_operator_without_rightarg() {
    assert_snapshot!(check("
create function e(int, int) returns bool
  language sql
  as 'select true';

create operator === (
  function = e,
  leftarg = int
);

create operator !== (
  function = e
);
"), @"
    error: operator `===` is missing `rightarg`
      ╭▸ 
    6 │ create operator === (
      │                 ━━━
      │
      ╰ help: postfix operators are not supported
    error: operator `!==` is missing `rightarg`
       ╭▸ 
    11 │ create operator !== (
       ╰╴                ━━━
    ");
}

#[test]
fn invalid_escape_string() {
    assert_snapshot!(check("
create table t (b text);

select b like 'a' escape 'ab' from t;
select b similar to 'a' escape 'ab' from t;
select substring(b similar 'a' escape 'ab') from t;

select b like 'a' escape '' from t;
select b not ilike 'a' escape '#' from t;
"), @"
    error: invalid escape string
      ╭▸ 
    4 │ select b like 'a' escape 'ab' from t;
      │                          ━━━━
      │
      ╰ help: the escape string must be empty or a single character
    error: invalid escape string
      ╭▸ 
    5 │ select b similar to 'a' escape 'ab' from t;
      │                                ━━━━
      │
      ╰ help: the escape string must be empty or a single character
    error: invalid escape string
      ╭▸ 
    6 │ select substring(b similar 'a' escape 'ab') from t;
      │                                       ━━━━
      │
      ╰ help: the escape string must be empty or a single character
    ");
}

#[test]
fn zero_length_row_comparison() {
    assert_snapshot!(check("
select row() = row();
select row() < row();

select row(1) = row(1);
"), @"
    error: cannot compare rows of zero length
      ╭▸ 
    2 │ select row() = row();
      ╰╴               ━━━━━
    error: cannot compare rows of zero length
      ╭▸ 
    3 │ select row() < row();
      ╰╴               ━━━━━
    ");
}

#[test]
fn operator_missing_function() {
    assert_snapshot!(check("
create operator ### (leftarg = int, rightarg = int);

create operator #### (leftarg = int, rightarg = int, function = int4pl);
"), @"
    error: operator `###` is missing `function`
      ╭▸ 
    2 │ create operator ### (leftarg = int, rightarg = int);
      ╰╴                ━━━
    ");
}

#[test]
fn between_operators() {
    assert_snapshot!(check("
select 1 between 'a'::text and 'b';
select null::point between null::point and null::point;
select null::json between null::json and null::json;

select 1 between 0 and 2;
select 1 between 0.5 and 2::int8;
select 'b' between 'a' and 'c';
select now() between now() and now();
select 1 between symmetric 2 and 0;
"), @"
    error: cannot find operator `int4 >= text`
      ╭▸ 
    2 │ select 1 between 'a'::text and 'b';
      │          ━━━━━━━
      │
      ╰ help: consider adding explicit type casts
    error: cannot find operator `point >= point`
      ╭▸ 
    3 │ select null::point between null::point and null::point;
      │                    ━━━━━━━
      │
      ╰ help: consider adding explicit type casts
    error: cannot find operator `json >= json`
      ╭▸ 
    4 │ select null::json between null::json and null::json;
      │                   ━━━━━━━
      │
      ╰ help: consider adding explicit type casts
    ");
}

#[test]
fn row_comparison_column_operators() {
    assert_snapshot!(check("
create table t (a int, b text);
create table s (x int, y text);

select (1, 'a'::text) = (1, 2);
select row(1, true) = row(1, 2);
select (1, true) < (1, 2);
select (1, 2) = (1, 'x');
select (1, 2) is distinct from (now(), 1);
select (1, 2) in ((1, now()));
select a from t where (a, b) = row(1, 2::int);
select a from t where (a, b) = (select y, x from s limit 1);
select a from t where (a, b) = any (select y, x from s);
select a from t where (a, b) < all (select y, x from s);

select (1, 'a'::text) = (1, 'b');
select a from t where (a, b) = (select x, y from s limit 1);
"), @"
    error: cannot find operator `text = int4`
      ╭▸ 
    5 │ select (1, 'a'::text) = (1, 2);
      │        ━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: consider adding explicit type casts
    error: cannot find operator `bool = int4`
      ╭▸ 
    6 │ select row(1, true) = row(1, 2);
      │        ━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: consider adding explicit type casts
    error: cannot find operator `bool < int4`
      ╭▸ 
    7 │ select (1, true) < (1, 2);
      │        ━━━━━━━━━━━━━━━━━━
      │
      ╰ help: consider adding explicit type casts
    error: invalid input value `x` for type `int4`
      ╭▸ 
    8 │ select (1, 2) = (1, 'x');
      ╰╴                    ━━━
    error: cannot find operator `int4 = timestamptz`
      ╭▸ 
    9 │ select (1, 2) is distinct from (now(), 1);
      │        ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: consider adding explicit type casts
    error: cannot find operator `int4 = timestamptz`
       ╭▸ 
    10 │ select (1, 2) in ((1, now()));
       │                   ━━━━━━━━━━
       │
       ╰ help: consider adding explicit type casts
    error: cannot find operator `text = int4`
       ╭▸ 
    11 │ select a from t where (a, b) = row(1, 2::int);
       │                       ━━━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ help: consider adding explicit type casts
    error: cannot find operator `int4 = text`
       ╭▸ 
    12 │ select a from t where (a, b) = (select y, x from s limit 1);
       │                                ━━━━━━━━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ help: consider adding explicit type casts
    error: cannot find operator `int4 = text`
       ╭▸ 
    13 │ select a from t where (a, b) = any (select y, x from s);
       │                                ━━━━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ help: consider adding explicit type casts
    error: cannot find operator `int4 < text`
       ╭▸ 
    14 │ select a from t where (a, b) < all (select y, x from s);
       │                                ━━━━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ help: consider adding explicit type casts
    ");
}

#[test]
fn in_list_untyped_literal_without_common_type() {
    assert_snapshot!(check("
select 'x' in (1, 'x'::text);

select '1' in (1, 'x'::text);
"), @"
    error: invalid input value `x` for type `int4`
      ╭▸ 
    2 │ select 'x' in (1, 'x'::text);
      ╰╴       ━━━
    ");
}

#[test]
fn row_comparison_type_without_operator() {
    assert_snapshot!(check("
select (point(1, 1), 1) < (point(1, 1), 2);
select row(null::point) = row(null::point);
select row(null::json) = row(null::json);
"), @"
    error: cannot find operator `point < point`
      ╭▸ 
    2 │ select (point(1, 1), 1) < (point(1, 1), 2);
      │        ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: consider adding explicit type casts
    error: cannot find operator `point = point`
      ╭▸ 
    3 │ select row(null::point) = row(null::point);
      │        ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: consider adding explicit type casts
    error: cannot find operator `json = json`
      ╭▸ 
    4 │ select row(null::json) = row(null::json);
      │        ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: consider adding explicit type casts
    ");
}

#[test]
fn prefix_operator_untyped_literal() {
    assert_snapshot!(check("
select |/ 'x';
select ||/ 'x';

create function f(int) returns int language sql as 'select 1';
create operator === (function = f, rightarg = int);
select === 'x';

select |/ '4';
"), @"
    error: invalid input value `x` for type `float8`
      ╭▸ 
    2 │ select |/ 'x';
      ╰╴          ━━━
    error: invalid input value `x` for type `float8`
      ╭▸ 
    3 │ select ||/ 'x';
      ╰╴           ━━━
    error: invalid input value `x` for type `int4`
      ╭▸ 
    7 │ select === 'x';
      ╰╴           ━━━
    ");
}

#[test]
fn quantified_operator_not_bool() {
    assert_snapshot!(check("
select 1 + any(array[1]);
select 1 - all(array[1]);
select 'a' || any(array['b']);
select 1 + any(select 1);
select (1 + any(array[1])) and true;

create function f(int, int) returns int language sql as 'select 1';
create operator === (function = f, leftarg = int, rightarg = int);
select 1 === all('{1}');

select 1 = any(array[1]);
"), @"
    error: operator used with `any` must return `bool`, found `int4`
      ╭▸ 
    2 │ select 1 + any(array[1]);
      ╰╴       ━━━━━━━━━━━━━━━━━
    error: operator used with `all` must return `bool`, found `int4`
      ╭▸ 
    3 │ select 1 - all(array[1]);
      ╰╴       ━━━━━━━━━━━━━━━━━
    error: operator used with `any` must return `bool`, found `text`
      ╭▸ 
    4 │ select 'a' || any(array['b']);
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━
    error: operator used with `any` must return `bool`, found `int4`
      ╭▸ 
    5 │ select 1 + any(select 1);
      ╰╴       ━━━━━━━━━━━━━━━━━
    error: operator used with `any` must return `bool`, found `int4`
      ╭▸ 
    6 │ select (1 + any(array[1])) and true;
      ╰╴        ━━━━━━━━━━━━━━━━━
    error: operator used with `all` must return `bool`, found `int4`
       ╭▸ 
    10 │ select 1 === all('{1}');
       ╰╴       ━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn equality_operator_not_bool() {
    assert_snapshot!(check("
create function eq(point, point) returns int language sql as 'select 1';
create operator = (function = eq, leftarg = point, rightarg = point);

select case point(1, 1) when point(1, 1) then 1 end;
select point(1, 1) is distinct from point(1, 1);
select point(1, 1) in (select point(1, 1));

select case 1 when 1 then 1 end;
select 1 is distinct from 2;
select 1 in (select 1);
"), @"
    error: the `=` operator used by a simple `case` must return `bool`, found `int4`
      ╭▸ 
    5 │ select case point(1, 1) when point(1, 1) then 1 end;
      ╰╴                             ━━━━━━━━━━━
    error: the `=` operator used by `is distinct from` must return `bool`, found `int4`
      ╭▸ 
    6 │ select point(1, 1) is distinct from point(1, 1);
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: the `=` operator used by `in` must return `bool`, found `int4`
      ╭▸ 
    7 │ select point(1, 1) in (select point(1, 1));
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}
