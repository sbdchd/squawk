use insta::assert_snapshot;

use super::check;

#[test]
fn more_statements_outside_transaction_blocks() {
    assert_snapshot!(check("
create table t (a int);
create table p (a int) partition by list (a);
create table p1
  partition of p
  for values in (1);
begin;
cluster;
reindex table concurrently t;
reindex system;
reindex table p;
alter table p detach partition p1 concurrently;
cluster p;
create subscription s connection 'dbname=x' publication pub;
reindex table t;
create subscription s2
  connection 'dbname=x'
  publication pub
  with (connect = false);
commit;
"), @"
    error: cannot run `cluster` inside a transaction block
      ╭▸ 
    8 │ cluster;
      ╰╴━━━━━━━━
    error: cannot run `reindex concurrently` inside a transaction block
      ╭▸ 
    9 │ reindex table concurrently t;
      ╰╴━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cannot run `reindex database, schema, or system` inside a transaction block
       ╭▸ 
    10 │ reindex system;
       ╰╴━━━━━━━━━━━━━━━
    error: cannot run `reindex on a partitioned table` inside a transaction block
       ╭▸ 
    11 │ reindex table p;
       ╰╴━━━━━━━━━━━━━━━━
    error: cannot run `detach partition concurrently` inside a transaction block
       ╭▸ 
    12 │ alter table p detach partition p1 concurrently;
       ╰╴━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cannot run `cluster on a partitioned table` inside a transaction block
       ╭▸ 
    13 │ cluster p;
       ╰╴━━━━━━━━━━
    error: cannot run `create subscription with create_slot = true` inside a transaction block
       ╭▸ 
    14 │ create subscription s connection 'dbname=x' publication pub;
       ╰╴━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn unresolved_savepoint() {
    assert_snapshot!(check("
begin;
savepoint a;
savepoint b;
release a;
rollback to b;
commit;
rollback to a;
"), @"
    error: cannot find savepoint `b`
      ╭▸ 
    6 │ rollback to b;
      ╰╴            ━
    error: `rollback to savepoint` can only be used in a transaction block
      ╭▸ 
    8 │ rollback to a;
      ╰╴━━━━━━━━━━━━━━
    ");
}

#[test]
fn unknown_prepared_transaction() {
    assert_snapshot!(check("
commit prepared 'foo';
rollback prepared 'bar';
"), @"no diagnostics");
}

#[test]
fn rollback_to_savepoint() {
    assert_snapshot!(check("
begin;
create table t (a int);
savepoint sp;
create table u (a int);
drop table t;
rollback to savepoint sp;
select a from t;
select a from u;
create table v (a int);
rollback to sp;
select a from v;
commit;
select a from t;
"), @"
    error: cannot find relation `u`
      ╭▸ 
    9 │ select a from u;
      │               ━
      ╰╴
    help: a relation with a similar name exists
      ╭╴
    9 - select a from u;
    9 + select a from t;
      ╰╴
    error: cannot find relation `v`
       ╭▸ 
    12 │ select a from v;
       │               ━
       ╰╴
    help: a relation with a similar name exists
       ╭╴
    12 - select a from v;
    12 + select a from t;
       ╰╴
    ");
}

#[test]
fn rollback_to_savepoint_search_path() {
    assert_snapshot!(check("
create schema app;
create table app.t (a int);
begin;
savepoint sp;
set local search_path = app;
select a from t;
rollback to sp;
select a from t;
set search_path = app;
savepoint sp2;
set search_path = public;
rollback to sp2;
select a from t;
commit;
select a from t;
"), @"
    error: cannot find relation `t`
      ╭▸ 
    9 │ select a from t;
      ╰╴              ━
    ");
}

#[test]
fn release_savepoint_keeps_changes() {
    assert_snapshot!(check("
begin;
savepoint a;
create table t (a int);
release a;
select a from t;
rollback;
select a from t;
"), @"
    error: cannot find relation `t`
      ╭▸ 
    8 │ select a from t;
      ╰╴              ━
    ");
}

#[test]
fn rollback_and_chain() {
    assert_snapshot!(check("
begin;
rollback and chain;
create table t (a int);
rollback;
select a from t;
begin;
commit and chain;
create table u (a int);
rollback;
select a from u;
"), @"
    error: cannot find relation `t`
      ╭▸ 
    6 │ select a from t;
      ╰╴              ━
    error: cannot find relation `u`
       ╭▸ 
    11 │ select a from u;
       ╰╴              ━
    ");
}

#[test]
fn prepare_transaction_keeps_changes() {
    assert_snapshot!(check("
begin;
create table t (a int);
prepare transaction 'foo';
rollback;
select a from t;
"), @"no diagnostics");
}

#[test]
fn rollback_in_function_body_keeps_outer_transaction() {
    assert_snapshot!(check("
begin;
drop table if exists t;
create function f() returns int language sql as $$
begin;
commit;
$$;
create table t (a int);
rollback;
select a from t;
"), @"
    error: cannot use `begin` in an SQL function
      ╭▸ 
    5 │ begin;
      ╰╴━━━━━━
    error: cannot use `commit` in an SQL function
      ╭▸ 
    6 │ commit;
      ╰╴━━━━━━━
    error: cannot find relation `t`
       ╭▸ 
    10 │ select a from t;
       ╰╴              ━
    ");
}

#[test]
fn on_commit_drop_temp_table() {
    assert_snapshot!(check("
begin;
create temp table t (a int) on commit drop;
commit;
create temp table t (b int);

begin;
create temp table u on commit drop as select 1 a;
commit;
create temp table u (b int);
"), @"no diagnostics");
}

#[test]
fn discard_temp_and_all() {
    assert_snapshot!(check("
create temp table t (a int);
create temp sequence s;
discard temp;
create temp table t (b int);
create temp sequence s;

create temp table t2 (a int);
create schema sc;
set search_path = sc;
prepare p as select 1;
discard all;
create temp table t2 (b int);
create table pt (a int);
select a from public.pt;
prepare p as select 1;
"), @"no diagnostics");
}

#[test]
fn rollback_prepared_catalog_changes() {
    assert_snapshot!(check("
begin;
create table t (a int);
prepare transaction 'g';
rollback prepared 'g';
create table t (b text);

create table u (a int);
begin;
drop table u;
prepare transaction 'g2';
rollback prepared 'g2';
select a from u;

create table w (a int);
begin;
alter table w add column b int;
prepare transaction 'g3';
rollback prepared 'g3';
alter table w add column b int;
"), @"no diagnostics");
}

#[test]
fn statement_in_transaction_block() {
    assert_snapshot!(check("
create table t (a int);
begin;
vacuum t;
create index concurrently i on t (a);
drop index concurrently i;
create database d;
discard all;
commit;

vacuum t;
discard all;
begin;
discard plans;
commit;
"), @"
    error: cannot run `vacuum` inside a transaction block
      ╭▸ 
    4 │ vacuum t;
      ╰╴━━━━━━━━━
    error: cannot run `create index concurrently` inside a transaction block
      ╭▸ 
    5 │ create index concurrently i on t (a);
      ╰╴━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cannot run `drop index concurrently` inside a transaction block
      ╭▸ 
    6 │ drop index concurrently i;
      ╰╴━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cannot run `create database` inside a transaction block
      ╭▸ 
    7 │ create database d;
      ╰╴━━━━━━━━━━━━━━━━━━
    error: cannot run `discard all` inside a transaction block
      ╭▸ 
    8 │ discard all;
      ╰╴━━━━━━━━━━━━
    ");
}

#[test]
fn statement_outside_transaction_block() {
    assert_snapshot!(check("
create table t (a int);
lock table t;
savepoint s;
release savepoint s;

begin;
lock table t;
savepoint s;
release savepoint s;
commit;
"), @"
    error: `lock table` can only be used in a transaction block
      ╭▸ 
    3 │ lock table t;
      ╰╴━━━━━━━━━━━━━
    error: `savepoint` can only be used in a transaction block
      ╭▸ 
    4 │ savepoint s;
      ╰╴━━━━━━━━━━━━
    error: `release savepoint` can only be used in a transaction block
      ╭▸ 
    5 │ release savepoint s;
      ╰╴━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn read_only_transaction() {
    assert_snapshot!(check("
create table t (a int);
begin read only;
insert into t values (1);
update t set a = 2;
create table u (a int);
create temp table v (a int);
commit;
begin;
set transaction read only;
delete from t;
commit;
set session characteristics as transaction read only;
insert into t values (1);
set session characteristics as transaction read write;

begin read only;
select * from t;
commit;
create temp table w (a int);
begin read only;
insert into w values (1);
commit;
begin read only read write;
insert into t values (1);
commit;
insert into t values (1);
"), @"
    error: cannot run this statement in a read-only transaction
      ╭▸ 
    4 │ insert into t values (1);
      ╰╴━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cannot run this statement in a read-only transaction
      ╭▸ 
    5 │ update t set a = 2;
      ╰╴━━━━━━━━━━━━━━━━━━━
    error: cannot run this statement in a read-only transaction
      ╭▸ 
    6 │ create table u (a int);
      ╰╴━━━━━━━━━━━━━━━━━━━━━━━
    error: cannot run this statement in a read-only transaction
      ╭▸ 
    7 │ create temp table v (a int);
      ╰╴━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cannot run this statement in a read-only transaction
       ╭▸ 
    11 │ delete from t;
       ╰╴━━━━━━━━━━━━━━
    error: cannot run this statement in a read-only transaction
       ╭▸ 
    14 │ insert into t values (1);
       ╰╴━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn transaction_mode_after_query() {
    assert_snapshot!(check("
begin;
select 1;
set transaction isolation level serializable;
commit;
begin read only;
select 1;
set transaction read write;
commit;

begin;
set transaction isolation level serializable;
select 1;
set transaction read only;
commit;
begin isolation level repeatable read;
set local search_path = public;
set transaction isolation level serializable;
commit;
"), @"
    error: cannot set the isolation level after the transaction has run a query
      ╭▸ 
    4 │ set transaction isolation level serializable;
      ╰╴                ━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cannot make the transaction read-write after it has run a query
      ╭▸ 
    8 │ set transaction read write;
      ╰╴                ━━━━━━━━━━
    ");
}

#[test]
fn reset_transaction_parameter() {
    assert_snapshot!(check("
reset transaction_isolation;
reset transaction_read_only;
reset transaction_deferrable;

reset search_path;
reset all;
"), @"
    error: parameter `transaction_isolation` cannot be reset
      ╭▸ 
    2 │ reset transaction_isolation;
      │       ━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: set it with `set transaction` instead
    error: parameter `transaction_read_only` cannot be reset
      ╭▸ 
    3 │ reset transaction_read_only;
      │       ━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: set it with `set transaction` instead
    error: parameter `transaction_deferrable` cannot be reset
      ╭▸ 
    4 │ reset transaction_deferrable;
      │       ━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: set it with `set transaction` instead
    ");
}

#[test]
fn prepare_transaction_temporary_objects() {
    assert_snapshot!(check("
create temp table t (a int);
begin;
select * from t;
prepare transaction 'x';
begin;
create temp table u (a int);
prepare transaction 'y';

create table v (a int);
begin;
select * from v;
prepare transaction 'z';
"), @"
    error: cannot prepare a transaction that has used temporary objects
      ╭▸ 
    5 │ prepare transaction 'x';
      ╰╴━━━━━━━━━━━━━━━━━━━━━━━━
    error: cannot prepare a transaction that has used temporary objects
      ╭▸ 
    8 │ prepare transaction 'y';
      ╰╴━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn checkpoint_options() {
    assert_snapshot!(check("
checkpoint (wrong);
checkpoint (mode wrong);

checkpoint (flush_unlogged);
checkpoint (mode fast);
checkpoint (mode 'spread');
checkpoint;
"), @"
    error: unknown `checkpoint` option `wrong`
      ╭▸ 
    2 │ checkpoint (wrong);
      │             ━━━━━
      │
      ╰ help: valid options are `flush_unlogged` and `mode`
    error: invalid `checkpoint` mode `wrong`
      ╭▸ 
    3 │ checkpoint (mode wrong);
      │                  ━━━━━
      │
      ╰ help: use `fast` or `spread`
    ");
}
