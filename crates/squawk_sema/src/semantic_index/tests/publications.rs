use insta::assert_snapshot;

use super::check;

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
