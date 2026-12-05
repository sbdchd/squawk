use insta::assert_snapshot;

use super::check;

#[test]
fn domain_polymorphic_args() {
    assert_snapshot!(check("
create domain ints as int[];
create domain posint as int;
create function f(x anyarray) returns int language sql return 1;
create function g(x anynonarray) returns int language sql return 1;
create table t (a ints, b posint);
select f(a), f(b), g(a), g(b) from t;
"), @"
    error: argument 1 of `f` has type `posint`, expected `anyarray`
      ╭▸ 
    7 │ select f(a), f(b), g(a), g(b) from t;
      │                ━
      │
      ╰ hint: consider adding explicit type casts
    error: argument 1 of `g` has type `ints`, expected `anynonarray`
      ╭▸ 
    7 │ select f(a), f(b), g(a), g(b) from t;
      │                      ━
      │
      ╰ hint: consider adding explicit type casts
    ");
}

#[test]
fn variadic_polymorphic_args() {
    assert_snapshot!(check("
create function f(variadic x anyarray) returns int language sql return 1;
create function g(variadic x anycompatiblearray) returns int language sql return 1;
create table t (a int, b bigint, c int[]);
select f(a, a), f(variadic c), g(a, b), g(variadic c) from t;
"), @"no diagnostics");
}

#[test]
fn polymorphic_args_must_agree() {
    assert_snapshot!(check("
create domain posint as int;
create function f(x anyelement, y anyelement) returns int language sql return 1;
create table t (a int, b text, c posint);
select f(a, a), f(a, b), f(a, '1'), f(a, c) from t;
"), @"
    error: function `f(int4, text)` does not exist
      ╭▸ 
    5 │ select f(a, a), f(a, b), f(a, '1'), f(a, c) from t;
      │                 ━
      │
      ╰ hint: consider adding explicit type casts
    error: function `f(int4, posint)` does not exist
      ╭▸ 
    5 │ select f(a, a), f(a, b), f(a, '1'), f(a, c) from t;
      │                                     ━
      │
      ╰ hint: consider adding explicit type casts
    ");
}

#[test]
fn polymorphic_array_element_must_match() {
    assert_snapshot!(check("
create function f(x anyarray, y anyelement) returns int language sql return 1;
create table t (a int[], b int, c text, d int2vector, e smallint);
select f(a, b), f(a, c), f(d, e), f(d, b) from t;
"), @"
    error: function `f(int4[], text)` does not exist
      ╭▸ 
    4 │ select f(a, b), f(a, c), f(d, e), f(d, b) from t;
      │                 ━
      │
      ╰ hint: consider adding explicit type casts
    error: function `f(int2vector, int4)` does not exist
      ╭▸ 
    4 │ select f(a, b), f(a, c), f(d, e), f(d, b) from t;
      │                                   ━
      │
      ╰ hint: consider adding explicit type casts
    ");
}

#[test]
fn polymorphic_nonarray_and_enum() {
    assert_snapshot!(check("
create type mood as enum ('sad', 'happy');
create function f(x anynonarray, y anyarray) returns int language sql return 1;
create function g(x anyenum, y anyelement) returns int language sql return 1;
create table t (a int, b int[], m mood);
select f(a, b), g(m, m), g(m, a) from t;
"), @"
    error: function `g(mood, int4)` does not exist
      ╭▸ 
    6 │ select f(a, b), g(m, m), g(m, a) from t;
      │                          ━
      │
      ╰ hint: consider adding explicit type casts
    ");
}

#[test]
fn polymorphic_range_subtype() {
    assert_snapshot!(check("
create function f(x anyrange, y anyelement) returns int language sql return 1;
create function g(x anymultirange, y anyrange) returns int language sql return 1;
create table t (r int4range, m int4multirange, n nummultirange, a int, b text);
select f(r, a), f(r, b), g(m, r), g(n, r) from t;
"), @"
    error: function `f(int4range, text)` does not exist
      ╭▸ 
    5 │ select f(r, a), f(r, b), g(m, r), g(n, r) from t;
      │                 ━
      │
      ╰ hint: consider adding explicit type casts
    error: function `g(nummultirange, int4range)` does not exist
      ╭▸ 
    5 │ select f(r, a), f(r, b), g(m, r), g(n, r) from t;
      │                                   ━
      │
      ╰ hint: consider adding explicit type casts
    ");
}

#[test]
fn variadic_polymorphic_conflict() {
    assert_snapshot!(check("
create function f(variadic x anyarray) returns int language sql return 1;
create table t (a int, b text);
select f(a, a), f(a, b), f(a, '1') from t;
"), @"
    error: function `f(int4, text)` does not exist
      ╭▸ 
    4 │ select f(a, a), f(a, b), f(a, '1') from t;
      │                 ━
      │
      ╰ hint: consider adding explicit type casts
    ");
}

#[test]
fn anycompatible_common_type() {
    assert_snapshot!(check("
create function f(x anycompatible, y anycompatible) returns int language sql return 1;
create function g(x anycompatiblearray, y anycompatible) returns int language sql return 1;
create function h(x anycompatiblenonarray, y anycompatible) returns int language sql return 1;
create table t (a int, b bigint, c text, d int[], e int[]);
select f(a, b), f(a, c), f(a, '1'), g(d, b), g(d, c), h(a, b), h(d, e) from t;
"), @"
    error: function `f(int4, text)` does not exist
      ╭▸ 
    6 │ select f(a, b), f(a, c), f(a, '1'), g(d, b), g(d, c), h(a, b), h(d, e) from t;
      │                 ━
      │
      ╰ hint: consider adding explicit type casts
    error: function `g(int4[], text)` does not exist
      ╭▸ 
    6 │ select f(a, b), f(a, c), f(a, '1'), g(d, b), g(d, c), h(a, b), h(d, e) from t;
      │                                              ━
      │
      ╰ hint: consider adding explicit type casts
    error: argument 1 of `h` has type `int4[]`, expected `anycompatiblenonarray`
      ╭▸ 
    6 │ select f(a, b), f(a, c), f(a, '1'), g(d, b), g(d, c), h(a, b), h(d, e) from t;
      │                                                                  ━
      │
      ╰ hint: consider adding explicit type casts
    ");
}

#[test]
fn anycompatible_range() {
    assert_snapshot!(check("
create function f(x anycompatiblerange, y anycompatible) returns int language sql return 1;
create function g(x anycompatiblemultirange, y anycompatiblerange) returns int language sql return 1;
create table t (r int4range, m int4multirange, n nummultirange, a smallint, b bigint);
select f(r, a), f(r, b), g(m, r), g(n, r) from t;
"), @"
    error: function `f(int4range, int8)` does not exist
      ╭▸ 
    5 │ select f(r, a), f(r, b), g(m, r), g(n, r) from t;
      │                 ━
      │
      ╰ hint: consider adding explicit type casts
    error: function `g(nummultirange, int4range)` does not exist
      ╭▸ 
    5 │ select f(r, a), f(r, b), g(m, r), g(n, r) from t;
      │                                   ━
      │
      ╰ hint: consider adding explicit type casts
    ");
}

#[test]
fn variadic_anycompatible() {
    assert_snapshot!(check("
create function f(variadic x anycompatiblearray) returns int language sql return 1;
create table t (a int, b bigint, c text);
select f(a, b), f(a, c) from t;
"), @"
    error: function `f(int4, text)` does not exist
      ╭▸ 
    4 │ select f(a, b), f(a, c) from t;
      │                 ━
      │
      ╰ hint: consider adding explicit type casts
    ");
}

#[test]
fn polymorphic_return_types() {
    assert_snapshot!(check("
create function id(x anyelement) returns anyelement language sql return x;
create function wrap(x anyelement) returns anyarray language sql return array[x];
create function first(x anyarray) returns anyelement language sql return x[1];
create function pick(x anycompatible, y anycompatible) returns anycompatible language sql return x;
create function is_int(x int) returns int language sql return 1;
create function is_ints(x int[]) returns int language sql return 1;
create function is_bigint(x bigint) returns int language sql return 1;
create function is_text(x text) returns int language sql return 1;
create table t (a int, b bigint, d int[]);
select is_int(id(a)), is_ints(wrap(a)), is_int(first(d)), is_bigint(pick(a, b)),
  is_text(id(a)), is_text(first(d)), is_int(pick(a, b)) from t;
"), @"
    error: argument 1 of `is_text` has type `int4`, expected `text`
       ╭▸ 
    12 │   is_text(id(a)), is_text(first(d)), is_int(pick(a, b)) from t;
       │           ━━━━━
       │
       ╰ hint: consider adding explicit type casts
    error: argument 1 of `is_text` has type `int4`, expected `text`
       ╭▸ 
    12 │   is_text(id(a)), is_text(first(d)), is_int(pick(a, b)) from t;
       │                           ━━━━━━━━
       │
       ╰ hint: consider adding explicit type casts
    error: argument 1 of `is_int` has type `int8`, expected `int4`
       ╭▸ 
    12 │   is_text(id(a)), is_text(first(d)), is_int(pick(a, b)) from t;
       │                                             ━━━━━━━━━━
       │
       ╰ hint: consider adding explicit type casts
    ");
}

#[test]
fn polymorphic_range_return_types() {
    assert_snapshot!(check("
create function is_int(x int) returns int language sql return 1;
create function is_mr(x int4multirange) returns int language sql return 1;
create function is_text(x text) returns int language sql return 1;
create table t (r int4range);
select is_int(lower(r)), is_mr(multirange(r)), is_text(lower(r)) from t;
"), @"
    error: argument 1 of `is_text` has type `int4`, expected `text`
      ╭▸ 
    6 │ select is_int(lower(r)), is_mr(multirange(r)), is_text(lower(r)) from t;
      │                                                        ━━━━━━━━
      │
      ╰ hint: consider adding explicit type casts
    ");
}

#[test]
fn anycompatible_unknown_literals_return_text() {
    assert_snapshot!(check("
create function pick(x anycompatible, y anycompatible) returns anycompatible language sql return x;
create function is_text(x text) returns int language sql return 1;
create function is_int(x int) returns int language sql return 1;
select is_text(pick('a', 'b')), is_int(pick('a', 'b'));
"), @"
    error: argument 1 of `is_int` has type `text`, expected `int4`
      ╭▸ 
    5 │ select is_text(pick('a', 'b')), is_int(pick('a', 'b'));
      │                                        ━━━━━━━━━━━━━━
      │
      ╰ hint: consider adding explicit type casts
    ");
}

#[test]
fn variadic_polymorphic_return_type() {
    assert_snapshot!(check("
create function f(variadic x anyarray) returns anyarray language sql return x;
create function is_ints(x int[]) returns int language sql return 1;
create function is_int(x int) returns int language sql return 1;
create table t (a int);
select is_ints(f(a, a)), is_int(f(a, a)) from t;
"), @"
    error: argument 1 of `is_int` has type `int4[]`, expected `int4`
      ╭▸ 
    6 │ select is_ints(f(a, a)), is_int(f(a, a)) from t;
      │                                 ━━━━━━━
      │
      ╰ hint: consider adding explicit type casts
    ");
}

#[test]
fn polymorphic_array_of_array() {
    assert_snapshot!(check("
create function f(variadic x anyarray) returns int language sql return 1;
create function g(variadic x anycompatiblearray) returns int language sql return 1;
create function h(x anyelement) returns anyarray language sql return array[x];
create function k(x anyelement, y anyarray) returns anyarray language sql return y;
create table t (a int, c int[]);
select f(c), f(variadic c), g(c), h(c), h(a), k(a, c) from t;
"), @"
    error: could not find array type for type `int4[]`
      ╭▸ 
    7 │ select f(c), f(variadic c), g(c), h(c), h(a), k(a, c) from t;
      ╰╴       ━
    error: could not find array type for type `int4[]`
      ╭▸ 
    7 │ select f(c), f(variadic c), g(c), h(c), h(a), k(a, c) from t;
      ╰╴                            ━
    error: could not find array type for type `int4[]`
      ╭▸ 
    7 │ select f(c), f(variadic c), g(c), h(c), h(a), k(a, c) from t;
      ╰╴                                  ━
    ");
}

#[test]
fn create_aggregate_polymorphic_sfunc() {
    assert_snapshot!(check("
create aggregate agg(int) (sfunc = array_append, stype = int[], initcond = '{}');
create aggregate agg2(anycompatible) (sfunc = array_append, stype = anycompatiblearray);
"), @"no diagnostics");
}

#[test]
fn array_of_array_like_types() {
    assert_snapshot!(check("
select array_sort(array['1 4'::int2vector]);
select array_fill('1 4'::oidvector, array[1]);
select array_append(array['1 4'::int2vector], '1 2');
create domain d as int[];
select array_fill(null::d, array[1]);
select array_fill(null::int[], array[1]);
select array_append(array['1 4'::int2vector], '1 2'::int2vector);
select array_append('1 4'::int2vector, 1::int2);
select array_fill('{}'::d[], array[1]);
"), @"
    error: could not find array type for type `int4[]`
      ╭▸ 
    7 │ select array_fill(null::int[], array[1]);
      ╰╴       ━━━━━━━━━━
    error: could not find array type for type `d[]`
       ╭▸ 
    10 │ select array_fill('{}'::d[], array[1]);
       ╰╴       ━━━━━━━━━━
    ");
}

#[test]
fn polymorphic_default_conflict() {
    assert_snapshot!(check("
create function f(a anyelement, b anyelement default 1) returns anyelement
  as 'select a'
  language sql;
select f(2.5);
select f('x'::text);
select f(2);
select f(2.5, 1.5);
"), @"
    error: mismatched types for `anyelement`
      ╭▸ 
    5 │ select f(2.5);
      │        ━
      │
      ├ note: expected `numeric`, found `int4` from the default for `b`
      ╰ hint: pass the parameter explicitly, or cast the arguments to the default's type
    error: mismatched types for `anyelement`
      ╭▸ 
    6 │ select f('x'::text);
      │        ━
      │
      ├ note: expected `text`, found `int4` from the default for `b`
      ╰ hint: pass the parameter explicitly, or cast the arguments to the default's type
    ");
}

#[test]
fn polymorphic_default_conflict_unnamed_param() {
    assert_snapshot!(check("
create function f(anyelement, anyelement default 1) returns anyelement
  as 'select $1'
  language sql;
select f(2.5);
"), @"
    error: mismatched types for `anyelement`
      ╭▸ 
    5 │ select f(2.5);
      │        ━
      │
      ├ note: expected `numeric`, found `int4` from the default for `$2`
      ╰ hint: pass the parameter explicitly, or cast the arguments to the default's type
    ");
}

#[test]
fn polymorphic_default_conflict_array_element() {
    assert_snapshot!(check("
create function f(a anyarray, b anyelement default 'x'::text) returns anyelement
  as 'select b'
  language sql;
select f(array[1]);
select f(array['y'::text]);
"), @"
    error: mismatched types for `anyelement`
      ╭▸ 
    5 │ select f(array[1]);
      │        ━
      │
      ├ note: expected `int4`, found `text` from the default for `b`
      ╰ hint: pass the parameter explicitly, or cast the arguments to the default's type
    ");
}

#[test]
fn polymorphic_default_conflict_anycompatible() {
    assert_snapshot!(check("
create function f(
  a anycompatible,
  b anycompatible default 1
) returns anycompatible
  as 'select a'
  language sql;
select f('x'::text);
select f(2.5);
"), @"
    error: mismatched types for `anycompatible`
      ╭▸ 
    8 │ select f('x'::text);
      │        ━
      │
      ├ note: expected `text`, found `int4` from the default for `b`
      ╰ hint: pass the parameter explicitly, or cast the arguments to the default's type
    ");
}

#[test]
fn polymorphic_array_constructor() {
    assert_snapshot!(check("
create function f1(anycompatible, anycompatiblearray) returns anycompatiblearray
  language sql
  as 'select array[$1] || $2';
create function f2(anycompatiblearray, anycompatible) returns anycompatiblearray
  language sql
  as 'select $1 || array[$2]';
create function f3(anyelement, anyarray) returns anyarray
  language sql
  as 'select array[$1] || $2';
"), @"no diagnostics");
}
