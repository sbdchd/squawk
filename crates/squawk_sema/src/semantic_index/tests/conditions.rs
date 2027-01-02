use insta::assert_snapshot;

use super::check;

#[test]
fn select() {
    assert_snapshot!(check("
create table t (
  a int,
  b bool
);
select a from t where a + 1;
select a from t group by a having sum(a);
select count(*) filter (where a) from t;
select a from t where b and 'true';
select a from t where null;
"), @"
    error: mismatched types for argument of `where`
      ╭▸ 
    6 │ select a from t where a + 1;
      │                       ━━━━━
      │
      ╰ note: expected `bool`, found `int4`
    error: mismatched types for argument of `having`
      ╭▸ 
    7 │ select a from t group by a having sum(a);
      │                                   ━━━━━━
      │
      ╰ note: expected `bool`, found `int8`
    error: mismatched types for argument of `filter`
      ╭▸ 
    8 │ select count(*) filter (where a) from t;
      │                               ━
      │
      ╰ note: expected `bool`, found `int4`
    ");
}

#[test]
fn assignment_cast_to_bool() {
    assert_snapshot!(check("
create type sw as enum (
  'on'
);
create function sb(sw) returns bool
  language sql
  immutable
  return $1 = 'on';
create cast (sw as bool) with function sb(sw) as assignment;
create table t (a sw);
select * from t where a;

create type sx as enum (
  'on'
);
create function sc(sx) returns bool
  language sql
  immutable
  return true;
create cast (sx as bool) with function sc(sx);
create table u (a sx);
select * from u where a;
"), @"
    error: mismatched types for argument of `where`
       ╭▸ 
    22 │ select * from u where a;
       │                       ━
       │
       ╰ note: expected `bool`, found `sx`
    ");
}

#[test]
fn join() {
    assert_snapshot!(check("
create table t (a int);
create table p (a int);
select * from t join p on t.a;
"), @"
    error: mismatched types for argument of `on`
      ╭▸ 
    4 │ select * from t join p on t.a;
      │                           ━━━
      │
      ╰ note: expected `bool`, found `int4`
    ");
}

#[test]
fn expressions() {
    assert_snapshot!(check("
create table t (
  a int,
  b bool,
  c text
);
select case when a then 1 when b then 2 end, case a when 1 then 1 end from t;
select a and b, b or c, not a from t;
"), @"
    error: mismatched types for argument of `when`
      ╭▸ 
    7 │ select case when a then 1 when b then 2 end, case a when 1 then 1 end from t;
      │                  ━
      │
      ╰ note: expected `bool`, found `int4`
    error: mismatched types for argument of `and`
      ╭▸ 
    8 │ select a and b, b or c, not a from t;
      │        ━
      │
      ╰ note: expected `bool`, found `int4`
    error: mismatched types for argument of `or`
      ╭▸ 
    8 │ select a and b, b or c, not a from t;
      │                      ━
      │
      ╰ note: expected `bool`, found `text`
    error: mismatched types for argument of `not`
      ╭▸ 
    8 │ select a and b, b or c, not a from t;
      │                             ━
      │
      ╰ note: expected `bool`, found `int4`
    ");
}

#[test]
fn delete() {
    assert_snapshot!(check("
create table t (c text);
delete from t where c;
"), @"
    error: mismatched types for argument of `where`
      ╭▸ 
    3 │ delete from t where c;
      │                     ━
      │
      ╰ note: expected `bool`, found `text`
    ");
}

#[test]
fn update() {
    assert_snapshot!(check("
create table t (a int);
update t set a = 1 where a;
"), @"
    error: mismatched types for argument of `where`
      ╭▸ 
    3 │ update t set a = 1 where a;
      │                          ━
      │
      ╰ note: expected `bool`, found `int4`
    ");
}

#[test]
fn merge() {
    assert_snapshot!(check("
create table t (
  a int,
  b bool
);
create table u (
  a int,
  b bool
);
merge into t
using u on u.a
when matched and t.a then
  delete;
"), @"
    error: mismatched types for argument of `on`
       ╭▸ 
    11 │ using u on u.a
       │            ━━━
       │
       ╰ note: expected `bool`, found `int4`
    error: mismatched types for argument of `when`
       ╭▸ 
    12 │ when matched and t.a then
       │                  ━━━
       │
       ╰ note: expected `bool`, found `int4`
    ");
}

#[test]
fn create_table() {
    assert_snapshot!(check("
create table u (
  a int,
  check (a)
);
"), @"
    error: mismatched types for argument of `check`
      ╭▸ 
    4 │   check (a)
      │          ━
      │
      ╰ note: expected `bool`, found `int4`
    ");
}

#[test]
fn create_domain() {
    assert_snapshot!(check("
create domain d as int check (value);
"), @"
    error: mismatched types for argument of `check`
      ╭▸ 
    2 │ create domain d as int check (value);
      │                               ━━━━━
      │
      ╰ note: expected `bool`, found `int4`
    ");
}

#[test]
fn create_policy() {
    assert_snapshot!(check("
create table t (
  a int,
  c text
);
create policy p on t using (a) with check (c);
"), @"
    error: mismatched types for argument of `policy`
      ╭▸ 
    6 │ create policy p on t using (a) with check (c);
      │                             ━
      │
      ╰ note: expected `bool`, found `int4`
    error: mismatched types for argument of `policy`
      ╭▸ 
    6 │ create policy p on t using (a) with check (c);
      │                                            ━
      │
      ╰ note: expected `bool`, found `text`
    ");
}

#[test]
fn create_trigger() {
    assert_snapshot!(check("
create table t (a int);
create function f() returns trigger
  language plpgsql
  as 'begin return new; end';
create trigger tr
  before insert
  on t
  for each row
  when (new.a)
  execute function f();
"), @"
    error: mismatched types for argument of `when`
       ╭▸ 
    10 │   when (new.a)
       │         ━━━━━
       │
       ╰ note: expected `bool`, found `int4`
    ");
}

#[test]
fn create_index() {
    assert_snapshot!(check("
create table t (a int);
create index i on t (a) where a;
"), @"
    error: mismatched types for argument of `where`
      ╭▸ 
    3 │ create index i on t (a) where a;
      │                               ━
      │
      ╰ note: expected `bool`, found `int4`
    ");
}

#[test]
fn create_publication() {
    assert_snapshot!(check("
create table t (a int);
create publication pub for table t where (a);
"), @"
    error: mismatched types for argument of `where`
      ╭▸ 
    3 │ create publication pub for table t where (a);
      │                                           ━
      │
      ╰ note: expected `bool`, found `int4`
    ");
}

#[test]
fn copy() {
    assert_snapshot!(check("
create table t (a int);
copy t from '/tmp/t' where a;
"), @"
    error: mismatched types for argument of `where`
      ╭▸ 
    3 │ copy t from '/tmp/t' where a;
      │                            ━
      │
      ╰ note: expected `bool`, found `int4`
    ");
}

#[test]
fn in_list() {
    assert_snapshot!(check("
create function eqi(int, text) returns int
  language sql
  return 1;
create operator = (
  leftarg = int,
  rightarg = text,
  function = eqi
);
create operator <> (
  leftarg = int,
  rightarg = text,
  function = eqi
);
create table t (
  a int,
  b text
);
select 1 from t where a in (1, 2) and a in ('1', '2') and a in (1, 2.5);
select 1 from t where a in ('x'::text);
select 1 from t where a not in ('x'::text, 'y'::text);
select 1 from t where a in (b);
select 1 from t where a in (1, now());
create function eqp(point, text) returns int
  language sql
  return 1;
create operator = (
  leftarg = point,
  rightarg = text,
  function = eqp
);
create table p (p point);
select 1 from p where p in ('x');
create function eqpp(point, point) returns int
  language sql
  return 1;
create operator = (
  leftarg = point,
  rightarg = point,
  function = eqpp
);
select 1 from p where p in (point '(1,1)', point '(2,2)');
"), @"
    error: mismatched types for result of operator `int4 = text`
       ╭▸ 
    20 │ select 1 from t where a in ('x'::text);
       │                             ━━━━━━━━━
       │
       ├ note: expected `bool`, found `int4`
       ╰ note: `in` compares each element using `=`
    error: mismatched types for result of operator `int4 <> text`
       ╭▸ 
    21 │ select 1 from t where a not in ('x'::text, 'y'::text);
       │                                 ━━━━━━━━━
       │
       ├ note: expected `bool`, found `int4`
       ╰ note: `not in` compares each element using `<>`
    error: mismatched types for result of operator `int4 <> text`
       ╭▸ 
    21 │ select 1 from t where a not in ('x'::text, 'y'::text);
       │                                            ━━━━━━━━━
       │
       ├ note: expected `bool`, found `int4`
       ╰ note: `not in` compares each element using `<>`
    error: mismatched types for result of operator `int4 = text`
       ╭▸ 
    22 │ select 1 from t where a in (b);
       │                             ━
       │
       ├ note: expected `bool`, found `int4`
       ╰ note: `in` compares each element using `=`
    error: cannot find operator `int4 = timestamptz`
       ╭▸ 
    23 │ select 1 from t where a in (1, now());
       │                                ━━━━━
       │
       ╰ help: consider adding explicit type casts
    error: mismatched types for result of operator `point = text`
       ╭▸ 
    33 │ select 1 from p where p in ('x');
       │                             ━━━
       │
       ├ note: expected `bool`, found `int4`
       ╰ note: `in` compares each element using `=`
    error: mismatched types for result of operator `point = point`
       ╭▸ 
    42 │ select 1 from p where p in (point '(1,1)', point '(2,2)');
       │                            ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
       │
       ├ note: expected `bool`, found `int4`
       ╰ note: `in` compares each element using `=`
    ");
}

#[test]
fn quantified_non_array() {
    assert_snapshot!(check("
create domain ints as int[];
create table t (
  a int,
  b int[],
  c ints,
  p point
);
select 1 = any(1);
select 1 from t where a = any(a);
select 1 from t where a = some(a + 1);
select 1 from t where a <> all(a);
select 1 from t where p = any(p);
select 1 from t where a = any(b) and a = any(c) and a = all('{1}') and a = any(null);
select 1 from t where a = any(array[1, 2]) and a = any(select a from t);
"), @"
    error: mismatched types for argument of `any`
      ╭▸ 
    9 │ select 1 = any(1);
      │                ━
      │
      ╰ note: expected an array, found `int4`
    error: mismatched types for argument of `any`
       ╭▸ 
    10 │ select 1 from t where a = any(a);
       │                               ━
       │
       ╰ note: expected an array, found `int4`
    error: mismatched types for argument of `some`
       ╭▸ 
    11 │ select 1 from t where a = some(a + 1);
       │                                ━━━━━
       │
       ╰ note: expected an array, found `int4`
    error: mismatched types for argument of `all`
       ╭▸ 
    12 │ select 1 from t where a <> all(a);
       │                                ━
       │
       ╰ note: expected an array, found `int4`
    error: cannot find operator `=`
       ╭▸ 
    13 │ select 1 from t where p = any(p);
       ╰╴                        ━
    error: mismatched types for argument of `any`
       ╭▸ 
    13 │ select 1 from t where p = any(p);
       │                               ━
       │
       ╰ note: expected an array, found `point`
    ");
}

#[test]
fn join_using() {
    assert_snapshot!(check("
create function eqi(int, text) returns int
  language sql
  return 1;
create operator = (
  leftarg = int,
  rightarg = text,
  function = eqi
);
create table t (a int);
create table p (a text);
select 1 from t join p using (a);
"), @"
    error: mismatched types for result of operator `int4 = text`
       ╭▸ 
    12 │ select 1 from t join p using (a);
       │                               ━
       │
       ├ note: expected `bool`, found `int4`
       ╰ note: `using` compares the joined columns using `=`
    error: mismatched types in `using`
       ╭▸ 
    12 │ select 1 from t join p using (a);
       │                               ━
       │
       ╰ note: expected `int4`, found `text`
    ");
}

#[test]
fn graph_table() {
    assert_snapshot!(check("
create table person (
  id int,
  name text
);
create table knows (
  src int,
  dst int
);
create property graph g
  vertex tables (person)
  edge tables (knows source person destination person);
select *
from graph_table(
  g
  match
    (a is person where a.id)-[e is knows]->(b)
  where b.name
  columns (a.name as n)
);
"), @"
    error: mismatched types for argument of `where`
       ╭▸ 
    17 │     (a is person where a.id)-[e is knows]->(b)
       │                        ━━━━
       │
       ╰ note: expected `bool`, found `int4`
    error: mismatched types for argument of `where`
       ╭▸ 
    18 │   where b.name
       │         ━━━━━━
       │
       ╰ note: expected `bool`, found `text`
    ");
}

#[test]
fn string_literal_conditions() {
    assert_snapshot!(check("
create table t (a int);
select 1 where 'yes';
select 1 from t where 'x';
select count(*) from t having ('nope');
select 'on' and true, 'x' or true, not 'f';
select case when 'x' then 1 end;
select count(*) filter (where 'x') from t;
"), @"
    error: invalid input value `x` for type `bool`
      ╭▸ 
    4 │ select 1 from t where 'x';
      │                       ━━━
      │
      ╰ note: expected one of `true`, `false`, `yes`, `no`, `on`, `off`, `1`, or `0`
    error: invalid input value `nope` for type `bool`
      ╭▸ 
    5 │ select count(*) from t having ('nope');
      │                                ━━━━━━
      │
      ╰ note: expected one of `true`, `false`, `yes`, `no`, `on`, `off`, `1`, or `0`
    error: invalid input value `x` for type `bool`
      ╭▸ 
    6 │ select 'on' and true, 'x' or true, not 'f';
      │                       ━━━
      │
      ╰ note: expected one of `true`, `false`, `yes`, `no`, `on`, `off`, `1`, or `0`
    error: invalid input value `x` for type `bool`
      ╭▸ 
    7 │ select case when 'x' then 1 end;
      │                  ━━━
      │
      ╰ note: expected one of `true`, `false`, `yes`, `no`, `on`, `off`, `1`, or `0`
    error: invalid input value `x` for type `bool`
      ╭▸ 
    8 │ select count(*) filter (where 'x') from t;
      │                               ━━━
      │
      ╰ note: expected one of `true`, `false`, `yes`, `no`, `on`, `off`, `1`, or `0`
    ");
}

#[test]
fn bool_tests() {
    assert_snapshot!(check("
create table t (
  a int,
  b bool
);
select a is true, a is not false, a is unknown from t;
select b is true, b is not unknown, null is false from t;
select 'x' is true, 'yes' is not true, 'nope' is unknown;
"), @"
    error: mismatched types for argument of `is true`
      ╭▸ 
    6 │ select a is true, a is not false, a is unknown from t;
      │        ━
      │
      ╰ note: expected `bool`, found `int4`
    error: mismatched types for argument of `is not false`
      ╭▸ 
    6 │ select a is true, a is not false, a is unknown from t;
      │                   ━
      │
      ╰ note: expected `bool`, found `int4`
    error: mismatched types for argument of `is unknown`
      ╭▸ 
    6 │ select a is true, a is not false, a is unknown from t;
      │                                   ━
      │
      ╰ note: expected `bool`, found `int4`
    error: invalid input value `x` for type `bool`
      ╭▸ 
    8 │ select 'x' is true, 'yes' is not true, 'nope' is unknown;
      │        ━━━
      │
      ╰ note: expected one of `true`, `false`, `yes`, `no`, `on`, `off`, `1`, or `0`
    error: invalid input value `nope` for type `bool`
      ╭▸ 
    8 │ select 'x' is true, 'yes' is not true, 'nope' is unknown;
      │                                        ━━━━━━
      │
      ╰ note: expected one of `true`, `false`, `yes`, `no`, `on`, `off`, `1`, or `0`
    ");
}

#[test]
fn string_literal_rhs_conditions() {
    assert_snapshot!(check("
select true or 'x', 1 = 1 and ('x');
"), @"
    error: invalid input value `x` for type `bool`
      ╭▸ 
    2 │ select true or 'x', 1 = 1 and ('x');
      │                ━━━
      │
      ╰ note: expected one of `true`, `false`, `yes`, `no`, `on`, `off`, `1`, or `0`
    error: invalid input value `x` for type `bool`
      ╭▸ 
    2 │ select true or 'x', 1 = 1 and ('x');
      │                                ━━━
      │
      ╰ note: expected one of `true`, `false`, `yes`, `no`, `on`, `off`, `1`, or `0`
    ");
}

#[test]
fn simple_case_string_literals() {
    assert_snapshot!(check("
create table t (
  a int,
  b bool
);
select case a when '1' then 1 when 'x' then 2 when ('y') then 3 end from t;
select case b when 'x' then 1 end from t;
select case 'x' when 'y' then 1 end;
select case 1 when 'x' then 1 end;
"), @"
    error: invalid input value `x` for type `int4`
      ╭▸ 
    6 │ select case a when '1' then 1 when 'x' then 2 when ('y') then 3 end from t;
      ╰╴                                   ━━━
    error: invalid input value `y` for type `int4`
      ╭▸ 
    6 │ select case a when '1' then 1 when 'x' then 2 when ('y') then 3 end from t;
      ╰╴                                                    ━━━
    error: invalid input value `x` for type `bool`
      ╭▸ 
    7 │ select case b when 'x' then 1 end from t;
      │                    ━━━
      │
      ╰ note: expected one of `true`, `false`, `yes`, `no`, `on`, `off`, `1`, or `0`
    error: invalid input value `x` for type `int4`
      ╭▸ 
    9 │ select case 1 when 'x' then 1 end;
      ╰╴                   ━━━
    ");
}

#[test]
fn in_list_literal_common_type() {
    assert_snapshot!(check("
select 1 in ('1.5', 2.5);
select 2 in ('2.0', 3.5);
select 1::int2 in ('40000', 1);

select 1 in ('1.5');
"), @"
    error: invalid input value `1.5` for type `int4`
      ╭▸ 
    6 │ select 1 in ('1.5');
      ╰╴             ━━━━━
    ");
}

#[test]
fn simple_case_operand_comparison() {
    assert_snapshot!(check("
create table t (a int, b bool);

select case 'x' when true then 1 end;
select case '1' when 1 then 1 end;
select case a when b then 1 when 2 then 2 end from t;

select case b when true then 1 end from t;
select case 1 when 1.5 then 1 end;
"), @"
    error: cannot find operator `text = bool`
      ╭▸ 
    4 │ select case 'x' when true then 1 end;
      │                      ━━━━
      │
      ╰ help: consider adding explicit type casts
    error: cannot find operator `text = int4`
      ╭▸ 
    5 │ select case '1' when 1 then 1 end;
      │                      ━
      │
      ╰ help: consider adding explicit type casts
    error: cannot find operator `int4 = bool`
      ╭▸ 
    6 │ select case a when b then 1 when 2 then 2 end from t;
      │                    ━
      │
      ╰ help: consider adding explicit type casts
    ");
}

#[test]
fn in_list_mixed_array_types() {
    assert_snapshot!(check("
create table t (
  a varchar[],
  b text[]
);

select * from t where a in (b, a);

select * from t where a in (a, a);
"), @"
    error: cannot find operator `varchar[] = text[]`
      ╭▸ 
    7 │ select * from t where a in (b, a);
      │                             ━
      │
      ╰ help: consider adding explicit type casts
    ");
}

#[test]
fn row_constructor_condition() {
    assert_snapshot!(check("
select 1 where row(1, 2);
select 1 where (1, 2);
select 1 having row(1);
"), @"
    error: mismatched types for argument of `where`
      ╭▸ 
    2 │ select 1 where row(1, 2);
      │                ━━━━━━━━━
      │
      ╰ note: expected `bool`, found `record`
    error: mismatched types for argument of `where`
      ╭▸ 
    3 │ select 1 where (1, 2);
      │                ━━━━━━
      │
      ╰ note: expected `bool`, found `record`
    error: mismatched types for argument of `having`
      ╭▸ 
    4 │ select 1 having row(1);
      │                 ━━━━━━
      │
      ╰ note: expected `bool`, found `record`
    ");
}
