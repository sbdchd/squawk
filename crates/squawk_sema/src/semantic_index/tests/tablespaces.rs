use insta::assert_snapshot;

use super::check;

#[test]
fn tablespace_missing() {
    assert_snapshot!(check("
create table t (a int, b int, unique (a) using index tablespace ts2) tablespace ts1;
create index i on t (b) tablespace ts3;
alter table t set tablespace ts4;
alter index i set tablespace ts5;
alter table all in tablespace ts6 set tablespace ts7;
reindex (tablespace ts8) table t;
create table u tablespace ts9 as select 1;
alter tablespace ts10 set (seq_page_cost = 1);
drop tablespace ts11;
drop tablespace if exists ts12;
"), @"
    error: cannot find tablespace `ts2`
      ╭▸ 
    2 │ create table t (a int, b int, unique (a) using index tablespace ts2) tablespace ts1;
      ╰╴                                                                ━━━
    error: cannot find tablespace `ts1`
      ╭▸ 
    2 │ create table t (a int, b int, unique (a) using index tablespace ts2) tablespace ts1;
      ╰╴                                                                                ━━━
    error: cannot find tablespace `ts3`
      ╭▸ 
    3 │ create index i on t (b) tablespace ts3;
      ╰╴                                   ━━━
    error: cannot find tablespace `ts4`
      ╭▸ 
    4 │ alter table t set tablespace ts4;
      ╰╴                             ━━━
    error: cannot find tablespace `ts5`
      ╭▸ 
    5 │ alter index i set tablespace ts5;
      ╰╴                             ━━━
    error: cannot find tablespace `ts6`
      ╭▸ 
    6 │ alter table all in tablespace ts6 set tablespace ts7;
      ╰╴                              ━━━
    error: cannot find tablespace `ts7`
      ╭▸ 
    6 │ alter table all in tablespace ts6 set tablespace ts7;
      ╰╴                                                 ━━━
    error: cannot find tablespace `ts8`
      ╭▸ 
    7 │ reindex (tablespace ts8) table t;
      ╰╴                    ━━━
    error: cannot find tablespace `ts9`
      ╭▸ 
    8 │ create table u tablespace ts9 as select 1;
      ╰╴                          ━━━
    error: cannot find tablespace `ts10`
      ╭▸ 
    9 │ alter tablespace ts10 set (seq_page_cost = 1);
      ╰╴                 ━━━━
    error: cannot find tablespace `ts11`
       ╭▸ 
    10 │ drop tablespace ts11;
       ╰╴                ━━━━
    ");
}

#[test]
fn tablespace_created_and_dropped() {
    assert_snapshot!(check("
create tablespace ts location '/data';
create table t (a int) tablespace ts;
create index i on t (a) tablespace pg_default;
alter table t set tablespace pg_default;
drop tablespace ts;
create table u (a int) tablespace ts;
"), @"
    error: cannot find tablespace `ts`
      ╭▸ 
    7 │ create table u (a int) tablespace ts;
      ╰╴                                  ━━
    ");
}

#[test]
fn duplicate_tablespace_and_database() {
    assert_snapshot!(check("
create tablespace ts location '/tmp';
create tablespace ts location '/tmp';
create database d;
create database d;
"), @"
    error: tablespace `ts` already exists
      ╭▸ 
    3 │ create tablespace ts location '/tmp';
      ╰╴                  ━━
    error: database `d` already exists
      ╭▸ 
    5 │ create database d;
      ╰╴                ━
    ");
}

#[test]
fn alter_tablespace_rename() {
    assert_snapshot!(check("
create tablespace ts location '/data';
create tablespace other location '/other';
alter tablespace ts rename to ts2;
create table t (a int) tablespace ts;
create table u (a int) tablespace ts2;
alter tablespace ts2 rename to other;
alter tablespace nope rename to x;
begin;
alter tablespace ts2 rename to ts3;
rollback;
create table v (a int) tablespace ts2;
create table w (a int) tablespace ts3;
"), @"
    error: cannot find tablespace `ts`
      ╭▸ 
    5 │ create table t (a int) tablespace ts;
      ╰╴                                  ━━
    error: tablespace `other` already exists
      ╭▸ 
    7 │ alter tablespace ts2 rename to other;
      ╰╴                               ━━━━━
    error: cannot find tablespace `nope`
      ╭▸ 
    8 │ alter tablespace nope rename to x;
      ╰╴                 ━━━━
    error: cannot find tablespace `ts3`
       ╭▸ 
    13 │ create table w (a int) tablespace ts3;
       ╰╴                                  ━━━
    ");
}

#[test]
fn repeated_set_tablespace() {
    assert_snapshot!(check("
create table t (a int);

alter table t set tablespace pg_default, set tablespace pg_default;
alter table t set access method heap, set access method heap;

alter table t set tablespace pg_default, set access method heap;
"), @"
    error: `set tablespace` can only be specified once
      ╭▸ 
    4 │ alter table t set tablespace pg_default, set tablespace pg_default;
      ╰╴                                         ━━━━━━━━━━━━━━━━━━━━━━━━━
    error: `set access method` can only be specified once
      ╭▸ 
    5 │ alter table t set access method heap, set access method heap;
      ╰╴                                      ━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn relation_in_pg_global() {
    assert_snapshot!(check("
create table t (a int);

alter table t set tablespace pg_global;
create table u (a int) tablespace pg_global;
create index i on t (a) tablespace pg_global;
alter index i set tablespace pg_global;
create materialized view m tablespace pg_global as select 1;

alter table t set tablespace pg_default;
"), @"
    error: only shared system catalogs can be placed in `pg_global`
      ╭▸ 
    4 │ alter table t set tablespace pg_global;
      ╰╴                             ━━━━━━━━━
    error: only shared system catalogs can be placed in `pg_global`
      ╭▸ 
    5 │ create table u (a int) tablespace pg_global;
      ╰╴                                  ━━━━━━━━━
    error: only shared system catalogs can be placed in `pg_global`
      ╭▸ 
    6 │ create index i on t (a) tablespace pg_global;
      ╰╴                                   ━━━━━━━━━
    error: only shared system catalogs can be placed in `pg_global`
      ╭▸ 
    7 │ alter index i set tablespace pg_global;
      ╰╴                             ━━━━━━━━━
    error: only shared system catalogs can be placed in `pg_global`
      ╭▸ 
    8 │ create materialized view m tablespace pg_global as select 1;
      ╰╴                                      ━━━━━━━━━
    ");
}
