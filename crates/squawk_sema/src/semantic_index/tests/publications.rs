use insta::assert_snapshot;

use super::check;

#[test]
fn temporary_table_in_publication() {
    assert_snapshot!(check("
create temp table t (a int);
create publication p for table t;
create table u (a int);
create publication q for table u;
alter publication q add table t;
"), @"
    error: cannot add temporary table `t` to a publication
      ╭▸ 
    3 │ create publication p for table t;
      ╰╴                               ━
    error: cannot add temporary table `t` to a publication
      ╭▸ 
    6 │ alter publication q add table t;
      ╰╴                              ━
    ");
}

#[test]
fn alter_publication_membership() {
    assert_snapshot!(check("
create table t (a int primary key);
create table u (a int primary key);
create publication p for table t;
alter publication p add table t;
alter publication p drop table u;
alter publication p add table u;
alter publication p drop table t;
"), @"
    error: table `t` is already a member of publication `p`
      ╭▸ 
    5 │ alter publication p add table t;
      ╰╴                    ━━━━━━━━━━━
    error: table `u` is not a member of publication `p`
      ╭▸ 
    6 │ alter publication p drop table u;
      ╰╴                    ━━━━━━━━━━━━
    ");
}

#[test]
fn publication_row_filter_expressions() {
    assert_snapshot!(check("
create table t (a int primary key);
create function user_defined_fn(int) returns bool
  language sql
  immutable
  as $$ select true $$;
create publication p1 for table t where (count(*) > 0);
create publication p2 for table t where (a > random());
create publication p3 for table t where (user_defined_fn(a));
create publication p4 for table t where (xmin::text = '1');
create publication ok for table t where (a > 0 and abs(a) < 10);
"), @"
    error: publication row filters cannot use aggregate function `count`
      ╭▸ 
    7 │ create publication p1 for table t where (count(*) > 0);
      ╰╴                                         ━━━━━
    error: publication row filters can only call immutable functions, not `random`
      ╭▸ 
    8 │ create publication p2 for table t where (a > random());
      ╰╴                                             ━━━━━━
    error: publication row filters cannot call user-defined function `user_defined_fn`
      ╭▸ 
    9 │ create publication p3 for table t where (user_defined_fn(a));
      ╰╴                                         ━━━━━━━━━━━━━━━
    error: publication row filters cannot reference system column `xmin`
       ╭▸ 
    10 │ create publication p4 for table t where (xmin::text = '1');
       ╰╴                                         ━━━━
    ");
}

#[test]
fn virtual_column_in_publication() {
    assert_snapshot!(check("
create table t (
  a int primary key,
  b int generated always as (a * 2) virtual,
  c int generated always as (a * 2) stored
);
create publication p for table t (a, b);
create publication q for table t (a, c);
"), @"
    error: cannot use virtual generated column `b` in a publication column list
      ╭▸ 
    7 │ create publication p for table t (a, b);
      ╰╴                                     ━
    ");
}

#[test]
fn create_publication() {
    assert_snapshot!(check("
create schema s;
create table t (a int, b int);
create table u (c int);
create publication p for table t (a, b) where (a > 0 and zz = 1), only u;
create publication p2 for table t (a, missing_col), missing_table;
create publication p3 for tables in schema s, current_schema;
create publication p4 for tables in schema missing_schema;
create publication p5 for all tables;
create publication p6 with (publish = 'insert');
create publication p;
"), @"
    error: cannot find column `zz`
      ╭▸ 
    5 │ create publication p for table t (a, b) where (a > 0 and zz = 1), only u;
      ╰╴                                                         ━━
    error: cannot find column `missing_col`
      ╭▸ 
    6 │ create publication p2 for table t (a, missing_col), missing_table;
      ╰╴                                      ━━━━━━━━━━━
    error: cannot find relation `missing_table`
      ╭▸ 
    6 │ create publication p2 for table t (a, missing_col), missing_table;
      ╰╴                                                    ━━━━━━━━━━━━━
    error: cannot find schema `missing_schema`
      ╭▸ 
    8 │ create publication p4 for tables in schema missing_schema;
      ╰╴                                           ━━━━━━━━━━━━━━
    error: publication `p` already exists
       ╭▸ 
    11 │ create publication p;
       ╰╴                   ━
    ");
}

#[test]
fn alter_publication() {
    assert_snapshot!(check("
create role r;
create table t (a int);
create publication p;
create publication p2;
alter publication p add table t where (a > 1);
alter publication p add table missing_table;
alter publication p drop table t;
alter publication p set table t (a, missing_col);
alter publication p set (publish = 'update');
alter publication p owner to r;
alter publication p owner to missing_role;
alter publication missing add table t;
alter publication p rename to p2;
alter publication p rename to p3;
alter publication p3 add table t;
alter publication p add table t;
"), @"
    error: cannot find relation `missing_table`
      ╭▸ 
    7 │ alter publication p add table missing_table;
      ╰╴                              ━━━━━━━━━━━━━
    error: cannot find column `missing_col`
      ╭▸ 
    9 │ alter publication p set table t (a, missing_col);
      ╰╴                                    ━━━━━━━━━━━
    error: cannot find role `missing_role`
       ╭▸ 
    12 │ alter publication p owner to missing_role;
       ╰╴                             ━━━━━━━━━━━━
    error: cannot find publication `missing`
       ╭▸ 
    13 │ alter publication missing add table t;
       ╰╴                  ━━━━━━━
    error: publication `p2` already exists
       ╭▸ 
    14 │ alter publication p rename to p2;
       ╰╴                              ━━
    error: table `t` is already a member of publication `p3`
       ╭▸ 
    16 │ alter publication p3 add table t;
       ╰╴                     ━━━━━━━━━━━
    error: cannot find publication `p`
       ╭▸ 
    17 │ alter publication p add table t;
       ╰╴                  ━
    ");
}

#[test]
fn drop_publication() {
    assert_snapshot!(check("
create publication p;
create publication p2;
drop publication p, p2;
drop publication p;
drop publication if exists p, missing;
begin;
create publication p3;
rollback;
drop publication p3;
"), @"
    error: cannot find publication `p`
      ╭▸ 
    5 │ drop publication p;
      ╰╴                 ━
    error: cannot find publication `p3`
       ╭▸ 
    10 │ drop publication p3;
       ╰╴                 ━━
    ");
}

#[test]
fn subscription() {
    assert_snapshot!(check("
create role r;
create foreign data wrapper w;
create server srv foreign data wrapper w;
create subscription sub connection 'host=x' publication remote_pub, other_pub;
create subscription sub2 server srv publication remote_pub;
create subscription sub3 server missing_server publication remote_pub;
create subscription sub connection 'host=x' publication remote_pub;
alter subscription sub add publication another_pub;
alter subscription sub set publication remote_pub with (refresh = false);
alter subscription sub drop publication other_pub;
alter subscription sub refresh publication;
alter subscription sub enable;
alter subscription sub disable;
alter subscription sub connection 'host=y';
alter subscription sub server srv;
alter subscription sub server missing_server;
alter subscription sub owner to r;
alter subscription sub owner to missing_role;
alter subscription missing enable;
alter subscription sub rename to sub2;
alter subscription sub rename to sub4;
drop subscription sub;
drop subscription sub4;
drop subscription if exists sub4;
"), @"
    error: cannot find server `missing_server`
      ╭▸ 
    7 │ create subscription sub3 server missing_server publication remote_pub;
      ╰╴                                ━━━━━━━━━━━━━━
    error: subscription `sub` already exists
      ╭▸ 
    8 │ create subscription sub connection 'host=x' publication remote_pub;
      ╰╴                    ━━━
    error: cannot find server `missing_server`
       ╭▸ 
    17 │ alter subscription sub server missing_server;
       ╰╴                              ━━━━━━━━━━━━━━
    error: cannot find role `missing_role`
       ╭▸ 
    19 │ alter subscription sub owner to missing_role;
       ╰╴                                ━━━━━━━━━━━━
    error: cannot find subscription `missing`
       ╭▸ 
    20 │ alter subscription missing enable;
       ╰╴                   ━━━━━━━
    error: subscription `sub2` already exists
       ╭▸ 
    21 │ alter subscription sub rename to sub2;
       ╰╴                                 ━━━━
    ");
}

#[test]
fn publication_is_document() {
    assert_snapshot!(check("
create table t (a xml);
create publication p for table t where (a is document);
select a is document, a is not document from t;
"), @"no diagnostics");
}

#[test]
fn is_document_requires_xml() {
    assert_snapshot!(check("
create domain xd as xml;
create table t (
  a xml,
  b text,
  c xd
);
select
  a is document,
  b is document,
  c is not document,
  '<a/>' is document,
  null is document,
  1 is not document,
  b::xml is document
from t;
"), @"
    error: mismatched types for argument of `is document`
       ╭▸ 
    10 │   b is document,
       │   ━
       │
       ╰ note: expected `xml`, found `text`
    error: mismatched types for argument of `is not document`
       ╭▸ 
    14 │   1 is not document,
       │   ━
       │
       ╰ note: expected `xml`, found `int4`
    ");
}

#[test]
fn publication_tables_in_schema_list() {
    assert_snapshot!(check("
create schema a;
create schema b;
create publication p for tables in schema a, b;
create publication p2 for tables in schema a, current_schema;
create publication p3 for tables in schema a, nosuch;
"), @"
    error: cannot find schema `nosuch`
      ╭▸ 
    6 │ create publication p3 for tables in schema a, nosuch;
      ╰╴                                              ━━━━━━
    ");
}

#[test]
fn drop_table_from_publication_with_options() {
    assert_snapshot!(check("
create table t (a int);
create publication p for table t;
alter publication p drop table t (a);
alter publication p drop table t where (a > 1);

alter publication p drop table t;
"), @"
    error: cannot specify a column list when dropping a table from a publication
      ╭▸ 
    4 │ alter publication p drop table t (a);
      ╰╴                                 ━━━
    error: cannot specify a `where` clause when dropping a table from a publication
      ╭▸ 
    5 │ alter publication p drop table t where (a > 1);
      ╰╴                                 ━━━━━━━━━━━━━
    ");
}

#[test]
fn all_tables_publication_members() {
    assert_snapshot!(check("
create table t (a int);
create publication p for all tables;
alter publication p add table t;
alter publication p drop table t;
alter publication p rename to q;
alter publication q set table t;

create publication r for table t;
alter publication r add tables in schema public;
"), @"
    error: cannot change the tables of publication `p` because it is defined `for all tables`
      ╭▸ 
    4 │ alter publication p add table t;
      ╰╴                  ━
    error: cannot change the tables of publication `p` because it is defined `for all tables`
      ╭▸ 
    5 │ alter publication p drop table t;
      ╰╴                  ━
    error: cannot change the tables of publication `q` because it is defined `for all tables`
      ╭▸ 
    7 │ alter publication q set table t;
      ╰╴                  ━
    ");
}

#[test]
fn set_unlogged_published_table() {
    assert_snapshot!(check("
create table t (a int);
create publication p for table t;
alter table t set unlogged;
create table u (a int);
create publication q;
alter publication q add table u;
alter publication q rename to r;
alter table u set unlogged;

create table v (a int);
create publication s for table v;
alter publication s drop table v;
alter table v set unlogged;
create table w (a int);
create publication x for table w;
drop publication x;
alter table w set unlogged;
create publication y for all tables;
create table z (a int);
alter table z set unlogged;
"), @"
    error: cannot make table `t` unlogged because publication `p` includes it
      ╭▸ 
    4 │ alter table t set unlogged;
      ╰╴              ━━━━━━━━━━━━
    error: cannot make table `u` unlogged because publication `r` includes it
      ╭▸ 
    9 │ alter table u set unlogged;
      ╰╴              ━━━━━━━━━━━━
    ");
}

#[test]
fn update_published_table_without_replica_identity() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
);
create publication p for table t;
update t set b = 1;
delete from t;
create schema s;
create table s.v (a int);
create publication r for tables in schema s;
delete from s.v;
create table w (a int primary key);
create publication q for table w;
alter table w replica identity nothing;
update w set a = 1;

create table x (a int);
create publication y for table x with (publish = 'insert');
update x set a = 1;
create table z (a int);
create publication g for table z;
alter table z replica identity full;
update z set a = 1;
create table pk (a int primary key);
create publication h for table pk;
update pk set a = 1;
create table i (a int not null);
create unique index i_a on i (a);
create publication j for table i;
alter table i replica identity using index i_a;
update i set a = 1;
create table k (a int);
update k set a = 1;
"), @"
    error: cannot update table `t` because it has no replica identity and publication `p` publishes updates
      ╭▸ 
    7 │ update t set b = 1;
      │        ━
      │
      ╰ help: add a primary key, or set one with `alter table ... replica identity`
    error: cannot delete from table `t` because it has no replica identity and publication `p` publishes deletes
      ╭▸ 
    8 │ delete from t;
      │             ━
      │
      ╰ help: add a primary key, or set one with `alter table ... replica identity`
    error: cannot delete from table `v` because it has no replica identity and publication `r` publishes deletes
       ╭▸ 
    12 │ delete from s.v;
       │             ━━━
       │
       ╰ help: add a primary key, or set one with `alter table ... replica identity`
    error: cannot update table `w` because it has no replica identity and publication `q` publishes updates
       ╭▸ 
    16 │ update w set a = 1;
       │        ━
       │
       ╰ help: add a primary key, or set one with `alter table ... replica identity`
    ");
}

#[test]
fn publish_option_case_and_quotes() {
    assert_snapshot!(check(r#"
create table t (a int);
create publication p for table t with (publish = 'INSERT, "update"');
update t set a = 1;
delete from t;
"#), @"
    error: cannot update table `t` because it has no replica identity and publication `p` publishes updates
      ╭▸ 
    4 │ update t set a = 1;
      │        ━
      │
      ╰ help: add a primary key, or set one with `alter table ... replica identity`
    ");
}

#[test]
fn update_table_in_all_tables_publication() {
    assert_snapshot!(check("
create table u (a int);
create table e (a int);
create publication q for all tables except (table e);
update u set a = 1;

update e set a = 1;
"), @"
    error: cannot update table `u` because it has no replica identity and publication `q` publishes updates
      ╭▸ 
    5 │ update u set a = 1;
      │        ━
      │
      ╰ help: add a primary key, or set one with `alter table ... replica identity`
    ");
}

#[test]
fn publication_filter_outside_replica_identity() {
    assert_snapshot!(check("
create table t (
  a int primary key,
  b int
);
create publication p for table t where (b > 1);
update t set a = 2;
delete from t;

create table u (
  a int primary key,
  b int
);
create publication q for table u where (a > 1);
update u set b = 2;
create table v (
  a int,
  b int
);
alter table v replica identity full;
create publication r for table v where (b > 1);
update v set a = 2;
create table w (
  a int primary key,
  b int
);
create publication s for table w where (b > 1) with (publish = 'insert');
update w set a = 2;
"), @"
    error: cannot update table `t` because the `where` clause of publication `p` uses column `b`, which is not part of the replica identity
      ╭▸ 
    7 │ update t set a = 2;
      ╰╴       ━
    error: cannot delete from table `t` because the `where` clause of publication `p` uses column `b`, which is not part of the replica identity
      ╭▸ 
    8 │ delete from t;
      ╰╴            ━
    ");
}

#[test]
fn publication_columns_outside_replica_identity() {
    assert_snapshot!(check("
create table t (
  a int primary key,
  b int
);
create publication p for table t (b);
update t set b = 1;
create table u (
  a int,
  b int
);
alter table u replica identity full;
create publication q for table u (a);
delete from u;

create table v (
  a int primary key,
  b int
);
create publication r for table v (a);
update v set b = 1;
create table w (
  a int primary key,
  b int
);
create publication s for table w (b) with (publish = 'insert');
update w set b = 1;
"), @"
    error: cannot update table `t` because the column list of publication `p` does not include replica identity column `a`
      ╭▸ 
    7 │ update t set b = 1;
      ╰╴       ━
    error: cannot delete from table `u` because the column list of publication `q` does not include replica identity column `b`
       ╭▸ 
    14 │ delete from u;
       ╰╴            ━
    ");
}

#[test]
fn partitioned_table_publication_options() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
)
  partition by list (a);
create publication p for table t (a);
create publication q for table t where (a > 1);
create publication r;
alter publication r add table t (a);

create publication s for table t (a) with (publish_via_partition_root = true);
create publication u with (publish_via_partition_root);
alter publication u add table t where (a > 1);
create table v (
  a int,
  b int
);
create publication w for table v (a);
"), @"
    error: cannot use a column list for partitioned table `t`
      ╭▸ 
    7 │ create publication p for table t (a);
      │                                  ━━━
      │
      ╰ help: set `publish_via_partition_root = true` on the publication
    error: cannot use a `where` clause for partitioned table `t`
      ╭▸ 
    8 │ create publication q for table t where (a > 1);
      │                                  ━━━━━━━━━━━━━
      │
      ╰ help: set `publish_via_partition_root = true` on the publication
    error: cannot use a column list for partitioned table `t`
       ╭▸ 
    10 │ alter publication r add table t (a);
       │                                 ━━━
       │
       ╰ help: set `publish_via_partition_root = true` on the publication
    ");
}

#[test]
fn set_all_tables_on_publication_with_tables() {
    assert_snapshot!(check("
create table t (a int);
create publication p for table t;
alter publication p set all tables;

create publication q;
alter publication q set all tables;
create publication r for all tables;
alter publication r set all tables;
create publication s for table t;
alter publication s drop table t;
alter publication s set all tables;
"), @"
    error: cannot set publication `p` to all tables because it already includes tables or schemas
      ╭▸ 
    4 │ alter publication p set all tables;
      │                     ━━━━━━━━━━━━━━
      │
      ╰ help: drop its tables and schemas first
    ");
}

#[test]
fn disable_publish_via_partition_root() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
)
  partition by list (a);
create publication p for table t (a) with (publish_via_partition_root = true);
alter publication p set (publish_via_partition_root = false);
create publication q for table t where (true) with (publish_via_partition_root);
alter publication q set (publish_via_partition_root = false);

create publication r for table t with (publish_via_partition_root);
alter publication r set (publish_via_partition_root = false);
create table u (a int);
create publication s for table u (a) with (publish_via_partition_root);
alter publication s set (publish_via_partition_root = false);
"), @"
    error: cannot set `publish_via_partition_root` to false for publication `p`
      ╭▸ 
    8 │ alter publication p set (publish_via_partition_root = false);
      │                         ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ note: it has a column list for partitioned table `t`
    error: cannot set `publish_via_partition_root` to false for publication `q`
       ╭▸ 
    10 │ alter publication q set (publish_via_partition_root = false);
       │                         ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ note: it has a `where` clause for partitioned table `t`
    ");
}

#[test]
fn update_partitions_of_published_table() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
)
  partition by list (a);
create table t1
  partition of t
  for values in (1);
create publication p for table t;
update t set b = 1;
update t1 set b = 1;
create table c (
  a int,
  b int
)
  partition by list (a);
create table c1
  partition of c
  for values in (1);
alter table c1 add primary key (a);
create publication r
  for table c where (b > 1)
  with (publish_via_partition_root = true);
update c set b = 1;

create table d (
  a int,
  b int
)
  partition by list (a);
create table d1
  partition of d
  for values in (1);
alter table d1 add primary key (a);
create publication s for table d;
update d set b = 1;
create table e (
  a int,
  b int
)
  partition by list (a);
update e set b = 1;
"), @"
    error: cannot update table `t1` because it has no replica identity and publication `p` publishes updates
       ╭▸ 
    11 │ update t set b = 1;
       │        ━
       │
       ╰ help: add a primary key, or set one with `alter table ... replica identity`
    error: cannot update table `t1` because it has no replica identity and publication `p` publishes updates
       ╭▸ 
    12 │ update t1 set b = 1;
       │        ━━
       │
       ╰ help: add a primary key, or set one with `alter table ... replica identity`
    error: cannot update table `c1` because the `where` clause of publication `r` uses column `b`, which is not part of the replica identity
       ╭▸ 
    25 │ update c set b = 1;
       ╰╴       ━
    ");
}

#[test]
fn publication_changes_roll_back() {
    assert_snapshot!(check("
begin;
create table t (a int);
savepoint s;
create publication p for table t;
rollback to s;
update t set a = 1;
create publication q;
savepoint s2;
alter publication q add table t;
rollback to s2;
update t set a = 1;
alter publication q set (publish = 'insert');
commit;

create publication r for table t;
update t set a = 1;
"), @"
    error: cannot update table `t` because it has no replica identity and publication `r` publishes updates
       ╭▸ 
    17 │ update t set a = 1;
       │        ━
       │
       ╰ help: add a primary key, or set one with `alter table ... replica identity`
    ");
}

#[test]
fn publication_alter_rolls_back() {
    assert_snapshot!(check("
create table t (a int);
create table u (a int);
create publication p for table t;
create publication q for table u with (publish = 'insert');

begin;
alter publication p drop table t;
alter publication q set (publish = 'update');
alter publication q rename to q2;
rollback;
update t set a = 1;
update u set a = 1;

begin;
alter publication p set table u;
rollback;
update t set a = 1;
drop publication q;
"), @"
    error: cannot update table `t` because it has no replica identity and publication `p` publishes updates
       ╭▸ 
    12 │ update t set a = 1;
       │        ━
       │
       ╰ help: add a primary key, or set one with `alter table ... replica identity`
    error: cannot update table `t` because it has no replica identity and publication `p` publishes updates
       ╭▸ 
    18 │ update t set a = 1;
       │        ━
       │
       ╰ help: add a primary key, or set one with `alter table ... replica identity`
    ");
}

#[test]
fn repeated_publication_table() {
    assert_snapshot!(check("
create table t (a int primary key, b int);

create publication p1 for table t (a), t (b);
create publication p2 for table t where (a > 0), t where (a > 1);

create publication p3 for table t, t;
"), @"
    error: conflicting or redundant column lists for table `t`
      ╭▸ 
    4 │ create publication p1 for table t (a), t (b);
      ╰╴                                       ━━━━━
    error: conflicting or redundant `where` clauses for table `t`
      ╭▸ 
    5 │ create publication p2 for table t where (a > 0), t where (a > 1);
      ╰╴                                                 ━━━━━━━━━━━━━━━
    ");
}

#[test]
fn publication_column_list_with_schema() {
    assert_snapshot!(check("
create schema s;
create table s.t (a int primary key);

create publication p for tables in schema s, table s.t (a);

create publication q for table s.t (a);
"), @"
    error: column lists cannot be used in publications with `tables in schema`
      ╭▸ 
    5 │ create publication p for tables in schema s, table s.t (a);
      ╰╴                                                       ━━━
    ");
}
