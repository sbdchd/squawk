use insta::assert_snapshot;

use super::check;

#[test]
fn inherit_on_partition_or_typed() {
    assert_snapshot!(check("
create table x (a int);
create table p (a int) partition by list (a);
create table p1
  partition of p
  for values in (1);
alter table p1 inherit x;

create type ty as (
  a int
);
create table typed_t
  of ty;
alter table typed_t inherit x;
"), @"
    error: cannot change inheritance of partition `p1`
      ╭▸ 
    7 │ alter table p1 inherit x;
      ╰╴               ━━━━━━━━━
    error: cannot change inheritance of typed table `typed_t`
       ╭▸ 
    14 │ alter table typed_t inherit x;
       ╰╴                    ━━━━━━━━━
    ");
}

#[test]
fn inherit_from_partition_or_temp() {
    assert_snapshot!(check("
create table p (a int) partition by list (a);
create table p1
  partition of p
  for values in (1);
create table c () inherits (p1);

create temp table tp (a int);
create table c2 () inherits (tp);
create temp table c3 () inherits (tp);
"), @"
    error: cannot inherit from partition `p1`
      ╭▸ 
    6 │ create table c () inherits (p1);
      ╰╴                            ━━
    error: cannot inherit from temporary table `tp`
      ╭▸ 
    9 │ create table c2 () inherits (tp);
      ╰╴                             ━━
    ");
}

#[test]
fn only_parent_changes() {
    assert_snapshot!(check("
create table p (
  a int,
  b int
);
create table c () inherits (p);
alter table only p add column z int;
alter table only p alter column a type int8;
alter table only p add constraint ck check (a > 0);
alter table only p add constraint ck2 check (a > 0) no inherit;

create table pp (
  a int,
  b int
)
  partition by list (a);
create table pc
  partition of pp
  for values in (1);
alter table only pp add constraint ck check (b > 0);
alter table only pp alter column b set not null;

create table pn (
  a int,
  b int not null
)
  partition by list (a);
create table pnc
  partition of pn
  for values in (1);
alter table pnc alter column b drop not null;

create table lone (a int);
alter table only lone add column z int;
"), @"
    error: cannot add a column to only the parent table while it has children
      ╭▸ 
    7 │ alter table only p add column z int;
      │                    ━━━━━━━━━━━━━━━━
      │
      ╰ help: remove `only`
    error: cannot change an inherited column type on only the parent table while it has children
      ╭▸ 
    8 │ alter table only p alter column a type int8;
      │                    ━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: remove `only`
    error: cannot add an inherited constraint to only the parent table while it has children
      ╭▸ 
    9 │ alter table only p add constraint ck check (a > 0);
      │                    ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: remove `only`
    error: cannot add an inherited constraint to only the parent table while it has children
       ╭▸ 
    20 │ alter table only pp add constraint ck check (b > 0);
       │                     ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ help: remove `only`
    error: cannot add an inherited constraint to only the parent table while it has children
       ╭▸ 
    21 │ alter table only pp alter column b set not null;
       │                     ━━━━━━━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ help: remove `only`
    error: cannot drop not null from column `b` because it is not null in a parent table
       ╭▸ 
    31 │ alter table pnc alter column b drop not null;
       ╰╴                               ━━━━━━━━━━━━━
    ");
}

#[test]
fn not_null_no_inherit_conflict() {
    assert_snapshot!(check("
create table p (
  a int not null,
  b int
);
create table c (a int not null no inherit) inherits (p);
create table d (b int not null no inherit) inherits (p);
"), @"
    error: cannot declare `not null no inherit` on column `a` because the parent makes it not null
      ╭▸ 
    6 │ create table c (a int not null no inherit) inherits (p);
      ╰╴             ━
    ");
}

#[test]
fn inherit_definition_checks() {
    assert_snapshot!(check(r#"
create table p1 (a int not null);
create table c1 (a int);
alter table c1 inherit p1;

create table p2 (a int);
create table c2 (a int generated always as (1) stored);
alter table c2 inherit p2;

create table p4 (
  a int,
  constraint ck check (a > 0)
);
create table c4 (a int);
alter table c4 inherit p4;

create table p5 (a text collate "C");
create table c5 (a text collate "POSIX");
alter table c5 inherit p5;

create table pp (a int) partition by list (a);
create table pp1
  partition of pp
  for values in (1);
create table c6 (a int);
alter table c6 inherit pp1;

create table ok (
  a int not null,
  constraint ck check (a > 0)
);
alter table ok inherit p4;
"#), @"
    error: cannot inherit from `p1` because column `a` must be not null
      ╭▸ 
    4 │ alter table c1 inherit p1;
      ╰╴                       ━━
    error: cannot inherit from `p2` because column `a` is generated in the child
      ╭▸ 
    8 │ alter table c2 inherit p2;
      ╰╴                       ━━
    error: cannot inherit from `p4` because the child is missing check constraint `ck`
       ╭▸ 
    15 │ alter table c4 inherit p4;
       ╰╴                       ━━
    error: column `a` has collation `POSIX`, but the inherited column has collation `C`
       ╭▸ 
    19 │ alter table c5 inherit p5;
       ╰╴                       ━━
    error: cannot inherit from partition `pp1`
       ╭▸ 
    26 │ alter table c6 inherit pp1;
       ╰╴                       ━━━
    ");
}

#[test]
fn inherit_preconditions() {
    assert_snapshot!(check("
create table p (
  a int,
  b int
);
create table c (a int);
alter table c inherit p;

create table q (a int) partition by range (a);
alter table c inherit q;
create table c2 () inherits (q);

create table r (a int);
alter table c no inherit r;

create table ok (
  a int,
  b int
);
alter table ok inherit p;
alter table ok no inherit p;
"), @"
    error: cannot inherit from `p` because the child is missing column `b`
      ╭▸ 
    7 │ alter table c inherit p;
      ╰╴                      ━
    error: cannot inherit from partitioned table `q`
       ╭▸ 
    10 │ alter table c inherit q;
       ╰╴                      ━
    error: cannot inherit from partitioned table `q`
       ╭▸ 
    11 │ create table c2 () inherits (q);
       ╰╴                             ━
    error: table `r` is not a parent of `c`
       ╭▸ 
    14 │ alter table c no inherit r;
       ╰╴                         ━
    ");
}

#[test]
fn drop_inherited_constraint() {
    assert_snapshot!(check("
create table p (
  a int,
  constraint c check (a > 0),
  constraint d check (a > 1) no inherit
);
create table ch (
  b int,
  constraint e check (b > 0)
)
  inherits (p);
alter table ch drop constraint c;
alter table ch drop constraint e;
alter table p drop constraint c;
"), @"
    error: cannot drop inherited constraint `c` of `ch`
       ╭▸ 
    12 │ alter table ch drop constraint c;
       │                                ━
       │
       ╰ help: drop the constraint from the parent table instead
    ");
}

#[test]
fn generation_mismatch() {
    assert_snapshot!(check("
create table p1 (
  a int,
  b int
);
create table c1 (
  a int,
  b int generated always as (a + 1) stored
)
  inherits (p1);

create table p2 (
  a int,
  b int generated always as (a + 1) stored
)
  partition by list (a);
create table c2
  partition of p2 (b default 1)
  for values in (1);

create table p3 (
  a int,
  b int generated always as (a + 1) stored
)
  partition by list (a);
create table c3 (
  a int,
  b int
);
alter table p3 attach partition c3 for values in (1);

create table p4 (
  a int,
  b int generated always as (a + 1) virtual
)
  partition by list (a);
create table c4 (
  a int,
  b int generated always as (a + 1) stored
);
alter table p4 attach partition c4 for values in (1);

create table c5 (
  a int,
  b int generated always as (a + 1) stored
);
alter table p3 attach partition c5 for values in (2);
"), @"
    error: column `b` is generated in the child but not in the parent
      ╭▸ 
    6 │ create table c1 (
      ╰╴             ━━
    error: column `b` inherits from a generated column but specifies a default
       ╭▸ 
    17 │ create table c2
       ╰╴             ━━
    error: column `b` must be a generated column in the child
       ╭▸ 
    30 │ alter table p3 attach partition c3 for values in (1);
       ╰╴                                ━━
    error: column `b` inherits from a generated column of a different kind
       ╭▸ 
    41 │ alter table p4 attach partition c4 for values in (1);
       ╰╴                                ━━
    ");
}

#[test]
fn inheritance_merge_definitions() {
    assert_snapshot!(check("
create table p (a int);
create table c () inherits (p, p);

create table g1 (a int generated always as (1) stored);
create table g (a int generated always as identity) inherits (g1);

create table h1 (a text compression pglz);
create table h (a text compression lz4) inherits (h1);

create table i1 (a text storage external);
create table i2 (a text storage plain);
create table i () inherits (i1, i2);
"), @"
    error: table `p` is inherited from more than once
      ╭▸ 
    3 │ create table c () inherits (p, p);
      ╰╴                               ━
    error: column `a` inherits from a generated column but is declared as an identity column
      ╭▸ 
    6 │ create table g (a int generated always as identity) inherits (g1);
      ╰╴             ━
    error: column `a` has conflicting compression methods
      ╭▸ 
    9 │ create table h (a text compression lz4) inherits (h1);
      ╰╴             ━
    error: column `a` inherits conflicting storage settings
       ╭▸ 
    13 │ create table i () inherits (i1, i2);
       ╰╴             ━
    ");
}

#[test]
fn inheritance_merge_conflicts() {
    assert_snapshot!(check(r#"
create table p1 (
  a int,
  b text collate "C"
);
create table p2 (
  a text,
  b text collate "POSIX"
);

create table c1 () inherits (p1, p2);

create table c2 (b text collate "POSIX") inherits (p1);

create table c3 (
  a int8,
  b text collate "C"
);
alter table c3 inherit p1;

create table c4 (
  a varchar(4),
  b text collate "C"
);
create table p3 (a varchar(3));
alter table c4 inherit p3;

create table c5 (z text) inherits (p1);
alter table p1 add column z int;

create table ok (
  a int,
  b text collate "C"
)
  inherits (p1);
"#), @r#"
    error: column `a` has type `int4`, but the inherited column has type `text`
       ╭▸ 
    11 │ create table c1 () inherits (p1, p2);
       ╰╴                                 ━━
    error: column `b` has collation `C`, but the inherited column has collation `POSIX`
       ╭▸ 
    11 │ create table c1 () inherits (p1, p2);
       ╰╴                                 ━━
    error: column `b` has collation `POSIX`, but the inherited column has collation `C`
       ╭▸ 
    13 │ create table c2 (b text collate "POSIX") inherits (p1);
       ╰╴                 ━
    error: column `a` has type `int8`, but the inherited column has type `int4`
       ╭▸ 
    19 │ alter table c3 inherit p1;
       ╰╴                       ━━
    error: column `a` has type `varchar(4)`, but the inherited column has type `varchar(3)`
       ╭▸ 
    26 │ alter table c4 inherit p3;
       ╰╴                       ━━
    error: column `z` has type `text`, but the inherited column has type `int4`
       ╭▸ 
    29 │ alter table p1 add column z int;
       ╰╴                          ━
    "#);
}

#[test]
fn alter_inherited_column_type() {
    assert_snapshot!(check("
create table p (a int);
create table c (b int) inherits (p);
alter table c alter column a type bigint;
alter table c alter column b type bigint;
alter table p alter column a type bigint;
"), @"
    error: cannot alter inherited column `a`
      ╭▸ 
    4 │ alter table c alter column a type bigint;
      │                              ━━━━━━━━━━━
      │
      ╰ help: change the column on the parent table instead
    ");
}

#[test]
fn drop_inherited_column() {
    assert_snapshot!(check("
create table p (
  a int,
  z int
);
create table c (y int) inherits (p);
alter table c drop column z;
alter table c drop column y;
alter table p drop column a;
"), @"
    error: cannot drop inherited column `z`
      ╭▸ 
    7 │ alter table c drop column z;
      │                           ━
      │
      ╰ help: change the column on the parent table instead
    ");
}

#[test]
fn inherited_column_type_conflict() {
    assert_snapshot!(check("
create table p (
  a int,
  b varchar(3)
);
create table c (a text) inherits (p);
create table d (b varchar(4)) inherits (p);
create table e (
  a int,
  b varchar(3)
)
  inherits (p);
"), @"
    error: column `a` has type `text`, but the inherited column has type `int4`
      ╭▸ 
    6 │ create table c (a text) inherits (p);
      ╰╴                ━
    error: column `b` has type `varchar(4)`, but the inherited column has type `varchar(3)`
      ╭▸ 
    7 │ create table d (b varchar(4)) inherits (p);
      ╰╴                ━
    ");
}

#[test]
fn inherits() {
    assert_snapshot!(check("
create table p (a int);
create table c (b int) inherits (p);
select a, b, nope from c;
create table d () inherits (nope2);
select x from d;
create table e () inherits (pg_class);
select relname, nope3 from e;
"), @"
    error: cannot find column `nope`
      ╭▸ 
    4 │ select a, b, nope from c;
      ╰╴             ━━━━
    error: cannot find relation `nope2`
      ╭▸ 
    5 │ create table d () inherits (nope2);
      ╰╴                            ━━━━━
    error: cannot find column `nope3`
      ╭▸ 
    8 │ select relname, nope3 from e;
      ╰╴                ━━━━━
    ");
}

#[test]
fn like() {
    assert_snapshot!(check("
create table s (a int);
create view v as select 1 as b;
create table t (like s, like v, c int);
select a, b, c, nope from t;
create table u (like nope2);
select x from u;
create type ty as (a int);
create table w (like ty);
select x from w;
create table p (a int);
create table q (like s) inherits (p);
select a, nope3 from q;
"), @"
    error: cannot find column `nope`
      ╭▸ 
    5 │ select a, b, c, nope from t;
      ╰╴                ━━━━
    error: cannot find relation `nope2`
      ╭▸ 
    6 │ create table u (like nope2);
      ╰╴                     ━━━━━
    error: cannot find column `nope3`
       ╭▸ 
    13 │ select a, nope3 from q;
       ╰╴          ━━━━━
    ");
}

#[test]
fn like_wrong_kind() {
    assert_snapshot!(check("
create sequence item;
create table items (a int);
create table t (like item);
create table u (like itms);
"), @"
    error: `item` is not a table, view, materialized view, composite type, or foreign table
      ╭▸ 
    4 │ create table t (like item);
      ╰╴                     ━━━━
    error: cannot find relation `itms`
      ╭▸ 
    5 │ create table u (like itms);
      │                      ━━━━
      ╰╴
    help: a relation with a similar name exists
      ╭╴
    5 │ create table u (like items);
      ╰╴                       +
    ");
}

#[test]
fn alter_table_inherit_and_of() {
    assert_snapshot!(check("
create type ty as (a int);
create table parent (a int);
create table child (a int);
alter table child inherit parent;
alter table child no inherit parent;
alter table child inherit nope;
alter table child no inherit nope2;
alter table child of ty;
alter table child not of;
alter table child of nope_type;
"), @"
    error: cannot find relation `nope`
      ╭▸ 
    7 │ alter table child inherit nope;
      ╰╴                          ━━━━
    error: cannot find relation `nope2`
      ╭▸ 
    8 │ alter table child no inherit nope2;
      ╰╴                             ━━━━━
    error: cannot find type `nope_type`
       ╭▸ 
    11 │ alter table child of nope_type;
       ╰╴                     ━━━━━━━━━
    ");
}

#[test]
fn drop_parent_requires_cascade() {
    assert_snapshot!(check("
create table t (a int);
create table u () inherits (t);
drop table t;
select a from u;
"), @"
    error: cannot drop table `t` because other objects depend on it
      ╭▸ 
    4 │ drop table t;
      │            ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    4 │ drop table t cascade;
      ╰╴             +++++++
    ");
}

#[test]
fn drop_parent_cascade_drops_children() {
    assert_snapshot!(check("
create table t (a int);
create table u () inherits (t);
create table v () inherits (u);
drop table t cascade;
select a from u;
select a from v;
"), @"
    error: cannot find relation `u`
      ╭▸ 
    6 │ select a from u;
      ╰╴              ━
    error: cannot find relation `v`
      ╭▸ 
    7 │ select a from v;
      ╰╴              ━
    ");
}

#[test]
fn drop_parent_with_children_listed() {
    assert_snapshot!(check("
create table t (a int);
create table u () inherits (t);
drop table t, u;
select a from u;
"), @"
    error: cannot find relation `u`
      ╭▸ 
    5 │ select a from u;
      ╰╴              ━
    ");
}

#[test]
fn drop_parent_after_no_inherit() {
    assert_snapshot!(check("
create table t (a int);
create table u () inherits (t);
alter table u no inherit t;
drop table t;
select a from u;
"), @"no diagnostics");
}

#[test]
fn drop_parent_cascade_rolled_back() {
    assert_snapshot!(check("
create table t (a int);
create table u () inherits (t);
begin;
drop table t cascade;
rollback;
select a from u;
"), @"no diagnostics");
}

#[test]
fn drop_partitioned_table_drops_partitions() {
    assert_snapshot!(check("
create table t (a int) partition by range (a);
create table u
  partition of t
  for values from (1) to (10)
  partition by range (a);
create table v
  partition of u
  for values from (1) to (5);
create index on u (a);
drop table t;
select a from u;
select a from v;
"), @"
    error: cannot find relation `u`
       ╭▸ 
    12 │ select a from u;
       ╰╴              ━
    error: cannot find relation `v`
       ╭▸ 
    13 │ select a from v;
       ╰╴              ━
    ");
}

#[test]
fn drop_partitioned_table_blocked_by_partition_dependent() {
    assert_snapshot!(check("
create table t (a int) partition by range (a);
create table u
  partition of t
  for values from (1) to (10);
create view w as
  select a from u;
drop table t;
select a from u;
"), @"
    error: cannot drop table `t` because other objects depend on it
      ╭▸ 
    8 │ drop table t;
      │            ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    8 │ drop table t cascade;
      ╰╴             +++++++
    ");
}

#[test]
fn rename_column_only_with_children() {
    assert_snapshot!(check("
create table t (a int);
create table child () inherits (t);
create table p (a int) partition by list (a);
create table p1 partition of p for values in (1);
create table lone (a int);
alter type t rename attribute a to z;
alter table only t rename column a to z;
alter table only p rename column a to z;
alter table only lone rename column a to z;
select a from t;
select a from child;
select z from lone;
alter table t rename column a to z;
select z from child;
"), @"
    error: inherited column `a` must be renamed in child tables too
      ╭▸ 
    7 │ alter type t rename attribute a to z;
      ╰╴                              ━
    error: inherited column `a` must be renamed in child tables too
      ╭▸ 
    8 │ alter table only t rename column a to z;
      ╰╴                                 ━
    error: inherited column `a` must be renamed in child tables too
      ╭▸ 
    9 │ alter table only p rename column a to z;
      ╰╴                                 ━
    ");
}

#[test]
fn rename_inherited_column() {
    assert_snapshot!(check("
create table t (a int, b int);
create table child () inherits (t);
create table grandchild () inherits (child);
create table p (a int) partition by list (a);
create table p1 partition of p for values in (1);
create table q (a int);
create table multi () inherits (t, q);
alter table child rename column a to z;
alter table grandchild rename column a to z;
alter table p1 rename column a to z;
alter table t rename column a to z;
alter table t rename column b to z;
"), @"
    error: cannot rename inherited column `a`
      ╭▸ 
    9 │ alter table child rename column a to z;
      ╰╴                                ━
    error: cannot rename inherited column `a`
       ╭▸ 
    10 │ alter table grandchild rename column a to z;
       ╰╴                                     ━
    error: cannot rename inherited column `a`
       ╭▸ 
    11 │ alter table p1 rename column a to z;
       ╰╴                             ━
    error: cannot rename inherited column `a`
       ╭▸ 
    12 │ alter table t rename column a to z;
       ╰╴                            ━
    ");
}

#[test]
fn rename_inherited_constraint() {
    assert_snapshot!(check("
create table t (
  a int constraint c check (a > 0),
  b int constraint nn not null,
  constraint ni check (b > 0) no inherit,
  constraint u unique (a)
);
create table child () inherits (t);
create table grandchild () inherits (child);
create table q (a int constraint c check (a > 0));
create table multi () inherits (t, q);
alter table child rename constraint c to d;
alter table child rename constraint nn to d;
alter table grandchild rename constraint c to d;
alter table only t rename constraint c to d;
alter table only t rename constraint ni to d2;
alter table only t rename constraint u to d3;
alter table t rename constraint c to d;
alter table t rename constraint nn to d4;
"), @"
    error: cannot rename inherited constraint `c`
       ╭▸ 
    12 │ alter table child rename constraint c to d;
       ╰╴                                    ━
    error: cannot rename inherited constraint `nn`
       ╭▸ 
    13 │ alter table child rename constraint nn to d;
       ╰╴                                    ━━
    error: cannot rename inherited constraint `c`
       ╭▸ 
    14 │ alter table grandchild rename constraint c to d;
       ╰╴                                         ━
    error: inherited constraint `c` must be renamed in child tables too
       ╭▸ 
    15 │ alter table only t rename constraint c to d;
       ╰╴                                     ━
    error: cannot rename inherited constraint `c`
       ╭▸ 
    18 │ alter table t rename constraint c to d;
       ╰╴                                ━
    ");
}

#[test]
fn inherit_circular() {
    assert_snapshot!(check("
create table t (x int);
create table u () inherits (t);
alter table t inherit u;
alter table t inherit t;
"), @"
    error: `t` cannot inherit from `u`
      ╭▸ 
    4 │ alter table t inherit u;
      │                       ━
      │
      ╰ note: `u` is already a child of `t`
    error: `t` cannot inherit from `t`
      ╭▸ 
    5 │ alter table t inherit t;
      │                       ━
      │
      ╰ note: `t` is already a child of `t`
    ");
}

#[test]
fn child_row_converts_to_parent() {
    assert_snapshot!(check("
create table base (i int);
create table derived () inherits (base);
create table more (j int) inherits (derived);
create table other (i int);
create table pt (i int) partition by range (i);
create table pt1
  partition of pt
  for values from (0) to (10);
create function f(base) returns int
  language sql
  as 'select 1';
create function g(pt) returns int
  language sql
  as 'select 1';
select derived::base from derived;
select f(derived.*) from derived;
select f(more) from more;
select (more::base).i from more;
select (more::base).j from more;
select f(other) from other;
select f(null::other);
select x::base[] from (select array[derived] as x from derived) s;
select base::derived from base;
select g(pt1) from pt1;
alter table derived no inherit base;
select f(derived) from derived;
select f(more) from more;
"), @"
    error: cannot find column `j`
       ╭▸ 
    20 │ select (more::base).j from more;
       ╰╴                    ━
    error: mismatched types for argument `$1` of `f`
       ╭▸ 
    21 │ select f(other) from other;
       │          ━━━━━
       │
       ╰ note: expected `base`, found `other`
    error: mismatched types for argument `$1` of `f`
       ╭▸ 
    22 │ select f(null::other);
       │          ━━━━━━━━━━━
       │
       ╰ note: expected `base`, found `other`
    error: cannot cast type `derived[]` to type `base[]`
       ╭▸ 
    23 │ select x::base[] from (select array[derived] as x from derived) s;
       ╰╴       ━━━━━━━━━
    error: cannot cast type `base` to type `derived`
       ╭▸ 
    24 │ select base::derived from base;
       ╰╴       ━━━━━━━━━━━━━
    error: mismatched types for argument `$1` of `f`
       ╭▸ 
    27 │ select f(derived) from derived;
       │          ━━━━━━━
       │
       ╰ note: expected `base`, found `derived`
    error: mismatched types for argument `$1` of `f`
       ╭▸ 
    28 │ select f(more) from more;
       │          ━━━━
       │
       ╰ note: expected `base`, found `more`
    ");
}

#[test]
fn inherit_from_foreign_table() {
    assert_snapshot!(check("
create foreign data wrapper zw; create server zs foreign data wrapper zw;
create foreign table ft (a int) server zs;
create table c () inherits (ft);
select a, b from c;
create foreign table fc () inherits (ft) server zs;
create view v as
  select 1 as a;
create table cv () inherits (v);
create table pc
  partition of ft default;
"), @"
    error: cannot find column `b`
      ╭▸ 
    5 │ select a, b from c;
      │           ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    5 - select a, b from c;
    5 + select a, a from c;
      ╰╴
    error: `v` is not a table or foreign table
      ╭▸ 
    9 │ create table cv () inherits (v);
      ╰╴                             ━
    error: `ft` is not a table
       ╭▸ 
    11 │   partition of ft default;
       ╰╴               ━━
    ");
}

#[test]
fn add_identity_column_with_children() {
    assert_snapshot!(check("
create table t (a int);
create table u () inherits (t);
alter table t add b int generated always as identity;

alter table u add c int generated always as identity;
create table p (a int) partition by list (a);
create table p1
  partition of p
  for values in (1);
alter table p add b int generated always as identity;
create table v (a int);
create table w () inherits (v);
drop table w;
alter table v add b int generated always as identity;
"), @"
    error: cannot add an identity column to table `t` because it has inheritance children
      ╭▸ 
    4 │ alter table t add b int generated always as identity;
      ╰╴                        ━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}
