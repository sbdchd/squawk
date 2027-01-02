use insta::assert_snapshot;

use super::check;

#[test]
fn set_returning_in_window_definition() {
    assert_snapshot!(check("
create table t (a int);
select sum(a) over (partition by generate_series(1, 2)) from t;
select sum(a) over (order by generate_series(1, 2)) from t;
select sum(a) over w from t window w as (order by generate_series(1, 2));
"), @"
    error: set-returning functions are not allowed in window definitions
      ╭▸ 
    3 │ select sum(a) over (partition by generate_series(1, 2)) from t;
      ╰╴                                 ━━━━━━━━━━━━━━━━━━━━━
    error: set-returning functions are not allowed in window definitions
      ╭▸ 
    4 │ select sum(a) over (order by generate_series(1, 2)) from t;
      ╰╴                             ━━━━━━━━━━━━━━━━━━━━━
    error: set-returning functions are not allowed in window definitions
      ╭▸ 
    5 │ select sum(a) over w from t window w as (order by generate_series(1, 2));
      ╰╴                                                  ━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn filter_on_window_function() {
    assert_snapshot!(check("
select row_number() filter (where true) over () from generate_series(1, 2) g;
select sum(g) filter (where true) over () from generate_series(1, 2) g;
"), @"
    error: cannot use `filter` with `row_number` because it is not an aggregate function
      ╭▸ 
    2 │ select row_number() filter (where true) over () from generate_series(1, 2) g;
      ╰╴                    ━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn window_clause() {
    assert_snapshot!(check("
create table t(a int, b int);
select count(*) over w from t window w as (partition by a order by b);
select count(*) over nope from t window w as ();
select count(*) over (nope2 order by a) from t;
select count(*) over w2 from t window w2 as (w2), w3 as (nope3);
select count(*) over w from t window w as (partition by nope4);
select (select count(*) over w from t) from t window w as ();
select count(*) over w from t window w as () order by sum(a) over w;
select * from (select count(*) over w from t window w as ()) s;
select * from t where false union select count(*) over w, 1 from t window w as ();
"), @"
    error: cannot find window `nope`
      ╭▸ 
    4 │ select count(*) over nope from t window w as ();
      ╰╴                     ━━━━
    error: cannot find window `nope2`
      ╭▸ 
    5 │ select count(*) over (nope2 order by a) from t;
      ╰╴                      ━━━━━
    error: cannot find window `w2`
      ╭▸ 
    6 │ select count(*) over w2 from t window w2 as (w2), w3 as (nope3);
      ╰╴                                             ━━
    error: cannot find window `nope3`
      ╭▸ 
    6 │ select count(*) over w2 from t window w2 as (w2), w3 as (nope3);
      ╰╴                                                         ━━━━━
    error: cannot find column `nope4`
      ╭▸ 
    7 │ select count(*) over w from t window w as (partition by nope4);
      ╰╴                                                        ━━━━━
    error: cannot find window `w`
      ╭▸ 
    8 │ select (select count(*) over w from t) from t window w as ();
      ╰╴                             ━
    ");
}

#[test]
fn similar_window() {
    assert_snapshot!(check("
create table t (a int, b int);
select count(*) over by_dpt from t window by_dept as (partition by a);
select count(*) over w from t window w as (by_dpt), by_dept as ();
"), @"
    error: cannot find window `by_dpt`
      ╭▸ 
    3 │ select count(*) over by_dpt from t window by_dept as (partition by a);
      │                      ━━━━━━
      ╰╴
    help: a window with a similar name exists
      ╭╴
    3 │ select count(*) over by_dept from t window by_dept as (partition by a);
      ╰╴                         +
    error: cannot find window `by_dpt`
      ╭▸ 
    4 │ select count(*) over w from t window w as (by_dpt), by_dept as ();
      ╰╴                                           ━━━━━━
    ");
}

#[test]
fn duplicate_window() {
    assert_snapshot!(check("
select 1 window w as (), w as ();
select 1 window w as (), x as (w);
"), @"
    error: window `w` defined more than once
      ╭▸ 
    2 │ select 1 window w as (), w as ();
      ╰╴                         ━
    ");
}

#[test]
fn window_function_not_allowed() {
    assert_snapshot!(check("
create table t (a int);
select 1 from t where row_number() over () > 1;
select 1 from t join t u on row_number() over () > 1;
select 1 from t group by row_number() over ();
select 1 from t having row_number() over () > 1;
select count(*) filter (where row_number() over () > 1) from t;
select row_number() over (order by row_number() over ()) from t;
select 1 from t limit row_number() over ();
values (row_number() over ());
update t set a = row_number() over ();
update t set a = 1 returning row_number() over ();
select * from t, generate_series(1, row_number() over ());
create table c (a int check (row_number() over () > 1));
select lag(lag(a) over ()) over () from t;
select row_number() over () + 1 from t;
select row_number() over () from t order by row_number() over ();
select 1 from t where exists (select row_number() over () from t u);
insert into t (a[row_number() over ()]) values (1);
prepare pp(bigint) as select $1;
execute pp(row_number() over ());
"), @"
    error: window functions are not allowed in `where`
      ╭▸ 
    3 │ select 1 from t where row_number() over () > 1;
      ╰╴                      ━━━━━━━━━━━━━━━━━━━━
    error: window functions are not allowed in `join` conditions
      ╭▸ 
    4 │ select 1 from t join t u on row_number() over () > 1;
      ╰╴                            ━━━━━━━━━━━━━━━━━━━━
    error: window functions are not allowed in `group by`
      ╭▸ 
    5 │ select 1 from t group by row_number() over ();
      ╰╴                         ━━━━━━━━━━━━━━━━━━━━
    error: window functions are not allowed in `having`
      ╭▸ 
    6 │ select 1 from t having row_number() over () > 1;
      ╰╴                       ━━━━━━━━━━━━━━━━━━━━
    error: window functions are not allowed in `filter`
      ╭▸ 
    7 │ select count(*) filter (where row_number() over () > 1) from t;
      ╰╴                              ━━━━━━━━━━━━━━━━━━━━
    error: window functions are not allowed in window definitions
      ╭▸ 
    8 │ select row_number() over (order by row_number() over ()) from t;
      ╰╴                                   ━━━━━━━━━━━━━━━━━━━━
    error: window functions are not allowed in `limit`
      ╭▸ 
    9 │ select 1 from t limit row_number() over ();
      ╰╴                      ━━━━━━━━━━━━━━━━━━━━
    error: window functions are not allowed in `values`
       ╭▸ 
    10 │ values (row_number() over ());
       ╰╴        ━━━━━━━━━━━━━━━━━━━━
    error: window functions are not allowed in `update`
       ╭▸ 
    11 │ update t set a = row_number() over ();
       ╰╴                 ━━━━━━━━━━━━━━━━━━━━
    error: window functions are not allowed in `returning`
       ╭▸ 
    12 │ update t set a = 1 returning row_number() over ();
       ╰╴                             ━━━━━━━━━━━━━━━━━━━━
    error: window functions are not allowed in functions in `from`
       ╭▸ 
    13 │ select * from t, generate_series(1, row_number() over ());
       ╰╴                                    ━━━━━━━━━━━━━━━━━━━━
    error: window functions are not allowed in check constraints
       ╭▸ 
    14 │ create table c (a int check (row_number() over () > 1));
       ╰╴                             ━━━━━━━━━━━━━━━━━━━━
    error: window functions cannot be nested
       ╭▸ 
    15 │ select lag(lag(a) over ()) over () from t;
       ╰╴           ━━━━━━━━━━━━━━
    error: window functions are not allowed in `insert`
       ╭▸ 
    19 │ insert into t (a[row_number() over ()]) values (1);
       ╰╴                 ━━━━━━━━━━━━━━━━━━━━
    error: window functions are not allowed in `execute` parameters
       ╭▸ 
    21 │ execute pp(row_number() over ());
       ╰╴           ━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn window_function_without_over() {
    assert_snapshot!(check("
create table t (a int);
select rank() from t;
select rank() over () from t;
select lag(a) from t;
create function w(int) returns int window language c as 'w';
select w(a) from t;
select w(a) over () from t;
select count(*) from t;
"), @"
    error: window function `rank` requires an `over` clause
      ╭▸ 
    3 │ select rank() from t;
      │        ━━━━━━
      ╰╴
    help: add an empty `over` clause to compute it over all rows
      ╭╴
    3 │ select rank() over () from t;
      ╰╴              +++++++
    error: window function `lag` requires an `over` clause
      ╭▸ 
    5 │ select lag(a) from t;
      │        ━━━━━━
      ╰╴
    help: add an empty `over` clause to compute it over all rows
      ╭╴
    5 │ select lag(a) over () from t;
      ╰╴              +++++++
    error: window function `w` requires an `over` clause
      ╭▸ 
    7 │ select w(a) from t;
      │        ━━━━
      ╰╴
    help: add an empty `over` clause to compute it over all rows
      ╭╴
    7 │ select w(a) over () from t;
      ╰╴            +++++++
    ");
}

#[test]
fn window_override() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
);
select count(*) over w2
from t
window w as (partition by a), w2 as (w partition by b);
select count(*) over w2 from t window w as (order by a), w2 as (w order by b);
select count(*) over w3
from t
window w as (partition by a), w2 as (w order by b), w3 as (w2 partition by a);
select count(*) over w2
from t
window w as (order by a rows unbounded preceding), w2 as (w);
select count(*) over (w)
from t
window w as (order by a rows unbounded preceding);
select count(*) over (w rows unbounded preceding)
from t
window w as (order by a rows unbounded preceding);
select count(*) over (w order by b)
from t
window w as (partition by a order by a);
select count(*) over (w partition by b) from t window w as ();
select count(*) over w from t window w as (order by a rows unbounded preceding);
select count(*) over (w order by b rows unbounded preceding)
from t
window w as (partition by a);
"), @"
    error: cannot override `partition by` clause of window `w`
      ╭▸ 
    8 │ window w as (partition by a), w2 as (w partition by b);
      │                                      ━
      ╰╴
    help: remove this `partition by` clause
      ╭╴
    8 - window w as (partition by a), w2 as (w partition by b);
    8 + window w as (partition by a), w2 as (w);
      ╰╴
    error: cannot override `order by` clause of window `w`
      ╭▸ 
    9 │ select count(*) over w2 from t window w as (order by a), w2 as (w order by b);
      │                                                                 ━
      ╰╴
    help: remove this `order by` clause
      ╭╴
    9 - select count(*) over w2 from t window w as (order by a), w2 as (w order by b);
    9 + select count(*) over w2 from t window w as (order by a), w2 as (w);
      ╰╴
    error: cannot override `partition by` clause of window `w2`
       ╭▸ 
    12 │ window w as (partition by a), w2 as (w order by b), w3 as (w2 partition by a);
       │                                                            ━━
       ╰╴
    help: remove this `partition by` clause
       ╭╴
    12 - window w as (partition by a), w2 as (w order by b), w3 as (w2 partition by a);
    12 + window w as (partition by a), w2 as (w order by b), w3 as (w2);
       ╰╴
    error: cannot copy window `w` because it has a frame clause
       ╭▸ 
    15 │ window w as (order by a rows unbounded preceding), w2 as (w);
       ╰╴                                                          ━
    error: cannot copy window `w` because it has a frame clause
       ╭▸ 
    16 │ select count(*) over (w)
       │                       ━
       ╰╴
    help: omit the parentheses in this `over` clause
       ╭╴
    16 - select count(*) over (w)
    16 + select count(*) over w
       ╰╴
    error: cannot copy window `w` because it has a frame clause
       ╭▸ 
    19 │ select count(*) over (w rows unbounded preceding)
       ╰╴                      ━
    error: cannot override `order by` clause of window `w`
       ╭▸ 
    22 │ select count(*) over (w order by b)
       │                       ━
       ╰╴
    help: remove this `order by` clause
       ╭╴
    22 - select count(*) over (w order by b)
    22 + select count(*) over (w)
       ╰╴
    error: cannot override `partition by` clause of window `w`
       ╭▸ 
    25 │ select count(*) over (w partition by b) from t window w as ();
       │                       ━
       ╰╴
    help: remove this `partition by` clause
       ╭╴
    25 - select count(*) over (w partition by b) from t window w as ();
    25 + select count(*) over (w) from t window w as ();
       ╰╴
    ");
}

#[test]
fn window_aggregate_order_by_and_distinct() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
);
select array_agg(a order by b) over () from t;
select string_agg(a::text, ',' order by b) over () from t;
select count(distinct a) over () from t;
select array_agg(a order by b), count(distinct a) from t;
"), @"
    error: aggregate `order by` is not supported for window functions
      ╭▸ 
    6 │ select array_agg(a order by b) over () from t;
      ╰╴                   ━━━━━━━━━━
    error: aggregate `order by` is not supported for window functions
      ╭▸ 
    7 │ select string_agg(a::text, ',' order by b) over () from t;
      ╰╴                               ━━━━━━━━━━
    error: `distinct` is not supported for window functions
      ╭▸ 
    8 │ select count(distinct a) over () from t;
      ╰╴             ━━━━━━━━
    ");
}

#[test]
fn frame_offset_string_literals() {
    assert_snapshot!(check("
create table t (
  a int,
  b numeric,
  c float4,
  d date,
  e text
);
select count(*) over (rows 'a' preceding) from t;
select count(*) over (
  order by a groups between '1' preceding and ('b') following
)
from t;
select count(*) over (order by a range '1.5' preceding) from t;
select count(*) over (order by b range 'x' preceding) from t;
select count(*) over (
  order by c range between current row and '1e400' following
)
from t;
select count(*) over (order by d range '1 day' preceding) from t;
select count(*) over (order by a, b rows '1' preceding) from t;
select count(*) over (order by a range '1' preceding) from t;
"), @"
    error: invalid input value `a` for type `int8`
      ╭▸ 
    9 │ select count(*) over (rows 'a' preceding) from t;
      ╰╴                           ━━━
    error: invalid input value `b` for type `int8`
       ╭▸ 
    11 │   order by a groups between '1' preceding and ('b') following
       ╰╴                                               ━━━
    error: invalid input value `1.5` for type `int4`
       ╭▸ 
    14 │ select count(*) over (order by a range '1.5' preceding) from t;
       ╰╴                                       ━━━━━
    error: invalid input value `x` for type `numeric`
       ╭▸ 
    15 │ select count(*) over (order by b range 'x' preceding) from t;
       ╰╴                                       ━━━
    error: value `1e400` is out of range for type `float8`
       ╭▸ 
    17 │   order by c range between current row and '1e400' following
       ╰╴                                           ━━━━━━━
    ");
}

#[test]
fn partition_by_hash_only_type() {
    assert_snapshot!(check("
create table t (a xid);
select row_number() over (partition by a) from t;
"), @"
    error: cannot partition by type `xid`
      ╭▸ 
    3 │ select row_number() over (partition by a) from t;
      │                                        ━
      │
      ╰ note: type `xid` has no ordering operator
    ");
}

#[test]
fn null_treatment_on_non_window_functions() {
    assert_snapshot!(check("
select sum(1) ignore nulls over ();
select abs(1) ignore nulls;
select lag(1) ignore nulls over ();
"), @"
    error: aggregate `sum` does not accept `ignore nulls`
      ╭▸ 
    2 │ select sum(1) ignore nulls over ();
      ╰╴              ━━━━━━━━━━━━
    error: `abs` does not accept `ignore nulls`
      ╭▸ 
    3 │ select abs(1) ignore nulls;
      │               ━━━━━━━━━━━━
      │
      ╰ note: only window functions accept `respect nulls` and `ignore nulls`
    ");
}

#[test]
fn ordered_set_aggregate_over() {
    assert_snapshot!(check("
select percentile_cont(0.5) within group (order by 1) over ();
"), @"
    error: ordered-set aggregate `percentile_cont` cannot be used as a window function
      ╭▸ 
    2 │ select percentile_cont(0.5) within group (order by 1) over ();
      ╰╴                                                      ━━━━━━━
    ");
}

#[test]
fn window_function_within_group() {
    assert_snapshot!(check("
select lead(1) within group (order by 1) over ();
"), @"
    error: window function `lead` does not accept `within group`
      ╭▸ 
    2 │ select lead(1) within group (order by 1) over ();
      ╰╴               ━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn aggregate_window_modify() {
    assert_snapshot!(check("
create aggregate a(int) (
  sfunc = int4pl,
  stype = int,
  finalfunc = int4abs,
  finalfunc_modify = read_write
);
select a(1) over ();
select a(1);
"), @"
    error: aggregate `a` cannot be used as a window function
      ╭▸ 
    8 │ select a(1) over ();
      │             ━━━━━━━
      │
      ╰ note: its final function modifies the aggregate state (`finalfunc_modify = read_write`)
    ");
}

#[test]
fn range_offset_order_by() {
    assert_snapshot!(check("
create table t (a int, b int);

select sum(a) over (range between 1 preceding and current row) from t;
select sum(a) over (order by a, b range between 1 preceding and current row) from t;

select sum(a) over (order by a range between 1 preceding and current row) from t;
select sum(a) over (order by a, b range between unbounded preceding and current row) from t;
select sum(a) over (w range between 1 preceding and current row) from t window w as (order by a);
"), @"
    error: `range` with an offset requires exactly one `order by` column
      ╭▸ 
    4 │ select sum(a) over (range between 1 preceding and current row) from t;
      ╰╴                    ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: `range` with an offset requires exactly one `order by` column
      ╭▸ 
    5 │ select sum(a) over (order by a, b range between 1 preceding and current row) from t;
      ╰╴                                  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn negative_frame_offset() {
    assert_snapshot!(check("
select sum(g) over (order by g rows between -1 preceding and current row) from generate_series(1, 2) g;
select sum(g) over (order by g rows between current row and -2 following) from generate_series(1, 2) g;

select sum(g) over (order by g rows between 0 preceding and 1 following) from generate_series(1, 2) g;
"), @"
    error: frame offset must not be negative
      ╭▸ 
    2 │ select sum(g) over (order by g rows between -1 preceding and current row) from generate_series(1, 2) g;
      ╰╴                                            ━━
    error: frame offset must not be negative
      ╭▸ 
    3 │ select sum(g) over (order by g rows between current row and -2 following) from generate_series(1, 2) g;
      ╰╴                                                            ━━
    ");
}

#[test]
fn frame_offset_column() {
    assert_snapshot!(check("
select sum(g) over (order by g rows between g preceding and current row) from generate_series(1, 2) g;

select sum(g) over (order by g rows between (select 1) preceding and current row) from generate_series(1, 2) g;
"), @"
    error: frame offset must not reference columns
      ╭▸ 
    2 │ select sum(g) over (order by g rows between g preceding and current row) from generate_series(1, 2) g;
      ╰╴                                            ━
    ");
}

#[test]
fn groups_without_order_by() {
    assert_snapshot!(check("
select sum(g) over (groups between 1 preceding and current row) from generate_series(1, 2) g;

select sum(g) over (order by g groups between 1 preceding and current row) from generate_series(1, 2) g;
"), @"
    error: `groups` mode requires an `order by` clause
      ╭▸ 
    2 │ select sum(g) over (groups between 1 preceding and current row) from generate_series(1, 2) g;
      ╰╴                    ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}
