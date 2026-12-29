use insta::assert_snapshot;

use super::check;

#[test]
fn update() {
    assert_snapshot!(check("
create table t(a int, b int);
create table u(c int);
update t set a = 1, z = 2 where b = 1 and y = 2;
update t set a = c from u where t.b = u.c returning a, c, x;
update t set (a, b) = (1, w), (v) = (select c from u);
update missing set a = 1;
"), @"
    error: cannot find column `t.z`
      ╭▸ 
    4 │ update t set a = 1, z = 2 where b = 1 and y = 2;
      │                     ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    4 - update t set a = 1, z = 2 where b = 1 and y = 2;
    4 + update t set a = 1, a = 2 where b = 1 and y = 2;
      ╰╴
    error: cannot find column `y`
      ╭▸ 
    4 │ update t set a = 1, z = 2 where b = 1 and y = 2;
      │                                           ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    4 - update t set a = 1, z = 2 where b = 1 and y = 2;
    4 + update t set a = 1, z = 2 where b = 1 and a = 2;
      ╰╴
    error: cannot find column `x`
      ╭▸ 
    5 │ update t set a = c from u where t.b = u.c returning a, c, x;
      │                                                           ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    5 - update t set a = c from u where t.b = u.c returning a, c, x;
    5 + update t set a = c from u where t.b = u.c returning a, c, a;
      ╰╴
    error: cannot find column `w`
      ╭▸ 
    6 │ update t set (a, b) = (1, w), (v) = (select c from u);
      │                           ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    6 - update t set (a, b) = (1, w), (v) = (select c from u);
    6 + update t set (a, b) = (1, a), (v) = (select c from u);
      ╰╴
    error: cannot find column `t.v`
      ╭▸ 
    6 │ update t set (a, b) = (1, w), (v) = (select c from u);
      │                                ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    6 - update t set (a, b) = (1, w), (v) = (select c from u);
    6 + update t set (a, b) = (1, w), (a) = (select c from u);
      ╰╴
    error: cannot find relation `missing`
      ╭▸ 
    7 │ update missing set a = 1;
      ╰╴       ━━━━━━━
    ");
}

#[test]
fn update_alias_hides_table_name() {
    assert_snapshot!(check("
create table t(a int);
update t as x set a = x.a + t.a;
"), @"
    error: table `t` is not in the `from` clause
      ╭▸ 
    3 │ update t as x set a = x.a + t.a;
      │                             ━
      ╰╴
    help: reference the table alias instead
      ╭╴
    3 - update t as x set a = x.a + t.a;
    3 + update t as x set a = x.a + x.a;
      ╰╴
    ");
}

#[test]
fn update_set_target_is_not_qualified_by_from() {
    assert_snapshot!(check("
create table t(a int);
create table u(c int);
update t set c = 1 from u;
"), @"
    error: cannot find column `t.c`
      ╭▸ 
    4 │ update t set c = 1 from u;
      │              ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    4 - update t set c = 1 from u;
    4 + update t set a = 1 from u;
      ╰╴
    ");
}

#[test]
fn update_target_is_not_a_cte() {
    assert_snapshot!(check("
with t as (select 1 a)
update t set a = 1;
"), @"
    error: cannot find relation `t`
      ╭▸ 
    3 │ update t set a = 1;
      ╰╴       ━
    ");
}

#[test]
fn update_in_cte() {
    assert_snapshot!(check("
create table t(a int);
with i as (update t set a = 1 returning a)
select a, b from i;
"), @"
    error: cannot find column `b`
      ╭▸ 
    4 │ select a, b from i;
      │           ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    4 - select a, b from i;
    4 + select a, a from i;
      ╰╴
    ");
}

#[test]
fn update_returning_old_new() {
    assert_snapshot!(check("
create table t(a int);
update t set a = 1 returning old.a, new.a, new.z;
"), @"
    error: cannot find column `new.z`
      ╭▸ 
    3 │ update t set a = 1 returning old.a, new.a, new.z;
      │                                                ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    3 - update t set a = 1 returning old.a, new.a, new.z;
    3 + update t set a = 1 returning old.a, new.a, new.a;
      ╰╴
    ");
}

#[test]
fn update_for_portion_of() {
    assert_snapshot!(check("
create table t(id int, valid_at daterange, b int);
update t for portion of valid_at from '2020-01-01' to '2021-01-01' set b = 1;
update t for portion of nope from '2020-01-01' to nope2 set b = 1;
update t for portion of valid_at (daterange('2020-01-01', nope3)) set b = 1;
"), @"
    error: cannot find column `t.nope`
      ╭▸ 
    4 │ update t for portion of nope from '2020-01-01' to nope2 set b = 1;
      ╰╴                        ━━━━
    error: cannot find column `nope2`
      ╭▸ 
    4 │ update t for portion of nope from '2020-01-01' to nope2 set b = 1;
      ╰╴                                                  ━━━━━
    error: cannot find column `nope3`
      ╭▸ 
    5 │ update t for portion of valid_at (daterange('2020-01-01', nope3)) set b = 1;
      ╰╴                                                          ━━━━━
    ");
}

#[test]
fn update_set_qualified_target() {
    assert_snapshot!(check("
create type pair as (x int, y int);
create table t(a int unique);
create table u(u pair);
update t set t.a = 1;
update t as x set x.a = 1, t.a = 2;
update u set u.x = 1;
insert into t values (1) on conflict (a) do update set t.a = 2;
"), @"
    error: cannot find column `t.t`
      ╭▸ 
    5 │ update t set t.a = 1;
      │              ━━
      ╰╴
    help: `set` target columns cannot be qualified with the relation name
      ╭╴
    5 - update t set t.a = 1;
    5 + update t set a = 1;
      ╰╴
    error: cannot find column `t.x`
      ╭▸ 
    6 │ update t as x set x.a = 1, t.a = 2;
      │                   ━━
      ╰╴
    help: `set` target columns cannot be qualified with the relation name
      ╭╴
    6 - update t as x set x.a = 1, t.a = 2;
    6 + update t as x set a = 1, t.a = 2;
      ╰╴
    error: cannot find column `t.t`
      ╭▸ 
    6 │ update t as x set x.a = 1, t.a = 2;
      │                            ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    6 - update t as x set x.a = 1, t.a = 2;
    6 + update t as x set x.a = 1, a.a = 2;
      ╰╴
    error: cannot find column `t.t`
      ╭▸ 
    8 │ insert into t values (1) on conflict (a) do update set t.a = 2;
      │                                                        ━━
      ╰╴
    help: `set` target columns cannot be qualified with the relation name
      ╭╴
    8 - insert into t values (1) on conflict (a) do update set t.a = 2;
    8 + insert into t values (1) on conflict (a) do update set a = 2;
      ╰╴
    ");
}

#[test]
fn update_set_composite_field_missing() {
    assert_snapshot!(check("
create type pair as (x int, y int);
create table t (p pair, q unknown_t, a int[]);
update t set p.x = 1, p.z = 2, q.z = 3, a[1].z = 4;
"), @"
    error: cannot find type `unknown_t`
      ╭▸ 
    3 │ create table t (p pair, q unknown_t, a int[]);
      │                           ━━━━━━━━━
      ╰╴
    help: a type with a similar name exists
      ╭╴
    3 - create table t (p pair, q unknown_t, a int[]);
    3 + create table t (p pair, q unknown, a int[]);
      ╰╴
    error: cannot find column `z`
      ╭▸ 
    4 │ update t set p.x = 1, p.z = 2, q.z = 3, a[1].z = 4;
      ╰╴                        ━
    error: cannot assign to field `z` of column `a` because its type `int4` is not a composite type
      ╭▸ 
    4 │ update t set p.x = 1, p.z = 2, q.z = 3, a[1].z = 4;
      ╰╴                                            ━━
    ");
}

#[test]
fn update_set_array_field_missing() {
    assert_snapshot!(check("
create type pair as (x int, y int);
create table t (a pair[]);
update t set a[1].x = 1, a[1].z = 2, a[1:2].x = 3, a[1][1:2].y = 4, a.x = 5;
"), @"
    error: cannot find column `z`
      ╭▸ 
    4 │ update t set a[1].x = 1, a[1].z = 2, a[1:2].x = 3, a[1][1:2].y = 4, a.x = 5;
      ╰╴                              ━
    error: cannot find column `x`
      ╭▸ 
    4 │ update t set a[1].x = 1, a[1].z = 2, a[1:2].x = 3, a[1][1:2].y = 4, a.x = 5;
      ╰╴                                            ━
    error: cannot find column `y`
      ╭▸ 
    4 │ update t set a[1].x = 1, a[1].z = 2, a[1:2].x = 3, a[1][1:2].y = 4, a.x = 5;
      ╰╴                                                             ━
    error: cannot find column `x`
      ╭▸ 
    4 │ update t set a[1].x = 1, a[1].z = 2, a[1:2].x = 3, a[1][1:2].y = 4, a.x = 5;
      ╰╴                                                                      ━
    ");
}

#[test]
fn duplicate_assignment() {
    assert_snapshot!(check("
create table t (a int[], b int unique);
update t set b = 1, b = 2;
update t set (a, b) = (null, 1), b = 2;
update t set a[1] = 1, a[2] = 2;
insert into t values ('{1}', 2) on conflict (b) do update set b = 1, b = 2;
"), @"
    error: column `b` assigned more than once
      ╭▸ 
    3 │ update t set b = 1, b = 2;
      ╰╴                    ━
    error: column `b` assigned more than once
      ╭▸ 
    4 │ update t set (a, b) = (null, 1), b = 2;
      ╰╴                                 ━
    error: column `b` assigned more than once
      ╭▸ 
    6 │ insert into t values ('{1}', 2) on conflict (b) do update set b = 1, b = 2;
      ╰╴                                                                     ━
    ");
}

#[test]
fn duplicate_from_source() {
    assert_snapshot!(check("
create table t (a int, b int);
update t set a = 1 from t;
update t x set a = 1 from t;
"), @"
    error: table `t` specified more than once
      ╭▸ 
    3 │ update t set a = 1 from t;
      ╰╴                        ━
    ");
}

#[test]
fn row_star_in_multi_column_set() {
    assert_snapshot!(check("
create table t (
  a int,
  b int,
  c int,
  unique (a, b)
);
create table u (
  a text,
  b text,
  c text
);
insert into t
values (1, 2, 3)
on conflict (a, b) do update set (a, b, c) = row(excluded.*);
update t set (a, b, c) = row(u.*) from u;
update t set (b, c, a) = row(1, t.*);
"), @"
    error: mismatched types for column `a`
       ╭▸ 
    16 │ update t set (a, b, c) = row(u.*) from u;
       │                              ━━━
       │
       ╰ note: expected `int4`, found `text`
    help: cast the expression to the column's type
       ╭╴
    16 │ update t set (a, b, c) = row(u.*::int4) from u;
       ╰╴                                ++++++
    error: mismatched types for column `b`
       ╭▸ 
    16 │ update t set (a, b, c) = row(u.*) from u;
       │                              ━━━
       │
       ╰ note: expected `int4`, found `text`
    help: cast the expression to the column's type
       ╭╴
    16 │ update t set (a, b, c) = row(u.*::int4) from u;
       ╰╴                                ++++++
    error: mismatched types for column `c`
       ╭▸ 
    16 │ update t set (a, b, c) = row(u.*) from u;
       │                              ━━━
       │
       ╰ note: expected `int4`, found `text`
    help: cast the expression to the column's type
       ╭╴
    16 │ update t set (a, b, c) = row(u.*::int4) from u;
       ╰╴                                ++++++
    error: row has 4 entries but 3 were expected
       ╭▸ 
    17 │ update t set (b, c, a) = row(1, t.*);
       ╰╴                         ━━━━━━━━━━━
    ");
}

#[test]
fn multi_column_set_count() {
    assert_snapshot!(check("
create table t (
  a int,
  b int,
  c int
);

update t set (a, b) = row(1, 2, 3);
update t set (a, b, c) = row(1, 2);
update t set (a, b) = (select 1);
update t set (a, b) = (select 1, 2, 3);
update t set (a, b) = (1, 2, 3);
"), @"
    error: row has 3 entries but 2 were expected
      ╭▸ 
    8 │ update t set (a, b) = row(1, 2, 3);
      ╰╴                      ━━━━━━━━━━━━
    error: row has 2 entries but 3 were expected
      ╭▸ 
    9 │ update t set (a, b, c) = row(1, 2);
      ╰╴                         ━━━━━━━━━
    error: subquery has 1 column but 2 were expected
       ╭▸ 
    10 │ update t set (a, b) = (select 1);
       ╰╴                      ━━━━━━━━━━
    error: subquery has 3 columns but 2 were expected
       ╭▸ 
    11 │ update t set (a, b) = (select 1, 2, 3);
       ╰╴                      ━━━━━━━━━━━━━━━━
    error: row has 3 entries but 2 were expected
       ╭▸ 
    12 │ update t set (a, b) = (1, 2, 3);
       ╰╴                      ━━━━━━━━━
    ");
}

#[test]
fn set_multiple_columns_from_subquery_type_mismatch() {
    assert_snapshot!(check("
create table t (
  a int,
  b text,
  c bool
);

update t set (a, b) = (select 1, true);
update t set (a, b) = (select '1', 'x');
update t set (a, c) = (select now(), 1);

update t set (a, b) = (select 1.5, 1);
update t set (a, b) = (select 1, 'x' union all select 2, 'y');
"), @"
    error: mismatched types for column `a`
      ╭▸ 
    9 │ update t set (a, b) = (select '1', 'x');
      │                               ━━━
      │
      ╰ note: expected `int4`, found `text`
    help: cast the expression to the column's type
      ╭╴
    9 │ update t set (a, b) = (select '1'::int4, 'x');
      ╰╴                                 ++++++
    error: mismatched types for column `a`
       ╭▸ 
    10 │ update t set (a, c) = (select now(), 1);
       │                               ━━━━━
       │
       ╰ note: expected `int4`, found `timestamptz`
    error: mismatched types for column `c`
       ╭▸ 
    10 │ update t set (a, c) = (select now(), 1);
       │                                      ━
       │
       ╰ note: expected `bool`, found `int4`
    help: cast the expression to the column's type
       ╭╴
    10 │ update t set (a, c) = (select now(), 1::bool);
       ╰╴                                      ++++++
    ");
}

#[test]
fn star_assignment_target() {
    assert_snapshot!(check("
create type c as (
  x int
);
create table t (a c);
update t set a.* = row(1);
"), @"
    error: row expansion with `.*` is not allowed here
      ╭▸ 
    6 │ update t set a.* = row(1);
      ╰╴              ━━
    ");
}

#[test]
fn multi_column_set_source() {
    assert_snapshot!(check("
create table t (a int primary key, b int, c int);

update t set (b, c) = (1);
update t set (b) = (1);
insert into t values (1, 1, 1) on conflict (a) do update set (b, c) = (1);

update t set (b) = row(1);
update t set (b, c) = (1, 2);
update t set (b, c) = (select 1, 2);
"), @"
    error: source for a multiple-column assignment must be a subquery or `row(...)`
      ╭▸ 
    4 │ update t set (b, c) = (1);
      │                       ━━━
      │
      ╰ help: write the value as `row(...)`
    error: source for a multiple-column assignment must be a subquery or `row(...)`
      ╭▸ 
    5 │ update t set (b) = (1);
      │                    ━━━
      │
      ╰ help: write the value as `row(...)`
    error: source for a multiple-column assignment must be a subquery or `row(...)`
      ╭▸ 
    6 │ insert into t values (1, 1, 1) on conflict (a) do update set (b, c) = (1);
      │                                                                       ━━━
      │
      ╰ help: write the value as `row(...)`
    ");
}

#[test]
fn returning_alias_collisions() {
    assert_snapshot!(check("
create table t (a int);

insert into t values (1) returning with (old as x, new as x) x.a;
update t set a = 1 returning with (old as t) t.a;
delete from t as u returning with (new as u) u.a;

update t set a = 1 returning with (old as o, new as n) o.a, n.a;
"), @"
    error: table `x` specified more than once
      ╭▸ 
    4 │ insert into t values (1) returning with (old as x, new as x) x.a;
      ╰╴                                                          ━
    error: table `t` specified more than once
      ╭▸ 
    5 │ update t set a = 1 returning with (old as t) t.a;
      ╰╴                                          ━
    error: table `u` specified more than once
      ╭▸ 
    6 │ delete from t as u returning with (new as u) u.a;
      ╰╴                                          ━
    ");
}

#[test]
fn subscript_and_field_assignment_types() {
    assert_snapshot!(check("
create table t (a int[]);
update t set a[1] = 'x'::text;
update t set a[1] = true;
update t set a[1] = 'x';
update t set a[1:2] = array[1, 2];
update t set a[1] = 1;

create type c as (x int);
create table u (c c);
update u set c.x = '1'::text;
update u set c.x = point(1, 1);
update u set c.x = 1;
"), @"
    error: mismatched types for column `a`
      ╭▸ 
    3 │ update t set a[1] = 'x'::text;
      │                     ━━━━━━━━━
      │
      ╰ note: expected `int4`, found `text`
    help: cast the expression to the column's type
      ╭╴
    3 │ update t set a[1] = 'x'::text::int4;
      ╰╴                             ++++++
    error: mismatched types for column `a`
      ╭▸ 
    4 │ update t set a[1] = true;
      │                     ━━━━
      │
      ╰ note: expected `int4`, found `bool`
    help: cast the expression to the column's type
      ╭╴
    4 │ update t set a[1] = true::int4;
      ╰╴                        ++++++
    error: invalid input value `x` for type `int4`
      ╭▸ 
    5 │ update t set a[1] = 'x';
      ╰╴                    ━━━
    error: mismatched types for column `c`
       ╭▸ 
    11 │ update u set c.x = '1'::text;
       │                    ━━━━━━━━━
       │
       ╰ note: expected `int4`, found `text`
    help: cast the expression to the column's type
       ╭╴
    11 │ update u set c.x = '1'::text::int4;
       ╰╴                            ++++++
    error: mismatched types for column `c`
       ╭▸ 
    12 │ update u set c.x = point(1, 1);
       │                    ━━━━━━━━━━━
       │
       ╰ note: expected `int4`, found `point`
    ");
}

#[test]
fn field_assignment_on_non_composite_column() {
    assert_snapshot!(check("
create table t (a int);
update t set a.x = 1;
insert into t (a.b) values (1);
"), @"
    error: cannot assign to field `x` of column `a` because its type `int4` is not a composite type
      ╭▸ 
    3 │ update t set a.x = 1;
      ╰╴              ━━
    error: cannot assign to field `b` of column `a` because its type `int4` is not a composite type
      ╭▸ 
    4 │ insert into t (a.b) values (1);
      ╰╴                ━━
    ");
}
