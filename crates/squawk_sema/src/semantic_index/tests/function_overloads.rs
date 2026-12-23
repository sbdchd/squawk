use insta::assert_snapshot;

use super::check;

#[test]
fn user_function_overloads_builtin() {
    assert_snapshot!(check("
create function lower(a int, b int) returns int language sql return a;
select lower('A'), lower(1, 2), lower(1, 2, 3);
"), @"
    error: cannot find function `lower(int4, int4, int4)`
      ╭▸ 
    3 │ select lower('A'), lower(1, 2), lower(1, 2, 3);
      │                                 ━━━━━
      │
      ├ note: `lower(anymultirange)` takes 1 argument but 3 arguments were supplied
      ├ note: `lower(anyrange)` takes 1 argument but 3 arguments were supplied
      ├ note: `lower(text)` takes 1 argument but 3 arguments were supplied
      ├ note: `lower(int4, int4)` takes 2 arguments but 3 arguments were supplied
      ╰ help: consider adding explicit type casts
    ");
}

#[test]
fn ambiguous_function_call() {
    assert_snapshot!(check("
create function f(x int) returns int language sql return 1;
create function f(x bigint) returns int language sql return 2;
select f('1'), f(1);
"), @"
    error: function `f` is ambiguous
      ╭▸ 
    4 │ select f('1'), f(1);
      │        ━
      │
      ├ note: candidate `f(int4)`
      ╰ note: candidate `f(int8)`
    ");
}

#[test]
fn unknown_literals_mixed_categories_ambiguous() {
    assert_snapshot!(check("
create function f(a int4, b float8) returns int language sql return 1;
create function f(a bool, b int4) returns text language sql return '';
create function g(a int4, b text) returns int language sql return 1;
create function g(a bool, b varchar) returns text language sql return '';
create function h(a int4, b int4) returns int language sql return 1;
create function h(a bool, b int8) returns text language sql return '';
create function k(x int) returns int language sql return 1;
select k(f('1', '1')), k(g('1', '1')), h('1', '1');
"), @"
    error: function `f` is ambiguous
      ╭▸ 
    9 │ select k(f('1', '1')), k(g('1', '1')), h('1', '1');
      │          ━
      │
      ├ note: candidate `f(int4, float8)`
      ╰ note: candidate `f(bool, int4)`
    error: function `g` is ambiguous
      ╭▸ 
    9 │ select k(f('1', '1')), k(g('1', '1')), h('1', '1');
      │                          ━
      │
      ├ note: candidate `g(int4, text)`
      ╰ note: candidate `g(bool, varchar)`
    error: function `h` is ambiguous
      ╭▸ 
    9 │ select k(f('1', '1')), k(g('1', '1')), h('1', '1');
      │                                        ━
      │
      ├ note: candidate `h(int4, int4)`
      ╰ note: candidate `h(bool, int8)`
    ");
}

#[test]
fn unknown_literal_assumes_known_type() {
    assert_snapshot!(check("
create function f(a int8, b int8) returns int language sql return 1;
create function f(a int8, b int2) returns text language sql return '';
create function k(x int) returns int language sql return 1;
create table t (x int4);
select k(f(x, '1')), f(x::int2, '1') from t;
"), @"
    error: function `f` is ambiguous
      ╭▸ 
    6 │ select k(f(x, '1')), f(x::int2, '1') from t;
      │                      ━
      │
      ├ note: candidate `f(int8, int8)`
      ╰ note: candidate `f(int8, int2)`
    ");
}

#[test]
fn xmlconcat_args_must_be_xml() {
    assert_snapshot!(check("
create domain d as xml;
create table t (
  a int,
  b text,
  c xml,
  e d
);
select xmlconcat(c, e, '<a/>', null), xmlconcat(a), xmlconcat(c, b) from t;
"), @"
    error: mismatched types for argument of `xmlconcat`
      ╭▸ 
    9 │ select xmlconcat(c, e, '<a/>', null), xmlconcat(a), xmlconcat(c, b) from t;
      │                                                 ━
      │
      ╰ note: expected `xml`, found `int4`
    error: mismatched types for argument of `xmlconcat`
      ╭▸ 
    9 │ select xmlconcat(c, e, '<a/>', null), xmlconcat(a), xmlconcat(c, b) from t;
      │                                                                  ━
      │
      ╰ note: expected `xml`, found `text`
    ");
}

#[test]
fn unresolved_overload_candidates() {
    assert_snapshot!(check("
create function f(a int) returns int language sql return 1;
create function f(a text, b int default 1) returns int language sql return 1;
create function f2(a bool) returns int language sql return 1;
create procedure p(a int) language sql as '';
create procedure p(a text, out b int) language sql as '';
select f(true);
call p(true);
select to_char(true, 'x');
"), @"
    error: cannot find function `f(bool)`
      ╭▸ 
    7 │ select f(true);
      │        ━
      │
      ├ note: `f(int4)` expects `int4` for argument `$1`, found `bool`
      ├ note: `f(text, int4)` expects `text` for argument `$1`, found `bool`
      ╰ help: consider adding explicit type casts
    error: cannot find procedure `p(bool)`
      ╭▸ 
    8 │ call p(true);
      │      ━
      │
      ├ note: `p(int4)` expects `int4` for argument `$1`, found `bool`
      ├ note: `p(text, out int4)` takes 2 arguments but 1 argument was supplied
      ╰ help: consider adding explicit type casts
    error: cannot find function `to_char(bool, unknown)`
      ╭▸ 
    9 │ select to_char(true, 'x');
      │        ━━━━━━━
      │
      ├ note: `to_char(interval, text)` expects `interval` for argument `$1`, found `bool`
      ├ note: `to_char(numeric, text)` expects `numeric` for argument `$1`, found `bool`
      ├ note: `to_char(float4, text)` expects `float4` for argument `$1`, found `bool`
      ├ note: `to_char(timestamptz, text)` expects `timestamptz` for argument `$1`, found `bool`
      ├ note: `to_char(timestamp, text)` expects `timestamp` for argument `$1`, found `bool`
      ├ note: and 3 other candidates
      ╰ help: consider adding explicit type casts
    ");
}

#[test]
fn overloads_reject_arg_names() {
    assert_snapshot!(check("
create function o(x int) returns int language sql return 1;
create function o(x text) returns int language sql return 1;
create procedure p(a int) language sql as '';
create procedure p(a text) language sql as '';
select o(z => 1);
select o(x => true);
call p(b => 1);
"), @"
    error: cannot find function `o(z => int4)`
      ╭▸ 
    6 │ select o(z => 1);
      │        ━
      │
      ├ note: candidate `o(int4)`
      ├ note: candidate `o(text)`
      ╰ note: no function with that name accepts the given argument names
    error: cannot find function `o(x => bool)`
      ╭▸ 
    7 │ select o(x => true);
      │        ━
      │
      ├ note: candidate `o(int4)`
      ├ note: candidate `o(text)`
      ╰ help: consider adding explicit type casts
    error: cannot find procedure `p(b => int4)`
      ╭▸ 
    8 │ call p(b => 1);
      │      ━
      │
      ├ note: candidate `p(int4)`
      ├ note: candidate `p(text)`
      ╰ note: no procedure with that name accepts the given argument names
    ");
}

#[test]
fn prefer_non_variadic() {
    assert_snapshot!(check("
select datemultirange(daterange('2018-03-03', '2018-04-04'));
create function v(int) returns int
  language sql
  as 'select 1';
create function v(variadic int[]) returns text
  language sql
  as 'select ''a''';
select v(1) + 1;
select v('1') + 1;
select v('1', 2) + 1;
select v(variadic array[1]) + 1;
create function w(int, variadic int[]) returns text
  language sql
  as 'select ''a''';
create function w(int, int) returns int
  language sql
  as 'select 1';
select w(1, 2) + 1;
select w(1, '2') + 1;
"), @"
    error: cannot find operator `text + int4`
       ╭▸ 
    11 │ select v('1', 2) + 1;
       │                  ━
       ╰╴
    help: use `||` to concatenate strings
       ╭╴
    11 - select v('1', 2) + 1;
    11 + select v('1', 2) || 1;
       ╰╴
    error: cannot find operator `text + int4`
       ╭▸ 
    12 │ select v(variadic array[1]) + 1;
       │                             ━
       ╰╴
    help: use `||` to concatenate strings
       ╭╴
    12 - select v(variadic array[1]) + 1;
    12 + select v(variadic array[1]) || 1;
       ╰╴
    ");
}

#[test]
fn domain_candidate_not_exact_match() {
    assert_snapshot!(check("
create domain d as int;
create function f(int, int) returns int language sql return 1;
create function f(d, d) returns date language sql return current_date;
select f(1::smallint, 1::d) = 1;
select f(1::d, 1::smallint) = 1;
select f(1::d, 1::d) = current_date;

create function opf1(int, int) returns int language sql return 1;
create function opf2(d, d) returns date language sql return current_date;
create operator #?# (function = opf1, leftarg = int, rightarg = int);
create operator #?# (function = opf2, leftarg = d, rightarg = d);
select (1::smallint #?# 1::d) = 1;
"), @"no diagnostics");
}

#[test]
fn functional_notation_on_function_result() {
    assert_snapshot!(check("
create table e (name text, hobby text);
create function one_e() returns e language sql as $$select 'a', 'b'$$;
select name(one_e()), hobby(one_e());
"), @"no diagnostics");
}

#[test]
fn substring_for_only_count_cast() {
    assert_snapshot!(check("
select substring('abcd' for '2'::text);
select substring('abcd' for 2::bigint);
select substring('abcd' for 1.6::numeric);
"), @"no diagnostics");
}

#[test]
fn overload_preferred_category_and_multi_unknown() {
    assert_snapshot!(check("
create function f(x timetz) returns text
  language sql
  return 'a';
create function f(x interval) returns int
  language sql
  return 1;
select f(time '12:00:00');

create function g1(a text, b int) returns int
  language sql
  return 1;
create function g1(a int, b text) returns int
  language sql
  return 2;
select g1('1', '2');

create function g2(a text, b int) returns int
  language sql
  return 1;
create function g2(a int, b date) returns int
  language sql
  return 2;
select g2('1', '2');

create function g3(a int, b float8) returns int
  language sql
  return 1;
create function g3(a float8, b int) returns int
  language sql
  return 2;
select g3('1', '2');
"), @"
    error: function `f` is ambiguous
      ╭▸ 
    8 │ select f(time '12:00:00');
      │        ━
      │
      ├ note: candidate `f(timetz)`
      ╰ note: candidate `f(interval)`
    error: function `g1` is ambiguous
       ╭▸ 
    16 │ select g1('1', '2');
       │        ━━
       │
       ├ note: candidate `g1(text, int4)`
       ╰ note: candidate `g1(int4, text)`
    error: function `g2` is ambiguous
       ╭▸ 
    24 │ select g2('1', '2');
       │        ━━
       │
       ├ note: candidate `g2(text, int4)`
       ╰ note: candidate `g2(int4, date)`
    error: function `g3` is ambiguous
       ╭▸ 
    32 │ select g3('1', '2');
       │        ━━
       │
       ├ note: candidate `g3(int4, float8)`
       ╰ note: candidate `g3(float8, int4)`
    ");
}

#[test]
fn cross_schema_shadowing_and_variadic_overloads() {
    assert_snapshot!(check("
create schema s1;
create schema s2;
set search_path to s1, s2;
create function s1.f(a int, b int default 0) returns int
  language sql
  return 1;
create function s2.f(a int) returns int
  language sql
  return 2;
select f(1);

create function s1.g(a int, b text) returns int
  language sql
  return 1;
create function s2.g(b text, a int) returns int
  language sql
  return 2;
select g(a => 1, b => 'x');

create function s1.v1(a int) returns int
  language sql
  return 1;
create function s1.v1(a int, variadic b int[] default '{}') returns int
  language sql
  return 2;
select v1(1);

create function s1.v2(variadic a int[]) returns int
  language sql
  return 1;
create function s1.v2(a int, variadic b int[]) returns int
  language sql
  return 2;
create function s1.v2(a int, b int) returns int
  language sql
  return 3;
select v2(1, 2);

create function s1.v3(a int, variadic b int[] default '{}') returns int
  language sql
  return 1;
select v3(a => 1);

create function s1.iv(variadic x int2vector) returns int
  language sql
  return 1;
select iv(1::int2, 2::int2);
select iv('1 2'::int2vector);
"), @"
    error: function `v1` is ambiguous
       ╭▸ 
    27 │ select v1(1);
       │        ━━
       │
       ├ note: candidate `v1(int4)`
       ╰ note: candidate `v1(int4, variadic int4[])`
    error: cannot find function `v3(a => int4)`
       ╭▸ 
    43 │ select v3(a => 1);
       │        ━━
       │
       ╰ help: consider adding explicit type casts
    error: mismatched types for argument `$1` of `iv`
       ╭▸ 
    49 │ select iv('1 2'::int2vector);
       │           ━━━━━━━━━━━━━━━━━
       │
       ├ note: expected `int2`, found `int2vector`
       ╰ help: consider adding explicit type casts
    ");
}

#[test]
fn xmlserialize_xmlroot_types() {
    assert_snapshot!(check("
create table t (
  s text,
  x xml,
  i int
);
create domain dt as text;

select xmlserialize(content '<a/>'::text as text);
select xmlserialize(content s as text) from t;
select xmlserialize(content x as int) from t;
select xmlserialize(content x as xml) from t;
select xmlroot(s, version '1.0') from t;
select xmlroot(i, version no value) from t;

select xmlserialize(document '<a/>' as text);
select xmlserialize(content x as varchar(10)) from t;
select xmlserialize(content x as name) from t;
select xmlserialize(content x as dt) from t;
select xmlroot('<a/>', version '1.0');
select xmlroot(x, version '1.0') from t;
"), @"
    error: mismatched types for argument of `xmlserialize`
      ╭▸ 
    9 │ select xmlserialize(content '<a/>'::text as text);
      │                             ━━━━━━━━━━━━
      │
      ╰ note: expected `xml`, found `text`
    error: mismatched types for argument of `xmlserialize`
       ╭▸ 
    10 │ select xmlserialize(content s as text) from t;
       │                             ━
       │
       ╰ note: expected `xml`, found `text`
    error: cannot cast `xmlserialize` result to type `int4`
       ╭▸ 
    11 │ select xmlserialize(content x as int) from t;
       ╰╴                                 ━━━
    error: cannot cast `xmlserialize` result to type `xml`
       ╭▸ 
    12 │ select xmlserialize(content x as xml) from t;
       ╰╴                                 ━━━
    error: mismatched types for argument of `xmlroot`
       ╭▸ 
    13 │ select xmlroot(s, version '1.0') from t;
       │                ━
       │
       ╰ note: expected `xml`, found `text`
    error: mismatched types for argument of `xmlroot`
       ╭▸ 
    14 │ select xmlroot(i, version no value) from t;
       │                ━
       │
       ╰ note: expected `xml`, found `int4`
    ");
}

#[test]
fn anyenum_rejects_untyped_argument() {
    assert_snapshot!(check("
create function f(anyenum) returns int
  language sql
  as 'select 1';
create function f(date) returns text
  language sql
  as 'select null';
select f('2020-01-01') || 'x';
"), @"no diagnostics");
}

#[test]
fn national_string_literal_is_bpchar() {
    assert_snapshot!(check("
create function f(bpchar) returns int
  language sql
  as 'select 1';
create function f(text) returns text
  language sql
  as 'select $1';
select f(n'a') + 1;
"), @"no diagnostics");
}
