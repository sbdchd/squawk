use insta::assert_snapshot;

use super::check;

#[test]
fn create_policy() {
    assert_snapshot!(check("
create role a;
create table t (owner text, b int);
create policy p on t
  as restrictive
  for update
  to a, public, current_user, missing_role
  using (owner = current_user and t.b > 0 and zz = 1)
  with check (b > 0 and t.yy = 1);
create policy p2 on t;
"), @"
    error: cannot find role `missing_role`
      ╭▸ 
    7 │   to a, public, current_user, missing_role
      ╰╴                              ━━━━━━━━━━━━
    error: cannot find column `zz`
      ╭▸ 
    8 │   using (owner = current_user and t.b > 0 and zz = 1)
      ╰╴                                              ━━
    error: cannot find column `t.yy`
      ╭▸ 
    9 │   with check (b > 0 and t.yy = 1);
      ╰╴                          ━━
    ");
}

#[test]
fn create_policy_unresolved() {
    assert_snapshot!(check("
create policy p on missing_table using (a = 1);
create view v as select 1 as a;
create policy p on v using (a = 1);
"), @"
    error: cannot find relation `missing_table`
      ╭▸ 
    2 │ create policy p on missing_table using (a = 1);
      ╰╴                   ━━━━━━━━━━━━━
    error: `v` is not a table
      ╭▸ 
    4 │ create policy p on v using (a = 1);
      ╰╴                   ━
    ");
}

#[test]
fn create_policy_subquery() {
    assert_snapshot!(check("
create table t (a int);
create table u (a int, b int);
create policy p on t using (exists (select 1 from u where u.a = t.a and b = a));
"), @"no diagnostics");
}

#[test]
fn duplicate_policy() {
    assert_snapshot!(check(r#"
create table t (a int);
create table u (a int);
create policy p on t;
create policy p on t;
create policy "P" on t;
create policy p on u;
"#), @"
    error: policy `p` on `t` already exists
      ╭▸ 
    5 │ create policy p on t;
      ╰╴              ━
    ");
}

#[test]
fn duplicate_policy_after_rollback() {
    assert_snapshot!(check("
create table t (a int);
begin;
create policy p on t;
rollback;
create policy p on t;
"), @"no diagnostics");
}

#[test]
fn drop_policy() {
    assert_snapshot!(check("
create table t (a int);
create policy p on t;
drop policy p on t;
drop policy p on t;
drop policy if exists p on t;
drop policy if exists p on missing_table;
drop policy p on missing_table;
create policy p on t;
"), @"
    error: cannot find policy `p`
      ╭▸ 
    5 │ drop policy p on t;
      ╰╴            ━
    error: cannot find relation `missing_table`
      ╭▸ 
    8 │ drop policy p on missing_table;
      ╰╴                 ━━━━━━━━━━━━━
    ");
}

#[test]
fn alter_policy() {
    assert_snapshot!(check("
create role a;
create table t (a int);
create policy p on t;
create policy p2 on t;
alter policy p on t to a, public, missing_role using (a > 0) with check (zz > 0);
alter policy p on t rename to p2;
alter policy p on t rename to p3;
alter policy p on t rename to p4;
alter policy missing on t to public;
alter policy p on missing_table to public;
drop policy p3 on t;
"), @"
    error: cannot find role `missing_role`
      ╭▸ 
    6 │ alter policy p on t to a, public, missing_role using (a > 0) with check (zz > 0);
      ╰╴                                  ━━━━━━━━━━━━
    error: cannot find column `zz`
      ╭▸ 
    6 │ alter policy p on t to a, public, missing_role using (a > 0) with check (zz > 0);
      ╰╴                                                                         ━━
    error: policy `p2` on `t` already exists
      ╭▸ 
    7 │ alter policy p on t rename to p2;
      ╰╴                              ━━
    error: cannot find policy `p`
      ╭▸ 
    9 │ alter policy p on t rename to p4;
      ╰╴             ━
    error: cannot find policy `missing`
       ╭▸ 
    10 │ alter policy missing on t to public;
       ╰╴             ━━━━━━━
    error: cannot find relation `missing_table`
       ╭▸ 
    11 │ alter policy p on missing_table to public;
       ╰╴                  ━━━━━━━━━━━━━
    ");
}

#[test]
fn drop_cascade_altered_policy() {
    assert_snapshot!(check("
create table rec1 (x int, y int);
create table rec2 (a int, b int);
create view rec2v as select * from rec2;
create policy r1 on rec1 using (true);
alter policy r1 on rec1 using (x = (select a from rec2v where b = y));
drop view rec2v cascade;
create policy r1 on rec1 using (true);
"), @"no diagnostics");
}

#[test]
fn policy_infinite_recursion() {
    assert_snapshot!(check("
create table t (a int);
create policy p on t using (exists(select from t u where u.a = t.a));
create table x (a int);
create table y (a int);
create policy px on x using (exists(select from y where y.a = x.a));
create policy py on y using (exists(select from x where x.a = y.a));

create table z (a int);
create table w (a int);
create policy pz on z using (exists(select from w where w.a = z.a));
create policy pw on w using (a > 0);
"), @"
    error: infinite recursion in policies on `t`
      ╭▸ 
    3 │ create policy p on t using (exists(select from t u where u.a = t.a));
      │                                                ━
      │
      ├ note: reading the table applies its policies again
      ╰ help: read the data through a `security definer` function instead
    error: infinite recursion in policies on `y`
      ╭▸ 
    7 │ create policy py on y using (exists(select from x where x.a = y.a));
      │                                                 ━
      │
      ├ note: reading the table applies its policies again
      ╰ help: read the data through a `security definer` function instead
    ");
}

#[test]
fn policy_clauses_for_command() {
    assert_snapshot!(check("
create table t (a int);

create policy p1 on t for insert using (a > 0);
create policy p2 on t for select with check (a > 0);
create policy p3 on t for delete with check (a > 0);

create policy p4 on t for insert with check (a > 0);
create policy p5 on t for select using (a > 0);
create policy p6 on t for update using (a > 0) with check (a > 0);
create policy p7 on t using (a > 0) with check (a > 0);
"), @"
    error: `using` is not allowed in policies for `insert`
      ╭▸ 
    4 │ create policy p1 on t for insert using (a > 0);
      ╰╴                                 ━━━━━━━━━━━━━
    error: `with check` is not allowed in policies for `select`
      ╭▸ 
    5 │ create policy p2 on t for select with check (a > 0);
      ╰╴                                 ━━━━━━━━━━━━━━━━━━
    error: `with check` is not allowed in policies for `delete`
      ╭▸ 
    6 │ create policy p3 on t for delete with check (a > 0);
      ╰╴                                 ━━━━━━━━━━━━━━━━━━
    ");
}
