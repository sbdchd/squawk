use insta::assert_snapshot;

use super::check;

#[test]
fn merge_with_rules() {
    assert_snapshot!(check("
create table t (a int);
create table l (a int);
create rule r as on update
  to t
  do also insert into l values (new.a);
merge into t
using (select 1 a) s on t.a = s.a
when matched then
  update set a = 2;

create table u (a int);
create view v as
  select a from u;
merge into v
using (select 1 a) s on v.a = s.a
when matched then
  update set a = 2;
"), @"
    error: cannot `merge` into `t` because it has rules
      ╭▸ 
    7 │ merge into t
      ╰╴           ━
    ");
}

#[test]
fn merge() {
    assert_snapshot!(check("
create table t(a int, b int);
create table u(c int, d int);
merge into t using u on t.a = u.c and z = 1
when matched and d > 0 and y = 1 then update set b = d, x = 1
when matched then delete
when not matched then insert (a, w) values (c, v)
when not matched by source then do nothing;
merge into missing using u on true when matched then delete;
merge into t using missing on true when matched then delete;
"), @"
    error: cannot find column `z`
      ╭▸ 
    4 │ merge into t using u on t.a = u.c and z = 1
      │                                       ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    4 - merge into t using u on t.a = u.c and z = 1
    4 + merge into t using u on t.a = u.c and a = 1
      ╰╴
    error: cannot find column `y`
      ╭▸ 
    5 │ when matched and d > 0 and y = 1 then update set b = d, x = 1
      │                            ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    5 - when matched and d > 0 and y = 1 then update set b = d, x = 1
    5 + when matched and d > 0 and a = 1 then update set b = d, x = 1
      ╰╴
    error: cannot find column `t.x`
      ╭▸ 
    5 │ when matched and d > 0 and y = 1 then update set b = d, x = 1
      │                                                         ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    5 - when matched and d > 0 and y = 1 then update set b = d, x = 1
    5 + when matched and d > 0 and y = 1 then update set b = d, a = 1
      ╰╴
    error: cannot find column `t.w`
      ╭▸ 
    7 │ when not matched then insert (a, w) values (c, v)
      │                                  ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    7 - when not matched then insert (a, w) values (c, v)
    7 + when not matched then insert (a, a) values (c, v)
      ╰╴
    error: cannot find column `v`
      ╭▸ 
    7 │ when not matched then insert (a, w) values (c, v)
      │                                                ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    7 - when not matched then insert (a, w) values (c, v)
    7 + when not matched then insert (a, w) values (c, c)
      ╰╴
    error: cannot find relation `missing`
      ╭▸ 
    9 │ merge into missing using u on true when matched then delete;
      ╰╴           ━━━━━━━
    error: cannot find relation `missing`
       ╭▸ 
    10 │ merge into t using missing on true when matched then delete;
       ╰╴                   ━━━━━━━
    ");
}

#[test]
fn merge_source_cannot_see_target() {
    assert_snapshot!(check("
create table t(a int);
create table u(c int);
merge into t using (select a from u) s on true when matched then delete;
merge into t using lateral (select t.a) s on true when matched then delete;
"), @"
    error: cannot find column `a`
      ╭▸ 
    4 │ merge into t using (select a from u) s on true when matched then delete;
      │                            ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    4 - merge into t using (select a from u) s on true when matched then delete;
    4 + merge into t using (select c from u) s on true when matched then delete;
      ╰╴
    error: table `t` is not in the `from` clause
      ╭▸ 
    5 │ merge into t using lateral (select t.a) s on true when matched then delete;
      ╰╴                                   ━
    ");
}

#[test]
fn merge_not_matched_visibility() {
    assert_snapshot!(check("
create table t(a int);
create table u(c int);
merge into t using u on t.a = u.c
when not matched and a = 1 then insert values (a)
when not matched by target then insert (a) values (t.a)
when not matched by source and c = 1 then update set a = u.c;
"), @"
    error: cannot find column `a`
      ╭▸ 
    5 │ when not matched and a = 1 then insert values (a)
      │                      ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    5 - when not matched and a = 1 then insert values (a)
    5 + when not matched and c = 1 then insert values (a)
      ╰╴
    error: cannot find column `a`
      ╭▸ 
    5 │ when not matched and a = 1 then insert values (a)
      │                                                ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    5 - when not matched and a = 1 then insert values (a)
    5 + when not matched and a = 1 then insert values (c)
      ╰╴
    error: table `t` is not in the `from` clause
      ╭▸ 
    6 │ when not matched by target then insert (a) values (t.a)
      ╰╴                                                   ━
    error: cannot find column `c`
      ╭▸ 
    7 │ when not matched by source and c = 1 then update set a = u.c;
      │                                ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    7 - when not matched by source and c = 1 then update set a = u.c;
    7 + when not matched by source and a = 1 then update set a = u.c;
      ╰╴
    error: table `u` is not in the `from` clause
      ╭▸ 
    7 │ when not matched by source and c = 1 then update set a = u.c;
      ╰╴                                                         ━
    ");
}

#[test]
fn merge_alias_hides_table_name() {
    assert_snapshot!(check("
create table t(a int);
create table u(c int);
merge into t as x using u as y on x.a = y.c and t.a = u.c when matched then delete;
"), @"
    error: table `t` is not in the `from` clause
      ╭▸ 
    4 │ merge into t as x using u as y on x.a = y.c and t.a = u.c when matched then delete;
      │                                                 ━
      ╰╴
    help: reference the table alias instead
      ╭╴
    4 - merge into t as x using u as y on x.a = y.c and t.a = u.c when matched then delete;
    4 + merge into t as x using u as y on x.a = y.c and x.a = u.c when matched then delete;
      ╰╴
    error: table `u` is not in the `from` clause
      ╭▸ 
    4 │ merge into t as x using u as y on x.a = y.c and t.a = u.c when matched then delete;
      │                                                       ━
      ╰╴
    help: reference the table alias instead
      ╭╴
    4 - merge into t as x using u as y on x.a = y.c and t.a = u.c when matched then delete;
    4 + merge into t as x using u as y on x.a = y.c and t.a = y.c when matched then delete;
      ╰╴
    ");
}

#[test]
fn merge_target_is_not_a_cte() {
    assert_snapshot!(check("
with t as (select 1 a)
merge into t using t s on true when matched then delete;
"), @"
    error: cannot find relation `t`
      ╭▸ 
    3 │ merge into t using t s on true when matched then delete;
      ╰╴           ━
    ");
}

#[test]
fn merge_returning() {
    assert_snapshot!(check("
create table t(a int);
create table u(c int);
merge into t using u on t.a = u.c
when matched then update set a = c
returning merge_action(), a, c, old.a, new.a, new.c, z;
"), @"
    error: cannot find column `new.c`
      ╭▸ 
    6 │ returning merge_action(), a, c, old.a, new.a, new.c, z;
      │                                                   ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    6 - returning merge_action(), a, c, old.a, new.a, new.c, z;
    6 + returning merge_action(), a, c, old.a, new.a, new.a, z;
      ╰╴
    error: cannot find column `z`
      ╭▸ 
    6 │ returning merge_action(), a, c, old.a, new.a, new.c, z;
      │                                                      ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    6 - returning merge_action(), a, c, old.a, new.a, new.c, z;
    6 + returning merge_action(), a, c, old.a, new.a, new.c, a;
      ╰╴
    ");
}

#[test]
fn merge_in_cte() {
    assert_snapshot!(check("
create table t(a int);
create table u(c int);
with m as (merge into t using u on t.a = u.c when matched then delete returning a)
select a, b from m;
"), @"
    error: cannot find column `b`
      ╭▸ 
    5 │ select a, b from m;
      │           ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    5 - select a, b from m;
    5 + select a, a from m;
      ╰╴
    ");
}

#[test]
fn duplicate_assignment_and_source() {
    assert_snapshot!(check("
create table t (a int, b int);
merge into t using t x on true when matched then update set a = 1, a = 2;
merge into t using t on true when matched then do nothing;
"), @"
    error: column `a` assigned more than once
      ╭▸ 
    3 │ merge into t using t x on true when matched then update set a = 1, a = 2;
      ╰╴                                                                   ━
    error: table `t` specified more than once
      ╭▸ 
    4 │ merge into t using t on true when matched then do nothing;
      ╰╴                   ━
    ");
}

#[test]
fn merge_insert_invalid_literals() {
    assert_snapshot!(check("
create table t (
  a numeric(3, 0),
  b bool
);
create table u (x int);
merge into t
using u on false
when not matched then
  insert (b) values ('x');
merge into t
using u on false
when not matched then
  insert values ('1000', 't');
"), @"
    error: invalid input value `x` for type `bool`
       ╭▸ 
    10 │   insert (b) values ('x');
       │                      ━━━
       │
       ╰ note: expected one of `true`, `false`, `yes`, `no`, `on`, `off`, `1`, or `0`
    error: value `1000` is out of range for type `numeric(3, 0)`
       ╭▸ 
    14 │   insert values ('1000', 't');
       │                  ━━━━━━
       │
       ╰ note: a field with precision 3 and scale 0 must round to an absolute value less than `10^3`
    ");
}

#[test]
fn merge_action_placement() {
    assert_snapshot!(check("
create table t (a int);
merge into t
using t as s on true
when matched then
  delete
returning merge_action(), (select x from merge_action() as x);
with m as (
  merge into t
  using t as s on true
  when matched then
    delete
  returning merge_action() as x
)
select x from m;
select merge_action();
select * from merge_action();
merge into t
using (select merge_action() as x) as s on true
when matched then
  delete;
merge into t
using t as s on true
when matched and merge_action() = 'a' then
  delete;
insert into t values (1) returning merge_action();
"), @"
    error: `merge_action` is only allowed in the `returning` list of a `merge`
       ╭▸ 
    16 │ select merge_action();
       ╰╴       ━━━━━━━━━━━━━━
    error: `merge_action` is only allowed in the `returning` list of a `merge`
       ╭▸ 
    17 │ select * from merge_action();
       ╰╴              ━━━━━━━━━━━━━━
    error: `merge_action` is only allowed in the `returning` list of a `merge`
       ╭▸ 
    19 │ using (select merge_action() as x) as s on true
       ╰╴              ━━━━━━━━━━━━━━
    error: `merge_action` is only allowed in the `returning` list of a `merge`
       ╭▸ 
    24 │ when matched and merge_action() = 'a' then
       ╰╴                 ━━━━━━━━━━━━━━
    error: `merge_action` is only allowed in the `returning` list of a `merge`
       ╭▸ 
    26 │ insert into t values (1) returning merge_action();
       ╰╴                                   ━━━━━━━━━━━━━━
    ");
}

#[test]
fn merge_insert_set_returning() {
    assert_snapshot!(check("
create table t (a int);
merge into t
using (select 1 as x) s on false
when not matched then
  insert values (generate_series(1, 2));
"), @"
    error: set-returning functions are not allowed in `merge insert` values
      ╭▸ 
    6 │   insert values (generate_series(1, 2));
      ╰╴                 ━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn merge_when_system_column() {
    assert_snapshot!(check("
create table t (a int);
merge into t
using (select 1 as b) s on true
when matched and t.ctid = '(0,1)' then
  delete;
merge into t
using (select 1 as b) s on true
when matched and xmin = '1' then
  delete;

merge into t
using (select 1 as b) s on true
when matched and t.tableoid = 1 then
  delete;
merge into t
using (select 1 as b) s on t.ctid = '(0,1)'
when matched then
  delete;
"), @"
    error: cannot use system column `ctid` in a `merge` `when` condition
      ╭▸ 
    5 │ when matched and t.ctid = '(0,1)' then
      ╰╴                   ━━━━
    error: cannot use system column `xmin` in a `merge` `when` condition
      ╭▸ 
    9 │ when matched and xmin = '1' then
      ╰╴                 ━━━━
    ");
}

#[test]
fn merge_view_partial_triggers() {
    assert_snapshot!(check("
create table t (a int);
create view v as
  select a from t;
create function g() returns trigger
  language plpgsql
  as 'begin return new; end';
create trigger g
  instead of insert
  on v
  for each row
  execute function g();
merge into v
using t on v.a = t.a
when matched then
  update set a = 1
when not matched then
  insert values (1);

merge into v
using t on v.a = t.a
when not matched then
  insert values (1);
create trigger h
  instead of update or delete
  on v
  for each row
  execute function g();
merge into v
using t on v.a = t.a
when matched then
  update set a = 1
when not matched then
  insert values (1);
"), @"
    error: cannot merge into view `v`
       ╭▸ 
    13 │ merge into v
       │            ━
       │
       ├ note: the view has `instead of` triggers for some of the `merge` actions but not all
       ╰ help: add `instead of` triggers for every action, or for none
    ");
}

#[test]
fn merge_insert_duplicate_column() {
    assert_snapshot!(check("
create table t (a int primary key, b int);

merge into t using (select 1 x) s on t.a = s.x when not matched then insert (a, a) values (1, 2);

merge into t using (select 1 x) s on t.a = s.x when not matched then insert (a, b) values (1, 2);
"), @"
    error: column `a` specified more than once
      ╭▸ 
    4 │ merge into t using (select 1 x) s on t.a = s.x when not matched then insert (a, a) values (1, 2);
      ╰╴                                                                                ━
    ");
}

#[test]
fn unreachable_merge_clause() {
    assert_snapshot!(check("
create table t (a int);

merge into t using (select 1 a) s on t.a = s.a
  when matched then delete
  when matched and s.a > 0 then update set a = 2;

merge into t using (select 1 a) s on t.a = s.a
  when matched and s.a > 0 then update set a = 2
  when matched then delete
  when not matched then insert values (1)
  when not matched by source then delete;
"), @"
    error: unreachable `when` clause after an unconditional `when` clause
      ╭▸ 
    6 │   when matched and s.a > 0 then update set a = 2;
      │   ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: move this clause before the unconditional clause or add a condition to that clause
    ");
}

#[test]
fn recursive_merge_with() {
    assert_snapshot!(check("
create table t (a int);

with recursive r(n) as (select 1)
merge into t using r on t.a = r.n when matched then delete;

with r(n) as (select 1)
merge into t using r on t.a = r.n when matched then delete;
"), @"
    error: `with recursive` is not supported for `merge`
      ╭▸ 
    4 │ with recursive r(n) as (select 1)
      ╰╴     ━━━━━━━━━
    ");
}
