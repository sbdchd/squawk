use insta::assert_snapshot;

use super::check;

#[test]
fn create_access_method() {
    assert_snapshot!(check("
create function h(internal) returns index_am_handler language c as 'h';
create function wrong(int) returns index_am_handler language c as 'h';
create access method a type index handler h;
create access method b type table handler missing;
create access method c type index handler wrong;
create access method a type index handler h;
create access method btree type index handler h;
"), @"
    error: cannot find function `missing`
      ╭▸ 
    5 │ create access method b type table handler missing;
      ╰╴                                          ━━━━━━━
    error: cannot find function `wrong`
      ╭▸ 
    6 │ create access method c type index handler wrong;
      ╰╴                                          ━━━━━
    error: access method `a` already exists
      ╭▸ 
    7 │ create access method a type index handler h;
      ╰╴                     ━
    error: access method `btree` already exists
      ╭▸ 
    8 │ create access method btree type index handler h;
      ╰╴                     ━━━━━
    ");
}

#[test]
fn access_method_handler_return_type() {
    assert_snapshot!(check("
create access method bad_index
  type index
  handler heap_tableam_handler;
create access method bad_table
  type table
  handler bthandler;

create function wrong_handler(internal) returns int
  language c
  as 'handler';
create access method bad_custom
  type index
  handler wrong_handler;

create access method good_index
  type index
  handler bthandler;
create access method good_table
  type table
  handler heap_tableam_handler;
"), @"
    error: access method handler `heap_tableam_handler` must return `index_am_handler`, found `table_am_handler`
      ╭▸ 
    4 │   handler heap_tableam_handler;
      ╰╴          ━━━━━━━━━━━━━━━━━━━━
    error: access method handler `bthandler` must return `table_am_handler`, found `index_am_handler`
      ╭▸ 
    7 │   handler bthandler;
      ╰╴          ━━━━━━━━━
    error: access method handler `wrong_handler` must return `index_am_handler`, found `int4`
       ╭▸ 
    14 │   handler wrong_handler;
       ╰╴          ━━━━━━━━━━━━━
    ");
}

#[test]
fn drop_access_method() {
    assert_snapshot!(check("
create function h(internal) returns index_am_handler language c as 'h';
create access method a type index handler h;
drop access method a;
drop access method a;
drop access method if exists a;
create access method a type index handler h;
"), @"
    error: cannot find access method `a`
      ╭▸ 
    5 │ drop access method a;
      ╰╴                   ━
    ");
}

#[test]
fn access_method_rollback() {
    assert_snapshot!(check("
create function h(internal) returns index_am_handler language c as 'h';
create table t (a int);
begin;
create access method a type index handler h;
rollback;
create index on t using a (a);
"), @"
    error: cannot find access method `a`
      ╭▸ 
    7 │ create index on t using a (a);
      ╰╴                        ━
    ");
}

#[test]
fn access_method_refs() {
    assert_snapshot!(check("
create table t (a int) using heap;
create table t2 (a int) using btree;
create table t3 (a int) using missing;
create table t4 using heap as select 1 as a;
create materialized view m using heap as select 1 as a;
create materialized view m2 using gist as select 1 as a;
create index on t using btree (a);
create index on t using hash (a);
create index on t using heap (a);
create index on t using missing (a);
alter table t set access method heap;
alter table t set access method gin;
create table t5 (a int, exclude using gist (a with =));
create table t6 (a int, exclude using missing (a with =));
"), @"
    error: `btree` is not a table access method
      ╭▸ 
    3 │ create table t2 (a int) using btree;
      ╰╴                              ━━━━━
    error: cannot find access method `missing`
      ╭▸ 
    4 │ create table t3 (a int) using missing;
      ╰╴                              ━━━━━━━
    error: `gist` is not a table access method
      ╭▸ 
    7 │ create materialized view m2 using gist as select 1 as a;
      ╰╴                                  ━━━━
    error: `heap` is not an index access method
       ╭▸ 
    10 │ create index on t using heap (a);
       ╰╴                        ━━━━
    error: cannot find access method `missing`
       ╭▸ 
    11 │ create index on t using missing (a);
       ╰╴                        ━━━━━━━
    error: `gin` is not a table access method
       ╭▸ 
    13 │ alter table t set access method gin;
       ╰╴                                ━━━
    error: type `int4` has no default operator class for access method `gist`
       ╭▸ 
    14 │ create table t5 (a int, exclude using gist (a with =));
       │                                             ━
       │
       ╰ help: specify an operator class
    error: cannot find access method `missing`
       ╭▸ 
    15 │ create table t6 (a int, exclude using missing (a with =));
       ╰╴                                      ━━━━━━━
    ");
}

#[test]
fn tablesample() {
    assert_snapshot!(check("
create table t (a int);
select a from t tablesample bernoulli (10);
select a from t tablesample system (10) repeatable (42);
select a from t tablesample pg_catalog.system (10);
select a from t tablesample nope (10);
select a from t tablesample bernoulli (nope);
select x.a from t as x tablesample system (1 + 2) repeatable (nope2);
"), @"
    error: cannot find function `nope`
      ╭▸ 
    6 │ select a from t tablesample nope (10);
      ╰╴                            ━━━━
    error: cannot find column `nope`
      ╭▸ 
    7 │ select a from t tablesample bernoulli (nope);
      ╰╴                                       ━━━━
    error: cannot find column `nope2`
      ╭▸ 
    8 │ select x.a from t as x tablesample system (1 + 2) repeatable (nope2);
      ╰╴                                                              ━━━━━
    ");
}

#[test]
fn tablesample_argument_types() {
    assert_snapshot!(check("
create table t (a int);

select * from t tablesample bernoulli (true);
select * from t tablesample system (10) repeatable ('x'::text);

select * from t tablesample bernoulli (1.5::numeric) repeatable (1::bigint);
"), @"
    error: mismatched types for argument of `tablesample`
      ╭▸ 
    4 │ select * from t tablesample bernoulli (true);
      │                                        ━━━━
      │
      ╰ note: expected `float4`, found `bool`
    error: mismatched types for argument of `repeatable`
      ╭▸ 
    5 │ select * from t tablesample system (10) repeatable ('x'::text);
      │                                                     ━━━━━━━━━
      │
      ╰ note: expected `float8`, found `text`
    ");
}

#[test]
fn tablesample_string_literals() {
    assert_snapshot!(check("
create table t (a int);
select a from t tablesample bernoulli ('10');
select a from t tablesample bernoulli ('x');
select a from t tablesample pg_catalog.system (('1e40'));
select a from t tablesample system (1) repeatable ('1e400');
select a from t tablesample nope ('x');
"), @"
    error: invalid input value `x` for type `float4`
      ╭▸ 
    4 │ select a from t tablesample bernoulli ('x');
      ╰╴                                       ━━━
    error: value `1e40` is out of range for type `float4`
      ╭▸ 
    5 │ select a from t tablesample pg_catalog.system (('1e40'));
      ╰╴                                                ━━━━━━
    error: value `1e400` is out of range for type `float8`
      ╭▸ 
    6 │ select a from t tablesample system (1) repeatable ('1e400');
      ╰╴                                                   ━━━━━━━
    error: cannot find function `nope`
      ╭▸ 
    7 │ select a from t tablesample nope ('x');
      ╰╴                            ━━━━
    ");
}

#[test]
fn rtree_is_gist() {
    assert_snapshot!(check("
create table t (
  a box,
  b int
);
create index on t using rtree (a);
create unique index on t using rtree (a);
create index on t using rtree (b);
create index on t using nope (a);
create table ex (
  a box,
  exclude using rtree (a with &&)
);
create operator family fam
  using rtree;
drop access method rtree;
"), @"
    error: access method `gist` does not support unique indexes
      ╭▸ 
    7 │ create unique index on t using rtree (a);
      ╰╴                               ━━━━━
    error: type `int4` has no default operator class for access method `gist`
      ╭▸ 
    8 │ create index on t using rtree (b);
      │                                ━
      │
      ╰ help: specify an operator class
    error: cannot find access method `nope`
      ╭▸ 
    9 │ create index on t using nope (a);
      ╰╴                        ━━━━
    error: cannot find access method `rtree`
       ╭▸ 
    15 │   using rtree;
       ╰╴        ━━━━━
    error: cannot find access method `rtree`
       ╭▸ 
    16 │ drop access method rtree;
       ╰╴                   ━━━━━
    ");
}
