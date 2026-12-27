use insta::assert_snapshot;

use super::check;

#[test]
fn create_statistics() {
    assert_snapshot!(check("
create table t (a int, b int);
create statistics s (ndistinct, dependencies) on a, b from t;
create statistics s2 on a, (b + 1), missing from t;
create statistics s3 on a, b from missing_table;
create statistics s on a, b from t;
create statistics if not exists s on a, b from t;
create statistics missing_schema.s4 on a, b from t;
"), @"
    error: cannot find column `missing`
      ╭▸ 
    4 │ create statistics s2 on a, (b + 1), missing from t;
      ╰╴                                    ━━━━━━━
    error: cannot find relation `missing_table`
      ╭▸ 
    5 │ create statistics s3 on a, b from missing_table;
      ╰╴                                  ━━━━━━━━━━━━━
    error: statistics object `s` already exists
      ╭▸ 
    6 │ create statistics s on a, b from t;
      ╰╴                  ━
    error: cannot find schema `missing_schema`
      ╭▸ 
    8 │ create statistics missing_schema.s4 on a, b from t;
      ╰╴                  ━━━━━━━━━━━━━━
    ");
}

#[test]
fn create_statistics_unnamed() {
    assert_snapshot!(check("
create table t (a int, b int);
create statistics on a, b from t;
create statistics on a, b from t;
create statistics on a, (b + 1) from t;
drop statistics t_a_b_stat;
drop statistics t_a_b_stat1;
drop statistics t_a_expr_stat;
drop statistics t_a_b_stat2;
"), @"
    error: cannot find statistics object `t_a_b_stat2`
      ╭▸ 
    9 │ drop statistics t_a_b_stat2;
      ╰╴                ━━━━━━━━━━━
    ");
}

#[test]
fn alter_statistics() {
    assert_snapshot!(check("
create role r;
create schema sc;
create table t (a int, b int);
create statistics s on a, b from t;
create statistics s2 on a, b from t;
alter statistics s owner to r;
alter statistics s owner to missing_role;
alter statistics s set statistics 100;
alter statistics missing owner to r;
alter statistics s rename to s2;
alter statistics s rename to s3;
alter statistics s3 set schema sc;
alter statistics sc.s3 owner to r;
alter statistics s3 owner to r;
"), @"
    error: cannot find role `missing_role`
      ╭▸ 
    8 │ alter statistics s owner to missing_role;
      ╰╴                            ━━━━━━━━━━━━
    error: cannot find statistics object `missing`
       ╭▸ 
    10 │ alter statistics missing owner to r;
       ╰╴                 ━━━━━━━
    error: statistics object `s2` already exists
       ╭▸ 
    11 │ alter statistics s rename to s2;
       ╰╴                             ━━
    error: cannot find statistics object `s3`
       ╭▸ 
    15 │ alter statistics s3 owner to r;
       ╰╴                 ━━
    ");
}

#[test]
fn drop_statistics() {
    assert_snapshot!(check("
create table t (a int, b int);
create statistics s on a, b from t;
create statistics s2 on a, b from t;
drop statistics s, s2;
drop statistics s;
drop statistics if exists s, missing;
create statistics s3 on a, b from t;
drop table t;
drop statistics s3;
"), @"
    error: cannot find statistics object `s`
      ╭▸ 
    6 │ drop statistics s;
      ╰╴                ━
    error: cannot find statistics object `s3`
       ╭▸ 
    10 │ drop statistics s3;
       ╰╴                ━━
    ");
}

#[test]
fn statistics_rollback() {
    assert_snapshot!(check("
create table t (a int, b int);
create statistics s on a, b from t;
begin;
drop statistics s;
create statistics s2 on a, b from t;
rollback;
drop statistics s;
drop statistics s2;
"), @"
    error: cannot find statistics object `s2`
      ╭▸ 
    9 │ drop statistics s2;
      ╰╴                ━━
    ");
}

#[test]
fn alter_statistics_if_exists() {
    assert_snapshot!(check("
alter statistics if exists missing set statistics 100;
alter statistics if exists nos.missing set statistics default;
alter statistics missing set statistics 100;
"), @"
    error: cannot find statistics object `missing`
      ╭▸ 
    4 │ alter statistics missing set statistics 100;
      ╰╴                 ━━━━━━━
    ");
}

#[test]
fn statistics_on_materialized_view() {
    assert_snapshot!(check("
create materialized view mv as
  select 1 a, 2 b;
create statistics st on a, b from mv;
create view v as
  select 1 a, 2 b;
create statistics st2 on a, b from v;
"), @"
    error: `v` is not a table, materialized view, or foreign table
      ╭▸ 
    7 │ create statistics st2 on a, b from v;
      ╰╴                                   ━
    ");
}

#[test]
fn statistics_column_limit() {
    assert_snapshot!(check("
create table t (
  a int,
  b int,
  c int,
  d int,
  e int,
  f int,
  g int,
  h int,
  i int
);
create statistics s1 on a, b, c, d, e, f, g, h, i from t;
create statistics s2 on a, b, c, d, e, f, g, (h + 1), (i + 1) from t;

create statistics s3 on a, b, c, d, e, f, g, h from t;
"), @"
    error: too many columns in statistics
       ╭▸ 
    13 │ create statistics s1 on a, b, c, d, e, f, g, h, i from t;
       │                                                 ━
       │
       ╰ note: statistics can have at most 8 columns and expressions, found 9
    error: too many columns in statistics
       ╭▸ 
    14 │ create statistics s2 on a, b, c, d, e, f, g, (h + 1), (i + 1) from t;
       │                                                       ━━━━━━━
       │
       ╰ note: statistics can have at most 8 columns and expressions, found 9
    ");
}
