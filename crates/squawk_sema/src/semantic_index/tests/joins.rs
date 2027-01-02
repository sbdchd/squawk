use insta::assert_snapshot;

use super::check;

#[test]
fn using_merges_columns() {
    assert_snapshot!(check("
with a as (select 1 id), b as (select 2 id)
select id from a join b using (id);
"), @"no diagnostics");
}

#[test]
fn lateral_sources() {
    assert_snapshot!(check("
create table a (x int);
create table b (y int);
select * from a, generate_series(1, x) g;
select * from generate_series(1, x) g, a;
select * from a, rows from (generate_series(1, x)) g;
select * from rows from (generate_series(1, x)) g, a;
select * from a, lateral (select x, y) w, b;
select * from a, (select x) v;
select * from a left join lateral (select a.x) v on true;
select * from a join (b cross join lateral (select x, y) v) on true;
select * from (b cross join lateral (select x) v cross join a);
"), @"
    error: cannot find column `x`
      ╭▸ 
    5 │ select * from generate_series(1, x) g, a;
      ╰╴                                 ━
    error: cannot find column `x`
      ╭▸ 
    7 │ select * from rows from (generate_series(1, x)) g, a;
      ╰╴                                            ━
    error: cannot find column `y`
      ╭▸ 
    8 │ select * from a, lateral (select x, y) w, b;
      │                                     ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    8 - select * from a, lateral (select x, y) w, b;
    8 + select * from a, lateral (select x, x) w, b;
      ╰╴
    error: cannot find column `x`
      ╭▸ 
    9 │ select * from a, (select x) v;
      │                          ━
      ╰╴
    help: to reference column `x` of table `a`, mark the subquery as `lateral`
      ╭╴
    9 │ select * from a, lateral (select x) v;
      ╰╴                 +++++++
    error: cannot find column `x`
       ╭▸ 
    12 │ select * from (b cross join lateral (select x) v cross join a);
       │                                             ━
       ╰╴
    help: a column with a similar name exists
       ╭╴
    12 - select * from (b cross join lateral (select x) v cross join a);
    12 + select * from (b cross join lateral (select y) v cross join a);
       ╰╴
    ");
}

#[test]
fn missing_lateral() {
    assert_snapshot!(check("
create table a (x int);
create table b (
  x int,
  y int
);
select * from a, (select a.x) v;
select * from a join (select x) v on true;
select * from a, (select 1 from (select x) w) v;
select * from a, (select (select x)) v;
select *
from a,
  (
    with c as (
      select x
    )
    select * from c
  ) v;
select * from a, (select * from b, (select y) w) v;
select * from a right join (select x) v on true;
select * from a full join (select a.x) v on true;
select * from a, b, (select x) v;
select * from (select x) v, a;
"), @"
    error: table `a` is not in the `from` clause
      ╭▸ 
    7 │ select * from a, (select a.x) v;
      │                          ━
      ╰╴
    help: to reference table `a`, mark the subquery as `lateral`
      ╭╴
    7 │ select * from a, lateral (select a.x) v;
      ╰╴                 +++++++
    error: cannot find column `x`
      ╭▸ 
    8 │ select * from a join (select x) v on true;
      │                              ━
      ╰╴
    help: to reference column `x` of table `a`, mark the subquery as `lateral`
      ╭╴
    8 │ select * from a join lateral (select x) v on true;
      ╰╴                     +++++++
    error: cannot find column `x`
      ╭▸ 
    9 │ select * from a, (select 1 from (select x) w) v;
      │                                         ━
      ╰╴
    help: to reference column `x` of table `a`, mark the subquery as `lateral`
      ╭╴
    9 │ select * from a, lateral (select 1 from (select x) w) v;
      ╰╴                 +++++++
    error: cannot find column `x`
       ╭▸ 
    10 │ select * from a, (select (select x)) v;
       │                                  ━
       ╰╴
    help: to reference column `x` of table `a`, mark the subquery as `lateral`
       ╭╴
    10 │ select * from a, lateral (select (select x)) v;
       ╰╴                 +++++++
    error: cannot find column `x`
       ╭▸ 
    15 │       select x
       │              ━
       ╰╴
    help: to reference column `x` of table `a`, mark the subquery as `lateral`
       ╭╴
    13 │   lateral (
       ╰╴  +++++++
    error: cannot find column `y`
       ╭▸ 
    19 │ select * from a, (select * from b, (select y) w) v;
       │                                            ━
       ╰╴
    help: to reference column `y` of table `b`, mark the subquery as `lateral`
       ╭╴
    19 │ select * from a, (select * from b, lateral (select y) w) v;
       ╰╴                                   +++++++
    error: cannot find column `x`
       ╭▸ 
    20 │ select * from a right join (select x) v on true;
       ╰╴                                   ━
    error: table `a` is not in the `from` clause
       ╭▸ 
    21 │ select * from a full join (select a.x) v on true;
       ╰╴                                  ━
    error: cannot find column `x`
       ╭▸ 
    22 │ select * from a, b, (select x) v;
       ╰╴                            ━
    error: cannot find column `x`
       ╭▸ 
    23 │ select * from (select x) v, a;
       ╰╴                      ━
    ");
}

#[test]
fn right_join_hides_lhs() {
    assert_snapshot!(check("
create table a (x int);
create table b (y int);
create table c (z int);
select * from a right join lateral (select x) v on true;
select * from a full join generate_series(1, x) g on true;
select * from a left join lateral (select x) v on true;
select * from c, a right join lateral (select z, a.x) v on true;
select * from a right join (b cross join lateral (select x, y) v) on true;
select * from a right join b on true cross join lateral (select x, y) v;
"), @"
    error: cannot find column `x`
      ╭▸ 
    5 │ select * from a right join lateral (select x) v on true;
      ╰╴                                           ━
    error: cannot find column `x`
      ╭▸ 
    6 │ select * from a full join generate_series(1, x) g on true;
      ╰╴                                             ━
    error: table `a` is not in the `from` clause
      ╭▸ 
    8 │ select * from c, a right join lateral (select z, a.x) v on true;
      ╰╴                                                 ━
    error: cannot find column `x`
      ╭▸ 
    9 │ select * from a right join (b cross join lateral (select x, y) v) on true;
      │                                                          ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    9 - select * from a right join (b cross join lateral (select x, y) v) on true;
    9 + select * from a right join (b cross join lateral (select y, y) v) on true;
      ╰╴
    ");
}

#[test]
fn join_condition_scope() {
    assert_snapshot!(check("
create table a (x int);
create table b (y int);
create table c (z int);
select * from a join b on x = y;
select * from a, b join c on x = z;
select * from b join c on x = z, a;
select * from a join (b join c on a.x = y) on true;
select * from a join (b join c on y = z) on x = z;
select * from a join b on exists (select 1 from c where z = x and y = 1);
select * from a join b using (nope);
select * from c, a join b using (z);
select (select 1 from b join c on x = y) from a;
"), @"
    error: cannot find column `x`
      ╭▸ 
    6 │ select * from a, b join c on x = z;
      │                              ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    6 - select * from a, b join c on x = z;
    6 + select * from a, b join c on y = z;
      ╰╴
    error: cannot find column `x`
      ╭▸ 
    7 │ select * from b join c on x = z, a;
      │                           ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    7 - select * from b join c on x = z, a;
    7 + select * from b join c on y = z, a;
      ╰╴
    error: table `a` is not in the `from` clause
      ╭▸ 
    8 │ select * from a join (b join c on a.x = y) on true;
      ╰╴                                  ━
    error: cannot find column `nope`
       ╭▸ 
    11 │ select * from a join b using (nope);
       ╰╴                              ━━━━
    error: cannot find column `z`
       ╭▸ 
    12 │ select * from c, a join b using (z);
       ╰╴                                 ━
    ");
}

#[test]
fn join_alias() {
    assert_snapshot!(check("
create table a (x int, y int);
create table b (x int, z int);
select j.x, j.y, j.z, j.w from (a join b using (x)) as j;
select a.x, b.z from (a join b using (x)) as j;
select j.x, j.y, j.z from (a natural join b) as j;
select j.p, j.q, j.r, j.x from (a join b using (x)) as j(p, q);
select x, y, z from (a join b using (x)) as j;
"), @"
    error: cannot find column `j.w`
      ╭▸ 
    4 │ select j.x, j.y, j.z, j.w from (a join b using (x)) as j;
      │                         ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    4 - select j.x, j.y, j.z, j.w from (a join b using (x)) as j;
    4 + select j.x, j.y, j.z, j.x from (a join b using (x)) as j;
      ╰╴
    error: table `a` is not in the `from` clause
      ╭▸ 
    5 │ select a.x, b.z from (a join b using (x)) as j;
      ╰╴       ━
    error: table `b` is not in the `from` clause
      ╭▸ 
    5 │ select a.x, b.z from (a join b using (x)) as j;
      ╰╴            ━
    error: cannot find column `j.r`
      ╭▸ 
    7 │ select j.p, j.q, j.r, j.x from (a join b using (x)) as j(p, q);
      │                    ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    7 - select j.p, j.q, j.r, j.x from (a join b using (x)) as j(p, q);
    7 + select j.p, j.q, j.p, j.x from (a join b using (x)) as j(p, q);
      ╰╴
    error: cannot find column `j.x`
      ╭▸ 
    7 │ select j.p, j.q, j.r, j.x from (a join b using (x)) as j(p, q);
      │                         ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    7 - select j.p, j.q, j.r, j.x from (a join b using (x)) as j(p, q);
    7 + select j.p, j.q, j.r, j.p from (a join b using (x)) as j(p, q);
      ╰╴
    ");
}

#[test]
fn join_using_alias() {
    assert_snapshot!(check("
create table a (x int, y int);
create table b (x int, z int);
create table c (w int);
select k.x, k.y from a join b using (x) as k;
select a.y, b.z, x from a join b using (x) as k;
select * from a join b using (x) as k, generate_series(1, k.x) g;
select * from a join b using (x) as k, (select k.x) v;
select * from a join b using (x) as k, c join a as d on k.x = w;
create view v (p, q, r, s) as select * from a join b using (x) as k;
select x from v;
create view u as select k.* from a join b using (x) as k;
select y from u;
"), @"
    error: cannot find column `k.y`
      ╭▸ 
    5 │ select k.x, k.y from a join b using (x) as k;
      │               ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    5 - select k.x, k.y from a join b using (x) as k;
    5 + select k.x, k.x from a join b using (x) as k;
      ╰╴
    error: table `k` is not in the `from` clause
      ╭▸ 
    8 │ select * from a join b using (x) as k, (select k.x) v;
      │                                                ━
      ╰╴
    help: to reference table `k`, mark the subquery as `lateral`
      ╭╴
    8 │ select * from a join b using (x) as k, lateral (select k.x) v;
      ╰╴                                       +++++++
    error: table `k` is not in the `from` clause
      ╭▸ 
    9 │ select * from a join b using (x) as k, c join a as d on k.x = w;
      ╰╴                                                        ━
    error: view `v` has 3 columns but 4 column names were specified
       ╭▸ 
    10 │ create view v (p, q, r, s) as select * from a join b using (x) as k;
       ╰╴                        ━
    error: cannot find column `x`
       ╭▸ 
    11 │ select x from v;
       │        ━
       ╰╴
    help: a column with a similar name exists
       ╭╴
    11 - select x from v;
    11 + select p from v;
       ╰╴
    error: cannot find column `y`
       ╭▸ 
    13 │ select y from u;
       │        ━
       ╰╴
    help: a column with a similar name exists
       ╭╴
    13 - select y from u;
    13 + select x from u;
       ╰╴
    ");
}

#[test]
fn merged_columns() {
    assert_snapshot!(check("
create table a (x int, y int);
create table b (x int, z int);
create table c (x int);
select x from a join b using (x);
select x from a join b using (x), c;
select x from a natural join b;
select x from a natural join b, c;
select x, y, z from a natural join b;
select x from a join b using (x) join c using (x);
select x from a join b on true;
"), @"
    error: column `x` is ambiguous
      ╭▸ 
    6 │ select x from a join b using (x), c;
      │        ━
      │
      ├ note: `x` could refer to `a.x`
      ├ note: `x` could also refer to `b.x`
      ╰ note: `x` could also refer to `c.x`
    error: column `x` is ambiguous
      ╭▸ 
    8 │ select x from a natural join b, c;
      │        ━
      │
      ├ note: `x` could refer to `a.x`
      ├ note: `x` could also refer to `b.x`
      ╰ note: `x` could also refer to `c.x`
    error: column `x` is ambiguous
       ╭▸ 
    11 │ select x from a join b on true;
       │        ━
       │
       ├ note: `x` could refer to `a.x`
       ╰ note: `x` could also refer to `b.x`
    ");
}

#[test]
fn right_join_lateral_hidden_source_blocks_outer_column() {
    assert_snapshot!(check("
create table t (a int);
create table o (a int);
select * from o where exists (
  select 1 from t right join lateral (select a) s on true
);
"), @"
    error: cannot find column `a`
      ╭▸ 
    5 │   select 1 from t right join lateral (select a) s on true
      ╰╴                                             ━
    ");
}

#[test]
fn join_alias_hides_inner_sources() {
    assert_snapshot!(check("
create table a (x int, k int);
create table c (y int, k int);
create table d (z int, k int);
create table e (w int, k int);
select * from (c join d on true) as i, c;
select * from a natural join (c join d using (k)) as i;
select k from a join (c join d using (k)) as i using (k);
select * from a full join (c join d using (k)) as i using (k);
select * from (c join d on true) as i for update of c;
select *
from ((c join d on true) as x join e on true) as y,
lateral (select y.w, x.y) s;
select * from (c join d on true) as i join e on c.y = e.w;
"), @"
    error: table `x` is not in the `from` clause
       ╭▸ 
    13 │ lateral (select y.w, x.y) s;
       ╰╴                     ━
    error: table `c` is not in the `from` clause
       ╭▸ 
    14 │ select * from (c join d on true) as i join e on c.y = e.w;
       ╰╴                                                ━
    ");
}

#[test]
fn cross_join_then_join_on_sees_left() {
    assert_snapshot!(check("
create table t (a int);
select * from t x cross join t y join t on x.a = t.a;
select * from t x natural join t y join t on x.a = t.a;
"), @"no diagnostics");
}

#[test]
fn join_alias_hides_inner_aliases() {
    assert_snapshot!(check("
create table t (a int);
create table u (b int);
select * from t x join (u x cross join u y) j on a = 1;
select * from t x join (u x cross join u x) j on true;
select * from t x join (u x cross join u y) on true;
"), @"
    error: table `x` specified more than once
      ╭▸ 
    5 │ select * from t x join (u x cross join u x) j on true;
      ╰╴                                         ━
    error: table `x` specified more than once
      ╭▸ 
    6 │ select * from t x join (u x cross join u y) on true;
      ╰╴                          ━
    ");
}

#[test]
fn join_using_missing_equality() {
    assert_snapshot!(check("
create table t (
  a int,
  j json,
  p point
);
create table u (
  a text,
  j json,
  p point
);
create table v (a bigint);

select * from t join u using (a);
select * from t join u using (j);
select * from t join u using (p);
select * from t natural join u;
select * from t join u on t.a = u.a;

select * from t join v using (a);
select * from t natural join v;
"), @"
    error: cannot find operator `int4 = text`
       ╭▸ 
    14 │ select * from t join u using (a);
       │                               ━
       │
       ╰ help: consider adding explicit type casts
    error: cannot find operator `json = json`
       ╭▸ 
    15 │ select * from t join u using (j);
       │                               ━
       │
       ╰ help: consider adding explicit type casts
    error: cannot find operator `point = point`
       ╭▸ 
    16 │ select * from t join u using (p);
       │                               ━
       │
       ╰ help: consider adding explicit type casts
    error: cannot find operator `int4 = text`
       ╭▸ 
    17 │ select * from t natural join u;
       │                 ━━━━━━━
       │
       ╰ help: consider adding explicit type casts
    error: cannot find operator `json = json`
       ╭▸ 
    17 │ select * from t natural join u;
       │                 ━━━━━━━
       │
       ╰ help: consider adding explicit type casts
    error: cannot find operator `point = point`
       ╭▸ 
    17 │ select * from t natural join u;
       │                 ━━━━━━━
       │
       ╰ help: consider adding explicit type casts
    error: cannot find operator `int4 = text`
       ╭▸ 
    18 │ select * from t join u on t.a = u.a;
       │                               ━
       │
       ╰ help: consider adding explicit type casts
    ");
}

#[test]
fn join_using_common_type() {
    assert_snapshot!(check(r#"
create table t (
  a text,
  b int,
  c varchar(3)
);
create table u (
  a "char",
  b bigint,
  c text
);

select * from t join u using (a);
select * from t natural join u;

select * from t join u using (b, c);
"#), @"
    error: mismatched types in `using`
       ╭▸ 
    13 │ select * from t join u using (a);
       │                               ━
       │
       ╰ note: expected `text`, found `char`
    error: mismatched types in `using`
       ╭▸ 
    14 │ select * from t natural join u;
       │                 ━━━━━━━
       │
       ╰ note: expected `text`, found `char`
    ");
}

#[test]
fn full_join_condition() {
    assert_snapshot!(check("
create table t (
  a int,
  b text
);

select * from t full join t u on t.a < u.a;

select * from t full join t u on t.a = 1;

select * from t full join t u on t.a = u.a or t.b = u.b;

select * from t full join t u on t.a = u.a and t.b < u.b;

select * from t full join t u on true;

select * from t full join t u on (t.a + 1 = u.a);

select * from t full join t u on t.a = t.a;

select * from t full join t u on t.a = u.a + t.a;

select * from t full join t u on u.a = t.a and t.a = t.a;

select * from (t full join t u on t.a = u.a) full join t v on t.a + u.a = v.a;
"), @"
    error: `full join` condition cannot be implemented
      ╭▸ 
    7 │ select * from t full join t u on t.a < u.a;
      │                                  ━━━━━━━━━
      │
      ╰ help: join on an `=` between the two sides that can be hashed or merged, like `on t.a = u.a`
    error: `full join` condition cannot be implemented
      ╭▸ 
    9 │ select * from t full join t u on t.a = 1;
      │                                  ━━━━━━━
      │
      ╰ help: join on an `=` between the two sides that can be hashed or merged, like `on t.a = u.a`
    error: `full join` condition cannot be implemented
       ╭▸ 
    11 │ select * from t full join t u on t.a = u.a or t.b = u.b;
       │                                  ━━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ help: join on an `=` between the two sides that can be hashed or merged, like `on t.a = u.a`
    error: `full join` condition cannot be implemented
       ╭▸ 
    19 │ select * from t full join t u on t.a = t.a;
       │                                  ━━━━━━━━━
       │
       ╰ help: join on an `=` between the two sides that can be hashed or merged, like `on t.a = u.a`
    error: `full join` condition cannot be implemented
       ╭▸ 
    21 │ select * from t full join t u on t.a = u.a + t.a;
       │                                  ━━━━━━━━━━━━━━━
       │
       ╰ help: join on an `=` between the two sides that can be hashed or merged, like `on t.a = u.a`
    ");
}

#[test]
fn duplicate_using_column() {
    assert_snapshot!(check("
create table t (a int, b int);
create table u (a int, b int);

select * from t join u using (a, a);

select * from t join u using (a, b);
"), @"
    error: column `a` appears more than once in `using`
      ╭▸ 
    5 │ select * from t join u using (a, a);
      ╰╴                                 ━
    ");
}

#[test]
fn join_using_alias_repeats_table_name() {
    assert_snapshot!(check("
create table t (a int);
create table u (a int);

select * from t join u using (a) as t;
select * from t, t x join u using (a) as t;

select * from t join u using (a) as j;
"), @"
    error: table `t` specified more than once
      ╭▸ 
    5 │ select * from t join u using (a) as t;
      ╰╴                                    ━
    error: table `t` specified more than once
      ╭▸ 
    6 │ select * from t, t x join u using (a) as t;
      ╰╴                                         ━
    ");
}

#[test]
fn using_column_missing_on_one_side() {
    assert_snapshot!(check("
create table t (a int);
create table u (b int, c int);
select * from t join u using (a);
select * from t join u using (c);
select * from t join u using (z);
"), @"
    error: column `a` in `using` does not exist in the right side of the join
      ╭▸ 
    4 │ select * from t join u using (a);
      ╰╴                              ━
    error: column `c` in `using` does not exist in the left side of the join
      ╭▸ 
    5 │ select * from t join u using (c);
      ╰╴                              ━
    error: cannot find column `z`
      ╭▸ 
    6 │ select * from t join u using (z);
      ╰╴                              ━
    ");
}

#[test]
fn using_column_ambiguous_on_one_side() {
    assert_snapshot!(check("
create table t (a int);
create table u (a int);
create table v (a int);
select * from (t cross join u) join v using (a);
select * from t join (select 1 a, 2 a) s using (a);
"), @"
    error: column `a` in `using` appears more than once in the left side of the join
      ╭▸ 
    5 │ select * from (t cross join u) join v using (a);
      ╰╴                                             ━
    error: column `a` in `using` appears more than once in the right side of the join
      ╭▸ 
    6 │ select * from t join (select 1 a, 2 a) s using (a);
      ╰╴                                                ━
    ");
}
