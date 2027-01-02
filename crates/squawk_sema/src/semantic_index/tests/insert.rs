use insta::assert_snapshot;

use super::check;

#[test]
fn insert() {
    assert_snapshot!(check("
create table t(a int, b int);
create table u(c int);
insert into t values (1, 2);
insert into t(a, z) values (1, 2);
insert into t select c, x from u;
insert into t default values returning a, y;
insert into missing values (1);
"), @"
    error: cannot find column `t.z`
      ╭▸ 
    5 │ insert into t(a, z) values (1, 2);
      │                  ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    5 - insert into t(a, z) values (1, 2);
    5 + insert into t(a, a) values (1, 2);
      ╰╴
    error: cannot find column `x`
      ╭▸ 
    6 │ insert into t select c, x from u;
      │                         ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    6 - insert into t select c, x from u;
    6 + insert into t select c, c from u;
      ╰╴
    error: cannot find column `y`
      ╭▸ 
    7 │ insert into t default values returning a, y;
      │                                           ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    7 - insert into t default values returning a, y;
    7 + insert into t default values returning a, a;
      ╰╴
    error: cannot find relation `missing`
      ╭▸ 
    8 │ insert into missing values (1);
      ╰╴            ━━━━━━━
    ");
}

#[test]
fn insert_values_cannot_see_target() {
    assert_snapshot!(check("
create table t(a int);
insert into t values (a);
insert into t select t.a;
"), @"
    error: cannot find column `a`
      ╭▸ 
    3 │ insert into t values (a);
      ╰╴                      ━
    error: table `t` is not in the `from` clause
      ╭▸ 
    4 │ insert into t select t.a;
      ╰╴                     ━
    ");
}

#[test]
fn insert_target_is_not_a_cte() {
    assert_snapshot!(check("
with t as (select 1 a)
insert into t values (1);
"), @"
    error: cannot find relation `t`
      ╭▸ 
    3 │ insert into t values (1);
      ╰╴            ━
    ");
}

#[test]
fn insert_in_cte() {
    assert_snapshot!(check("
create table t(a int);
with i as (insert into t values (1) returning a)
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
fn insert_with_cte_source() {
    assert_snapshot!(check("
create table t(a int);
with v as (select 1 x)
insert into t select x, y from v;
"), @"
    error: cannot find column `y`
      ╭▸ 
    4 │ insert into t select x, y from v;
      │                         ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    4 - insert into t select x, y from v;
    4 + insert into t select x, x from v;
      ╰╴
    error: `insert` has 2 expressions but 1 target column
      ╭▸ 
    4 │ insert into t select x, y from v;
      ╰╴                        ━
    ");
}

#[test]
fn insert_on_conflict() {
    assert_snapshot!(check("
create table t(a int unique, b int);
insert into t values (1, 2) on conflict (a, z) do nothing;
insert into t values (1, 2) on conflict ((excluded.a)) do nothing;
insert into t values (1, 2) on conflict (a) where b > 0 do update set b = excluded.b + t.b, z = 1 where excluded.y = 1;
insert into t values (1, 2) on conflict (a) do update set b = b;
insert into t values (1, 2) on conflict (a) do update set b = (select b);
insert into t values (1, 2) on conflict (a) do update set (a, b) = (excluded.a, excluded.b) returning excluded.a;
"), @"
    error: cannot find column `z`
      ╭▸ 
    3 │ insert into t values (1, 2) on conflict (a, z) do nothing;
      │                                             ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    3 - insert into t values (1, 2) on conflict (a, z) do nothing;
    3 + insert into t values (1, 2) on conflict (a, a) do nothing;
      ╰╴
    error: table `excluded` is not in the `from` clause
      ╭▸ 
    4 │ insert into t values (1, 2) on conflict ((excluded.a)) do nothing;
      ╰╴                                          ━━━━━━━━
    error: cannot find column `t.z`
      ╭▸ 
    5 │ insert into t values (1, 2) on conflict (a) where b > 0 do update set b = excluded.b + t.b, z = 1 where excluded.y = 1;
      │                                                                                             ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    5 - insert into t values (1, 2) on conflict (a) where b > 0 do update set b = excluded.b + t.b, z = 1 where excluded.y = 1;
    5 + insert into t values (1, 2) on conflict (a) where b > 0 do update set b = excluded.b + t.b, a = 1 where excluded.y = 1;
      ╰╴
    error: cannot find column `excluded.y`
      ╭▸ 
    5 │ insert into t values (1, 2) on conflict (a) where b > 0 do update set b = excluded.b + t.b, z = 1 where excluded.y = 1;
      │                                                                                                                  ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    5 - insert into t values (1, 2) on conflict (a) where b > 0 do update set b = excluded.b + t.b, z = 1 where excluded.y = 1;
    5 + insert into t values (1, 2) on conflict (a) where b > 0 do update set b = excluded.b + t.b, z = 1 where excluded.a = 1;
      ╰╴
    error: column `b` is ambiguous
      ╭▸ 
    6 │ insert into t values (1, 2) on conflict (a) do update set b = b;
      │                                                               ━
      │
      ├ note: `b` could refer to `t.b`
      ╰ note: `b` could also refer to `excluded.b`
    error: column `b` is ambiguous
      ╭▸ 
    7 │ insert into t values (1, 2) on conflict (a) do update set b = (select b);
      │                                                                       ━
      │
      ├ note: `b` could refer to `t.b`
      ╰ note: `b` could also refer to `excluded.b`
    error: table `excluded` is not in the `from` clause
      ╭▸ 
    8 │ insert into t values (1, 2) on conflict (a) do update set (a, b) = (excluded.a, excluded.b) returning excluded.a;
      ╰╴                                                                                                      ━━━━━━━━
    ");
}

#[test]
fn insert_alias() {
    assert_snapshot!(check("
create table t(a int unique);
insert into t as x values (1) on conflict (a) do update set a = x.a + t.a returning x.a;
"), @"
    error: table `t` is not in the `from` clause
      ╭▸ 
    3 │ insert into t as x values (1) on conflict (a) do update set a = x.a + t.a returning x.a;
      │                                                                       ━
      ╰╴
    help: reference the table alias instead
      ╭╴
    3 - insert into t as x values (1) on conflict (a) do update set a = x.a + t.a returning x.a;
    3 + insert into t as x values (1) on conflict (a) do update set a = x.a + x.a returning x.a;
      ╰╴
    ");
}

#[test]
fn on_conflict_do_select_for_update_of_excluded() {
    assert_snapshot!(check("
create table t (a int primary key);
insert into t values (1) on conflict (a) do select for update of excluded returning *;
"), @"
    error: table `excluded` is not in the `from` clause
      ╭▸ 
    3 │ insert into t values (1) on conflict (a) do select for update of excluded returning *;
      ╰╴                                                                 ━━━━━━━━
    ");
}

#[test]
fn duplicate_target_column() {
    assert_snapshot!(check("
create table t (a int[], b int);
insert into t (a, a) values (1, 2);
insert into t (a, a[2]) values ('{1}', 2);
insert into t (a[1], a[2]) values (1, 2);
"), @"
    error: column `a` specified more than once
      ╭▸ 
    3 │ insert into t (a, a) values (1, 2);
      ╰╴                  ━
    error: column `a` specified more than once
      ╭▸ 
    4 │ insert into t (a, a[2]) values ('{1}', 2);
      ╰╴                  ━━━━
    ");
}

#[test]
fn insert_column_count_mismatch() {
    assert_snapshot!(check("
create table t (a int, b int);
create table u (a int, b int, c int);
insert into t (a) values (1, 2);
insert into t (a, b) values (1);
insert into t values (1, 2, 3);
insert into t values (default, default, default);
insert into t select 1, 2, 3;
insert into t (a, b) select 1;
insert into t (a, b) values ((1, 2));
insert into t select * from u;
insert into t values (1);
insert into t (a, b) values (1, 2), (3, 4);
insert into t select * from t;
insert into t (a, b) select * from t;
insert into t default values;
insert into t select * from missing;
insert into missing values (1, 2, 3);
insert into missing (a) values (1, 2);
"), @"
    error: `insert` has 2 expressions but 1 target column
      ╭▸ 
    4 │ insert into t (a) values (1, 2);
      ╰╴                             ━
    error: `insert` has 2 target columns but 1 expression
      ╭▸ 
    5 │ insert into t (a, b) values (1);
      ╰╴                  ━
    error: `insert` has 3 expressions but 2 target columns
      ╭▸ 
    6 │ insert into t values (1, 2, 3);
      ╰╴                            ━
    error: `insert` has 3 expressions but 2 target columns
      ╭▸ 
    7 │ insert into t values (default, default, default);
      ╰╴                                        ━━━━━━━
    error: `insert` has 3 expressions but 2 target columns
      ╭▸ 
    8 │ insert into t select 1, 2, 3;
      ╰╴                           ━
    error: `insert` has 2 target columns but 1 expression
      ╭▸ 
    9 │ insert into t (a, b) select 1;
      ╰╴                  ━
    error: `insert` has 2 target columns but 1 expression
       ╭▸ 
    10 │ insert into t (a, b) values ((1, 2));
       │                   ━
       ╰╴
    help: remove the extra parentheses
       ╭╴
    10 - insert into t (a, b) values ((1, 2));
    10 + insert into t (a, b) values (1, 2);
       ╰╴
    error: mismatched types for column `a`
       ╭▸ 
    10 │ insert into t (a, b) values ((1, 2));
       │                              ━━━━━━
       │
       ╰ note: expected `int4`, found `record`
    error: `insert` has 3 expressions but 2 target columns
       ╭▸ 
    11 │ insert into t select * from u;
       ╰╴              ━━━━━━━━━━━━━━━
    error: cannot find relation `missing`
       ╭▸ 
    17 │ insert into t select * from missing;
       ╰╴                            ━━━━━━━
    error: cannot find relation `missing`
       ╭▸ 
    18 │ insert into missing values (1, 2, 3);
       ╰╴            ━━━━━━━
    error: cannot find relation `missing`
       ╭▸ 
    19 │ insert into missing (a) values (1, 2);
       ╰╴            ━━━━━━━
    error: `insert` has 2 expressions but 1 target column
       ╭▸ 
    19 │ insert into missing (a) values (1, 2);
       ╰╴                                   ━
    ");
}

#[test]
fn on_conflict_partial_index() {
    assert_snapshot!(check("
create table t (
  email text,
  deleted_at timestamptz,
  tenant int
);
create unique index on t (email) where deleted_at is null;
create unique index on t (tenant);
create unique index on t (tenant) where deleted_at is null;

insert into t values ('a') on conflict (email) do nothing;

insert into t values ('a') on conflict (email) do update set tenant = 1;

insert into t
values ('a')
on conflict (email) where deleted_at is null do nothing;

insert into t values ('a') on conflict (tenant) do nothing;
"), @"
    error: no unique or exclusion constraint matches the `on conflict` target
       ╭▸ 
    11 │ insert into t values ('a') on conflict (email) do nothing;
       ╰╴                                       ━━━━━━━
    error: no unique or exclusion constraint matches the `on conflict` target
       ╭▸ 
    13 │ insert into t values ('a') on conflict (email) do update set tenant = 1;
       ╰╴                                       ━━━━━━━
    ");
}

#[test]
fn on_conflict_exclusion_constraint() {
    assert_snapshot!(check("
create table ex (
  a int,
  b int unique,
  exclude using btree (a with =)
);

alter table ex add constraint ex_b_excl exclude using btree (b with =);

insert into ex
values (1)
on conflict on constraint ex_a_excl do update set a = 2;

insert into ex
values (1)
on conflict on constraint ex_b_excl do update set a = 2;

insert into ex
values (1)
on conflict on constraint ex_a_excl do select
returning *;

insert into ex values (1) on conflict on constraint ex_a_excl do nothing;

insert into ex
values (1)
on conflict on constraint ex_b_key do update set a = 2;

create function f() returns void
  language sql
  as $$
  insert into ex values (1) on conflict on constraint ex_a_excl do update set a = 2;
$$;
"), @"
    error: `on conflict do update` is not supported for exclusion constraints
       ╭▸ 
    12 │ on conflict on constraint ex_a_excl do update set a = 2;
       ╰╴                          ━━━━━━━━━
    error: `on conflict do update` is not supported for exclusion constraints
       ╭▸ 
    16 │ on conflict on constraint ex_b_excl do update set a = 2;
       ╰╴                          ━━━━━━━━━
    error: `on conflict do select` is not supported for exclusion constraints
       ╭▸ 
    20 │ on conflict on constraint ex_a_excl do select
       ╰╴                          ━━━━━━━━━
    ");
}

#[test]
fn on_conflict_on_deferrable_constraint() {
    assert_snapshot!(check("
create table t (
  a int,
  b int default 0,
  c int,
  constraint t_a unique (a) deferrable,
  constraint t_b primary key (b) deferrable initially deferred,
  constraint t_c unique (c) not deferrable
);

create table ex (
  a int,
  constraint ex_a exclude using btree (a with =) deferrable
);

insert into t values (1) on conflict on constraint t_a do nothing;

insert into t values (1) on conflict on constraint t_b do update set a = 1;

insert into t values (1) on conflict on constraint t_c do nothing;

insert into ex values (1) on conflict on constraint ex_a do nothing;

insert into ex values (1) on conflict on constraint ex_a do update set a = 1;

create function f() returns void
  language sql
  as $$
  insert into t values (1) on conflict on constraint t_a do nothing;
$$;
"), @"
    error: deferrable constraints cannot be used as conflict targets
       ╭▸ 
    16 │ insert into t values (1) on conflict on constraint t_a do nothing;
       ╰╴                                                   ━━━
    error: deferrable constraints cannot be used as conflict targets
       ╭▸ 
    18 │ insert into t values (1) on conflict on constraint t_b do update set a = 1;
       ╰╴                                                   ━━━
    error: deferrable constraints cannot be used as conflict targets
       ╭▸ 
    22 │ insert into ex values (1) on conflict on constraint ex_a do nothing;
       ╰╴                                                    ━━━━
    error: `on conflict do update` is not supported for exclusion constraints
       ╭▸ 
    24 │ insert into ex values (1) on conflict on constraint ex_a do update set a = 1;
       ╰╴                                                    ━━━━
    ");
}

#[test]
fn on_conflict_on_constraint_without_index() {
    assert_snapshot!(check("
create table p (id int primary key);

create table t (
  a int primary key,
  b int,
  c int not null default 0,
  constraint t_b check (b > 0),
  constraint t_fk foreign key (b) references p
);

insert into t values (1) on conflict on constraint t_b do nothing;

insert into t values (1) on conflict on constraint t_fk do update set b = 1;

insert into t values (1) on conflict on constraint t_c_not_null do nothing;

insert into t values (1) on conflict on constraint t_pkey do nothing;
"), @"
    error: constraint in `on conflict` clause has no associated index
       ╭▸ 
    12 │ insert into t values (1) on conflict on constraint t_b do nothing;
       │                                                    ━━━
       │
       ╰ note: only primary key, unique, and exclusion constraints can be used with `on conflict on constraint`
    error: constraint in `on conflict` clause has no associated index
       ╭▸ 
    14 │ insert into t values (1) on conflict on constraint t_fk do update set b = 1;
       │                                                    ━━━━
       │
       ╰ note: only primary key, unique, and exclusion constraints can be used with `on conflict on constraint`
    error: constraint in `on conflict` clause has no associated index
       ╭▸ 
    16 │ insert into t values (1) on conflict on constraint t_c_not_null do nothing;
       │                                                    ━━━━━━━━━━━━
       │
       ╰ note: only primary key, unique, and exclusion constraints can be used with `on conflict on constraint`
    ");
}

#[test]
fn on_conflict_with_rules() {
    assert_snapshot!(check("
create table t (a int primary key);
create rule r as on update to t do instead nothing;
insert into t values (1) on conflict do nothing;

create table i (a int primary key);
create rule r as on insert to i do also notify x;
insert into i values (1) on conflict (a) do update set a = 2;

create table n (a int primary key);
create rule r1 as on insert to n do instead nothing;
create rule r2 as on insert to n do also nothing;
create rule r3 as on delete to n do also notify x;
insert into n values (1) on conflict do nothing;

create table d (a int primary key);
create rule r as on update to d do also notify x;
drop rule r on d;
insert into d values (1) on conflict do nothing;

create table b (a int primary key);

create view v as select * from b;
create rule r as on insert to v do also notify x;
create rule r2 as on update to v do also notify x;
insert into v values (1) on conflict do nothing;

create view w as select * from b;
create rule r as on insert to w do instead insert into t values (new.a);
insert into w values (1) on conflict do nothing;

create view u as select * from b;
create rule r as on insert to u do instead nothing;
create rule r2 as on update to u do also notify x;
insert into u values (1) on conflict do nothing;
"), @"
    error: `insert` with `on conflict` cannot be used on a table with `insert` or `update` rules
      ╭▸ 
    4 │ insert into t values (1) on conflict do nothing;
      │                          ━━━━━━━━━━━
      │
      ╰ note: `t` has an `on update` rule `r`
    error: `insert` with `on conflict` cannot be used on a table with `insert` or `update` rules
      ╭▸ 
    8 │ insert into i values (1) on conflict (a) do update set a = 2;
      │                          ━━━━━━━━━━━
      │
      ╰ note: `i` has an `on insert` rule `r`
    error: `insert` with `on conflict` cannot be used on a table with `insert` or `update` rules
       ╭▸ 
    30 │ insert into w values (1) on conflict do nothing;
       │                          ━━━━━━━━━━━
       │
       ╰ note: `w` has an `on insert` rule `r`
    error: `insert` with `on conflict` cannot be used on a table with `insert` or `update` rules
       ╭▸ 
    35 │ insert into u values (1) on conflict do nothing;
       │                          ━━━━━━━━━━━
       │
       ╰ note: `u` has an `on update` rule `r2`
    ");
}

#[test]
fn on_conflict_with_disabled_rules() {
    assert_snapshot!(check("
create table t1 (a int primary key);
create rule r as on insert
  to t1
  do also notify x;
alter table t1 disable rule r;
insert into t1 values (1) on conflict do nothing;

create table t2 (a int primary key);
create rule r as on update
  to t2
  do also notify x;
alter table t2 disable rule r;
insert into t2 values (1) on conflict do nothing;

create table t3 (a int primary key);
create rule r as on insert
  to t3
  do also notify x;
alter table t3 enable replica rule r;
insert into t3 values (1) on conflict do nothing;

create table t4 (a int primary key);
create rule r as on insert
  to t4
  do also notify x;
alter table t4 enable always rule r;
insert into t4 values (1) on conflict do nothing;

create table t5 (a int primary key);
create rule r as on insert
  to t5
  do also notify x;
alter table t5 disable rule r;
alter table t5 enable rule r;
insert into t5 values (1) on conflict do nothing;

create table t6 (a int primary key);
create rule r as on insert
  to t6
  do also notify x;
begin;
alter table t6 disable rule r;
rollback;
insert into t6 values (1) on conflict do nothing;

create table t7 (a int primary key);
create rule r as on insert
  to t7
  do also notify x;
alter table t7 disable rule r;
create or replace rule r as on insert
  to t7
  do also notify y;
insert into t7 values (1) on conflict do nothing;

create table t8 (a int primary key);
create rule r as on insert
  to t8
  do also notify x;
alter table t8 disable rule r;
alter rule r on t8 rename to r2;
insert into t8 values (1) on conflict do nothing;
"), @"
    error: `insert` with `on conflict` cannot be used on a table with `insert` or `update` rules
       ╭▸ 
    14 │ insert into t2 values (1) on conflict do nothing;
       │                           ━━━━━━━━━━━
       │
       ╰ note: `t2` has an `on update` rule `r`
    error: `insert` with `on conflict` cannot be used on a table with `insert` or `update` rules
       ╭▸ 
    28 │ insert into t4 values (1) on conflict do nothing;
       │                           ━━━━━━━━━━━
       │
       ╰ note: `t4` has an `on insert` rule `r`
    error: `insert` with `on conflict` cannot be used on a table with `insert` or `update` rules
       ╭▸ 
    36 │ insert into t5 values (1) on conflict do nothing;
       │                           ━━━━━━━━━━━
       │
       ╰ note: `t5` has an `on insert` rule `r`
    error: `insert` with `on conflict` cannot be used on a table with `insert` or `update` rules
       ╭▸ 
    45 │ insert into t6 values (1) on conflict do nothing;
       │                           ━━━━━━━━━━━
       │
       ╰ note: `t6` has an `on insert` rule `r`
    ");
}

#[test]
fn on_conflict_whole_row() {
    assert_snapshot!(check("
create table t (a int primary key);

insert into t values (1) on conflict (t) do nothing;

insert into t as x values (1) on conflict (x) do nothing;

insert into t values (1) on conflict ((t)) do nothing;

insert into t values (1) on conflict (a, t) do nothing;

insert into t values (1) on conflict (t) do update set a = 1;

insert into t values (1) on conflict (a) where t is not null do nothing;

create table c (t int primary key);
insert into c values (1) on conflict (t) do nothing;
"), @"
    error: whole-row conflict targets are not supported
      ╭▸ 
    4 │ insert into t values (1) on conflict (t) do nothing;
      │                                       ━
      │
      ╰ help: list the columns of a unique index instead
    error: whole-row conflict targets are not supported
      ╭▸ 
    6 │ insert into t as x values (1) on conflict (x) do nothing;
      │                                            ━
      │
      ╰ help: list the columns of a unique index instead
    error: whole-row conflict targets are not supported
      ╭▸ 
    8 │ insert into t values (1) on conflict ((t)) do nothing;
      │                                        ━
      │
      ╰ help: list the columns of a unique index instead
    error: whole-row conflict targets are not supported
       ╭▸ 
    10 │ insert into t values (1) on conflict (a, t) do nothing;
       │                                          ━
       │
       ╰ help: list the columns of a unique index instead
    error: whole-row conflict targets are not supported
       ╭▸ 
    12 │ insert into t values (1) on conflict (t) do update set a = 1;
       │                                       ━
       │
       ╰ help: list the columns of a unique index instead
    ");
}

#[test]
fn on_conflict_system_catalog() {
    assert_snapshot!(check("
insert into pg_class (oid) values (1) on conflict do nothing;

insert into pg_catalog.pg_namespace (oid, nspname) values (1, 'x') on conflict (oid) do nothing;

insert into information_schema.sql_features (feature_id) values ('x') on conflict do nothing;
insert into information_schema.sql_features (feature_id) values ('x') on conflict (feature_id) do nothing;
insert into pg_catalog.pg_namespace (oid, nspname) values (1, 'x') on conflict (nspowner) do nothing;
"), @"
    error: `on conflict` is not supported for system catalog tables
      ╭▸ 
    2 │ insert into pg_class (oid) values (1) on conflict do nothing;
      ╰╴                                      ━━━━━━━━━━━
    error: `on conflict` is not supported for system catalog tables
      ╭▸ 
    4 │ insert into pg_catalog.pg_namespace (oid, nspname) values (1, 'x') on conflict (oid) do nothing;
      ╰╴                                                                   ━━━━━━━━━━━
    error: no unique or exclusion constraint matches the `on conflict` target
      ╭▸ 
    7 │ insert into information_schema.sql_features (feature_id) values ('x') on conflict (feature_id) do nothing;
      ╰╴                                                                                  ━━━━━━━━━━━━
    error: `on conflict` is not supported for system catalog tables
      ╭▸ 
    8 │ insert into pg_catalog.pg_namespace (oid, nspname) values (1, 'x') on conflict (nspowner) do nothing;
      ╰╴                                                                   ━━━━━━━━━━━
    ");
}

#[test]
fn on_conflict_foreign_table() {
    assert_snapshot!(check("
create function h() returns fdw_handler
  language c
  as 'h';
create foreign data wrapper w handler h;
create server s foreign data wrapper w;
create foreign table ft (
  a int not null,
  b int
)
  server s;

insert into ft values (1) on conflict (a) do update set a = 1;

insert into ft values (1) on conflict ((a + 1)) do nothing;

insert into ft values (1) on conflict do nothing;
"), @"
    error: no unique or exclusion constraint matches the `on conflict` target
       ╭▸ 
    13 │ insert into ft values (1) on conflict (a) do update set a = 1;
       │                                       ━━━
       │
       ╰ note: foreign tables cannot have unique or exclusion constraints
    error: no unique or exclusion constraint matches the `on conflict` target
       ╭▸ 
    15 │ insert into ft values (1) on conflict ((a + 1)) do nothing;
       │                                       ━━━━━━━━━
       │
       ╰ note: foreign tables cannot have unique or exclusion constraints
    ");
}

#[test]
fn on_conflict_do_select_without_returning() {
    assert_snapshot!(check("
create table t (a int primary key);

insert into t values (1) on conflict (a) do select;

insert into t values (1) on conflict (a) do select for update where t.a > 0;

insert into t values (1) on conflict (a) do select returning *;
"), @"
    error: `on conflict do select` requires a `returning` clause
      ╭▸ 
    4 │ insert into t values (1) on conflict (a) do select;
      │                                          ━━━━━━━━━
      ╰╴
    help: add a `returning` clause to return the conflicting rows
      ╭╴
    4 │ insert into t values (1) on conflict (a) do select returning *;
      ╰╴                                                   +++++++++++
    error: `on conflict do select` requires a `returning` clause
      ╭▸ 
    6 │ insert into t values (1) on conflict (a) do select for update where t.a > 0;
      │                                          ━━━━━━━━━
      ╰╴
    help: add a `returning` clause to return the conflicting rows
      ╭╴
    6 │ insert into t values (1) on conflict (a) do select for update where t.a > 0 returning *;
      ╰╴                                                                            +++++++++++
    ");
}

#[test]
fn on_conflict_missing_target() {
    assert_snapshot!(check(r#"
create table t (
  id int primary key,
  b int
);

create table u (
  a int,
  "B c" int,
  unique (a, "B c")
);

create table p (
  a int unique,
  b int default 0
);

alter table p add primary key (b);

create table n (
  a int unique deferrable,
  b int
);

create unique index on n (b) where b > 0;

insert into t values (1) on conflict do update set b = 1;

insert into u values (1) on conflict do update set a = 1;

insert into p values (1) on conflict do update set a = 1;

insert into n values (1) on conflict do update set a = 1;

insert into t values (1) on conflict do select for update returning *;

insert into t values (1) on conflict do nothing;

create function f() returns void
  language sql
  as $$
  insert into t values (1) on conflict do update set b = 1;
$$;
"#), @r#"
    error: `on conflict do update` requires a conflict target
       ╭▸ 
    27 │ insert into t values (1) on conflict do update set b = 1;
       │                          ━━━━━━━━━━━
       ╰╴
    help: specify the columns of a unique key
       ╭╴
    27 │ insert into t values (1) on conflict (id) do update set b = 1;
       ╰╴                                     ++++
    error: `on conflict do update` requires a conflict target
       ╭▸ 
    29 │ insert into u values (1) on conflict do update set a = 1;
       │                          ━━━━━━━━━━━
       ╰╴
    help: specify the columns of a unique key
       ╭╴
    29 │ insert into u values (1) on conflict (a, "B c") do update set a = 1;
       ╰╴                                     ++++++++++
    error: `on conflict do update` requires a conflict target
       ╭▸ 
    31 │ insert into p values (1) on conflict do update set a = 1;
       │                          ━━━━━━━━━━━
       ╰╴
    help: specify the columns of a unique key
       ╭╴
    31 │ insert into p values (1) on conflict (b) do update set a = 1;
       ╰╴                                     +++
    error: `on conflict do update` requires a conflict target
       ╭▸ 
    33 │ insert into n values (1) on conflict do update set a = 1;
       │                          ━━━━━━━━━━━
       │
       ╰ help: specify a conflict target, like `on conflict (column_name)`
    error: `on conflict do select` requires a conflict target
       ╭▸ 
    35 │ insert into t values (1) on conflict do select for update returning *;
       │                          ━━━━━━━━━━━
       ╰╴
    help: specify the columns of a unique key
       ╭╴
    35 │ insert into t values (1) on conflict (id) do select for update returning *;
       ╰╴                                     ++++
    error: `on conflict do update` requires a conflict target
       ╭▸ 
    42 │   insert into t values (1) on conflict do update set b = 1;
       │                            ━━━━━━━━━━━
       │
       ╰ help: specify a conflict target, like `on conflict (column_name)`
    "#);
}

#[test]
fn on_conflict_without_matching_arbiter() {
    assert_snapshot!(check("
create table t (
  id int primary key,
  a int,
  b int,
  c int unique,
  d int,
  e int unique deferrable,
  unique (a, b)
);
create unique index t_d on t (d) where d > 0;
create unique index t_lower on t ((a), (lower(b::text)));
insert into t (id) values (1) on conflict (id) do nothing;
insert into t (id) values (1) on conflict (a) do nothing;
insert into t (id) values (1) on conflict (b, a) do nothing;
insert into t (id) values (1) on conflict (a, b, a) do nothing;
insert into t (id) values (1) on conflict (a, b, c) do nothing;
insert into t (id) values (1) on conflict (c) do update set a = 1;
insert into t (id) values (1) on conflict (d) do nothing;
insert into t (id) values (1) on conflict (d) where d > 0 do nothing;
insert into t (id) values (1) on conflict (e) do nothing;
insert into t (id) values (1) on conflict ((id)) do nothing;
insert into t (id) values (1) on conflict (a, lower(b::text)) do nothing;
drop index t_d;
insert into t (id) values (1) on conflict (d) where d > 0 do nothing;
create table pa (id int primary key) partition by range (id);
create table pa1
  partition of pa
  for values from (0) to (10);
create table pa2 (id int not null);
alter table pa attach partition pa2 for values from (10) to (20);
insert into pa1 values (1) on conflict (id) do nothing;
insert into pa2 values (11) on conflict (id) do nothing;
insert into pa values (1) on conflict (id) do nothing;
create function f() returns void
  language sql
  as $$
  insert into t (id) values (1) on conflict (a) do nothing;
$$;
"), @"
    error: no unique or exclusion constraint matches the `on conflict` target
       ╭▸ 
    14 │ insert into t (id) values (1) on conflict (a) do nothing;
       ╰╴                                          ━━━
    error: no unique or exclusion constraint matches the `on conflict` target
       ╭▸ 
    17 │ insert into t (id) values (1) on conflict (a, b, c) do nothing;
       ╰╴                                          ━━━━━━━━━
    error: no unique or exclusion constraint matches the `on conflict` target
       ╭▸ 
    19 │ insert into t (id) values (1) on conflict (d) do nothing;
       ╰╴                                          ━━━
    error: deferrable constraints cannot be used as conflict targets
       ╭▸ 
    21 │ insert into t (id) values (1) on conflict (e) do nothing;
       ╰╴                                          ━━━
    error: no unique or exclusion constraint matches the `on conflict` target
       ╭▸ 
    25 │ insert into t (id) values (1) on conflict (d) where d > 0 do nothing;
       ╰╴                                          ━━━
    ");
}

#[test]
fn write_identity_columns() {
    assert_snapshot!(check("
create table t (
  id int generated always as identity,
  name text,
  c int generated by default as identity
);
insert into t (id, name) values (1, 'a');
insert into t (id, name) values (default, 'a'), (1, 'b');
insert into t (id, name) values (default, 'a'), (default, 'b');
insert into t values (default, 'x');
insert into t (id) overriding system value values (2);
insert into t (id) overriding user value values (2);
insert into t (id) select 1;
insert into t (c) values (1);
update t set id = 1;
update t set id = default;
update t set (name, id) = ('x', 1);
update t set (name, id) = (select 'x', 1);
update t set c = 5;
insert into t (name) values ('a') on conflict do nothing;
alter table t alter column c  set generated always;
insert into t (c) values (1);
alter table t alter column id  set generated by default;
insert into t (id) values (1);
create view v as
  select * from t;
insert into v (name) values ('a');
"), @"
    error: column `id` can only be set to `default`
      ╭▸ 
    7 │ insert into t (id, name) values (1, 'a');
      │                ━━
      │
      ├ note: `id` is an identity column defined as `generated always`
      ╰ help: use `overriding system value` to insert an explicit value
    help: use `default` to assign the generated value
      ╭╴
    7 - insert into t (id, name) values (1, 'a');
    7 + insert into t (id, name) values (default, 'a');
      ╰╴
    error: column `id` can only be set to `default`
      ╭▸ 
    8 │ insert into t (id, name) values (default, 'a'), (1, 'b');
      │                ━━
      │
      ├ note: `id` is an identity column defined as `generated always`
      ╰ help: use `overriding system value` to insert an explicit value
    help: use `default` to assign the generated value
      ╭╴
    8 - insert into t (id, name) values (default, 'a'), (1, 'b');
    8 + insert into t (id, name) values (default, 'a'), (default, 'b');
      ╰╴
    error: column `id` can only be set to `default`
       ╭▸ 
    13 │ insert into t (id) select 1;
       │                ━━
       │
       ├ note: `id` is an identity column defined as `generated always`
       ╰ help: use `overriding system value` to insert an explicit value
    error: column `id` can only be set to `default`
       ╭▸ 
    15 │ update t set id = 1;
       │              ━━
       │
       ╰ note: `id` is an identity column defined as `generated always`
    help: use `default` to assign the generated value
       ╭╴
    15 - update t set id = 1;
    15 + update t set id = default;
       ╰╴
    error: column `id` can only be set to `default`
       ╭▸ 
    17 │ update t set (name, id) = ('x', 1);
       │                     ━━
       │
       ╰ note: `id` is an identity column defined as `generated always`
    help: use `default` to assign the generated value
       ╭╴
    17 - update t set (name, id) = ('x', 1);
    17 + update t set (name, id) = ('x', default);
       ╰╴
    error: column `id` can only be set to `default`
       ╭▸ 
    18 │ update t set (name, id) = (select 'x', 1);
       │                     ━━
       │
       ╰ note: `id` is an identity column defined as `generated always`
    error: column `c` can only be set to `default`
       ╭▸ 
    22 │ insert into t (c) values (1);
       │                ━
       │
       ├ note: `c` is an identity column defined as `generated always`
       ╰ help: use `overriding system value` to insert an explicit value
    help: use `default` to assign the generated value
       ╭╴
    22 - insert into t (c) values (1);
    22 + insert into t (c) values (default);
       ╰╴
    ");
}

#[test]
fn write_generated_columns() {
    assert_snapshot!(check("
create table t (
  name text,
  b int generated always as (1) stored
);
insert into t values ('a', 1);
insert into t (b) overriding system value values (2);
update t set b = default;
update t set b = 2;
"), @"
    error: column `b` can only be set to `default`
      ╭▸ 
    6 │ insert into t values ('a', 1);
      │                            ━
      │
      ╰ note: `b` is a generated column
    help: use `default` to assign the generated value
      ╭╴
    6 - insert into t values ('a', 1);
    6 + insert into t values ('a', default);
      ╰╴
    error: column `b` can only be set to `default`
      ╭▸ 
    7 │ insert into t (b) overriding system value values (2);
      │                ━
      │
      ╰ note: `b` is a generated column
    help: use `default` to assign the generated value
      ╭╴
    7 - insert into t (b) overriding system value values (2);
    7 + insert into t (b) overriding system value values (default);
      ╰╴
    error: column `b` can only be set to `default`
      ╭▸ 
    9 │ update t set b = 2;
      │              ━
      │
      ╰ note: `b` is a generated column
    help: use `default` to assign the generated value
      ╭╴
    9 - update t set b = 2;
    9 + update t set b = default;
      ╰╴
    ");
}

#[test]
fn on_conflict_with_rules_through_views() {
    assert_snapshot!(check("
create table t (a int primary key);
create rule r as on update to t do instead nothing;
create view v as select * from t;
insert into v values (1) on conflict do nothing;
create view v2 as select * from v where a > 0;
insert into v2 values (1) on conflict do nothing;

create table t2 (a int primary key);
create view v3 as select * from t2;
create rule r3 as on update to v3 do also notify x;
insert into v3 values (1) on conflict do nothing;
create function f() returns trigger
  language plpgsql
  as $$begin return new; end$$;
create trigger tg instead of insert on v3 for each row execute function f();
insert into v3 values (1) on conflict do nothing;

create view v4 as select distinct * from t;
insert into v4 values (1) on conflict do nothing;
create view v5 as select t.a from t join t2 using (a);
insert into v5 values (1) on conflict do nothing;
create view v6 as
  select count(*)::int as a from t;
insert into v6 values (1) on conflict do nothing;
create view v7 as
  select row_number() over ()::int as a from t;
insert into v7 values (1) on conflict do nothing;
create view v8 as
  select generate_series(1, a) as a from t;
insert into v8 values (1) on conflict do nothing;
create view v9 as
  select * from t tablesample system (50);
insert into v9 values (1) on conflict do nothing;
create view v10 as
  select * from t for update;
insert into v10 values (1) on conflict do nothing;
create table u (b int);
create view v11 as
  select (select max(t.a) from u) as a from t;
insert into v11 values (1) on conflict do nothing;
create view v12 as
  select 1 as a from t;
insert into v12 values (1) on conflict do nothing;
create view v13 as
  select t from t;
insert into v13 default values on conflict do nothing;
create view v14 as
  select a + 0 as x, a from t;
insert into v14 (a) values (1) on conflict do nothing;
"), @"
    error: `insert` with `on conflict` cannot be used on a table with `insert` or `update` rules
      ╭▸ 
    5 │ insert into v values (1) on conflict do nothing;
      │                          ━━━━━━━━━━━
      │
      ╰ note: `t` has an `on update` rule `r`
    error: `insert` with `on conflict` cannot be used on a table with `insert` or `update` rules
      ╭▸ 
    7 │ insert into v2 values (1) on conflict do nothing;
      │                           ━━━━━━━━━━━
      │
      ╰ note: `t` has an `on update` rule `r`
    error: `insert` with `on conflict` cannot be used on a table with `insert` or `update` rules
       ╭▸ 
    17 │ insert into v3 values (1) on conflict do nothing;
       │                           ━━━━━━━━━━━
       │
       ╰ note: `v3` has an `on update` rule `r3`
    error: cannot insert into view `v4`
       ╭▸ 
    20 │ insert into v4 values (1) on conflict do nothing;
       │             ━━
       │
       ├ note: views containing `distinct` are not automatically updatable
       ╰ help: add an `instead of` trigger or an unconditional `do instead` rule
    error: cannot insert into view `v5`
       ╭▸ 
    22 │ insert into v5 values (1) on conflict do nothing;
       │             ━━
       │
       ├ note: views that do not select from a single table or view are not automatically updatable
       ╰ help: add an `instead of` trigger or an unconditional `do instead` rule
    error: cannot insert into view `v6`
       ╭▸ 
    25 │ insert into v6 values (1) on conflict do nothing;
       │             ━━
       │
       ├ note: views that return aggregate functions are not automatically updatable
       ╰ help: add an `instead of` trigger or an unconditional `do instead` rule
    error: cannot insert into view `v7`
       ╭▸ 
    28 │ insert into v7 values (1) on conflict do nothing;
       │             ━━
       │
       ├ note: views that return window functions are not automatically updatable
       ╰ help: add an `instead of` trigger or an unconditional `do instead` rule
    error: cannot insert into view `v8`
       ╭▸ 
    31 │ insert into v8 values (1) on conflict do nothing;
       │             ━━
       │
       ├ note: views that return set-returning functions are not automatically updatable
       ╰ help: add an `instead of` trigger or an unconditional `do instead` rule
    error: cannot insert into view `v9`
       ╭▸ 
    34 │ insert into v9 values (1) on conflict do nothing;
       │             ━━
       │
       ├ note: views containing `tablesample` are not automatically updatable
       ╰ help: add an `instead of` trigger or an unconditional `do instead` rule
    error: `insert` with `on conflict` cannot be used on a table with `insert` or `update` rules
       ╭▸ 
    37 │ insert into v10 values (1) on conflict do nothing;
       │                            ━━━━━━━━━━━
       │
       ╰ note: `t` has an `on update` rule `r`
    error: cannot insert into view `v11`
       ╭▸ 
    41 │ insert into v11 values (1) on conflict do nothing;
       │             ━━━
       │
       ├ note: views that return aggregate functions are not automatically updatable
       ╰ help: add an `instead of` trigger or an unconditional `do instead` rule
    error: cannot insert into view `v12`
       ╭▸ 
    44 │ insert into v12 values (1) on conflict do nothing;
       │             ━━━
       │
       ├ note: views that have no updatable columns are not automatically updatable
       ╰ help: add an `instead of` trigger or an unconditional `do instead` rule
    error: `insert` with `on conflict` cannot be used on a table with `insert` or `update` rules
       ╭▸ 
    50 │ insert into v14 (a) values (1) on conflict do nothing;
       │                                ━━━━━━━━━━━
       │
       ╰ note: `t` has an `on update` rule `r`
    ");
}

#[test]
fn assignment_type_mismatch() {
    assert_snapshot!(check("
create table t (a int, b text, c int[], d bool);
insert into t (a) values (now());
insert into t (a) values ('1'::text);
insert into t (a) values (1.5);
insert into t (b) values (1);
insert into t (a, b) values (1, 'x'), (now() + interval '1 day', 'y');
insert into t select now();
insert into t (d) values (1);
insert into t (c) values (array['a'::text]);
insert into t (a) values ('1');
update t set a = '1'::text;
update t set (a, b) = (now(), 1);
create table u (a int default '1'::text);
create table v (a int default 1.5);
insert into t values (1, 'x', default, true);
alter table t alter column d set default 0;
"), @"
    error: mismatched types for column `a`
      ╭▸ 
    3 │ insert into t (a) values (now());
      │                           ━━━━━
      │
      ╰ note: expected `int4`, found `timestamptz`
    error: mismatched types for column `a`
      ╭▸ 
    4 │ insert into t (a) values ('1'::text);
      │                           ━━━━━━━━━
      │
      ╰ note: expected `int4`, found `text`
    help: cast the expression to the column's type
      ╭╴
    4 │ insert into t (a) values ('1'::text::int4);
      ╰╴                                   ++++++
    error: mismatched types for column `a`
      ╭▸ 
    7 │ insert into t (a, b) values (1, 'x'), (now() + interval '1 day', 'y');
      │                                        ━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ note: expected `int4`, found `timestamptz`
    error: mismatched types for column `a`
      ╭▸ 
    8 │ insert into t select now();
      │                      ━━━━━
      │
      ╰ note: expected `int4`, found `timestamptz`
    error: mismatched types for column `d`
      ╭▸ 
    9 │ insert into t (d) values (1);
      │                           ━
      │
      ╰ note: expected `bool`, found `int4`
    help: cast the expression to the column's type
      ╭╴
    9 │ insert into t (d) values (1::bool);
      ╰╴                           ++++++
    error: mismatched types for column `c`
       ╭▸ 
    10 │ insert into t (c) values (array['a'::text]);
       │                           ━━━━━━━━━━━━━━━━
       │
       ╰ note: expected `int4[]`, found `text[]`
    help: cast the expression to the column's type
       ╭╴
    10 │ insert into t (c) values (array['a'::text]::int4[]);
       ╰╴                                          ++++++++
    error: mismatched types for column `a`
       ╭▸ 
    12 │ update t set a = '1'::text;
       │                  ━━━━━━━━━
       │
       ╰ note: expected `int4`, found `text`
    help: cast the expression to the column's type
       ╭╴
    12 │ update t set a = '1'::text::int4;
       ╰╴                          ++++++
    error: mismatched types for column `a`
       ╭▸ 
    13 │ update t set (a, b) = (now(), 1);
       │                        ━━━━━
       │
       ╰ note: expected `int4`, found `timestamptz`
    error: mismatched types for default of column `a`
       ╭▸ 
    14 │ create table u (a int default '1'::text);
       │                               ━━━━━━━━━
       │
       ╰ note: expected `int4`, found `text`
    help: cast the expression to the column's type
       ╭╴
    14 │ create table u (a int default '1'::text::int4);
       ╰╴                                       ++++++
    error: mismatched types for default of column `d`
       ╭▸ 
    17 │ alter table t alter column d set default 0;
       │                                          ━
       │
       ╰ note: expected `bool`, found `int4`
    help: cast the expression to the column's type
       ╭╴
    17 │ alter table t alter column d set default 0::bool;
       ╰╴                                          ++++++
    ");
}

#[test]
fn insert_parenthesized_values_literals() {
    assert_snapshot!(check("
create table t (a int);
insert into t (a) (values ('2'));
insert into t (a) (values ('2'), ('3'));
insert into t (a) select '2';
insert into t (a) (select '2');
"), @"no diagnostics");
}

#[test]
fn invalid_literal_assignments() {
    assert_snapshot!(check("
create type mood as enum (
  'happy'
);
create table t (
  a bool,
  b int2,
  c mood
);
insert into t values ('nope', '40000', 'sad');
update t set a = 'x';
"), @"
    error: invalid input value `nope` for type `bool`
       ╭▸ 
    10 │ insert into t values ('nope', '40000', 'sad');
       │                       ━━━━━━
       │
       ╰ note: expected one of `true`, `false`, `yes`, `no`, `on`, `off`, `1`, or `0`
    error: value `40000` is out of range for type `int2`
       ╭▸ 
    10 │ insert into t values ('nope', '40000', 'sad');
       │                               ━━━━━━━
       │
       ╰ note: `int2` values range from -32768 to 32767
    error: invalid input value `sad` for enum `mood`
       ╭▸ 
    10 │ insert into t values ('nope', '40000', 'sad');
       ╰╴                                       ━━━━━
    error: invalid input value `x` for type `bool`
       ╭▸ 
    11 │ update t set a = 'x';
       │                  ━━━
       │
       ╰ note: expected one of `true`, `false`, `yes`, `no`, `on`, `off`, `1`, or `0`
    ");
}

#[test]
fn insert_select_invalid_literals() {
    assert_snapshot!(check("
create table t (
  a numeric(3, 0),
  b bool
);
insert into t (a, b) select '1', 'x';
insert into t (a) (values ('1'), ('1000'));
"), @"
    error: invalid input value `x` for type `bool`
      ╭▸ 
    6 │ insert into t (a, b) select '1', 'x';
      │                                  ━━━
      │
      ╰ note: expected one of `true`, `false`, `yes`, `no`, `on`, `off`, `1`, or `0`
    error: value `1000` is out of range for type `numeric(3, 0)`
      ╭▸ 
    7 │ insert into t (a) (values ('1'), ('1000'));
      │                                   ━━━━━━
      │
      ╰ note: a field with precision 3 and scale 0 must round to an absolute value less than `10^3`
    ");
}

#[test]
fn on_conflict_index_collation_and_op_class() {
    assert_snapshot!(check(r#"
create table t (n char(4));
create unique index on t (n collate "C" bpchar_pattern_ops);
insert into t values ('a') on conflict (n) do nothing;
alter index t_n_idx rename to x;
create table tt (n text);
create unique index on tt ((n collate "C"));
insert into tt values ('a') on conflict (n) do nothing;
alter index tt_n_idx rename to x2;
create table ttt (
  n text,
  m text
);
create unique index on ttt ((n || m) collate "C");
insert into ttt values ('a') on conflict (n) do nothing;
create table fk (a text references tt (n));
"#), @"
    error: no unique or exclusion constraint matches the `on conflict` target
       ╭▸ 
    15 │ insert into ttt values ('a') on conflict (n) do nothing;
       ╰╴                                         ━━━
    ");
}

#[test]
fn upsert_returning_star_excludes_excluded() {
    assert_snapshot!(check("
create table w (
  k int primary key,
  v text
);
create table y (a int);
with t as (
  insert into w values (1, 'a') on conflict (k) do nothing returning *
)
select k from t;
with t as (
  insert into w as x
  values (1, 'a')
  on conflict (k) do update set v = excluded.v
  returning *
)
select k, v from t;
with t as (
  insert into w values (1, 'a') on conflict (k) do nothing returning *
)
select * from t join y on t.k = y.a order by k;
insert into w
values (1, 'a')
on conflict (k) do update set v = excluded.v
returning excluded.k;
"), @"
    error: table `excluded` is not in the `from` clause
       ╭▸ 
    25 │ returning excluded.k;
       ╰╴          ━━━━━━━━
    ");
}

#[test]
fn literal_too_long_for_column() {
    assert_snapshot!(check(r#"
create table v (
  a varchar(3),
  c char(3),
  b bit(3),
  vb varbit(3),
  d bit,
  e char
);
create domain short as varchar(3);
create table s (x short);

insert into v (a) values ('toolong'), ('héél'), ('abcd ');
insert into v (c, b, vb) values ('abcd', '10', '1011');
insert into v (b, d, e) values ('x1', '10', 'ab');
update v set a = 'toolong';
update v set (a, c) = ('x', 'toolong');
insert into v (a) select 'toolong';
insert into s values ('toolong');

insert into v (a, c, b, vb, d, e) values (
  'ab   ', 'abc  ', '101', '10', '1', 'a'
);
insert into v (a) values (e'ab\t'), ('héé');
create table dflt (
  a varchar(3) default 'toolong',
  b bit(3) default '10'
);
select 'toolong'::varchar(3), '1011'::bit(3);
"#), @"
    error: value is too long for type `varchar(3)`
       ╭▸ 
    13 │ insert into v (a) values ('toolong'), ('héél'), ('abcd ');
       │                           ━━━━━━━━━
       │
       ╰ note: the value has 7 characters
    error: value is too long for type `varchar(3)`
       ╭▸ 
    13 │ insert into v (a) values ('toolong'), ('héél'), ('abcd ');
       │                                        ━━━━━━
       │
       ╰ note: the value has 4 characters
    error: value is too long for type `varchar(3)`
       ╭▸ 
    13 │ insert into v (a) values ('toolong'), ('héél'), ('abcd ');
       │                                                  ━━━━━━━
       │
       ╰ note: the value has 5 characters
    error: value is too long for type `bpchar(3)`
       ╭▸ 
    14 │ insert into v (c, b, vb) values ('abcd', '10', '1011');
       │                                  ━━━━━━
       │
       ╰ note: the value has 4 characters
    error: bit string length 2 does not match type `bit(3)`
       ╭▸ 
    14 │ insert into v (c, b, vb) values ('abcd', '10', '1011');
       ╰╴                                         ━━━━
    error: value is too long for type `varbit(3)`
       ╭▸ 
    14 │ insert into v (c, b, vb) values ('abcd', '10', '1011');
       │                                                ━━━━━━
       │
       ╰ note: the value has 4 bits
    error: bit string length 4 does not match type `bit(3)`
       ╭▸ 
    15 │ insert into v (b, d, e) values ('x1', '10', 'ab');
       ╰╴                                ━━━━
    error: bit string length 2 does not match type `bit(1)`
       ╭▸ 
    15 │ insert into v (b, d, e) values ('x1', '10', 'ab');
       ╰╴                                      ━━━━
    error: value is too long for type `bpchar(1)`
       ╭▸ 
    15 │ insert into v (b, d, e) values ('x1', '10', 'ab');
       │                                             ━━━━
       │
       ╰ note: the value has 2 characters
    error: value is too long for type `varchar(3)`
       ╭▸ 
    16 │ update v set a = 'toolong';
       │                  ━━━━━━━━━
       │
       ╰ note: the value has 7 characters
    error: value is too long for type `bpchar(3)`
       ╭▸ 
    17 │ update v set (a, c) = ('x', 'toolong');
       │                             ━━━━━━━━━
       │
       ╰ note: the value has 7 characters
    error: value is too long for type `varchar(3)`
       ╭▸ 
    18 │ insert into v (a) select 'toolong';
       │                          ━━━━━━━━━
       │
       ╰ note: the value has 7 characters
    error: value is too long for type `varchar(3)`
       ╭▸ 
    19 │ insert into s values ('toolong');
       │                       ━━━━━━━━━
       │
       ╰ note: the value has 7 characters
    ");
}

#[test]
fn insert_select_type_mismatch() {
    assert_snapshot!(check("
create table t (
  a int,
  b text
);
create table u (x bool);
create table v (c varchar(3));

insert into t (a) select true union all select false;
insert into t (a) table u;
insert into t (a) select now() union all select now();

insert into t (a) select distinct '1';
insert into t (a) select '1' group by 1;
insert into t (a) select '1' as x order by x;
insert into t (a) (select '1' order by 1);
insert into t (a) select distinct on (1) '1';
insert into t (a) select '1' union select '2';

insert into t (a) values ('1') order by 1;
insert into t (a) values ('1'), ('2') limit 1;
insert into t (a) with c as (
  select 1
)
values ('1');
insert into t (a) (values ('1')) offset 0;

insert into v (c) select distinct 'toolong';
insert into v (c) values ('x'), ('toolong') limit 1;
insert into v (c) select 'x' union select 'toolong';
insert into v (c) select 'x' union all (select 'y' union all select 'toolong');

insert into t (a) select 1.5 union all select 2;
insert into t (a, b) select distinct on (2) 1, '1';
insert into t (a) select '1' limit 1;
insert into t (a) select '1' as x from u group by x;
insert into t (a) values ('1'), (2.5) order by 1;
insert into t (a) (values ('1'));
"), @"
    error: mismatched types for column `a`
      ╭▸ 
    9 │ insert into t (a) select true union all select false;
      │                          ━━━━
      │
      ╰ note: expected `int4`, found `bool`
    error: mismatched types for column `a`
       ╭▸ 
    10 │ insert into t (a) table u;
       │                   ━━━━━━━
       │
       ╰ note: expected `int4`, found `bool`
    error: mismatched types for column `a`
       ╭▸ 
    11 │ insert into t (a) select now() union all select now();
       │                          ━━━━━
       │
       ╰ note: expected `int4`, found `timestamptz`
    error: mismatched types for column `a`
       ╭▸ 
    13 │ insert into t (a) select distinct '1';
       │                                   ━━━
       │
       ╰ note: expected `int4`, found `text`
    help: cast the expression to the column's type
       ╭╴
    13 │ insert into t (a) select distinct '1'::int4;
       ╰╴                                     ++++++
    error: mismatched types for column `a`
       ╭▸ 
    14 │ insert into t (a) select '1' group by 1;
       │                          ━━━
       │
       ╰ note: expected `int4`, found `text`
    help: cast the expression to the column's type
       ╭╴
    14 │ insert into t (a) select '1'::int4 group by 1;
       ╰╴                            ++++++
    error: mismatched types for column `a`
       ╭▸ 
    15 │ insert into t (a) select '1' as x order by x;
       │                          ━━━
       │
       ╰ note: expected `int4`, found `text`
    help: cast the expression to the column's type
       ╭╴
    15 │ insert into t (a) select '1'::int4 as x order by x;
       ╰╴                            ++++++
    error: mismatched types for column `a`
       ╭▸ 
    16 │ insert into t (a) (select '1' order by 1);
       │                           ━━━
       │
       ╰ note: expected `int4`, found `text`
    help: cast the expression to the column's type
       ╭╴
    16 │ insert into t (a) (select '1'::int4 order by 1);
       ╰╴                             ++++++
    error: mismatched types for column `a`
       ╭▸ 
    17 │ insert into t (a) select distinct on (1) '1';
       │                                          ━━━
       │
       ╰ note: expected `int4`, found `text`
    help: cast the expression to the column's type
       ╭╴
    17 │ insert into t (a) select distinct on (1) '1'::int4;
       ╰╴                                            ++++++
    error: mismatched types for column `a`
       ╭▸ 
    18 │ insert into t (a) select '1' union select '2';
       │                          ━━━
       │
       ╰ note: expected `int4`, found `text`
    error: mismatched types for column `a`
       ╭▸ 
    20 │ insert into t (a) values ('1') order by 1;
       │                           ━━━
       │
       ╰ note: expected `int4`, found `text`
    help: cast the expression to the column's type
       ╭╴
    20 │ insert into t (a) values ('1'::int4) order by 1;
       ╰╴                             ++++++
    error: mismatched types for column `a`
       ╭▸ 
    21 │ insert into t (a) values ('1'), ('2') limit 1;
       │                           ━━━
       │
       ╰ note: expected `int4`, found `text`
    help: cast the expression to the column's type
       ╭╴
    21 │ insert into t (a) values ('1'::int4), ('2') limit 1;
       ╰╴                             ++++++
    error: mismatched types for column `a`
       ╭▸ 
    25 │ values ('1');
       │         ━━━
       │
       ╰ note: expected `int4`, found `text`
    help: cast the expression to the column's type
       ╭╴
    25 │ values ('1'::int4);
       ╰╴           ++++++
    error: mismatched types for column `a`
       ╭▸ 
    26 │ insert into t (a) (values ('1')) offset 0;
       │                            ━━━
       │
       ╰ note: expected `int4`, found `text`
    help: cast the expression to the column's type
       ╭╴
    26 │ insert into t (a) (values ('1'::int4)) offset 0;
       ╰╴                              ++++++
    error: value is too long for type `varchar(3)`
       ╭▸ 
    28 │ insert into v (c) select distinct 'toolong';
       │                                   ━━━━━━━━━
       │
       ╰ note: the value has 7 characters
    error: value is too long for type `varchar(3)`
       ╭▸ 
    29 │ insert into v (c) values ('x'), ('toolong') limit 1;
       │                                  ━━━━━━━━━
       │
       ╰ note: the value has 7 characters
    error: value is too long for type `varchar(3)`
       ╭▸ 
    30 │ insert into v (c) select 'x' union select 'toolong';
       │                                           ━━━━━━━━━
       │
       ╰ note: the value has 7 characters
    error: value is too long for type `varchar(3)`
       ╭▸ 
    31 │ insert into v (c) select 'x' union all (select 'y' union all select 'toolong');
       │                                                                     ━━━━━━━━━
       │
       ╰ note: the value has 7 characters
    ");
}

#[test]
fn record_into_scalar_column() {
    assert_snapshot!(check("
create table t (a int);
insert into t values ((1, 2));
insert into t values (row(1));
update t set a = row(1, 2);
insert into t select (1, 2);
"), @"
    error: mismatched types for column `a`
      ╭▸ 
    3 │ insert into t values ((1, 2));
      │                       ━━━━━━
      │
      ╰ note: expected `int4`, found `record`
    error: mismatched types for column `a`
      ╭▸ 
    4 │ insert into t values (row(1));
      │                       ━━━━━━
      │
      ╰ note: expected `int4`, found `record`
    error: mismatched types for column `a`
      ╭▸ 
    5 │ update t set a = row(1, 2);
      │                  ━━━━━━━━━
      │
      ╰ note: expected `int4`, found `record`
    error: mismatched types for column `a`
      ╭▸ 
    6 │ insert into t select (1, 2);
      │                      ━━━━━━
      │
      ╰ note: expected `int4`, found `record`
    ");
}

#[test]
fn view_duplicate_base_column() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
);
create view v as
  select a, a as c, b from t;
insert into v values (1, 2);
insert into v (b, c, a) values (1, 2, 3);

insert into v values (1);
insert into v (a, b) values (1, 2);
create view w as
  select a, a as c from t;
create rule r as on insert
  to w
  do instead insert into t values (new.a);
insert into w values (1, 2);
"), @"
    error: base column `a` assigned more than once
      ╭▸ 
    8 │ insert into v values (1, 2);
      │             ━
      │
      ╰ note: view columns `a` and `c` both refer to it
    error: base column `a` assigned more than once
      ╭▸ 
    9 │ insert into v (b, c, a) values (1, 2, 3);
      │               ━━━━━━━━━
      │
      ╰ note: view columns `c` and `a` both refer to it
    ");
}

#[test]
fn on_conflict_do_nothing_deferrable_arbiter() {
    assert_snapshot!(check("
create table t (
  a int unique deferrable,
  b int unique
);
insert into t values (1, 1) on conflict do nothing;

insert into t values (1, 1) on conflict (b) do nothing;
create table u (a int unique deferrable initially immediate);
alter table u drop constraint u_a_key;
insert into u values (1) on conflict do nothing;
"), @"
    error: deferrable constraints cannot be used as conflict targets
      ╭▸ 
    6 │ insert into t values (1, 1) on conflict do nothing;
      ╰╴                            ━━━━━━━━━━━
    ");
}

#[test]
fn on_conflict_inherited_target() {
    assert_snapshot!(check("
create table t (a int unique);
create table u (b int) inherits (t);
insert into u values (1) on conflict (a) do nothing;

create table w (b int unique) inherits (t);
insert into w values (1, 1) on conflict (b) do nothing;
insert into t values (1) on conflict (a) do nothing;
"), @"
    error: no unique or exclusion constraint matches the `on conflict` target
      ╭▸ 
    4 │ insert into u values (1) on conflict (a) do nothing;
      ╰╴                                     ━━━
    ");
}

#[test]
fn returning_partitioned_system_column() {
    assert_snapshot!(check("
create table t (a int) partition by list (a);
create table t1
  partition of t default;
insert into t values (1) returning xmin;
insert into t values (1) returning t.cmax;

insert into t values (1) returning ctid, tableoid;
insert into t1 values (1) returning xmin;
"), @"
    error: cannot return system column `xmin` from an insert into a partitioned table
      ╭▸ 
    5 │ insert into t values (1) returning xmin;
      │                                    ━━━━
      │
      ╰ note: inserts into a partitioned table can only return the system columns `ctid` and `tableoid`
    error: cannot return system column `cmax` from an insert into a partitioned table
      ╭▸ 
    6 │ insert into t values (1) returning t.cmax;
      │                                      ━━━━
      │
      ╰ note: inserts into a partitioned table can only return the system columns `ctid` and `tableoid`
    ");
}

#[test]
fn default_into_accessor() {
    assert_snapshot!(check("
create type ct as (x int);
create table t (c int[], k ct);

insert into t (c[1]) values (default);
insert into t (k.x) values (default);

insert into t (c, k) values (default, default);
update t set c = default;
"), @"
    error: cannot set an array element to `default`
      ╭▸ 
    5 │ insert into t (c[1]) values (default);
      ╰╴                             ━━━━━━━
    error: cannot set a subfield to `default`
      ╭▸ 
    6 │ insert into t (k.x) values (default);
      ╰╴                            ━━━━━━━
    ");
}

#[test]
fn constant_overflows_column_type() {
    assert_snapshot!(check("
create table t (a int2, b int4, c numeric(3, 1), d varchar(2), e bit varying(2), f int2[]);

insert into t (a) values (40000);
update t set a = 40000;
insert into t (b) values (3000000000);
insert into t (c) values (100);
insert into t (d) values ('abc'::text);
insert into t (e) values (B'101');
insert into t (f) values (array[40000]);

insert into t (a, b, c, d, e, f) values (-32768, 1, 99.9, 'ab', B'10', array[1]);
"), @"
    error: value `40000` is out of range for type `int2`
      ╭▸ 
    4 │ insert into t (a) values (40000);
      │                           ━━━━━
      │
      ╰ note: `int2` values range from -32768 to 32767
    error: value `40000` is out of range for type `int2`
      ╭▸ 
    5 │ update t set a = 40000;
      │                  ━━━━━
      │
      ╰ note: `int2` values range from -32768 to 32767
    error: value `3000000000` is out of range for type `int4`
      ╭▸ 
    6 │ insert into t (b) values (3000000000);
      │                           ━━━━━━━━━━
      │
      ╰ note: `int4` values range from -2147483648 to 2147483647
    error: value `100` is out of range for type `numeric(3, 1)`
      ╭▸ 
    7 │ insert into t (c) values (100);
      │                           ━━━
      │
      ╰ note: a field with precision 3 and scale 1 must round to an absolute value less than `10^2`
    error: value is too long for type `varchar(2)`
      ╭▸ 
    8 │ insert into t (d) values ('abc'::text);
      │                           ━━━━━
      │
      ╰ note: the value has 3 characters
    error: value is too long for type `varbit(2)`
      ╭▸ 
    9 │ insert into t (e) values (B'101');
      │                           ━━━━━━
      │
      ╰ note: the value has 3 bits
    error: value `40000` is out of range for type `int2`
       ╭▸ 
    10 │ insert into t (f) values (array[40000]);
       │                                 ━━━━━
       │
       ╰ note: `int2` values range from -32768 to 32767
    ");
}

#[test]
fn values_columns_keep_typmod() {
    assert_snapshot!(check("
create table t1 as values ('a'::varchar(3));
insert into t1 values ('abcde');

create table t2 as select * from (values ('a'::varchar(3)), ('b'::varchar(3))) v;
insert into t2 values ('abcde');

create table t3 as values (1::numeric(3, 1));
insert into t3 values ('100');

create view v as values ('a'::varchar(3));
create table t4 as select * from v;
insert into t4 values ('abcde');

create table t5 as values ('a'::varchar(3)) union all values ('b'::varchar(3));
insert into t5 values ('abcde');

create table t6 as values ('a'::varchar(3)), ('b'::varchar(4));
insert into t6 values ('abcde');
"), @"
    error: value is too long for type `varchar(3)`
      ╭▸ 
    3 │ insert into t1 values ('abcde');
      │                        ━━━━━━━
      │
      ╰ note: the value has 5 characters
    error: value is too long for type `varchar(3)`
      ╭▸ 
    6 │ insert into t2 values ('abcde');
      │                        ━━━━━━━
      │
      ╰ note: the value has 5 characters
    error: value `100` is out of range for type `numeric(3, 1)`
      ╭▸ 
    9 │ insert into t3 values ('100');
      │                        ━━━━━
      │
      ╰ note: a field with precision 3 and scale 1 must round to an absolute value less than `10^2`
    error: value is too long for type `varchar(3)`
       ╭▸ 
    13 │ insert into t4 values ('abcde');
       │                        ━━━━━━━
       │
       ╰ note: the value has 5 characters
    error: value is too long for type `varchar(3)`
       ╭▸ 
    16 │ insert into t5 values ('abcde');
       │                        ━━━━━━━
       │
       ╰ note: the value has 5 characters
    ");
}

#[test]
fn merge_insert_arity() {
    assert_snapshot!(check("
create table t (a int, b int);
merge into t using (select 1 a) s on t.a = s.a when not matched then insert values (1, 2, 3);
merge into t using (select 1 a) s on t.a = s.a when not matched then insert (a) values (1, 2);
merge into t using (select 1 a) s on t.a = s.a when not matched then insert (a, b) values (1);
merge into t using (select 1 a) s on t.a = s.a when not matched then insert values (1);
"), @"
    error: `insert` has 3 expressions but 2 target columns
      ╭▸ 
    3 │ merge into t using (select 1 a) s on t.a = s.a when not matched then insert values (1, 2, 3);
      ╰╴                                                                                          ━
    error: `insert` has 2 expressions but 1 target column
      ╭▸ 
    4 │ merge into t using (select 1 a) s on t.a = s.a when not matched then insert (a) values (1, 2);
      ╰╴                                                                                           ━
    error: `insert` has 2 target columns but 1 expression
      ╭▸ 
    5 │ merge into t using (select 1 a) s on t.a = s.a when not matched then insert (a, b) values (1);
      ╰╴                                                                                ━
    ");
}

#[test]
fn merge_insert_into_generated_columns() {
    assert_snapshot!(check("
create table t (a int primary key, c int generated always as identity, g int generated always as (a + 1) stored);
merge into t using (select 1 x) s on t.a = s.x when not matched then insert (a, c) values (1, 2);
merge into t using (select 1 x) s on t.a = s.x when not matched then insert (a, g) values (1, 2);
merge into t using (select 1 x) s on t.a = s.x when not matched then insert (a, c) overriding system value values (1, 2);
merge into t using (select 1 x) s on t.a = s.x when not matched then insert (a, c) values (1, default);
"), @"
    error: column `c` can only be set to `default`
      ╭▸ 
    3 │ merge into t using (select 1 x) s on t.a = s.x when not matched then insert (a, c) values (1, 2);
      │                                                                                 ━
      │
      ├ note: `c` is an identity column defined as `generated always`
      ╰ help: use `overriding system value` to insert an explicit value
    help: use `default` to assign the generated value
      ╭╴
    3 - merge into t using (select 1 x) s on t.a = s.x when not matched then insert (a, c) values (1, 2);
    3 + merge into t using (select 1 x) s on t.a = s.x when not matched then insert (a, c) values (1, default);
      ╰╴
    error: column `g` can only be set to `default`
      ╭▸ 
    4 │ merge into t using (select 1 x) s on t.a = s.x when not matched then insert (a, g) values (1, 2);
      │                                                                                 ━
      │
      ╰ note: `g` is a generated column
    help: use `default` to assign the generated value
      ╭╴
    4 - merge into t using (select 1 x) s on t.a = s.x when not matched then insert (a, g) values (1, 2);
    4 + merge into t using (select 1 x) s on t.a = s.x when not matched then insert (a, g) values (1, default);
      ╰╴
    ");
}

#[test]
fn record_value_into_composite() {
    assert_snapshot!(check("
create type c as (p int, q text);
create table k (k c);

insert into k select row(1, 'x');
insert into k select (1, 'x');
insert into k select row(1, 'x') union all select row(2, 'y');
insert into k select r from (select row(1, 'x'::text) r) s;
with w as (select row(1, 'x'::text) r) insert into k select r from w;
insert into k select null::record;
update k set k = (select row(1, 'x'::text));
update k set k = s.r from (select row(1, 'x'::text) r) s;

create function g(c) returns int language sql as 'select 1';
select g(r) from (select row(1, 'x'::text) r) s;

insert into k values (row(1, 'x'));
update k set k = row(1, 'x');
insert into k select k from k;
select g(row(1, 'x'));
select g(k) from k;
"), @"
    error: cannot cast type `record` to type `c`
      ╭▸ 
    5 │ insert into k select row(1, 'x');
      ╰╴                     ━━━━━━━━━━━
    error: cannot cast type `record` to type `c`
      ╭▸ 
    6 │ insert into k select (1, 'x');
      ╰╴                     ━━━━━━━━
    error: cannot cast type `record` to type `c`
      ╭▸ 
    7 │ insert into k select row(1, 'x') union all select row(2, 'y');
      ╰╴                     ━━━━━━━━━━━
    error: cannot cast type `record` to type `c`
      ╭▸ 
    8 │ insert into k select r from (select row(1, 'x'::text) r) s;
      ╰╴                     ━
    error: cannot cast type `record` to type `c`
      ╭▸ 
    9 │ with w as (select row(1, 'x'::text) r) insert into k select r from w;
      ╰╴                                                            ━
    error: cannot cast type `record` to type `c`
       ╭▸ 
    10 │ insert into k select null::record;
       ╰╴                     ━━━━━━━━━━━━
    error: cannot cast type `record` to type `c`
       ╭▸ 
    11 │ update k set k = (select row(1, 'x'::text));
       ╰╴                 ━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cannot cast type `record` to type `c`
       ╭▸ 
    12 │ update k set k = s.r from (select row(1, 'x'::text) r) s;
       ╰╴                 ━━━
    error: cannot cast type `record` to type `c`
       ╭▸ 
    15 │ select g(r) from (select row(1, 'x'::text) r) s;
       ╰╴         ━
    ");
}

#[test]
fn dml_on_sequence() {
    assert_snapshot!(check("
create sequence s;
insert into s default values;
delete from s;
update s set last_value = 1;
create materialized view m as select 1 a;
insert into m values (1);
delete from m;
"), @"
    error: cannot change sequence `s`
      ╭▸ 
    3 │ insert into s default values;
      │             ━
      │
      ╰ help: use `nextval`, `setval`, or `alter sequence` instead
    error: cannot change sequence `s`
      ╭▸ 
    4 │ delete from s;
      │             ━
      │
      ╰ help: use `nextval`, `setval`, or `alter sequence` instead
    error: cannot change sequence `s`
      ╭▸ 
    5 │ update s set last_value = 1;
      │        ━
      │
      ╰ help: use `nextval`, `setval`, or `alter sequence` instead
    error: cannot change materialized view `m`
      ╭▸ 
    7 │ insert into m values (1);
      │             ━
      │
      ╰ help: use `refresh materialized view` to update its contents
    error: cannot change materialized view `m`
      ╭▸ 
    8 │ delete from m;
      │             ━
      │
      ╰ help: use `refresh materialized view` to update its contents
    ");
}

#[test]
fn varchar_array_element_too_long() {
    assert_snapshot!(check("
create table t (v varchar(3)[]);

insert into t values ('{abcd}');
insert into t values ('{a, abcd}');
insert into t values (array['abcd']);

insert into t values ('{abc}');
insert into t values (array['abc', 'ab ']);
insert into t values ('{\"abc  \"}');
"), @"
    error: value is too long for type `varchar(3)`
      ╭▸ 
    4 │ insert into t values ('{abcd}');
      │                       ━━━━━━━━
      │
      ╰ note: the value has 4 characters
    error: value is too long for type `varchar(3)`
      ╭▸ 
    5 │ insert into t values ('{a, abcd}');
      │                       ━━━━━━━━━━━
      │
      ╰ note: the value has 4 characters
    error: value is too long for type `varchar(3)`
      ╭▸ 
    6 │ insert into t values (array['abcd']);
      │                             ━━━━━━
      │
      ╰ note: the value has 4 characters
    ");
}

#[test]
fn composite_field_too_long() {
    assert_snapshot!(check("
create type c1 as (v varchar(2));
create type c2 as (inner_value c1, n int);
create table t (c c1, d c2);

insert into t (c) values (row('abc'));
insert into t (d) values (row(row('abc'), 1));

insert into t (c) values (row('ab'));
select row('abc')::c1;
"), @"
    error: value is too long for type `varchar(2)`
      ╭▸ 
    6 │ insert into t (c) values (row('abc'));
      │                               ━━━━━
      │
      ╰ note: the value has 3 characters
    error: value is too long for type `varchar(2)`
      ╭▸ 
    7 │ insert into t (d) values (row(row('abc'), 1));
      │                                   ━━━━━
      │
      ╰ note: the value has 3 characters
    ");
}

#[test]
fn insert_into_field_and_subscript_targets() {
    assert_snapshot!(check("
create type c2 as (x int);
create table t (c c2, a int[]);

insert into t (c.x) values ('x');
insert into t (a[1]) values ('y');

insert into t (c.x, a[1]) values ('1', '2');
"), @"
    error: invalid input value `x` for type `int4`
      ╭▸ 
    5 │ insert into t (c.x) values ('x');
      ╰╴                            ━━━
    error: invalid input value `y` for type `int4`
      ╭▸ 
    6 │ insert into t (a[1]) values ('y');
      ╰╴                             ━━━
    ");
}
