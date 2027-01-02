use insta::assert_snapshot;

use super::check;

#[test]
fn index_on_virtual_column() {
    assert_snapshot!(check("
create table t (
  a int,
  b int generated always as (a * 2) virtual,
  c int generated always as (a * 2) stored
);
create index on t (b);
create index on t ((b + 1));
create index on t (a) where b > 0;
create index on t (c);
"), @"
    error: cannot index virtual generated column `b`
      ╭▸ 
    7 │ create index on t (b);
      │                    ━
      │
      ╰ help: make the column `stored`, or index its generation expression
    error: cannot index virtual generated column `b`
      ╭▸ 
    8 │ create index on t ((b + 1));
      │                     ━
      │
      ╰ help: make the column `stored`, or index its generation expression
    error: cannot index virtual generated column `b`
      ╭▸ 
    9 │ create index on t (a) where b > 0;
      │                             ━
      │
      ╰ help: make the column `stored`, or index its generation expression
    ");
}

#[test]
fn mutable_index_predicate() {
    assert_snapshot!(check("
create table t (a int);

create index on t (a) where random() > 0.5;
create index on t (a) where extract(epoch from now()) > a;

create function stable_f(int) returns boolean
  language sql
  stable
  return true;
create function volatile_f(int) returns boolean
  language sql
  volatile
  return true;
create function immutable_f(int) returns boolean
  language sql
  immutable
  return true;
create operator === (
  function = stable_f,
  rightarg = int
);

create index on t (a) where stable_f(a);
create index on t (a) where volatile_f(a);
create index on t (a) where === a;

create index on t (a) where immutable_f(a);
create index on t (a) where a > 1;
"), @"
    error: index predicate calls volatile function `random`
      ╭▸ 
    4 │ create index on t (a) where random() > 0.5;
      │                             ━━━━━━
      │
      ╰ help: index predicates can only call immutable functions
    error: index predicate calls stable function `now`
      ╭▸ 
    5 │ create index on t (a) where extract(epoch from now()) > a;
      │                                                ━━━
      │
      ╰ help: index predicates can only call immutable functions
    error: index predicate calls stable function `stable_f`
       ╭▸ 
    24 │ create index on t (a) where stable_f(a);
       │                             ━━━━━━━━
       │
       ╰ help: index predicates can only call immutable functions
    error: index predicate calls volatile function `volatile_f`
       ╭▸ 
    25 │ create index on t (a) where volatile_f(a);
       │                             ━━━━━━━━━━
       │
       ╰ help: index predicates can only call immutable functions
    error: index predicate uses stable operator `===`
       ╭▸ 
    26 │ create index on t (a) where === a;
       │                             ━━━
       │
       ╰ help: index predicates can only call immutable functions
    ");
}

#[test]
fn mutable_index_expression() {
    assert_snapshot!(check("
create table t (a int);

create index on t ((random()));
create index on t ((a + extract(epoch from now())));

create function stable_f(int) returns int
  language sql
  stable
  return $1;
create function volatile_f(int) returns int
  language sql
  volatile
  return $1;
create function immutable_f(int) returns int
  language sql
  immutable
  return $1;
create operator === (
  function = stable_f,
  rightarg = int
);

create index on t (stable_f(a));
create index on t (volatile_f(a));
create index on t ((=== a));

create index on t (immutable_f(a));
create index on t ((a + 1));
"), @"
    error: index expression calls volatile function `random`
      ╭▸ 
    4 │ create index on t ((random()));
      │                     ━━━━━━
      │
      ╰ help: index expressions can only call immutable functions
    error: index expression calls stable function `now`
      ╭▸ 
    5 │ create index on t ((a + extract(epoch from now())));
      │                                            ━━━
      │
      ╰ help: index expressions can only call immutable functions
    error: index expression calls stable function `stable_f`
       ╭▸ 
    24 │ create index on t (stable_f(a));
       │                    ━━━━━━━━
       │
       ╰ help: index expressions can only call immutable functions
    error: index expression calls volatile function `volatile_f`
       ╭▸ 
    25 │ create index on t (volatile_f(a));
       │                    ━━━━━━━━━━
       │
       ╰ help: index expressions can only call immutable functions
    error: index expression uses stable operator `===`
       ╭▸ 
    26 │ create index on t ((=== a));
       │                     ━━━
       │
       ╰ help: index expressions can only call immutable functions
    ");
}

#[test]
fn create_index_unknown_table() {
    assert_snapshot!(check("
create index idx on t(x);
"), @"
    error: cannot find relation `t`
      ╭▸ 
    2 │ create index idx on t(x);
      ╰╴                    ━
    ");
}

#[test]
fn create_index_unknown_column() {
    assert_snapshot!(check("
create table t(a int);
create index idx on t(a, b) include (c) where d > 0;
"), @"
    error: cannot find column `b`
      ╭▸ 
    3 │ create index idx on t(a, b) include (c) where d > 0;
      │                          ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    3 - create index idx on t(a, b) include (c) where d > 0;
    3 + create index idx on t(a, a) include (c) where d > 0;
      ╰╴
    error: cannot find column `c`
      ╭▸ 
    3 │ create index idx on t(a, b) include (c) where d > 0;
      │                                      ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    3 - create index idx on t(a, b) include (c) where d > 0;
    3 + create index idx on t(a, b) include (a) where d > 0;
      ╰╴
    error: cannot find column `d`
      ╭▸ 
    3 │ create index idx on t(a, b) include (c) where d > 0;
      │                                               ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    3 - create index idx on t(a, b) include (c) where d > 0;
    3 + create index idx on t(a, b) include (c) where a > 0;
      ╰╴
    ");
}

#[test]
fn drop_index_unknown() {
    assert_snapshot!(check("
drop index idx;
drop index if exists idx2;
"), @"
    error: cannot find index `idx`
      ╭▸ 
    2 │ drop index idx;
      ╰╴           ━━━
    ");
}

#[test]
fn drop_index_twice() {
    assert_snapshot!(check("
create table t(a int);
create index idx on t(a);
drop index idx;
drop index idx;
"), @"
    error: cannot find index `idx`
      ╭▸ 
    5 │ drop index idx;
      ╰╴           ━━━
    ");
}

#[test]
fn cluster_using_temp_index() {
    assert_snapshot!(check("
create temp table t(a int);
create index idx on t(a);
create table u(a int);
cluster u using idx;
"), @"
    error: index `idx` is not an index on table `u`
      ╭▸ 
    5 │ cluster u using idx;
      ╰╴                ━━━
    ");
}

#[test]
fn rollback_create_index() {
    assert_snapshot!(check("
create table t (a int);
begin;
create index i on t (a);
rollback;
drop index i;
"), @"
    error: cannot find index `i`
      ╭▸ 
    6 │ drop index i;
      ╰╴           ━
    ");
}

#[test]
fn duplicate_index() {
    assert_snapshot!(check("
create table t (a int);
create index i on t (a);
create index i on t (a);
create index if not exists i on t (a);
create index t on t (a);
create index on t (a);
create index on t (a);
"), @"
    error: relation `i` already exists
      ╭▸ 
    4 │ create index i on t (a);
      ╰╴             ━
    error: relation `t` already exists
      ╭▸ 
    6 │ create index t on t (a);
      ╰╴             ━
    ");
}

#[test]
fn index_item_collate_reported_once() {
    assert_snapshot!(check("
create table t (b text);
create index on t (b collate missing1);
insert into t values ('x') on conflict (b collate missing2) do nothing;
"), @"
    error: cannot find collation `missing1`
      ╭▸ 
    3 │ create index on t (b collate missing1);
      ╰╴                             ━━━━━━━━
    error: cannot find collation `missing2`
      ╭▸ 
    4 │ insert into t values ('x') on conflict (b collate missing2) do nothing;
      ╰╴                                                  ━━━━━━━━
    ");
}

#[test]
fn repack() {
    assert_snapshot!(check("
create table t (a int);
create index i on t (a);
create view v as select 1 a;
repack t;
repack t using index i;
repack t using index nope;
repack v;
"), @"
    error: cannot find index `nope`
      ╭▸ 
    7 │ repack t using index nope;
      ╰╴                     ━━━━
    error: `v` is not a table or materialized view
      ╭▸ 
    8 │ repack v;
      ╰╴       ━
    ");
}

#[test]
fn alter_index_rename() {
    assert_snapshot!(check("
create table t (a int, b int);
create index i on t (a);
create index j on t (b);
alter index i rename to i2;
drop index i;
alter index i2 rename to j;
alter index i2 rename to t;
alter index nope rename to x;
alter index if exists nope rename to x;
begin;
alter index i2 rename to i3;
rollback;
drop index i3;
drop index i2;
"), @"
    error: cannot find index `i`
      ╭▸ 
    6 │ drop index i;
      ╰╴           ━
    error: relation `j` already exists
      ╭▸ 
    7 │ alter index i2 rename to j;
      ╰╴                         ━
    error: relation `t` already exists
      ╭▸ 
    8 │ alter index i2 rename to t;
      ╰╴                         ━
    error: cannot find index `nope`
      ╭▸ 
    9 │ alter index nope rename to x;
      ╰╴            ━━━━
    error: cannot find index `i3`
       ╭▸ 
    14 │ drop index i3;
       ╰╴           ━━
    ");
}

#[test]
fn reindex_schema() {
    assert_snapshot!(check("
create schema s;
reindex schema s;
reindex schema concurrently s;
reindex (verbose) schema nope;
"), @"
    error: cannot find schema `nope`
      ╭▸ 
    5 │ reindex (verbose) schema nope;
      ╰╴                         ━━━━
    ");
}

#[test]
fn create_index_on_non_indexable_relation() {
    assert_snapshot!(check("
create view v as select 1 a;
create sequence s;
create materialized view m as select 1 a;
create table p (a int) partition by range (a);
create index iv on v (a);
create index is_ on s (last_value);
create index im on m (a);
create index ip on p (a);
drop index iv;
drop index im;
"), @"
    error: cannot create index on view `v`
      ╭▸ 
    6 │ create index iv on v (a);
      ╰╴                   ━
    error: cannot create index on sequence `s`
      ╭▸ 
    7 │ create index is_ on s (last_value);
      ╰╴                    ━
    error: cannot find index `iv`
       ╭▸ 
    10 │ drop index iv;
       ╰╴           ━━
    ");
}

#[test]
fn unnamed_index_generated_name() {
    assert_snapshot!(check("
create table ti (a int, b int);
create index on ti (a);
create unique index on ti (a);
create index on ti (lower(b::text)) include (b);
drop index ti_a_idx;
drop index ti_a_idx1;
drop index ti_expr_b_idx;
drop index ti_lower_b_idx;
create index on ti (a);
create index ti_a_idx on ti (b);
"), @"
    error: cannot find index `ti_expr_b_idx`
      ╭▸ 
    8 │ drop index ti_expr_b_idx;
      ╰╴           ━━━━━━━━━━━━━
    error: relation `ti_a_idx` already exists
       ╭▸ 
    11 │ create index ti_a_idx on ti (b);
       ╰╴             ━━━━━━━━
    ");
}

#[test]
fn unique_index_unsupported_access_method() {
    assert_snapshot!(check("
create table t (
  a int,
  r int4range,
  v tsvector
);
create unique index on t using btree (a);
create unique index on t using hash (a);
create unique index on t using gist (r);
create unique index on t using gin (v);
create unique index on t using spgist (r);
create unique index on t using brin (a);
create index on t using gin (v);
create extension bloom;
create unique index on t using bloom (a);
"), @"
    error: access method `hash` does not support unique indexes
      ╭▸ 
    8 │ create unique index on t using hash (a);
      ╰╴                               ━━━━
    error: access method `gist` does not support unique indexes
      ╭▸ 
    9 │ create unique index on t using gist (r);
      ╰╴                               ━━━━
    error: access method `gin` does not support unique indexes
       ╭▸ 
    10 │ create unique index on t using gin (v);
       ╰╴                               ━━━
    error: access method `spgist` does not support unique indexes
       ╭▸ 
    11 │ create unique index on t using spgist (r);
       ╰╴                               ━━━━━━
    error: access method `brin` does not support unique indexes
       ╭▸ 
    12 │ create unique index on t using brin (a);
       ╰╴                               ━━━━
    error: access method `bloom` does not support unique indexes
       ╭▸ 
    15 │ create unique index on t using bloom (a);
       ╰╴                               ━━━━━
    ");
}

#[test]
fn drop_column_drops_dependent_indexes() {
    assert_snapshot!(check("
create table t (
  a int,
  b int,
  c int
);
create index t_inc on t (a) include (b);
create index t_expr on t (lower(b::text));
create index t_pred on t (a) where c > 0;
alter table t drop column b;
alter table t drop column c;
drop index t_inc;
drop index t_expr;
drop index t_pred;

create table u (
  a int,
  b int,
  unique (a) include (b)
);
alter table u drop column b;
alter table u drop constraint u_a_key;

create table e (
  a int,
  b int,
  exclude ((a + b) with =)
);
alter table e drop column b;
alter table e drop constraint e_expr_excl;

create table r (
  a int,
  b int
);
create index r_expr on r ((a + b));
alter table r rename column b to x;
alter table r drop column x;
drop index r_expr;
"), @"
    error: cannot find index `t_inc`
       ╭▸ 
    12 │ drop index t_inc;
       ╰╴           ━━━━━
    error: cannot find index `t_expr`
       ╭▸ 
    13 │ drop index t_expr;
       ╰╴           ━━━━━━
    error: cannot find index `t_pred`
       ╭▸ 
    14 │ drop index t_pred;
       ╰╴           ━━━━━━
    error: cannot find constraint `u_a_key`
       ╭▸ 
    22 │ alter table u drop constraint u_a_key;
       ╰╴                              ━━━━━━━
    error: cannot drop column `e.b` because other objects depend on it
       ╭▸ 
    29 │ alter table e drop column b;
       │                           ━
       │
       ├ note: constraint `e_expr_excl` depends on column `b`
       ╰ help: use `drop column ... cascade` to drop the dependent objects too
    error: cannot find index `r_expr`
       ╭▸ 
    39 │ drop index r_expr;
       ╰╴           ━━━━━━
    ");
}

#[test]
fn no_default_operator_class() {
    assert_snapshot!(check("
create domain dj as json;
create type comp as (
  a int
);
create type mood as enum (
  'a'
);
create table t (
  j json,
  x xml,
  p point,
  s text,
  b jsonb,
  v tsvector,
  ai int[],
  c comp,
  m mood,
  d dj,
  i int
);
create table k1 (j json primary key);
create table k2 (x xml unique);
create table k3 (d dj primary key);
create table k4 (
  ai int[] primary key,
  c comp unique,
  m mood unique
);
create index on t (p);
create index on t using gin (s);
create index on t using gin (b);
create index on t using gist (v);
create index on t ((j -> 'a'));
create index on t using hash (j);
create index on t (i) include (j);
create index on t (s text_pattern_ops);
alter table t add primary key (x);
create extension btree_gin;
create index on t using gin (s);
create table e1 (j json, exclude using gist (j with =));
create table e2 (p point, exclude using gist (p with ~=));
create table e3 (j json, exclude (j with =));
alter table t add exclude using gist (j with =);
"), @"
    error: type `json` has no default operator class for access method `btree`
       ╭▸ 
    22 │ create table k1 (j json primary key);
       │                         ━━━━━━━━━━━
       │
       ╰ help: specify an operator class
    error: type `xml` has no default operator class for access method `btree`
       ╭▸ 
    23 │ create table k2 (x xml unique);
       │                        ━━━━━━
       │
       ╰ help: specify an operator class
    error: type `dj` has no default operator class for access method `btree`
       ╭▸ 
    24 │ create table k3 (d dj primary key);
       │                       ━━━━━━━━━━━
       │
       ╰ help: specify an operator class
    error: type `point` has no default operator class for access method `btree`
       ╭▸ 
    30 │ create index on t (p);
       │                    ━
       │
       ╰ help: specify an operator class
    error: type `text` has no default operator class for access method `gin`
       ╭▸ 
    31 │ create index on t using gin (s);
       │                              ━
       │
       ╰ help: specify an operator class
    error: type `json` has no default operator class for access method `btree`
       ╭▸ 
    34 │ create index on t ((j -> 'a'));
       │                    ━━━━━━━━━━
       │
       ╰ help: specify an operator class
    error: type `json` has no default operator class for access method `hash`
       ╭▸ 
    35 │ create index on t using hash (j);
       │                               ━
       │
       ╰ help: specify an operator class
    error: type `xml` has no default operator class for access method `btree`
       ╭▸ 
    38 │ alter table t add primary key (x);
       │                   ━━━━━━━━━━━━━━━
       │
       ╰ help: specify an operator class
    error: type `json` has no default operator class for access method `gist`
       ╭▸ 
    41 │ create table e1 (j json, exclude using gist (j with =));
       │                                              ━
       │
       ╰ help: specify an operator class
    error: cannot find operator `=`
       ╭▸ 
    41 │ create table e1 (j json, exclude using gist (j with =));
       ╰╴                                                    ━
    error: type `json` has no default operator class for access method `btree`
       ╭▸ 
    43 │ create table e3 (j json, exclude (j with =));
       │                                   ━
       │
       ╰ help: specify an operator class
    error: cannot find operator `=`
       ╭▸ 
    43 │ create table e3 (j json, exclude (j with =));
       ╰╴                                         ━
    error: type `json` has no default operator class for access method `gist`
       ╭▸ 
    44 │ alter table t add exclude using gist (j with =);
       │                                       ━
       │
       ╰ help: specify an operator class
    error: cannot find operator `=`
       ╭▸ 
    44 │ alter table t add exclude using gist (j with =);
       ╰╴                                             ━
    ");
}

#[test]
fn tied_default_operator_classes() {
    assert_snapshot!(check("
create access method myam type index handler bthandler;
create operator class c1 default for type regclass using myam as
  operator 1 = (oid, oid),
  function 1 btoidcmp(oid, oid);
create operator class c2 default for type regproc using myam as
  operator 1 = (oid, oid),
  function 1 btoidcmp(oid, oid);
create table t (a int4);

create index on t using myam (a);
"), @"
    error: type `int4` has no default operator class for access method `myam`
       ╭▸ 
    11 │ create index on t using myam (a);
       │                               ━
       │
       ╰ help: specify an operator class
    ");
}

#[test]
fn alter_index_column_statistics() {
    assert_snapshot!(check("
create table t (a int, b int);
create index i on t (a, b);
create index j on t ((a + 1));
alter table t add primary key (a);

alter index i alter column 2 set statistics 100;
alter index t_pkey alter column 1 set statistics 100;
alter index j alter column 1 set statistics 100;

create index k on t (a, (b + 1));
alter index k alter column 1 set statistics 100;
alter index k alter column 2 set statistics 100;

alter table t rename column a to c;
alter index k alter column 1 set statistics 100;
"), @"
    error: cannot alter statistics on non-expression column `b` of index `i`
      ╭▸ 
    7 │ alter index i alter column 2 set statistics 100;
      │                            ━
      │
      ╰ help: alter statistics on the table column instead
    error: cannot alter statistics on non-expression column `a` of index `t_pkey`
      ╭▸ 
    8 │ alter index t_pkey alter column 1 set statistics 100;
      │                                 ━
      │
      ╰ help: alter statistics on the table column instead
    error: cannot alter statistics on non-expression column `a` of index `k`
       ╭▸ 
    12 │ alter index k alter column 1 set statistics 100;
       │                            ━
       │
       ╰ help: alter statistics on the table column instead
    error: cannot alter statistics on non-expression column `c` of index `k`
       ╭▸ 
    16 │ alter index k alter column 1 set statistics 100;
       │                            ━
       │
       ╰ help: alter statistics on the table column instead
    ");
}

#[test]
fn alter_table_rename_index() {
    assert_snapshot!(check("
create table t (a int);
create index i on t (a);
alter table i rename to j;
alter index j rename to k;
drop index k;
drop index i;
"), @"
    error: cannot find index `i`
      ╭▸ 
    7 │ drop index i;
      ╰╴           ━
    ");
}

#[test]
fn catalog_index() {
    assert_snapshot!(check("
reindex index pg_index_indrelid_index;
reindex index pg_catalog.pg_depend_reference_index;
"), @"no diagnostics");
}

#[test]
fn index_name_multiple_expressions() {
    assert_snapshot!(check("
create table t (a int, b text);
create index on t (a, (a + 1), (b || 'x'));
drop index t_a_expr_expr1_idx;
"), @"no diagnostics");
}

#[test]
fn like_including_indexes_and_statistics() {
    assert_snapshot!(check("
create table r4 (a int, b int);
create index on r4 (a);
create statistics on a, (a + b) from r4;

create table r9 (like r4 including all);
drop index r9_a_idx;

create table r10 (like r4 including statistics);
drop statistics r10_a_expr_stat;
"), @"no diagnostics");
}

#[test]
fn alter_table_on_matview_and_index() {
    assert_snapshot!(check("
create table t (a int);
create materialized view m as
  select a from t;
alter table m replica identity full;
alter table m set tablespace pg_default;
alter table m set access method heap;

create index i on t (a);
alter table i owner to current_user;
alter table i set tablespace pg_default;
alter table i set (fillfactor = 50), set tablespace pg_default;
alter index i rename to j;
alter table j set tablespace pg_default;
alter table j owner to nope;

create view v as
  select 1 as a;
alter table v replica identity full;
alter table v set tablespace pg_default;
"), @"
    error: cannot find role `nope`
       ╭▸ 
    15 │ alter table j owner to nope;
       ╰╴                       ━━━━
    error: `v` is not a table or materialized view
       ╭▸ 
    19 │ alter table v replica identity full;
       ╰╴            ━
    error: `v` is not a table or materialized view
       ╭▸ 
    20 │ alter table v set tablespace pg_default;
       ╰╴            ━
    ");
}

#[test]
fn drop_index_required_by() {
    assert_snapshot!(check(r#"
create table t (
  a int primary key,
  b int unique,
  c int,
  constraint ex exclude (c with =)
);
create table p (a int) partition by list (a);
create table p1
  partition of p
  for values in (1);
create index p_a_idx on p (a);
create index plain on t (c);

drop index t_pkey;
drop index t_b_key;
drop index ex;
drop index if exists t_pkey cascade;
drop index p1_a_idx;
drop index plain, t_pkey;
drop index p_a_idx;

alter table t drop constraint t_pkey;
drop index t_pkey;
"#), @"
    error: cannot drop index `t_pkey` because constraint `t_pkey` on table `t` requires it
       ╭▸ 
    15 │ drop index t_pkey;
       │            ━━━━━━
       │
       ╰ help: drop the constraint instead
    error: cannot drop index `t_b_key` because constraint `t_b_key` on table `t` requires it
       ╭▸ 
    16 │ drop index t_b_key;
       │            ━━━━━━━
       │
       ╰ help: drop the constraint instead
    error: cannot drop index `ex` because constraint `ex` on table `t` requires it
       ╭▸ 
    17 │ drop index ex;
       │            ━━
       │
       ╰ help: drop the constraint instead
    error: cannot drop index `t_pkey` because constraint `t_pkey` on table `t` requires it
       ╭▸ 
    18 │ drop index if exists t_pkey cascade;
       │                      ━━━━━━
       │
       ╰ help: drop the constraint instead
    error: cannot drop index `p1_a_idx` because partitioned index `p_a_idx` requires it
       ╭▸ 
    19 │ drop index p1_a_idx;
       │            ━━━━━━━━
       │
       ╰ help: drop the partitioned index instead
    error: cannot drop index `t_pkey` because constraint `t_pkey` on table `t` requires it
       ╭▸ 
    20 │ drop index plain, t_pkey;
       │                   ━━━━━━
       │
       ╰ help: drop the constraint instead
    error: cannot find index `t_pkey`
       ╭▸ 
    24 │ drop index t_pkey;
       ╰╴           ━━━━━━
    ");
}

#[test]
fn gin_array_element_type() {
    assert_snapshot!(check("
create table t (
  a json[],
  b int[]
);
create index on t using gin (a);
create index on t using gin (b);
"), @"
    error: cannot use type `json[]` in a `gin` index
      ╭▸ 
    6 │ create index on t using gin (a);
      │                              ━
      │
      ╰ note: type `json` has no ordering operator
    ");
}

#[test]
fn key_column_named_like_table() {
    assert_snapshot!(check("
create table t (a int);
create index on t (t);
create index on t (a) include (t);
"), @"
    error: cannot find column `t`
      ╭▸ 
    3 │ create index on t (t);
      │                    ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    3 - create index on t (t);
    3 + create index on t (a);
      ╰╴
    error: cannot find column `t`
      ╭▸ 
    4 │ create index on t (a) include (t);
      │                                ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    4 - create index on t (a) include (t);
    4 + create index on t (a) include (a);
      ╰╴
    ");
}

#[test]
fn index_system_column() {
    assert_snapshot!(check("
create table t (a int);
create index on t (a) where tableoid = 1;
create index on t ((xmin::text));
create index on t (ctid);

create index on t (a) where a = 1;
"), @"
    error: cannot index system columns
      ╭▸ 
    3 │ create index on t (a) where tableoid = 1;
      ╰╴                            ━━━━━━━━
    error: cannot index system columns
      ╭▸ 
    4 │ create index on t ((xmin::text));
      ╰╴                    ━━━━
    error: cannot index system columns
      ╭▸ 
    5 │ create index on t (ctid);
      ╰╴                   ━━━━
    ");
}

#[test]
fn index_untyped_constant() {
    assert_snapshot!(check("
create table t (a int);
create index on t (('x'));
create index on t ((null));

create index on t (('x'::text));
"), @"
    error: type `unknown` has no default operator class for access method `btree`
      ╭▸ 
    3 │ create index on t (('x'));
      │                    ━━━━━
      │
      ╰ help: specify an operator class
    error: type `unknown` has no default operator class for access method `btree`
      ╭▸ 
    4 │ create index on t ((null));
      │                    ━━━━━━
      │
      ╰ help: specify an operator class
    ");
}

#[test]
fn index_pseudo_type_expression() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
);
create index on t ((row(a, b)));

create index on t ((row(a, b)::text));
"), @"
    error: column `row` cannot have pseudo-type `record`
      ╭▸ 
    6 │ create index on t ((row(a, b)));
      │                    ━━━━━━━━━━━
      │
      ╰ note: pseudo-types can only be used for function arguments and return types
    ");
}

#[test]
fn like_copies_whole_row_index() {
    assert_snapshot!(check("
create table t (a int);
create index i on t (a) where t is not null;
create table u (like t including indexes);

create table v (like t);
create table w (a int);
create index j on w (a) where w.a > 0;
create table x (like w including indexes);
"), @"
    error: cannot copy index `i` because it references the whole row of `t`
      ╭▸ 
    4 │ create table u (like t including indexes);
      ╰╴                ━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn reindex_table_materialized_view() {
    assert_snapshot!(check("
create view v as
  select 1 as a;
reindex table v;

create materialized view m as
  select 1 as a;
reindex table m;
"), @"
    error: `v` is not a table or materialized view
      ╭▸ 
    4 │ reindex table v;
      ╰╴              ━
    ");
}

#[test]
fn cluster_materialized_view() {
    assert_snapshot!(check("
create materialized view m as
  select 1 as a;
create index i on m (a);
cluster m using i;
cluster i on m;
"), @"no diagnostics");
}

#[test]
fn drop_repeated_index() {
    assert_snapshot!(check("
create table t (a int);
create index i on t (a);
drop index i, i;
create index j on t (a);
"), @"no diagnostics");
}

#[test]
fn wrong_relation_kind() {
    assert_snapshot!(check("
create table t (a int);
create index i on t (a);

drop index t;
drop index if exists t;
select nextval('t');

begin;
lock table i;
commit;
comment on column i.a is 'x';
select nextval('i');
"), @"
    error: `t` is not an index
      ╭▸ 
    5 │ drop index t;
      │            ━
      ╰╴
    help: use `drop table` to drop a table
      ╭╴
    5 - drop index t;
    5 + drop table t;
      ╰╴
    error: `t` is not an index
      ╭▸ 
    6 │ drop index if exists t;
      │                      ━
      ╰╴
    help: use `drop table` to drop a table
      ╭╴
    6 - drop index if exists t;
    6 + drop table if exists t;
      ╰╴
    error: `t` is not a sequence
      ╭▸ 
    7 │ select nextval('t');
      ╰╴                ━
    error: `i` is an index
       ╭▸ 
    10 │ lock table i;
       │            ━
       │
       ╰ note: this operation is not supported for indexes
    error: `i` is an index
       ╭▸ 
    12 │ comment on column i.a is 'x';
       │                   ━
       │
       ╰ note: this operation is not supported for indexes
    error: `i` is an index
       ╭▸ 
    13 │ select nextval('i');
       │                 ━
       │
       ╰ note: this operation is not supported for indexes
    ");
}

#[test]
fn access_method_capabilities() {
    assert_snapshot!(check("
create table t (a int, b int, arr int[]);

create index on t using hash (a, b);
create index on t using gin (arr desc);
create index on t using hash (a nulls first);
create index on t (a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a);

create index on t using btree (a desc nulls first, b);
create index on t using gin (arr);
"), @"
    error: access method `hash` does not support multicolumn indexes
      ╭▸ 
    4 │ create index on t using hash (a, b);
      ╰╴                                 ━
    error: access method `gin` does not support `asc`/`desc` options
      ╭▸ 
    5 │ create index on t using gin (arr desc);
      ╰╴                                 ━━━━
    error: access method `hash` does not support `nulls first`/`nulls last` options
      ╭▸ 
    6 │ create index on t using hash (a nulls first);
      ╰╴                                ━━━━━━━━━━━
    error: an index can have at most 32 columns, found 33
      ╭▸ 
    7 │ create index on t (a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a);
      ╰╴                  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn included_column_options() {
    assert_snapshot!(check(r#"
create table t (a int, b text);

create index on t (a) include ((a + 1));
create index on t (a) include (b text_pattern_ops);
create index on t (a) include (b collate "C");
create index on t (a) include (b desc);
create index on t (a) include (a nulls first);

create index on t (a) include (b);
"#), @r#"
    error: included columns do not support expressions
      ╭▸ 
    4 │ create index on t (a) include ((a + 1));
      ╰╴                               ━━━━━━━
    error: included columns do not support operator classes
      ╭▸ 
    5 │ create index on t (a) include (b text_pattern_ops);
      ╰╴                                 ━━━━━━━━━━━━━━━━
    error: included columns do not support collations
      ╭▸ 
    6 │ create index on t (a) include (b collate "C");
      ╰╴                               ━━━━━━━━━━━━━
    error: included columns do not support ordering options
      ╭▸ 
    7 │ create index on t (a) include (b desc);
      ╰╴                                 ━━━━
    error: included columns do not support ordering options
      ╭▸ 
    8 │ create index on t (a) include (a nulls first);
      ╰╴                                 ━━━━━━━━━━━
    "#);
}

#[test]
fn access_method_included_columns() {
    assert_snapshot!(check("
create table t (a int, arr int[]);

create index i on t using hash (a) include (a);
create index on t using gin (arr) include (a);

create index on t using btree (a) include (arr);
"), @"
    error: access method `hash` does not support included columns
      ╭▸ 
    4 │ create index i on t using hash (a) include (a);
      ╰╴                                   ━━━━━━━━━━━
    error: access method `gin` does not support included columns
      ╭▸ 
    5 │ create index on t using gin (arr) include (a);
      ╰╴                                  ━━━━━━━━━━━
    ");
}

#[test]
fn unsuitable_constraint_index() {
    assert_snapshot!(check("
create table t (a int);
create table u (a int);
create index i1 on t (a);
alter table t add primary key using index i1;
create unique index i2 on t (a) where a > 0;
alter table t add primary key using index i2;
create unique index i3 on t (a) nulls not distinct;
alter table t add primary key using index i3;
create unique index i4 on t ((a + 1));
alter table t add unique using index i4;
create unique index i5 on u (a);
alter table t add unique using index i5;
create table p (a int) partition by list (a);
create unique index pi on p (a);
alter table p add constraint pu unique using index pi;

create unique index i6 on t (a);
alter table t add primary key using index i6;
"), @"
    error: index `i1` cannot be used for this constraint because it is not unique
      ╭▸ 
    5 │ alter table t add primary key using index i1;
      ╰╴                              ━━━━━━━━━━━━━━
    error: index `i2` cannot be used for this constraint because it is partial
      ╭▸ 
    7 │ alter table t add primary key using index i2;
      ╰╴                              ━━━━━━━━━━━━━━
    error: index `i3` cannot be used for this constraint because it uses `nulls not distinct`
      ╭▸ 
    9 │ alter table t add primary key using index i3;
      ╰╴                              ━━━━━━━━━━━━━━
    error: index `i4` cannot be used for this constraint because it contains expressions
       ╭▸ 
    11 │ alter table t add unique using index i4;
       ╰╴                         ━━━━━━━━━━━━━━
    error: index `i5` cannot be used for this constraint because it belongs to a different table
       ╭▸ 
    13 │ alter table t add unique using index i5;
       ╰╴                         ━━━━━━━━━━━━━━
    error: index `pi` cannot be used for this constraint because it is on a partitioned table, which does not support `using index`
       ╭▸ 
    16 │ alter table p add constraint pu unique using index pi;
       ╰╴                                       ━━━━━━━━━━━━━━
    ");
}

#[test]
fn unsuitable_replica_identity_index() {
    assert_snapshot!(check("
create table t1 (a int);
create index i1 on t1 (a);
alter table t1 replica identity using index i1;
create table t2 (a int);
create unique index i2 on t2 (a);
alter table t2 replica identity using index i2;
create table t6 (a int);
create unique index i6 on t6 (a) where a > 0;
alter table t6 replica identity using index i6;
create table t7 (a int not null);
create unique index i7 on t7 ((a + 1));
alter table t7 replica identity using index i7;
create table t8 (a int not null, unique (a) deferrable);
alter table t8 replica identity using index t8_a_key;

create table t9 (a int primary key);
alter table t9 replica identity using index t9_pkey;
"), @"
    error: index `i1` cannot be used as replica identity because it is not unique
      ╭▸ 
    4 │ alter table t1 replica identity using index i1;
      ╰╴                                ━━━━━━━━━━━━━━
    error: index `i2` cannot be used as replica identity because it has a nullable column
      ╭▸ 
    7 │ alter table t2 replica identity using index i2;
      ╰╴                                ━━━━━━━━━━━━━━
    error: index `i6` cannot be used as replica identity because it is partial
       ╭▸ 
    10 │ alter table t6 replica identity using index i6;
       ╰╴                                ━━━━━━━━━━━━━━
    error: index `i7` cannot be used as replica identity because it contains expressions
       ╭▸ 
    13 │ alter table t7 replica identity using index i7;
       ╰╴                                ━━━━━━━━━━━━━━
    error: index `t8_a_key` cannot be used as replica identity because it is not immediate
       ╭▸ 
    15 │ alter table t8 replica identity using index t8_a_key;
       ╰╴                                ━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn cluster_index_checks() {
    assert_snapshot!(check("
create table t (a int);
create table u (a int);
create index i on u (a);
cluster t using i;
alter table t cluster on i;
cluster i on t;

cluster t;

create index h on t using hash (a);
cluster t using h;
alter table t cluster on h;

create index b on t (a);
cluster t using b;
cluster t;
alter table t set without cluster;
cluster t;

alter table u cluster on i;
cluster u;
drop index i;
cluster u;
"), @"
    error: index `i` is not an index on table `t`
      ╭▸ 
    5 │ cluster t using i;
      ╰╴                ━
    error: index `i` is not an index on table `t`
      ╭▸ 
    6 │ alter table t cluster on i;
      ╰╴                         ━
    error: index `i` is not an index on table `t`
      ╭▸ 
    7 │ cluster i on t;
      ╰╴        ━
    error: table `t` has no previously clustered index
      ╭▸ 
    9 │ cluster t;
      │         ━
      │
      ╰ help: specify an index with `using`
    error: cannot cluster on index `h` because access method `hash` does not support clustering
       ╭▸ 
    12 │ cluster t using h;
       ╰╴                ━
    error: cannot cluster on index `h` because access method `hash` does not support clustering
       ╭▸ 
    13 │ alter table t cluster on h;
       ╰╴                         ━
    error: table `t` has no previously clustered index
       ╭▸ 
    19 │ cluster t;
       │         ━
       │
       ╰ help: specify an index with `using`
    error: table `u` has no previously clustered index
       ╭▸ 
    24 │ cluster u;
       │         ━
       │
       ╰ help: specify an index with `using`
    ");
}

#[test]
fn set_statistics_on_virtual_or_included_columns() {
    assert_snapshot!(check("
create table t (a int, b int generated always as (a + 1) virtual);
alter table t alter column b set statistics 10;

create table u (a int, b int);
create index i on u ((a + 1)) include (b);
alter index i alter column 2 set statistics 10;
alter index i alter column 1 set statistics 10;
"), @"
    error: cannot alter statistics on virtual generated column `b`
      ╭▸ 
    3 │ alter table t alter column b set statistics 10;
      ╰╴                           ━
    error: cannot alter statistics on included column `b` of index `i`
      ╭▸ 
    7 │ alter index i alter column 2 set statistics 10;
      ╰╴                           ━
    ");
}

#[test]
fn alter_index_column_number_out_of_range() {
    assert_snapshot!(check("
create table t (a int, b int);
create index i on t ((a + 1));
alter index i alter column 2 set statistics 10;

create index j on t ((a + 1)) include (b);
alter index j alter column 3 set statistics 10;
"), @"
    error: index `i` has no column number 2
      ╭▸ 
    4 │ alter index i alter column 2 set statistics 10;
      │                            ━
      │
      ╰ note: index `i` has 1 column
    error: index `j` has no column number 3
      ╭▸ 
    7 │ alter index j alter column 3 set statistics 10;
      │                            ━
      │
      ╰ note: index `j` has 2 columns
    ");
}
