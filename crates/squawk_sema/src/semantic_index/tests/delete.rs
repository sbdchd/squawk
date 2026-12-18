use insta::assert_snapshot;

use super::check;

#[test]
fn delete() {
    assert_snapshot!(check("
create table t(a int, b int);
create table u(c int);
delete from t where a = 1 and z = 2;
delete from t using u where t.a = u.c returning a, c, y;
delete from missing;
"), @"
    error: cannot find column `z`
      ╭▸ 
    4 │ delete from t where a = 1 and z = 2;
      │                               ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    4 - delete from t where a = 1 and z = 2;
    4 + delete from t where a = 1 and a = 2;
      ╰╴
    error: cannot find column `y`
      ╭▸ 
    5 │ delete from t using u where t.a = u.c returning a, c, y;
      │                                                       ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    5 - delete from t using u where t.a = u.c returning a, c, y;
    5 + delete from t using u where t.a = u.c returning a, c, a;
      ╰╴
    error: cannot find relation `missing`
      ╭▸ 
    6 │ delete from missing;
      ╰╴            ━━━━━━━
    ");
}

#[test]
fn delete_alias_hides_table_name() {
    assert_snapshot!(check("
create table t(a int);
delete from t as x where x.a = 1 and t.a = 1;
"), @"
    error: table `t` is not in the `from` clause
      ╭▸ 
    3 │ delete from t as x where x.a = 1 and t.a = 1;
      │                                      ━
      ╰╴
    help: reference the table alias instead
      ╭╴
    3 - delete from t as x where x.a = 1 and t.a = 1;
    3 + delete from t as x where x.a = 1 and x.a = 1;
      ╰╴
    ");
}

#[test]
fn delete_target_is_not_a_cte() {
    assert_snapshot!(check("
with t as (select 1 a)
delete from t;
"), @"
    error: cannot find relation `t`
      ╭▸ 
    3 │ delete from t;
      ╰╴            ━
    ");
}

#[test]
fn delete_in_cte() {
    assert_snapshot!(check("
create table t(a int);
with d as (delete from t returning a)
select a, b from d;
"), @"
    error: cannot find column `b`
      ╭▸ 
    4 │ select a, b from d;
      │           ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    4 - select a, b from d;
    4 + select a, a from d;
      ╰╴
    ");
}

#[test]
fn delete_returning_old_new() {
    assert_snapshot!(check("
create table t(a int);
delete from t returning a, old.a, new.a, old.z, old.*;
delete from t where old.a = 1;
"), @"
    error: cannot find column `old.z`
      ╭▸ 
    3 │ delete from t returning a, old.a, new.a, old.z, old.*;
      │                                              ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    3 - delete from t returning a, old.a, new.a, old.z, old.*;
    3 + delete from t returning a, old.a, new.a, old.a, old.*;
      ╰╴
    error: table `old` is not in the `from` clause
      ╭▸ 
    4 │ delete from t where old.a = 1;
      ╰╴                    ━━━
    ");
}

#[test]
fn delete_returning_old_new_renamed() {
    assert_snapshot!(check("
create table t(a int);
delete from t returning with (old as o, new as n) o.a, n.a, old.a;
"), @"
    error: table `old` is not in the `from` clause
      ╭▸ 
    3 │ delete from t returning with (old as o, new as n) o.a, n.a, old.a;
      ╰╴                                                            ━━━
    ");
}

#[test]
fn delete_for_portion_of() {
    assert_snapshot!(check("
create table t(id int, valid_at daterange);
delete from t for portion of valid_at from '2020-01-01' to '2021-01-01' where id = 1;
delete from t for portion of nope (daterange(null, nope2));
"), @"
    error: cannot find column `t.nope`
      ╭▸ 
    4 │ delete from t for portion of nope (daterange(null, nope2));
      ╰╴                             ━━━━
    error: cannot find column `nope2`
      ╭▸ 
    4 │ delete from t for portion of nope (daterange(null, nope2));
      ╰╴                                                   ━━━━━
    ");
}
