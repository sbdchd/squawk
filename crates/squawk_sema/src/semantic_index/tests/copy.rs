use insta::assert_snapshot;

use super::check;

#[test]
fn copy_generated_column() {
    assert_snapshot!(check("
create table t (
  a int,
  b int generated always as (a) stored
);
copy t (a, b) from stdin;
copy t (b) to stdout;
copy t (a) from stdin;
copy t from stdin;
"), @"
    error: cannot use generated column `b` in `copy`
      ╭▸ 
    6 │ copy t (a, b) from stdin;
      │            ━
      │
      ╰ help: remove the column from the column list
    error: cannot use generated column `b` in `copy`
      ╭▸ 
    7 │ copy t (b) to stdout;
      │         ━
      │
      ╰ help: remove the column from the column list
    ");
}

#[test]
fn copy_wrong_relation_kind() {
    assert_snapshot!(check("
create table t (a int);
create view v as select 1 a;
create materialized view m as select 1 a;
create sequence s;
create foreign data wrapper w;
create server srv foreign data wrapper w;
create foreign table ft (a int) server srv;
create index i on t (a);
copy t to stdout;
copy m to stdout;
copy ft to stdout;
copy s to stdout;
copy t from stdin;
copy ft from stdin;
copy v from stdin;
copy m from stdin;
copy s from stdin;
copy i to stdout;
copy public.i (a) from stdin;
"), @"
    error: cannot copy from foreign table `ft`
       ╭▸ 
    12 │ copy ft to stdout;
       │      ━━
       │
       ╰ help: try the `copy (select ...) to` variant
    error: cannot copy from sequence `s`
       ╭▸ 
    13 │ copy s to stdout;
       ╰╴     ━
    error: cannot use foreign table `ft` because foreign-data wrapper `w` has no handler
       ╭▸ 
    15 │ copy ft from stdin;
       │      ━━
       │
       ╰ help: add one with `alter foreign data wrapper ... handler`
    error: cannot copy to view `v`
       ╭▸ 
    16 │ copy v from stdin;
       │      ━
       │
       ╰ help: to enable copying to a view, provide an `instead of insert` trigger
    error: cannot copy to materialized view `m`
       ╭▸ 
    17 │ copy m from stdin;
       ╰╴     ━
    error: cannot copy to sequence `s`
       ╭▸ 
    18 │ copy s from stdin;
       ╰╴     ━
    error: `i` is an index
       ╭▸ 
    19 │ copy i to stdout;
       │      ━
       │
       ╰ note: this operation is not supported for indexes
    error: `i` is an index
       ╭▸ 
    20 │ copy public.i (a) from stdin;
       │             ━
       │
       ╰ note: this operation is not supported for indexes
    ");
}

#[test]
fn copy() {
    assert_snapshot!(check("
create table t (a int, b int);
create view v as select 1 a;
copy t from stdin;
copy t (a, b) to stdout;
copy t (nope) from stdin;
copy nope from stdin;
copy v to stdout;
copy (select a from t) to stdout;
copy (select nope from t) to stdout;
copy t from stdin where a > 1;
copy t from stdin where nope > 1;
copy t to stdout with (format csv, force_quote (a, nope));
copy t from stdin with (format csv, force_not_null (b), force_null (nope));
copy t to stdout with (format csv, force_quote *);
copy t to stdout csv force quote a, nope;
copy t from stdin csv force not null nope;
"), @"
    error: cannot find column `nope`
      ╭▸ 
    6 │ copy t (nope) from stdin;
      ╰╴        ━━━━
    error: cannot find relation `nope`
      ╭▸ 
    7 │ copy nope from stdin;
      ╰╴     ━━━━
    error: cannot copy from view `v`
      ╭▸ 
    8 │ copy v to stdout;
      │      ━
      │
      ╰ help: try the `copy (select ...) to` variant
    error: cannot find column `nope`
       ╭▸ 
    10 │ copy (select nope from t) to stdout;
       ╰╴             ━━━━
    error: cannot find column `nope`
       ╭▸ 
    12 │ copy t from stdin where nope > 1;
       ╰╴                        ━━━━
    error: cannot find column `nope`
       ╭▸ 
    13 │ copy t to stdout with (format csv, force_quote (a, nope));
       ╰╴                                                   ━━━━
    error: cannot find column `nope`
       ╭▸ 
    14 │ copy t from stdin with (format csv, force_not_null (b), force_null (nope));
       ╰╴                                                                    ━━━━
    error: cannot find column `nope`
       ╭▸ 
    16 │ copy t to stdout csv force quote a, nope;
       ╰╴                                    ━━━━
    error: cannot find column `nope`
       ╭▸ 
    17 │ copy t from stdin csv force not null nope;
       ╰╴                                     ━━━━
    ");
}

#[test]
fn copy_where_column_kind() {
    assert_snapshot!(check("
create table t (
  a int,
  b int generated always as (a) stored,
  c int generated always as (a) virtual
);
copy t (a) from stdin where b > 1;
copy t (a) from stdin where c > 1;
copy t (a) from stdin where xmin = '1';

copy t (a) from stdin where a > 1;
"), @"
    error: cannot use generated column `b` in a `copy from` `where` condition
      ╭▸ 
    7 │ copy t (a) from stdin where b > 1;
      │                             ━
      │
      ╰ note: generated columns are not computed yet when `copy from` filters rows
    error: cannot use generated column `c` in a `copy from` `where` condition
      ╭▸ 
    8 │ copy t (a) from stdin where c > 1;
      │                             ━
      │
      ╰ note: generated columns are not computed yet when `copy from` filters rows
    error: cannot use system column `xmin` in a `copy from` `where` condition
      ╭▸ 
    9 │ copy t (a) from stdin where xmin = '1';
      ╰╴                            ━━━━
    ");
}

#[test]
fn copy_query_rules() {
    assert_snapshot!(check("
create table t (a int);
create rule r as on insert
  to t
  do also notify x;
copy (insert into t values (1) returning a) to stdout;
create table u (a int);
create rule s as on delete
  to u
  do also notify x;
copy (delete from u returning a) to stdout;

copy (update t set a = 1 returning a) to stdout;
alter table t disable rule r;
copy (insert into t values (1) returning a) to stdout;
"), @"
    error: cannot `copy` a statement that rule `r` rewrites
      ╭▸ 
    6 │ copy (insert into t values (1) returning a) to stdout;
      │       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ note: `do also` rules are not supported for `copy`
    error: cannot `copy` a statement that rule `s` rewrites
       ╭▸ 
    11 │ copy (delete from u returning a) to stdout;
       │       ━━━━━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ note: `do also` rules are not supported for `copy`
    ");
}

#[test]
fn copy_to_relative_path() {
    assert_snapshot!(check("
create table t (a int);

copy t to 'relative.csv';

copy t to '/tmp/absolute.csv';
copy t from 'relative.csv';
copy t to program 'gzip > out.gz';
"), @"
    error: relative paths are not allowed for `copy to` a file
      ╭▸ 
    4 │ copy t to 'relative.csv';
      │           ━━━━━━━━━━━━━━
      │
      ╰ help: use an absolute path, or `stdout` to write through the client
    ");
}

#[test]
fn copy_duplicate_column() {
    assert_snapshot!(check("
create table t (a int, b int);

copy t (a, a) to stdout;

copy t (a, b) to stdout;
"), @"
    error: column `a` specified more than once
      ╭▸ 
    4 │ copy t (a, a) to stdout;
      ╰╴           ━
    ");
}

#[test]
fn copy_query_without_returning() {
    assert_snapshot!(check("
create table t (a int);

copy (delete from t) to stdout;

copy (delete from t returning a) to stdout;
copy (select a from t) to stdout;
"), @"
    error: `copy` query must have a `returning` clause
      ╭▸ 
    4 │ copy (delete from t) to stdout;
      ╰╴      ━━━━━━━━━━━━━
    ");
}
