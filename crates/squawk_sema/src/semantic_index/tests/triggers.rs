use insta::assert_snapshot;

use super::check;

#[test]
fn trigger_relation_kinds() {
    assert_snapshot!(check("
create table t (a int);
create view v as
  select a from t;
create table p (a int) partition by list (a);
create table g (
  a int,
  b int generated always as (a + 1) stored
);
create function f() returns trigger
  language plpgsql
  as $$ begin return new; end $$;

create trigger tr1
  instead of insert
  on t
  for each row
  execute function f();
create trigger tr2
  before insert
  on v
  for each row
  execute function f();
create trigger tr3
  before insert
  on g
  for each row
  when (new.b > 0)
  execute function f();
create trigger tr4
  after insert
  on p
  referencing new table as nt
  for each row
  execute function f();
create materialized view m as
  select 1 as a;
create trigger tr5
  after insert
  on m
  for each statement
  execute function f();
create sequence s;
create trigger tr6
  after insert
  on s
  for each statement
  execute function f();
create trigger tr7
  after truncate
  on v
  for each statement
  execute function f();

create trigger ok1
  instead of insert
  on v
  for each row
  execute function f();
create trigger ok2
  before insert
  on v
  for each statement
  execute function f();
create trigger ok3
  after insert
  on g
  for each row
  when (new.b > 0)
  execute function f();
create trigger ok4
  after insert
  on p
  referencing new table as nt
  for each statement
  execute function f();
"), @"
    error: table `t` cannot have `instead of` triggers
       ╭▸ 
    16 │   on t
       ╰╴  ━━━━
    error: view `v` cannot have row-level `before` or `after` triggers
       ╭▸ 
    21 │   on v
       │   ━━━━
       │
       ╰ help: use an `instead of` trigger or a statement-level trigger
    error: `before` trigger `when` condition cannot reference generated column `new.b`
       ╭▸ 
    28 │   when (new.b > 0)
       │             ━
       │
       ╰ help: generated columns are computed after `before` triggers run
    error: partitioned table `p` cannot have row-level triggers with transition tables
       ╭▸ 
    32 │   on p
       │   ━━━━
       │
       ╰ help: use `for each statement`
    error: materialized view `m` cannot have triggers
       ╭▸ 
    40 │   on m
       ╰╴  ━━━━
    error: sequence `s` cannot have triggers
       ╭▸ 
    46 │   on s
       ╰╴  ━━━━
    error: view `v` cannot have `truncate` triggers
       ╭▸ 
    51 │   on v
       ╰╴  ━━━━
    ");
}

#[test]
fn create_trigger() {
    assert_snapshot!(check("
create table t (a int, b int);
create table u (c int);
create function f() returns trigger language plpgsql as 'begin return new; end';
create trigger tr after update of a, z on t
  for each row
  when (new.a > old.b and new.zz = 1)
  execute function f('arg');
create constraint trigger tr2 after insert on t from u
  for each row execute procedure f();
"), @"
    error: cannot find column `z`
      ╭▸ 
    5 │ create trigger tr after update of a, z on t
      ╰╴                                     ━
    error: cannot find column `new.zz`
      ╭▸ 
    7 │   when (new.a > old.b and new.zz = 1)
      ╰╴                              ━━
    ");
}

#[test]
fn create_trigger_unresolved() {
    assert_snapshot!(check("
create trigger tr after insert on missing_table
  for each row execute function missing_fn();
create function f(int) returns trigger language c as 'lib', 'f';
create table t (a int);
create constraint trigger tr after insert on t
  from missing_from
  for each row execute function f();
"), @"
    error: cannot find relation `missing_table`
      ╭▸ 
    2 │ create trigger tr after insert on missing_table
      ╰╴                                  ━━━━━━━━━━━━━
    error: cannot find function `missing_fn()`
      ╭▸ 
    3 │   for each row execute function missing_fn();
      ╰╴                                ━━━━━━━━━━
    error: cannot find relation `missing_from`
      ╭▸ 
    7 │   from missing_from
      ╰╴       ━━━━━━━━━━━━
    error: function `f` takes 1 argument but 0 arguments were supplied
      ╭▸ 
    8 │   for each row execute function f();
      │                                 ━
      │
      ╰ note: missing `$1`
    ");
}

#[test]
fn create_trigger_when_unqualified_column() {
    assert_snapshot!(check("
create table t (a int);
create function f() returns trigger language plpgsql as 'begin return new; end';
create trigger tr after update on t
  for each row when (a > 1) execute function f();
"), @"
    error: column `a` is ambiguous
      ╭▸ 
    5 │   for each row when (a > 1) execute function f();
      │                      ━
      │
      ├ note: `a` could refer to `old.a`
      ╰ note: `a` could also refer to `new.a`
    ");
}

#[test]
fn duplicate_trigger() {
    assert_snapshot!(check(r#"
create table t (a int);
create table u (a int);
create function f() returns trigger language plpgsql as 'begin return new; end';
create trigger tr after insert on t for each row execute function f();
create trigger tr after insert on t for each row execute function f();
create trigger "TR" after insert on t for each row execute function f();
create trigger tr after insert on u for each row execute function f();
create or replace trigger tr after insert on t for each row execute function f();
"#), @"
    error: trigger `tr` on `t` already exists
      ╭▸ 
    6 │ create trigger tr after insert on t for each row execute function f();
      ╰╴               ━━
    ");
}

#[test]
fn duplicate_trigger_after_drop_table() {
    assert_snapshot!(check("
create table t (a int);
create function f() returns trigger language plpgsql as 'begin return new; end';
create trigger tr after insert on t for each row execute function f();
drop table t;
create table t (a int);
create trigger tr after insert on t for each row execute function f();
"), @"no diagnostics");
}

#[test]
fn duplicate_trigger_after_rollback() {
    assert_snapshot!(check("
create table t (a int);
create function f() returns trigger language plpgsql as 'begin return new; end';
begin;
create trigger tr after insert on t for each row execute function f();
rollback;
create trigger tr after insert on t for each row execute function f();
"), @"no diagnostics");
}

#[test]
fn drop_trigger() {
    assert_snapshot!(check("
create table t (a int);
create function f() returns trigger language plpgsql as 'begin return new; end';
create trigger tr after insert on t for each row execute function f();
drop trigger tr on t;
drop trigger tr on t;
drop trigger if exists tr on t;
drop trigger if exists tr on missing_table;
drop trigger tr on missing_table;
create trigger tr after insert on t for each row execute function f();
"), @"
    error: cannot find trigger `tr`
      ╭▸ 
    6 │ drop trigger tr on t;
      ╰╴             ━━
    error: cannot find relation `missing_table`
      ╭▸ 
    9 │ drop trigger tr on missing_table;
      ╰╴                   ━━━━━━━━━━━━━
    ");
}

#[test]
fn drop_trigger_rollback() {
    assert_snapshot!(check("
create table t (a int);
create function f() returns trigger language plpgsql as 'begin return new; end';
create trigger tr after insert on t for each row execute function f();
begin;
drop trigger tr on t;
rollback;
drop trigger tr on t;
drop trigger tr on t;
"), @"
    error: cannot find trigger `tr`
      ╭▸ 
    9 │ drop trigger tr on t;
      ╰╴             ━━
    ");
}

#[test]
fn alter_trigger_rename() {
    assert_snapshot!(check("
create table t (a int);
create function f() returns trigger language plpgsql as 'begin return new; end';
create trigger tr after insert on t for each row execute function f();
create trigger other after insert on t for each row execute function f();
alter trigger tr on t rename to tr2;
alter trigger tr on t rename to tr3;
alter trigger tr2 on t rename to other;
drop trigger tr2 on t;
alter trigger missing on t depends on extension missing_ext;
"), @"
    error: cannot find trigger `tr`
      ╭▸ 
    7 │ alter trigger tr on t rename to tr3;
      ╰╴              ━━
    error: trigger `other` on `t` already exists
      ╭▸ 
    8 │ alter trigger tr2 on t rename to other;
      ╰╴                                 ━━━━━
    error: cannot find trigger `missing`
       ╭▸ 
    10 │ alter trigger missing on t depends on extension missing_ext;
       ╰╴              ━━━━━━━
    error: cannot find extension `missing_ext`
       ╭▸ 
    10 │ alter trigger missing on t depends on extension missing_ext;
       ╰╴                                                ━━━━━━━━━━━
    ");
}

#[test]
fn replace_constraint_trigger() {
    assert_snapshot!(check("
create table t (a int);
create function f() returns trigger language plpgsql as 'begin return new; end';
create constraint trigger tr after insert on t for each row execute function f();
create or replace trigger tr after insert on t for each row execute function f();
"), @"
    error: trigger `tr` on `t` is a constraint trigger
      ╭▸ 
    5 │ create or replace trigger tr after insert on t for each row execute function f();
      ╰╴                          ━━
    ");
}

#[test]
fn alter_table_triggers() {
    assert_snapshot!(check("
create table t (a int);
create function tf() returns trigger language plpgsql as 'begin return new; end';
create trigger tr before insert on t for each row execute function tf();
alter table t disable trigger tr;
alter table t enable trigger tr;
alter table t enable always trigger tr;
alter table t enable replica trigger tr;
alter table t disable trigger all, enable trigger user;
alter table t disable trigger nope;
alter table t enable always trigger nope2;
"), @"
    error: cannot find trigger `nope`
       ╭▸ 
    10 │ alter table t disable trigger nope;
       ╰╴                              ━━━━
    error: cannot find trigger `nope2`
       ╭▸ 
    11 │ alter table t enable always trigger nope2;
       ╰╴                                    ━━━━━
    ");
}

#[test]
fn trigger_function_return_type() {
    assert_snapshot!(check("
create table t (a int);
create function f() returns int
  language sql
  as 'select 1';
create function tf() returns trigger
  language plpgsql
  as 'begin return new; end';
create function etf() returns event_trigger
  language plpgsql
  as 'begin end';
create trigger tr
  before insert
  on t
  for each row
  execute function f();
create trigger tr2
  before insert
  on t
  for each row
  execute function tf();
create trigger tr3
  before insert
  on t
  for each row
  execute function etf();
create trigger tr4
  before update
  on t
  for each row
  execute function suppress_redundant_updates_trigger();
create event trigger et on ddl_command_start execute function f();
create event trigger et2 on ddl_command_start execute function tf();
create event trigger et3 on ddl_command_start execute function etf();
"), @"
    error: function `f` must return `trigger`
       ╭▸ 
    16 │   execute function f();
       ╰╴                   ━
    error: function `etf` must return `trigger`
       ╭▸ 
    26 │   execute function etf();
       ╰╴                   ━━━
    error: function `f` must return `event_trigger`
       ╭▸ 
    32 │ create event trigger et on ddl_command_start execute function f();
       ╰╴                                                              ━
    error: function `tf` must return `event_trigger`
       ╭▸ 
    33 │ create event trigger et2 on ddl_command_start execute function tf();
       ╰╴                                                               ━━
    ");
}

#[test]
fn create_trigger_referencing_row() {
    assert_snapshot!(check("
create table t (a int);
create function tf() returns trigger language plpgsql as 'begin return null; end';
create trigger tr after update on t
  referencing old row as o new table as n
  for each statement
  execute function tf();
"), @"
    error: row variable naming in the `referencing` clause is not supported
      ╭▸ 
    5 │   referencing old row as o new table as n
      │                   ━━━
      ╰╴
    help: use `old table` or `new table` to name transition tables
      ╭╴
    5 -   referencing old row as o new table as n
    5 +   referencing old table as o new table as n
      ╰╴
    ");
}

#[test]
fn partition_row_triggers() {
    assert_snapshot!(check("
create function f() returns trigger
  language plpgsql
  as 'begin return null; end';
create table p (a int) partition by range (a);
create table p2
  partition of p
  for values from (0) to (10);
create trigger row_trg
  after insert
  on p
  for each row
  execute function f();
create trigger stmt_trg
  after insert
  on p
  for each statement
  execute function f();
alter table only p2 disable trigger row_trg;
alter table p2 disable trigger stmt_trg;
create trigger row_trg
  after insert
  on p2
  for each row
  execute function f();
create trigger stmt_trg
  after insert
  on p2
  for each row
  execute function f();
alter trigger row_trg on p rename to renamed;
alter table p2 enable trigger renamed;
alter table p detach partition p2;
alter table p2 enable trigger renamed;
"), @"
    error: cannot find trigger `stmt_trg`
       ╭▸ 
    20 │ alter table p2 disable trigger stmt_trg;
       ╰╴                               ━━━━━━━━
    error: trigger `row_trg` on `p2` already exists
       ╭▸ 
    21 │ create trigger row_trg
       ╰╴               ━━━━━━━
    error: cannot find trigger `renamed`
       ╭▸ 
    34 │ alter table p2 enable trigger renamed;
       ╰╴                              ━━━━━━━
    ");
}

#[test]
fn set_constraints_constraint_trigger() {
    assert_snapshot!(check("
create table t (a int);
create function f() returns trigger
  language plpgsql
  as $$ begin return null; end $$;
create constraint trigger ctrig
  after insert
  on t
  deferrable
  for each row
  execute function f();
create trigger plain
  after insert
  on t
  for each row
  execute function f();
set constraints ctrig deferred;
set constraints plain deferred;
"), @"
    error: cannot find constraint `plain`
       ╭▸ 
    18 │ set constraints plain deferred;
       ╰╴                ━━━━━
    ");
}

#[test]
fn trigger_function_args() {
    assert_snapshot!(check("
create function f1(a int) returns trigger
  language plpgsql
  as 'begin return null; end';

create function f2(variadic a int[]) returns event_trigger
  language plpgsql
  as 'begin end';

create function f3(inout a int) returns event_trigger
  language plpgsql
  as 'begin end';

create function f4(a int) returns trigger
  language c
  as 'lib', 'f4';

create function f5() returns trigger
  language plpgsql
  as 'begin return null; end';
"), @"
    error: trigger functions cannot have declared arguments
      ╭▸ 
    2 │ create function f1(a int) returns trigger
      │                   ━━━━━━━
      │
      ╰ help: use `tg_nargs` and `tg_argv` to access the trigger's arguments
    error: event trigger functions cannot have declared arguments
      ╭▸ 
    6 │ create function f2(variadic a int[]) returns event_trigger
      ╰╴                  ━━━━━━━━━━━━━━━━━━
    error: function `f3` must return `int4` because it has `out` parameters
       ╭▸ 
    10 │ create function f3(inout a int) returns event_trigger
       │                                         ━━━━━━━━━━━━━
       ╰╴
    help: the `out` parameters already determine the result type
       ╭╴
    10 - create function f3(inout a int) returns event_trigger
    10 + create function f3(inout a int)
       ╰╴
    ");
}

#[test]
fn composite_equality_field_type() {
    assert_snapshot!(check("
create function g() returns trigger
  language plpgsql
  as 'begin return new; end';
create table t (
  a json,
  b int
);
create trigger g
  before update
  on t
  for each row
  when (old.* is distinct from new.*)
  execute function g();

create table u (
  a int,
  b text
);
create trigger g
  before update
  on u
  for each row
  when (old.* is distinct from new.*)
  execute function g();
"), @"
    error: operator `=` cannot compare values of type `t`
       ╭▸ 
    13 │   when (old.* is distinct from new.*)
       │         ━━━━━━━━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ note: field `a` of type `t` has type `json`, which has no equality operator
    ");
}

#[test]
fn drop_cloned_partition_trigger() {
    assert_snapshot!(check("
create table t (a int) partition by list (a);
create table p
  partition of t
  for values in (1);
create trigger tr
  after insert
  on t
  for each row
  execute function suppress_redundant_updates_trigger();
drop trigger tr on p;

drop trigger tr on t;
drop trigger tr on p;
"), @"
    error: cannot drop trigger `tr` on table `p` because trigger `tr` on table `t` requires it
       ╭▸ 
    11 │ drop trigger tr on p;
       │              ━━
       │
       ╰ help: drop the trigger on the partitioned table instead
    error: cannot find trigger `tr`
       ╭▸ 
    14 │ drop trigger tr on p;
       ╰╴             ━━
    ");
}

#[test]
fn tsvector_update_trigger_columns() {
    assert_snapshot!(check("
create table t (
  d tsvector,
  a int,
  b text
);
create trigger g
  before insert
  on t
  for each row
  execute function tsvector_update_trigger(d, 'pg_catalog.english', a);
create trigger h
  before insert
  on t
  for each row
  execute function tsvector_update_trigger(a, 'pg_catalog.english', b);

create trigger i
  before insert
  on t
  for each row
  execute function tsvector_update_trigger(d, 'pg_catalog.english', b);
create trigger j
  before insert
  on t
  for each row
  execute function tsvector_update_trigger('d', 'pg_catalog.english', 'b');
"), @"
    error: column `a` is not of a character type
       ╭▸ 
    11 │   execute function tsvector_update_trigger(d, 'pg_catalog.english', a);
       ╰╴                                                                    ━
    error: column `a` is not of type `tsvector`
       ╭▸ 
    16 │   execute function tsvector_update_trigger(a, 'pg_catalog.english', b);
       ╰╴                                           ━
    ");
}

#[test]
fn trigger_when_relations() {
    assert_snapshot!(check("
create table t (a int);
create function f() returns trigger language plpgsql as $$ begin return new; end $$;

create trigger tr1 before insert on t for each row when (old.a is null) execute function f();
create trigger tr2 after insert on t for each row when (old.a > 0) execute function f();
create trigger tr3 before insert or update on t for each row when (old.a is null) execute function f();
create trigger tr6 before delete on t for each row when (new.a is null) execute function f();
create trigger tr7 after insert on t for each statement when (new.a is null) execute function f();

create trigger tr4 before update on t for each row when (old.a is distinct from new.a) execute function f();
create trigger tr5 before insert on t for each row when (new.a is null) execute function f();
"), @"
    error: `insert` trigger's `when` condition cannot reference `old` values
      ╭▸ 
    5 │ create trigger tr1 before insert on t for each row when (old.a is null) execute function f();
      ╰╴                                                         ━━━
    error: `insert` trigger's `when` condition cannot reference `old` values
      ╭▸ 
    6 │ create trigger tr2 after insert on t for each row when (old.a > 0) execute function f();
      ╰╴                                                        ━━━
    error: `insert` trigger's `when` condition cannot reference `old` values
      ╭▸ 
    7 │ create trigger tr3 before insert or update on t for each row when (old.a is null) execute function f();
      ╰╴                                                                   ━━━
    error: `delete` trigger's `when` condition cannot reference `new` values
      ╭▸ 
    8 │ create trigger tr6 before delete on t for each row when (new.a is null) execute function f();
      ╰╴                                                         ━━━
    error: statement trigger's `when` condition cannot reference column values
      ╭▸ 
    9 │ create trigger tr7 after insert on t for each statement when (new.a is null) execute function f();
      │                                                               ━━━
      │
      ╰ help: use `for each row` to reference `old` or `new`
    ");
}

#[test]
fn trigger_definitions() {
    assert_snapshot!(check("
create table t (a int);
create view v as select a from t;
create function f() returns trigger language plpgsql as $$ begin return new; end $$;

create trigger tr1 before truncate on t for each row execute function f();
create trigger tr2 before insert on t referencing new table as nt for each row execute function f();
create trigger tr3 after insert or update on t referencing new table as nt for each row execute function f();
create trigger tr4 after delete on t referencing new table as nt for each row execute function f();
create trigger tr5 after insert on t referencing old table as ot for each row execute function f();
create trigger tr6 after truncate on t referencing old table as ot for each statement execute function f();
create trigger tr7 after update of a on t referencing old table as ot for each row execute function f();
create trigger tr8 instead of insert on v for each statement execute function f();
create trigger tr9 instead of insert on v for each row when (true) execute function f();
create trigger tr10 instead of update of a on v for each row execute function f();
create trigger tr11 after update on t referencing old table as x new table as x for each row execute function f();
create trigger tr12 after update on t referencing old table as x old table as y for each row execute function f();
"), @"
    error: `truncate` triggers cannot be `for each row`
      ╭▸ 
    6 │ create trigger tr1 before truncate on t for each row execute function f();
      ╰╴                                        ━━━━━━━━━━━━
    error: transition tables can only be used with `after` triggers
      ╭▸ 
    7 │ create trigger tr2 before insert on t referencing new table as nt for each row execute function f();
      ╰╴                                      ━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: transition tables cannot be used with triggers on more than one event
      ╭▸ 
    8 │ create trigger tr3 after insert or update on t referencing new table as nt for each row execute function f();
      ╰╴                                               ━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: `new table` can only be used with `insert` or `update` triggers
      ╭▸ 
    9 │ create trigger tr4 after delete on t referencing new table as nt for each row execute function f();
      ╰╴                                                 ━━━━━━━━━━━━━━━
    error: `old table` can only be used with `delete` or `update` triggers
       ╭▸ 
    10 │ create trigger tr5 after insert on t referencing old table as ot for each row execute function f();
       ╰╴                                                 ━━━━━━━━━━━━━━━
    error: `truncate` triggers cannot use transition tables
       ╭▸ 
    11 │ create trigger tr6 after truncate on t referencing old table as ot for each statement execute function f();
       ╰╴                                       ━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: transition tables cannot be used with column-specific triggers
       ╭▸ 
    12 │ create trigger tr7 after update of a on t referencing old table as ot for each row execute function f();
       ╰╴                                          ━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: `instead of` triggers must be `for each row`
       ╭▸ 
    13 │ create trigger tr8 instead of insert on v for each statement execute function f();
       ╰╴                   ━━━━━━━━━━
    error: `instead of` triggers cannot have `when` conditions
       ╭▸ 
    14 │ create trigger tr9 instead of insert on v for each row when (true) execute function f();
       ╰╴                                                       ━━━━━━━━━━━
    error: `instead of` triggers cannot have column lists
       ╭▸ 
    15 │ create trigger tr10 instead of update of a on v for each row execute function f();
       ╰╴                               ━━━━━━━━━━━
    error: `old table` and `new table` cannot have the same name
       ╭▸ 
    16 │ create trigger tr11 after update on t referencing old table as x new table as x for each row execute function f();
       ╰╴                                                                              ━
    error: `old table` cannot be specified more than once
       ╭▸ 
    17 │ create trigger tr12 after update on t referencing old table as x old table as y for each row execute function f();
       ╰╴                                                                 ━━━━━━━━━━━━━━
    ");
}
