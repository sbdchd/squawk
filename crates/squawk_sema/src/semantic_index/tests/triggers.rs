use insta::assert_snapshot;

use super::check;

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
    error: column `z` does not exist
      ╭▸ 
    5 │ create trigger tr after update of a, z on t
      ╰╴                                     ━
    error: column `new.zz` does not exist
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
create trigger tr after insert on t
  from missing_from
  for each row execute function f();
"), @"
    error: relation `missing_table` does not exist
      ╭▸ 
    2 │ create trigger tr after insert on missing_table
      ╰╴                                  ━━━━━━━━━━━━━
    error: function `missing_fn()` does not exist
      ╭▸ 
    3 │   for each row execute function missing_fn();
      ╰╴                                ━━━━━━━━━━
    error: relation `missing_from` does not exist
      ╭▸ 
    7 │   from missing_from
      ╰╴       ━━━━━━━━━━━━
    error: function `f` takes 1 argument but 0 were supplied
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
    error: column reference `a` is ambiguous
      ╭▸ 
    5 │   for each row when (a > 1) execute function f();
      ╰╴                     ━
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
    error: trigger `tr` for relation `t` already exists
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
    error: trigger `tr` does not exist
      ╭▸ 
    6 │ drop trigger tr on t;
      ╰╴             ━━
    error: relation `missing_table` does not exist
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
    error: trigger `tr` does not exist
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
    error: trigger `tr` does not exist
      ╭▸ 
    7 │ alter trigger tr on t rename to tr3;
      ╰╴              ━━
    error: trigger `other` for relation `t` already exists
      ╭▸ 
    8 │ alter trigger tr2 on t rename to other;
      ╰╴                                 ━━━━━
    error: trigger `missing` does not exist
       ╭▸ 
    10 │ alter trigger missing on t depends on extension missing_ext;
       ╰╴              ━━━━━━━
    error: extension `missing_ext` does not exist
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
create or replace constraint trigger tr2 after insert on t for each row execute function f();
"), @"
    error: trigger `tr` for relation `t` is a constraint trigger
      ╭▸ 
    5 │ create or replace trigger tr after insert on t for each row execute function f();
      ╰╴                          ━━
    error: `create or replace constraint trigger` is not supported
      ╭▸ 
    6 │ create or replace constraint trigger tr2 after insert on t for each row execute function f();
      ╰╴       ━━━━━━━━━━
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
    error: trigger `nope` does not exist
       ╭▸ 
    10 │ alter table t disable trigger nope;
       ╰╴                              ━━━━
    error: trigger `nope2` does not exist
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
    error: function `f` must return type `trigger`
       ╭▸ 
    16 │   execute function f();
       ╰╴                   ━
    error: function `etf` must return type `trigger`
       ╭▸ 
    26 │   execute function etf();
       ╰╴                   ━━━
    error: function `f` must return type `event_trigger`
       ╭▸ 
    32 │ create event trigger et on ddl_command_start execute function f();
       ╰╴                                                              ━
    error: function `tf` must return type `event_trigger`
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
    error: trigger `stmt_trg` does not exist
       ╭▸ 
    20 │ alter table p2 disable trigger stmt_trg;
       ╰╴                               ━━━━━━━━
    error: trigger `row_trg` for relation `p2` already exists
       ╭▸ 
    21 │ create trigger row_trg
       ╰╴               ━━━━━━━
    error: trigger `renamed` does not exist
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
    error: constraint `plain` does not exist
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
      ╰ hint: use `tg_nargs` and `tg_argv` to access the trigger's arguments
    error: event trigger functions cannot have declared arguments
      ╭▸ 
    6 │ create function f2(variadic a int[]) returns event_trigger
      ╰╴                  ━━━━━━━━━━━━━━━━━━
    error: function result type must be `int4` because of `out` parameters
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
