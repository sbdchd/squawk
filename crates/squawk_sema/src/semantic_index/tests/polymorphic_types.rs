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
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    4 │ create function f(x anyarray) returns int language sql return 1;
      ╰╴                                                       ━━━━━━━━
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    5 │ create function g(x anynonarray) returns int language sql return 1;
      ╰╴                                                          ━━━━━━━━
    error: mismatched types for argument `$1` of `f`
      ╭▸ 
    7 │ select f(a), f(b), g(a), g(b) from t;
      │                ━
      │
      ╰ note: expected `anyarray`, found `posint`
    error: mismatched types for argument `$1` of `g`
      ╭▸ 
    7 │ select f(a), f(b), g(a), g(b) from t;
      │                      ━
      │
      ╰ note: expected `anynonarray`, found `ints`
    ");
}

#[test]
fn variadic_polymorphic_args() {
    assert_snapshot!(check("
create function f(variadic x anyarray) returns int language sql return 1;
create function g(variadic x anycompatiblearray) returns int language sql return 1;
create table t (a int, b bigint, c int[]);
select f(a, a), f(variadic c), g(a, b), g(variadic c) from t;
"), @"
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    2 │ create function f(variadic x anyarray) returns int language sql return 1;
      ╰╴                                                                ━━━━━━━━
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    3 │ create function g(variadic x anycompatiblearray) returns int language sql return 1;
      ╰╴                                                                          ━━━━━━━━
    ");
}

#[test]
fn polymorphic_args_must_agree() {
    assert_snapshot!(check("
create domain posint as int;
create function f(x anyelement, y anyelement) returns int language sql return 1;
create table t (a int, b text, c posint);
select f(a, a), f(a, b), f(a, '1'), f(a, c) from t;
"), @"
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    3 │ create function f(x anyelement, y anyelement) returns int language sql return 1;
      ╰╴                                                                       ━━━━━━━━
    error: cannot find function `f(int4, text)`
      ╭▸ 
    5 │ select f(a, a), f(a, b), f(a, '1'), f(a, c) from t;
      ╰╴                ━
    error: cannot find function `f(int4, posint)`
      ╭▸ 
    5 │ select f(a, a), f(a, b), f(a, '1'), f(a, c) from t;
      ╰╴                                    ━
    ");
}

#[test]
fn polymorphic_array_element_must_match() {
    assert_snapshot!(check("
create function f(x anyarray, y anyelement) returns int language sql return 1;
create table t (a int[], b int, c text, d int2vector, e smallint);
select f(a, b), f(a, c), f(d, e), f(d, b) from t;
"), @"
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    2 │ create function f(x anyarray, y anyelement) returns int language sql return 1;
      ╰╴                                                                     ━━━━━━━━
    error: cannot find function `f(int4[], text)`
      ╭▸ 
    4 │ select f(a, b), f(a, c), f(d, e), f(d, b) from t;
      ╰╴                ━
    error: cannot find function `f(int2vector, int4)`
      ╭▸ 
    4 │ select f(a, b), f(a, c), f(d, e), f(d, b) from t;
      ╰╴                                  ━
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
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    3 │ create function f(x anynonarray, y anyarray) returns int language sql return 1;
      ╰╴                                                                      ━━━━━━━━
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    4 │ create function g(x anyenum, y anyelement) returns int language sql return 1;
      ╰╴                                                                    ━━━━━━━━
    error: cannot find function `g(mood, int4)`
      ╭▸ 
    6 │ select f(a, b), g(m, m), g(m, a) from t;
      ╰╴                         ━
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
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    2 │ create function f(x anyrange, y anyelement) returns int language sql return 1;
      ╰╴                                                                     ━━━━━━━━
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    3 │ create function g(x anymultirange, y anyrange) returns int language sql return 1;
      ╰╴                                                                        ━━━━━━━━
    error: cannot find function `f(int4range, text)`
      ╭▸ 
    5 │ select f(r, a), f(r, b), g(m, r), g(n, r) from t;
      ╰╴                ━
    error: cannot find function `g(nummultirange, int4range)`
      ╭▸ 
    5 │ select f(r, a), f(r, b), g(m, r), g(n, r) from t;
      ╰╴                                  ━
    ");
}

#[test]
fn variadic_polymorphic_conflict() {
    assert_snapshot!(check("
create function f(variadic x anyarray) returns int language sql return 1;
create table t (a int, b text);
select f(a, a), f(a, b), f(a, '1') from t;
"), @"
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    2 │ create function f(variadic x anyarray) returns int language sql return 1;
      ╰╴                                                                ━━━━━━━━
    error: cannot find function `f(int4, text)`
      ╭▸ 
    4 │ select f(a, a), f(a, b), f(a, '1') from t;
      ╰╴                ━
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
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    2 │ create function f(x anycompatible, y anycompatible) returns int language sql return 1;
      ╰╴                                                                             ━━━━━━━━
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    3 │ create function g(x anycompatiblearray, y anycompatible) returns int language sql return 1;
      ╰╴                                                                                  ━━━━━━━━
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    4 │ create function h(x anycompatiblenonarray, y anycompatible) returns int language sql return 1;
      ╰╴                                                                                     ━━━━━━━━
    error: cannot find function `f(int4, text)`
      ╭▸ 
    6 │ select f(a, b), f(a, c), f(a, '1'), g(d, b), g(d, c), h(a, b), h(d, e) from t;
      ╰╴                ━
    error: cannot find function `g(int4[], text)`
      ╭▸ 
    6 │ select f(a, b), f(a, c), f(a, '1'), g(d, b), g(d, c), h(a, b), h(d, e) from t;
      ╰╴                                             ━
    error: mismatched types for argument `$1` of `h`
      ╭▸ 
    6 │ select f(a, b), f(a, c), f(a, '1'), g(d, b), g(d, c), h(a, b), h(d, e) from t;
      │                                                                  ━
      │
      ╰ note: expected `anycompatiblenonarray`, found `int4[]`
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
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    2 │ create function f(x anycompatiblerange, y anycompatible) returns int language sql return 1;
      ╰╴                                                                                  ━━━━━━━━
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    3 │ create function g(x anycompatiblemultirange, y anycompatiblerange) returns int language sql return 1;
      ╰╴                                                                                            ━━━━━━━━
    error: cannot find function `f(int4range, int8)`
      ╭▸ 
    5 │ select f(r, a), f(r, b), g(m, r), g(n, r) from t;
      ╰╴                ━
    error: cannot find function `g(nummultirange, int4range)`
      ╭▸ 
    5 │ select f(r, a), f(r, b), g(m, r), g(n, r) from t;
      ╰╴                                  ━
    ");
}

#[test]
fn variadic_anycompatible() {
    assert_snapshot!(check("
create function f(variadic x anycompatiblearray) returns int language sql return 1;
create table t (a int, b bigint, c text);
select f(a, b), f(a, c) from t;
"), @"
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    2 │ create function f(variadic x anycompatiblearray) returns int language sql return 1;
      ╰╴                                                                          ━━━━━━━━
    error: cannot find function `f(int4, text)`
      ╭▸ 
    4 │ select f(a, b), f(a, c) from t;
      ╰╴                ━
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
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    2 │ create function id(x anyelement) returns anyelement language sql return x;
      ╰╴                                                                 ━━━━━━━━
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    3 │ create function wrap(x anyelement) returns anyarray language sql return array[x];
      ╰╴                                                                 ━━━━━━━━━━━━━━━
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    4 │ create function first(x anyarray) returns anyelement language sql return x[1];
      ╰╴                                                                  ━━━━━━━━━━━
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    5 │ create function pick(x anycompatible, y anycompatible) returns anycompatible language sql return x;
      ╰╴                                                                                          ━━━━━━━━
    error: mismatched types for argument `$1` of `is_text`
       ╭▸ 
    12 │   is_text(id(a)), is_text(first(d)), is_int(pick(a, b)) from t;
       │           ━━━━━
       │
       ╰ note: expected `text`, found `int4`
    error: mismatched types for argument `$1` of `is_text`
       ╭▸ 
    12 │   is_text(id(a)), is_text(first(d)), is_int(pick(a, b)) from t;
       │                           ━━━━━━━━
       │
       ╰ note: expected `text`, found `int4`
    error: mismatched types for argument `$1` of `is_int`
       ╭▸ 
    12 │   is_text(id(a)), is_text(first(d)), is_int(pick(a, b)) from t;
       │                                             ━━━━━━━━━━
       │
       ╰ note: expected `int4`, found `int8`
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
    error: mismatched types for argument `$1` of `is_text`
      ╭▸ 
    6 │ select is_int(lower(r)), is_mr(multirange(r)), is_text(lower(r)) from t;
      │                                                        ━━━━━━━━
      │
      ╰ note: expected `text`, found `int4`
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
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    2 │ create function pick(x anycompatible, y anycompatible) returns anycompatible language sql return x;
      ╰╴                                                                                          ━━━━━━━━
    error: mismatched types for argument `$1` of `is_int`
      ╭▸ 
    5 │ select is_text(pick('a', 'b')), is_int(pick('a', 'b'));
      │                                        ━━━━━━━━━━━━━━
      │
      ╰ note: expected `int4`, found `text`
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
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    2 │ create function f(variadic x anyarray) returns anyarray language sql return x;
      ╰╴                                                                     ━━━━━━━━
    error: mismatched types for argument `$1` of `is_int`
      ╭▸ 
    6 │ select is_ints(f(a, a)), is_int(f(a, a)) from t;
      │                                 ━━━━━━━
      │
      ╰ note: expected `int4`, found `int4[]`
    ");
}

#[test]
fn polymorphic_output_array_of_array() {
    assert_snapshot!(check("
create function dup(x anyelement, out a anyelement, out b anyarray)
  language sql
  as $$ select $1, array[$1] $$;
create function tab(x anyelement) returns table (a anyelement, b anyarray)
  language sql
  as $$ select $1, array[$1] $$;
create function compat(
  x anycompatible
) returns table (a anycompatible, b anycompatiblearray)
  language sql
  as $$ select $1, array[$1] $$;

select (dup(array[1])).b;
select ((array[1]).dup).b;

select (tab(array[1])).b;
select b from tab(array[1]);

select (compat(array[1])).b;
"), @"
    error: type `int4[]` has no array type
       ╭▸ 
    14 │ select (dup(array[1])).b;
       ╰╴        ━━━
    error: type `int4[]` has no array type
       ╭▸ 
    15 │ select ((array[1]).dup).b;
       ╰╴                   ━━━
    error: type `int4[]` has no array type
       ╭▸ 
    17 │ select (tab(array[1])).b;
       ╰╴        ━━━
    error: type `int4[]` has no array type
       ╭▸ 
    18 │ select b from tab(array[1]);
       ╰╴              ━━━
    error: type `int4[]` has no array type
       ╭▸ 
    20 │ select (compat(array[1])).b;
       ╰╴        ━━━━━━
    ");
}

#[test]
fn polymorphic_output_array_valid_elements() {
    assert_snapshot!(check("
create function dup(x anyelement, out a anyelement, out b anyarray)
  language sql
  as $$ select $1, array[$1] $$;
create function first(x anyarray, out a anyelement, out b anyarray)
  language sql
  as $$ select $1[1], $1 $$;

select (dup(1)).b;
select ((1).dup).b;
select (first(array[1])).a;
select b from first(array[1]);
"), @"no diagnostics");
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
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    2 │ create function f(variadic x anyarray) returns int language sql return 1;
      ╰╴                                                                ━━━━━━━━
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    3 │ create function g(variadic x anycompatiblearray) returns int language sql return 1;
      ╰╴                                                                          ━━━━━━━━
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    4 │ create function h(x anyelement) returns anyarray language sql return array[x];
      ╰╴                                                              ━━━━━━━━━━━━━━━
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    5 │ create function k(x anyelement, y anyarray) returns anyarray language sql return y;
      ╰╴                                                                          ━━━━━━━━
    error: type `int4[]` has no array type
      ╭▸ 
    7 │ select f(c), f(variadic c), g(c), h(c), h(a), k(a, c) from t;
      ╰╴       ━
    error: type `int4[]` has no array type
      ╭▸ 
    7 │ select f(c), f(variadic c), g(c), h(c), h(a), k(a, c) from t;
      ╰╴                            ━
    error: type `int4[]` has no array type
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
    error: type `int4[]` has no array type
      ╭▸ 
    7 │ select array_fill(null::int[], array[1]);
      ╰╴       ━━━━━━━━━━
    error: type `d[]` has no array type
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
      ╰ help: pass the parameter explicitly, or cast the arguments to the default's type
    error: mismatched types for `anyelement`
      ╭▸ 
    6 │ select f('x'::text);
      │        ━
      │
      ├ note: expected `text`, found `int4` from the default for `b`
      ╰ help: pass the parameter explicitly, or cast the arguments to the default's type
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
      ╰ help: pass the parameter explicitly, or cast the arguments to the default's type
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
      ╰ help: pass the parameter explicitly, or cast the arguments to the default's type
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
      ╰ help: pass the parameter explicitly, or cast the arguments to the default's type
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

#[test]
fn polymorphic_enum_domain_compatible_range_and_return_constraints() {
    assert_snapshot!(check("
create type mood as enum (
  'sad',
  'happy'
);
create domain my_mood as mood;
select enum_first(null::my_mood);

create type textrange as range (subtype = text);
create type bpcharrange as range (subtype = bpchar);
create domain myint as int;
create type myintrange as range (subtype = myint);
create function fc(x anycompatible, r anycompatiblerange) returns anycompatible
  language sql
  return x;
create function fc2(r anycompatiblerange, x anycompatible) returns anycompatible
  language sql
  return x;
select fc('a'::varchar, textrange('a', 'z'));
select fc('a'::text, bpcharrange('a', 'z'));
select fc2(myintrange(1::myint, 5::myint), 2::int);
select fc2(null, 'a');

create function r_nonarray(x anyelement) returns anynonarray
  language sql
  return x;
create function r_enum(x anyelement) returns anyenum
  language sql
  return x;
create function r_compat_nonarray(x anycompatible) returns anycompatiblenonarray
  language sql
  return x;
select r_nonarray(array[1]);
select r_enum(1);
select r_compat_nonarray(array[1]);
"), @"
    error: mismatched types for argument `$1` of `enum_first`
      ╭▸ 
    7 │ select enum_first(null::my_mood);
      │                   ━━━━━━━━━━━━━
      │
      ╰ note: expected `anyenum`, found `my_mood`
    error: unquoted function bodies cannot have polymorphic parameters
       ╭▸ 
    15 │   return x;
       ╰╴  ━━━━━━━━
    error: unquoted function bodies cannot have polymorphic parameters
       ╭▸ 
    18 │   return x;
       ╰╴  ━━━━━━━━
    error: cannot find function `fc(varchar, textrange)`
       ╭▸ 
    19 │ select fc('a'::varchar, textrange('a', 'z'));
       ╰╴       ━━
    error: cannot find function `fc(text, bpcharrange)`
       ╭▸ 
    20 │ select fc('a'::text, bpcharrange('a', 'z'));
       ╰╴       ━━
    error: cannot find function `fc2(myintrange, int4)`
       ╭▸ 
    21 │ select fc2(myintrange(1::myint, 5::myint), 2::int);
       ╰╴       ━━━
    error: cannot infer type for `anycompatiblerange`
       ╭▸ 
    22 │ select fc2(null, 'a');
       │        ━━━
       │
       ╰ help: add an explicit type cast to the argument
    error: unquoted function bodies cannot have polymorphic parameters
       ╭▸ 
    26 │   return x;
       ╰╴  ━━━━━━━━
    error: unquoted function bodies cannot have polymorphic parameters
       ╭▸ 
    29 │   return x;
       ╰╴  ━━━━━━━━
    error: unquoted function bodies cannot have polymorphic parameters
       ╭▸ 
    32 │   return x;
       ╰╴  ━━━━━━━━
    error: mismatched types for `anynonarray`
       ╭▸ 
    33 │ select r_nonarray(array[1]);
       │        ━━━━━━━━━━
       │
       ╰ note: `int4[]` is an array type
    error: mismatched types for `anyenum`
       ╭▸ 
    34 │ select r_enum(1);
       │        ━━━━━━
       │
       ╰ note: `int4` is not an enum type
    error: mismatched types for `anycompatiblenonarray`
       ╭▸ 
    35 │ select r_compat_nonarray(array[1]);
       │        ━━━━━━━━━━━━━━━━━
       │
       ╰ note: `int4[]` is an array type
    ");
}

#[test]
fn polymorphic_defaults_dotted_and_missing_arrays() {
    assert_snapshot!(check("
create function f(a anyelement, b anyelement default 1) returns anyelement
  language sql
  return a;
create function pg_catalog.pf(
  a anyelement,
  b anyelement default 1
) returns anyelement
  language sql
  return a;
select (2.5).f;
select treat(2.5 as pf);
select f('not_an_int');

create function dc1(
  a anycompatible default 1,
  b anycompatible default 'x'::text
) returns anycompatible
  language sql
  return a;
create function dc2(
  a anyelement default 1,
  b anyelement default 'x'::text
) returns anyelement
  language sql
  return a;
create function dc3(
  a anyelement,
  b anyrange default int4range(1, 2)
) returns anyelement
  language sql
  return a;
select dc1();
select dc2();
select dc3('x'::text);

create function ma1(x anyelement default array[1]) returns anyarray
  language sql
  return array[x];
create function ma2(
  x anyelement default array[1],
  out a anyelement,
  out b anyarray
)
  language sql
  as 'select x, array[x]';
create function ma3(x anyelement, y anyarray) returns anyelement
  language sql
  return x;
create function ma4(x anycompatible, y anycompatiblearray) returns anycompatible
  language sql
  return x;
select ma1();
select (ma2()).b;
select ma3(array[1], null);
select ma4(array[1], null);
"), @"
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    4 │   return a;
      ╰╴  ━━━━━━━━
    error: unquoted function bodies cannot have polymorphic parameters
       ╭▸ 
    10 │   return a;
       ╰╴  ━━━━━━━━
    error: mismatched types for `anyelement`
       ╭▸ 
    11 │ select (2.5).f;
       │              ━
       │
       ├ note: expected `numeric`, found `int4` from the default for `b`
       ╰ help: pass the parameter explicitly, or cast the arguments to the default's type
    error: mismatched types for `anyelement`
       ╭▸ 
    12 │ select treat(2.5 as pf);
       │                     ━━
       │
       ├ note: expected `numeric`, found `int4` from the default for `b`
       ╰ help: pass the parameter explicitly, or cast the arguments to the default's type
    error: invalid input value `not_an_int` for type `int4`
       ╭▸ 
    13 │ select f('not_an_int');
       ╰╴         ━━━━━━━━━━━━
    error: unquoted function bodies cannot have polymorphic parameters
       ╭▸ 
    20 │   return a;
       ╰╴  ━━━━━━━━
    error: unquoted function bodies cannot have polymorphic parameters
       ╭▸ 
    26 │   return a;
       ╰╴  ━━━━━━━━
    error: unquoted function bodies cannot have polymorphic parameters
       ╭▸ 
    32 │   return a;
       ╰╴  ━━━━━━━━
    error: mismatched types for `anycompatible`
       ╭▸ 
    33 │ select dc1();
       │        ━━━
       │
       ├ note: expected `int4`, found `text` from the default for `b`
       ╰ help: pass the parameter explicitly, or cast the arguments to the default's type
    error: mismatched types for `anyelement`
       ╭▸ 
    34 │ select dc2();
       │        ━━━
       │
       ├ note: expected `int4`, found `text` from the default for `b`
       ╰ help: pass the parameter explicitly, or cast the arguments to the default's type
    error: mismatched types for `anyrange`
       ╭▸ 
    35 │ select dc3('x'::text);
       │        ━━━
       │
       ├ note: expected `text`, found `int4` from the default for `b`
       ╰ help: pass the parameter explicitly, or cast the arguments to the default's type
    error: unquoted function bodies cannot have polymorphic parameters
       ╭▸ 
    39 │   return array[x];
       ╰╴  ━━━━━━━━━━━━━━━
    error: unquoted function bodies cannot have polymorphic parameters
       ╭▸ 
    49 │   return x;
       ╰╴  ━━━━━━━━
    error: unquoted function bodies cannot have polymorphic parameters
       ╭▸ 
    52 │   return x;
       ╰╴  ━━━━━━━━
    error: type `int4[]` has no array type
       ╭▸ 
    53 │ select ma1();
       ╰╴       ━━━
    error: type `int4[]` has no array type
       ╭▸ 
    54 │ select (ma2()).b;
       ╰╴        ━━━
    error: type `int4[]` has no array type
       ╭▸ 
    55 │ select ma3(array[1], null);
       ╰╴       ━━━
    error: type `int4[]` has no array type
       ╭▸ 
    56 │ select ma4(array[1], null);
       ╰╴       ━━━
    ");
}

#[test]
fn anyarray_value_as_anyarray_argument() {
    assert_snapshot!(check("
select unnest(most_common_vals) from pg_stats;

select array_length(most_common_vals, 1) from pg_stats;
"), @"
    error: cannot infer element type of `anyarray` argument
      ╭▸ 
    2 │ select unnest(most_common_vals) from pg_stats;
      ╰╴       ━━━━━━
    ");
}

#[test]
fn anyarray_value_common_type() {
    assert_snapshot!(check("
select coalesce(most_common_vals, array[1]) from pg_stats;

select coalesce(most_common_vals, most_common_vals) from pg_stats;

create function f(a anyarray) returns anyarray
  language sql
  as 'select coalesce(a, array[1])';
"), @"
    error: mismatched types in `coalesce`
      ╭▸ 
    2 │ select coalesce(most_common_vals, array[1]) from pg_stats;
      │                                   ━━━━━━━━
      │
      ╰ note: expected `anyarray`, found `int4[]`
    ");
}

#[test]
fn polymorphic_sql_body_operator() {
    assert_snapshot!(check("
create function f(anyelement) returns int
  language sql
  as 'select $1 + 1';
select f('a'::text);

select f(1);
select f(1.5);
create function g(anyarray) returns int
  language sql
  as 'select array_length($1 || 1, 1)';
select g(array[1]);
"), @"
    error: cannot find operator `text + int4`
      ╭▸ 
    5 │ select f('a'::text);
      │        ━━━━━━━━━━━━
      │
      ╰ note: the body of function `f` refers to it
    ");
}

#[test]
fn polymorphic_sql_body_result() {
    assert_snapshot!(check("
create function f(anyelement) returns anyelement
  language sql
  as 'select 1';
select f('2020-01-01'::date);

select f(1);
select f(1::bigint);
create function g(anyelement) returns anyelement
  language sql
  as 'select $1';
select g('2020-01-01'::date);
"), @"
    error: mismatched return type for this call to `f`
      ╭▸ 
    5 │ select f('2020-01-01'::date);
      │        ━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ note: expected `date`, found `int4`
    ");
}

#[test]
fn untyped_literals_bound_to_container_params() {
    assert_snapshot!(check("
select array[1, 2] @> '{x}';
select array_cat(array[1], '{x}');
select int4range(1, 2) + '1';
select int4range(1, 2) * '1';
select int4range(1, 2) @> '1';
select range_merge(int4range(1, 2), 'bad');

select array[1, 2] @> '{1}';
select int4range(1, 2) + '[1,3)';
"), @"
    error: invalid input value `x` for type `int4`
      ╭▸ 
    2 │ select array[1, 2] @> '{x}';
      ╰╴                        ━
    error: invalid input value `x` for type `int4`
      ╭▸ 
    3 │ select array_cat(array[1], '{x}');
      ╰╴                             ━
    error: expected `[` or `(` at start of range value
      ╭▸ 
    4 │ select int4range(1, 2) + '1';
      ╰╴                          ━
    error: expected `[` or `(` at start of range value
      ╭▸ 
    5 │ select int4range(1, 2) * '1';
      ╰╴                          ━
    error: expected `[` or `(` at start of range value
      ╭▸ 
    6 │ select int4range(1, 2) @> '1';
      ╰╴                           ━
    error: expected `[` or `(` at start of range value
      ╭▸ 
    7 │ select range_merge(int4range(1, 2), 'bad');
      ╰╴                                     ━━━
    ");
}

#[test]
fn polymorphic_call_with_only_untyped_literal_inputs() {
    assert_snapshot!(check("
select array_length('{1}', 1);
select array_dims('{1}');

select array_cat('{1}', '{2}');
select array_append('{1}', 2);
select array_length('{1}'::int[], 1);
"), @"
    error: cannot determine the polymorphic type because the input is an untyped literal
      ╭▸ 
    2 │ select array_length('{1}', 1);
      │                    ━━━━━━━━━━
      │
      ╰ help: cast the literal to a concrete type
    error: cannot determine the polymorphic type because the input is an untyped literal
      ╭▸ 
    3 │ select array_dims('{1}');
      │                  ━━━━━━━
      │
      ╰ help: cast the literal to a concrete type
    ");
}
