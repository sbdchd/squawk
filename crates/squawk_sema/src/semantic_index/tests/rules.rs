use insta::assert_snapshot;

use super::check;

#[test]
fn replace_return_rule_shape() {
    assert_snapshot!(check(r#"
create table t (a int);
create view v as
  select a from t;
create or replace rule "_RETURN" as on select
  to v
  do instead (
    select a from t;
    select a from t
  );
create or replace rule "_RETURN" as on select
  to v
  do instead delete from t;
create or replace rule "_RETURN" as on select
  to v
  do instead nothing;
create or replace rule "_RETURN" as on select
  to v
    where true
  do instead select a from t;
create or replace rule "_RETURN" as on select
  to v
  do instead select 'x'::text as a;
create or replace rule "_RETURN" as on select
  to v
  do instead select a, a from t;
create or replace rule "_RETURN" as on select
  to v
  do instead select a from t;
"#), @"
    error: `on select` rules cannot have multiple actions
       ╭▸ 
     7 │     do instead (
       │ ┏━━━━━━━━━━━━━━┛
     8 │ ┃     select a from t;
     9 │ ┃     select a from t
    10 │ ┃   );
       ╰╴┗━━━┛
    error: `on select` rules must be `do instead select ...`
       ╭▸ 
    13 │   do instead delete from t;
       ╰╴             ━━━━━━━━━━━━━
    error: `on select` rules must be `do instead select ...`
       ╭▸ 
    16 │   do instead nothing;
       ╰╴             ━━━━━━━
    error: `on select` rules cannot have a `where` condition
       ╭▸ 
    19 │     where true
       ╰╴    ━━━━━━━━━━
    error: `on select` rule returns `text` for column `a`, but the view has `int4`
       ╭▸ 
    23 │   do instead select 'x'::text as a;
       ╰╴             ━━━━━━━━━━━━━━━━━━━━━
    error: `on select` rule returns 2 columns, but the view has 1
       ╭▸ 
    26 │   do instead select a, a from t;
       ╰╴             ━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn rules_on_unsupported_relations() {
    assert_snapshot!(check("
create materialized view m as
  select 1 as a;
create rule r1 as on insert
  to m
  do nothing;
create sequence s;
create rule r2 as on insert
  to s
  do nothing;
create foreign data wrapper w;
create server srv foreign data wrapper w;
create foreign table ft (a int) server srv;
create rule r3 as on insert
  to ft
  do nothing;
"), @"
    error: materialized view `m` cannot have rules
      ╭▸ 
    4 │   create rule r1 as on insert
      │ ┏━━━━━━━━━━━━━━━━━━━┛
    5 │ ┃   to m
      ╰╴┗━━━━━━┛
    error: sequence `s` cannot have rules
      ╭▸ 
    8 │   create rule r2 as on insert
      │ ┏━━━━━━━━━━━━━━━━━━━┛
    9 │ ┃   to s
      ╰╴┗━━━━━━┛
    error: foreign table `ft` cannot have rules
       ╭▸ 
    14 │   create rule r3 as on insert
       │ ┏━━━━━━━━━━━━━━━━━━━┛
    15 │ ┃   to ft
       ╰╴┗━━━━━━━┛
    ");
}

#[test]
fn select_rule_on_table() {
    assert_snapshot!(check("
create table t (a int);
create rule r as on select
  to t
  do instead select 1 as a;
"), @"
    error: table `t` cannot have `on select` rules
      ╭▸ 
    3 │   create rule r as on select
      │ ┏━━━━━━━━━━━━━━━━━━┛
    4 │ ┃   to t
      │ ┗━━━━━━┛
      │
      ╰ help: use a view instead
    ");
}

#[test]
fn create_rule() {
    assert_snapshot!(check("
create table t (a int, b int);
create table log (a int);
create rule r as on update to t
  where new.a > old.b and new.zz = 1
  do also (
    insert into log values (new.a, old.zz);
    update log set a = new.a where log.a = old.a;
    delete from log where a = old.b;
    select new.a;
    notify c;
  );
create rule r2 as on insert to t do instead nothing;
create rule r3 as on delete to t do instead delete from log where a = old.a;
"), @"
    error: cannot find column `new.zz`
      ╭▸ 
    5 │   where new.a > old.b and new.zz = 1
      ╰╴                              ━━
    error: `insert` has 2 expressions but 1 target column
      ╭▸ 
    7 │     insert into log values (new.a, old.zz);
      ╰╴                                   ━━━━━━
    error: cannot find column `old.zz`
      ╭▸ 
    7 │     insert into log values (new.a, old.zz);
      ╰╴                                       ━━
    error: rules with `where` conditions can only have `select`, `insert`, `update`, or `delete` actions
       ╭▸ 
    11 │     notify c;
       ╰╴    ━━━━━━━━━
    ");
}

#[test]
fn create_rule_unresolved() {
    assert_snapshot!(check("
create rule r as on insert to missing_table do instead nothing;
create table t (a int);
create rule r as on insert to t do instead insert into missing_log values (new.a);
"), @"
    error: cannot find relation `missing_table`
      ╭▸ 
    2 │ create rule r as on insert to missing_table do instead nothing;
      ╰╴                              ━━━━━━━━━━━━━
    error: cannot find relation `missing_log`
      ╭▸ 
    4 │ create rule r as on insert to t do instead insert into missing_log values (new.a);
      ╰╴                                                       ━━━━━━━━━━━
    ");
}

#[test]
fn create_rule_where_unqualified_column() {
    assert_snapshot!(check("
create table t (a int);
create rule r as on update to t where a > 1 do instead nothing;
"), @"
    error: column `a` is ambiguous
      ╭▸ 
    3 │ create rule r as on update to t where a > 1 do instead nothing;
      │                                       ━
      │
      ├ note: `a` could refer to `old.a`
      ╰ note: `a` could also refer to `new.a`
    ");
}

#[test]
fn create_rule_action_unqualified_column() {
    assert_snapshot!(check("
create table t (a int);
create table log (b int);
create rule r as on insert to t do also insert into log values (a);
"), @"
    error: cannot find column `a`
      ╭▸ 
    4 │ create rule r as on insert to t do also insert into log values (a);
      ╰╴                                                                ━
    ");
}

#[test]
fn create_rule_on_view() {
    assert_snapshot!(check("
create table t (a int);
create view v as select a from t;
create rule r as on insert to v do instead insert into t values (new.a);
"), @"no diagnostics");
}

#[test]
fn duplicate_rule() {
    assert_snapshot!(check(r#"
create table t (a int);
create table u (a int);
create rule r as on insert to t do instead nothing;
create rule r as on insert to t do instead nothing;
create rule "R" as on insert to t do instead nothing;
create rule r as on insert to u do instead nothing;
create or replace rule r as on insert to t do instead nothing;
"#), @"
    error: rule `r` on `t` already exists
      ╭▸ 
    5 │ create rule r as on insert to t do instead nothing;
      ╰╴            ━
    ");
}

#[test]
fn duplicate_rule_after_drop_table() {
    assert_snapshot!(check("
create table t (a int);
create rule r as on insert to t do instead nothing;
drop table t;
create table t (a int);
create rule r as on insert to t do instead nothing;
"), @"no diagnostics");
}

#[test]
fn duplicate_rule_after_rollback() {
    assert_snapshot!(check("
create table t (a int);
begin;
create rule r as on insert to t do instead nothing;
rollback;
create rule r as on insert to t do instead nothing;
"), @"no diagnostics");
}

#[test]
fn drop_rule() {
    assert_snapshot!(check("
create table t (a int);
create rule r as on insert to t do instead nothing;
drop rule r on t;
drop rule r on t;
drop rule if exists r on t;
drop rule if exists r on missing_table;
drop rule r on missing_table;
create rule r as on insert to t do instead nothing;
"), @"
    error: cannot find rule `r`
      ╭▸ 
    5 │ drop rule r on t;
      ╰╴          ━
    error: cannot find relation `missing_table`
      ╭▸ 
    8 │ drop rule r on missing_table;
      ╰╴               ━━━━━━━━━━━━━
    ");
}

#[test]
fn drop_rule_rollback() {
    assert_snapshot!(check("
create table t (a int);
create rule r as on insert to t do instead nothing;
begin;
drop rule r on t;
rollback;
drop rule r on t;
"), @"no diagnostics");
}

#[test]
fn alter_rule_rename() {
    assert_snapshot!(check("
create table t (a int);
create rule r as on insert to t do instead nothing;
create rule r2 as on update to t do instead nothing;
alter rule r on t rename to r2;
alter rule r on t rename to r3;
alter rule r on t rename to r4;
alter rule missing on t rename to r5;
alter rule r on missing_table rename to r6;
drop rule r3 on t;
"), @"
    error: rule `r2` on `t` already exists
      ╭▸ 
    5 │ alter rule r on t rename to r2;
      ╰╴                            ━━
    error: cannot find rule `r`
      ╭▸ 
    7 │ alter rule r on t rename to r4;
      ╰╴           ━
    error: cannot find rule `missing`
      ╭▸ 
    8 │ alter rule missing on t rename to r5;
      ╰╴           ━━━━━━━
    error: cannot find relation `missing_table`
      ╭▸ 
    9 │ alter rule r on missing_table rename to r6;
      ╰╴                ━━━━━━━━━━━━━
    ");
}

#[test]
fn alter_table_enable_disable_rule() {
    assert_snapshot!(check("
create table t (a int);
create rule r as on insert to t do instead nothing;
alter table t disable rule r;
alter table t enable rule r;
alter table t enable always rule r;
alter table t enable replica rule r;
alter table t disable rule missing;
alter table if exists missing_table disable rule r;
"), @"
    error: cannot find rule `missing`
      ╭▸ 
    8 │ alter table t disable rule missing;
      ╰╴                           ━━━━━━━
    ");
}

#[test]
fn view_return_rule() {
    assert_snapshot!(check(r#"
create table t (a int);
create view v as select a from t;
create materialized view m as select a from t;
create rule "_RETURN" as on select to v do instead select a from t;
create or replace rule "_RETURN" as on select to v do instead select a from t;
create rule _return as on select to v do instead select a from t;
drop rule "_RETURN" on v;
drop rule "_RETURN" on m;
drop rule "_RETURN" on t;
alter rule "_RETURN" on v rename to r;
alter rule "_RETURN" on m rename to r;
"#), @r#"
    error: rule `_RETURN` on `v` already exists
      ╭▸ 
    5 │ create rule "_RETURN" as on select to v do instead select a from t;
      ╰╴            ━━━━━━━━━
    error: cannot drop rule `_RETURN` on view `v` because view `v` requires it
      ╭▸ 
    8 │ drop rule "_RETURN" on v;
      ╰╴          ━━━━━━━━━
    error: cannot drop rule `_RETURN` on materialized view `m` because materialized view `m` requires it
      ╭▸ 
    9 │ drop rule "_RETURN" on m;
      ╰╴          ━━━━━━━━━
    error: cannot find rule `_RETURN`
       ╭▸ 
    10 │ drop rule "_RETURN" on t;
       ╰╴          ━━━━━━━━━
    error: cannot rename an `on select` rule
       ╭▸ 
    11 │ alter rule "_RETURN" on v rename to r;
       ╰╴                                    ━
    error: cannot rename an `on select` rule
       ╭▸ 
    12 │ alter rule "_RETURN" on m rename to r;
       ╰╴                                    ━
    "#);
}

#[test]
fn view_return_rule_after_replace_view() {
    assert_snapshot!(check(r#"
create table t (a int);
create view v as select a from t;
create or replace view v as select a from t;
create rule "_RETURN" as on select to v do instead select a from t;
"#), @r#"
    error: rule `_RETURN` on `v` already exists
      ╭▸ 
    5 │ create rule "_RETURN" as on select to v do instead select a from t;
      ╰╴            ━━━━━━━━━
    "#);
}

#[test]
fn rule_cycle() {
    assert_snapshot!(check("
create table t (a int);
create rule r as on insert
  to t
  do also insert into t values (new.a);
insert into t values (1);
create view v as
  select 1 as a;
create rule rr as on update
  to v
  do instead update v set a = new.a;
update v set a = 2;"), @"
    error: infinite recursion in rules on `t`
      ╭▸ 
    6 │ insert into t values (1);
      ╰╴            ━
    error: infinite recursion in rules on `v`
       ╭▸ 
    12 │ update v set a = 2;
       ╰╴       ━
    ");
}

#[test]
fn rule_where_sees_event_relations() {
    assert_snapshot!(check("
create table t (a int);
create table t2 (a int);
create rule r1 as on insert to t where a < 100 do instead insert into t2 values (new.a);
create rule r2 as on delete to t where a < 100 do instead nothing;
create rule r3 as on update to t where a < 100 do instead nothing;
create rule r4 as on insert to t where old.a < 100 do instead nothing;
"), @"
    error: column `a` is ambiguous
      ╭▸ 
    6 │ create rule r3 as on update to t where a < 100 do instead nothing;
      │                                        ━
      │
      ├ note: `a` could refer to `old.a`
      ╰ note: `a` could also refer to `new.a`
    error: table `old` is not in the `from` clause
      ╭▸ 
    7 │ create rule r4 as on insert to t where old.a < 100 do instead nothing;
      ╰╴                                       ━━━
    ");
}

#[test]
fn rule_values_new_star() {
    assert_snapshot!(check("
create table t (a int, b text);
create view v as select * from t;
create table log (a int, b text);
create rule r as on update to v do also insert into log values (new.*);
create rule r2 as on update to v do also insert into log values (old.*, 1);
"), @"
    error: `insert` has 3 expressions but 2 target columns
      ╭▸ 
    6 │ create rule r2 as on update to v do also insert into log values (old.*, 1);
      ╰╴                                                                        ━
    ");
}

#[test]
fn conditional_rule_action() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
);
create rule r as on update
  to t
    where new.a > 1
  do instead notify x;
create rule s as on update
  to t
    where new.a > 1
  do also (
    select 1;
    notify y
  );

create rule q as on update
  to t
  do instead notify x;
create rule w as on update
  to t
    where new.a > 1
  do also select 1;
"), @"
    error: rules with `where` conditions can only have `select`, `insert`, `update`, or `delete` actions
      ╭▸ 
    9 │   do instead notify x;
      ╰╴             ━━━━━━━━━
    error: rules with `where` conditions can only have `select`, `insert`, `update`, or `delete` actions
       ╭▸ 
    15 │     notify y
       ╰╴    ━━━━━━━━
    ");
}

#[test]
fn rule_old_new_in_with() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
);
create table u (a int);
create rule r as on update
  to t
  do instead with x as (
    select old.a
  )
  insert into u
  select a from x;
create rule s as on insert
  to t
  do also with x as (
    select new.a
  )
  insert into u
  select a from x;

create rule q as on update
  to t
  do instead with x as (
    select 1 as a
  )
  insert into u
  select old.a from x;
"), @"
    error: cannot refer to `old` within a `with` query
       ╭▸ 
    10 │     select old.a
       ╰╴           ━━━
    error: cannot refer to `new` within a `with` query
       ╭▸ 
    17 │     select new.a
       ╰╴           ━━━
    ");
}

#[test]
fn rule_old_new_in_set_operation() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
);
create table u (a int);
create rule r as on update
  to t
  do instead select new.a union select 1;
create rule s as on update
  to t
  do instead insert into u select new.a union select 1;

create rule q as on update
  to t
  do instead select 1 union select 2;
create rule w as on update
  to t
  do instead select new.a;
"), @"
    error: set operation members in rule actions cannot refer to `new`
      ╭▸ 
    9 │   do instead select new.a union select 1;
      ╰╴                    ━━━
    error: set operation members in rule actions cannot refer to `new`
       ╭▸ 
    12 │   do instead insert into u select new.a union select 1;
       ╰╴                                  ━━━
    ");
}

#[test]
fn rule_returning_list_types() {
    assert_snapshot!(check("
create table t (
  a int,
  b text
);
create view v as
  select * from t;
create rule r as on insert
  to v
  do instead insert into t values (new.a, new.b) returning b, a;
create rule r2 as on update
  to v
  do instead update t set a = new.a returning a;
create rule r3 as on delete
  to v
  do instead delete from t where a = old.a returning a, b, a;

create view w as
  select * from t;
create rule r4 as on insert
  to w
  do instead insert into t values (new.a, new.b) returning a, b;
"), @"
    error: `returning` entry 1 does not match the type of column `a`
       ╭▸ 
    10 │   do instead insert into t values (new.a, new.b) returning b, a;
       │                                                  ━━━━━━━━━━━━━━
       │
       ╰ note: expected `int4`, found `text`
    error: rule `returning` list has too few entries
       ╭▸ 
    13 │   do instead update t set a = new.a returning a;
       │                                     ━━━━━━━━━━━
       │
       ╰ note: the relation has 2 columns, but `returning` lists 1
    error: rule `returning` list has too many entries
       ╭▸ 
    16 │   do instead delete from t where a = old.a returning a, b, a;
       │                                            ━━━━━━━━━━━━━━━━━
       │
       ╰ note: the relation has 2 columns, but `returning` lists 3
    ");
}

#[test]
fn rule_returning_support() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
);
create table u (
  a int,
  b int
);
create rule r as on update
  to t
  do instead nothing;
update t set a = 1 returning a;
create rule s as on delete
  to t
  do instead delete from u where a = old.a;
delete from t returning a;

update t set a = 1;
create rule q as on insert
  to t
  do instead insert into u values (new.a, new.b) returning *;
insert into t values (1, 2) returning a;
create rule w as on insert
  to u
  do also notify x;
insert into u values (1, 2) returning a;
"), @"
    error: cannot use `update returning` on `t` because a `do instead` rule rewrites it without `returning`
       ╭▸ 
    13 │ update t set a = 1 returning a;
       │        ━
       │
       ╰ help: add a `returning` clause to the `do instead` rule
    error: cannot use `delete returning` on `t` because a `do instead` rule rewrites it without `returning`
       ╭▸ 
    17 │ delete from t returning a;
       │             ━
       │
       ╰ help: add a `returning` clause to the `do instead` rule
    ");
}

#[test]
fn rule_data_modifying_with() {
    assert_snapshot!(check("
create table log (a int);
create table t1 (a int);
create rule r as on insert
  to t1
  do instead nothing;
with q as (
  insert into t1 values (1)
)
select 1;
create table t2 (a int);
create rule s as on delete
  to t2
  do also delete from log;
with q as (
  delete from t2
)
select 1;
create table t3 (a int);
create rule c as on update
  to t3
    where old.a > 0
  do instead update log set a = 1;
with q as (
  update t3 set a = 1
)
select 1;
create table t4 (a int);
create rule m as on insert
  to t4
  do instead (
    insert into log values (1);
    insert into log values (2)
  );
with q as (
  insert into t4 values (1)
)
select 1;

create table t5 (a int);
create rule i as on insert
  to t5
  do instead insert into log values (new.a);
with q as (
  insert into t5 values (1)
)
select 1;
"), @"
    error: cannot use this statement in `with` because rule `r` rewrites it
      ╭▸ 
    8 │   insert into t1 values (1)
      │               ━━
      │
      ╰ note: `do instead nothing` rules are not supported for data-modifying statements in `with`
    error: cannot use this statement in `with` because rule `s` rewrites it
       ╭▸ 
    16 │   delete from t2
       │               ━━
       │
       ╰ note: `do also` rules are not supported for data-modifying statements in `with`
    error: cannot use this statement in `with` because rule `c` rewrites it
       ╭▸ 
    25 │   update t3 set a = 1
       │          ━━
       │
       ╰ note: conditional `do instead` rules are not supported for data-modifying statements in `with`
    error: cannot use this statement in `with` because rule `m` rewrites it
       ╭▸ 
    36 │   insert into t4 values (1)
       │               ━━
       │
       ╰ note: multi-statement `do instead` rules are not supported for data-modifying statements in `with`
    ");
}

#[test]
fn rule_with_multiple_queries() {
    assert_snapshot!(check("
create table log (a int);
create table t (
  a int,
  b int
);
create rule r as on insert
  to t
  do also insert into log values (new.a);
with w as (
  select 1 as a
)
insert into t
select a, a from w;

insert into t values (1, 1);
create table u (a int);
create rule s as on insert
  to u
  do instead insert into log values (new.a);
with w as (
  select 1 as a
)
insert into u
select a from w;
"), @"
    error: cannot use `with` here because rules on `t` rewrite this statement into multiple statements
       ╭▸ 
    10 │ ┏ with w as (
    11 │ ┃   select 1 as a
    12 │ ┃ )
       ╰╴┗━┛
    ");
}

#[test]
fn rule_with_name_conflict() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
);
create table u (a int);
create rule r as on update
  to t
  do also with w as (
    select 1
  )
  insert into u
  values (1);
with w as (
  select 1
)
update t
set a = 1;

update t set a = 1;
"), @"
    error: `with` query `w` is also defined in an action of rule `r`
       ╭▸ 
    14 │ with w as (
       │      ━
       │
       ╰ help: rename the `with` query
    ");
}

#[test]
fn rule_new_multiple_assignment() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
);
create table u (a int);
create rule r as on update
  to t
  do also insert into u values (new.a);
update t set (a, b) = (select 1, 2);

update t set (a, b) = (1, 2);
update t set a = 1, b = 2;
update t set (b) = (select 2);
"), @"
    error: rule `r` reads `new.a`, which this multiple assignment sets
       ╭▸ 
    10 │ update t set (a, b) = (select 1, 2);
       │               ━
       │
       ├ note: `new` in `on update` rules cannot reference columns assigned from a multi-column subquery
       ╰ help: assign the column separately
    ");
}

#[test]
fn rule_infinite_recursion() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
);
create rule r as on insert
  to t
  do also insert into t values (1);
insert into t values (1);
create table x (a int);
create table y (a int);
create rule rx as on delete
  to x
  do also delete from y;
create rule ry as on delete
  to y
  do also delete from x;
delete from x;

create table u (a int);
create table log (a int);
create rule ru as on insert
  to u
  do also insert into log values (new.a);
insert into u values (1);
"), @"
    error: infinite recursion in rules on `t`
      ╭▸ 
    9 │ insert into t values (1);
      ╰╴            ━
    error: infinite recursion in rules on `x`
       ╭▸ 
    18 │ delete from x;
       ╰╴            ━
    ");
}

#[test]
fn rule_relation_not_available() {
    assert_snapshot!(check(r#"
create table t (a int);
create table l (a int);
create view v as select a from t;

create rule r1 as on insert to t do also insert into l values (old.a);
create rule r2 as on delete to t do also insert into l values (new.a);
create or replace rule "_RETURN" as on select to v do instead select new.a;

create rule r3 as on update to t do also insert into l values (new.a + old.a);
"#), @r#"
    error: `on insert` rules cannot use `old`
      ╭▸ 
    6 │ create rule r1 as on insert to t do also insert into l values (old.a);
      ╰╴                                                               ━━━
    error: `on delete` rules cannot use `new`
      ╭▸ 
    7 │ create rule r2 as on delete to t do also insert into l values (new.a);
      ╰╴                                                               ━━━
    error: `on select` rules cannot use `new`
      ╭▸ 
    8 │ create or replace rule "_RETURN" as on select to v do instead select new.a;
      ╰╴                                                                     ━━━
    "#);
}

#[test]
fn conditional_rule_set_operation() {
    assert_snapshot!(check("
create table t (a int);

create rule r1 as on insert to t where new.a > 0 do instead select 1 union select 2;

create rule r2 as on insert to t do instead select 1 union select 2;
"), @"
    error: conditional rules cannot use `union`, `intersect`, or `except`
      ╭▸ 
    4 │ create rule r1 as on insert to t where new.a > 0 do instead select 1 union select 2;
      ╰╴                                                            ━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn rule_returning() {
    assert_snapshot!(check("
create table t (a int);
create table l (a int);

create rule r1 as on insert to t do also insert into l values (new.a) returning *;
create rule r2 as on insert to t where new.a > 0 do instead insert into l values (new.a) returning *;

create rule r3 as on insert to t do instead insert into l values (new.a) returning *;
"), @"
    error: `returning` is only supported in `do instead` rules
      ╭▸ 
    5 │ create rule r1 as on insert to t do also insert into l values (new.a) returning *;
      ╰╴                                                                      ━━━━━━━━━━━
    error: `returning` is not supported in conditional rules
      ╭▸ 
    6 │ create rule r2 as on insert to t where new.a > 0 do instead insert into l values (new.a) returning *;
      ╰╴                                                                                         ━━━━━━━━━━━
    ");
}
