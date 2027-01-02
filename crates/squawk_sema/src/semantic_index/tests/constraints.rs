use insta::assert_snapshot;

use super::check;

#[test]
fn constraint_unknown_columns() {
    assert_snapshot!(check("
create table u(x int);
create table t(
  a int check (b > 0),
  primary key (c),
  unique (a) include (d),
  foreign key (e) references u (f)
);
"), @"
    error: cannot find column `b`
      ╭▸ 
    4 │   a int check (b > 0),
      │                ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    4 -   a int check (b > 0),
    4 +   a int check (a > 0),
      ╰╴
    error: cannot find column `c`
      ╭▸ 
    5 │   primary key (c),
      ╰╴               ━
    error: cannot find column `d`
      ╭▸ 
    6 │   unique (a) include (d),
      ╰╴                      ━
    error: cannot find column `e`
      ╭▸ 
    7 │   foreign key (e) references u (f)
      ╰╴               ━
    error: cannot find column `f`
      ╭▸ 
    7 │   foreign key (e) references u (f)
      ╰╴                                ━
    ");
}

#[test]
fn constraint_unknown_referenced_table() {
    assert_snapshot!(check("
create table t(a int references u(x), foreign key (a) references v);
"), @"
    error: cannot find relation `u`
      ╭▸ 
    2 │ create table t(a int references u(x), foreign key (a) references v);
      │                                 ━
      ╰╴
    help: a relation with a similar name exists
      ╭╴
    2 - create table t(a int references u(x), foreign key (a) references v);
    2 + create table t(a int references t(x), foreign key (a) references v);
      ╰╴
    error: cannot find relation `v`
      ╭▸ 
    2 │ create table t(a int references u(x), foreign key (a) references v);
      │                                                                  ━
      ╰╴
    help: a relation with a similar name exists
      ╭╴
    2 - create table t(a int references u(x), foreign key (a) references v);
    2 + create table t(a int references u(x), foreign key (a) references t);
      ╰╴
    ");
}

#[test]
fn drop_constraint_unknown() {
    assert_snapshot!(check("
create table t(a int primary key);
alter table t drop constraint c;
alter table t drop constraint if exists d;
alter table t drop constraint t_pkey;
alter table t drop constraint t_pkey;
"), @"
    error: cannot find constraint `c`
      ╭▸ 
    3 │ alter table t drop constraint c;
      ╰╴                              ━
    error: cannot find constraint `t_pkey`
      ╭▸ 
    6 │ alter table t drop constraint t_pkey;
      ╰╴                              ━━━━━━
    ");
}

#[test]
fn drop_constraint_unknown_table() {
    assert_snapshot!(check("
alter table if exists t drop constraint c;
"), @"no diagnostics");
}

#[test]
fn drop_constraint_inherited_table() {
    assert_snapshot!(check("
create table p(a int check (a > 0));
create table c() inherits (p);
create table l(like p including all);
alter table c drop constraint p_a_check;
alter table l drop constraint p_a_check;
"), @"
    error: cannot drop inherited constraint `p_a_check` of `c`
      ╭▸ 
    5 │ alter table c drop constraint p_a_check;
      │                               ━━━━━━━━━
      │
      ╰ help: drop the constraint from the parent table instead
    ");
}

#[test]
fn on_conflict_on_constraint_unknown() {
    assert_snapshot!(check("
create table t(a int);
insert into t values (1) on conflict on constraint c do nothing;
"), @"
    error: cannot find constraint `c`
      ╭▸ 
    3 │ insert into t values (1) on conflict on constraint c do nothing;
      ╰╴                                                   ━
    ");
}

#[test]
fn set_constraints_unknown() {
    assert_snapshot!(check("
set constraints c deferred;
set constraints all immediate;
"), @"
    error: cannot find constraint `c`
      ╭▸ 
    2 │ set constraints c deferred;
      ╰╴                ━
    ");
}

#[test]
fn constraint_created_in_rolled_back_transaction() {
    assert_snapshot!(check("
create table t(a int);
begin;
alter table t add constraint c check (a > 0);
rollback;
alter table t drop constraint c;
"), @"
    error: cannot find constraint `c`
      ╭▸ 
    6 │ alter table t drop constraint c;
      ╰╴                              ━
    ");
}

#[test]
fn duplicate_constraint() {
    assert_snapshot!(check("
create table t (a int constraint c check (a > 0), b int);
alter table t add constraint c check (b > 0);
alter table t add constraint t unique (a);
create table u (a int constraint c check (a > 0));
"), @"
    error: constraint `c` on `t` already exists
      ╭▸ 
    3 │ alter table t add constraint c check (b > 0);
      ╰╴                             ━
    error: relation `t` already exists
      ╭▸ 
    4 │ alter table t add constraint t unique (a);
      ╰╴                             ━
    ");
}

#[test]
fn alter_table_rename_constraint() {
    assert_snapshot!(check("
create table t (a int constraint c check (a > 0), b int constraint d check (b > 0));
alter table t rename constraint c to c2;
alter table t drop constraint c;
alter table t rename constraint c2 to d;
alter table t rename constraint nope to x;
begin;
alter table t rename constraint c2 to c3;
rollback;
alter table t drop constraint c2;
alter table t drop constraint c3;
"), @"
    error: cannot find constraint `c`
      ╭▸ 
    4 │ alter table t drop constraint c;
      ╰╴                              ━
    error: constraint `d` on `t` already exists
      ╭▸ 
    5 │ alter table t rename constraint c2 to d;
      ╰╴                                      ━
    error: cannot find constraint `nope`
      ╭▸ 
    6 │ alter table t rename constraint nope to x;
      ╰╴                                ━━━━
    error: cannot find constraint `c3`
       ╭▸ 
    11 │ alter table t drop constraint c3;
       ╰╴                              ━━
    ");
}

#[test]
fn rename_index_backed_constraint() {
    assert_snapshot!(check("
create table t (a int constraint pk primary key, b int constraint u unique);
alter table t rename constraint pk to pk2;
drop index pk;
alter index pk2 set tablespace pg_default;
alter index u rename to u2;
alter table t drop constraint u;
alter table t drop constraint u2;
drop index u2;
alter table t rename constraint pk2 to t;
"), @"
    error: cannot find index `pk`
      ╭▸ 
    4 │ drop index pk;
      ╰╴           ━━
    error: cannot find constraint `u`
      ╭▸ 
    7 │ alter table t drop constraint u;
      ╰╴                              ━
    error: cannot find index `u2`
      ╭▸ 
    9 │ drop index u2;
      ╰╴           ━━
    error: relation `t` already exists
       ╭▸ 
    10 │ alter table t rename constraint pk2 to t;
       ╰╴                                       ━
    ");
}

#[test]
fn exclusion_constraint_operators() {
    assert_snapshot!(check("
create schema s;
create operator s.=== (leftarg = int, rightarg = int, function = int4eq);
create table t (
  a int,
  r tstzrange,
  exclude using gist (a with =, r with &&),
  exclude (a with operator(s.===)),
  exclude (a with operator(public.===)),
  exclude (a with !!!),
  exclude using gist (a with &&)
);
"), @"
    error: type `int4` has no default operator class for access method `gist`
      ╭▸ 
    7 │   exclude using gist (a with =, r with &&),
      │                       ━
      │
      ╰ help: specify an operator class
    error: exclusion operator `===` is not commutative
      ╭▸ 
    8 │   exclude (a with operator(s.===)),
      │                            ━━━━━
      │
      ╰ help: exclusion constraints require commutative operators
    error: cannot find operator `===`
      ╭▸ 
    9 │   exclude (a with operator(public.===)),
      ╰╴                                  ━━━
    error: cannot find operator `!!!`
       ╭▸ 
    10 │   exclude (a with !!!),
       ╰╴                  ━━━
    error: type `int4` has no default operator class for access method `gist`
       ╭▸ 
    11 │   exclude using gist (a with &&)
       │                       ━
       │
       ╰ help: specify an operator class
    error: cannot find operator `&&`
       ╭▸ 
    11 │   exclude using gist (a with &&)
       ╰╴                             ━━
    ");
}

#[test]
fn exclusion_constraint_btree_gist_default_operator_class() {
    assert_snapshot!(check("
create extension btree_gist;
create table t (
  a int,
  r tstzrange,
  exclude using gist (a with =, r with &&)
);
"), @"no diagnostics");
}

#[test]
fn multiple_primary_keys() {
    assert_snapshot!(check("
create table t (
  a int primary key,
  b int primary key
);
create table u (
  a int,
  b int,
  primary key (a),
  primary key (b)
);

create table v (
  a int primary key,
  b int
);
alter table v add primary key (b);

create table w (
  a int primary key,
  b int
);
alter table w drop constraint w_pkey, add primary key (b);

create table x (
  a int primary key,
  b int
);
alter table x drop constraint x_pkey;
alter table x add primary key (b);

create table p (a int primary key);
create table c (b int primary key) inherits (p);

create table l1 (
  like v including all excluding indexes,
  primary key (b)
);
create table l2 (
  like v including all,
  primary key (b)
);
create table l3 (
  primary key (b),
  like v including indexes
);

create table l4 (like v including indexes);
alter table l4 add primary key (b);

create table l5 (like v including indexes);
alter table l5 drop constraint l5_pkey;
alter table l5 add primary key (b);

create table pp (
  a int,
  b int,
  primary key (a)
)
  partition by range (a);
create table pc
  partition of pp (primary key (b))
  for values from (1) to (2);

create table pd
  partition of pp
  for values from (2) to (3);
alter table pd add primary key (b);

create table pm
  partition of pp
  for values from (3) to (4)
  partition by range (a);
create table pg
  partition of pm (primary key (b))
  for values from (3) to (4);

create table l6 (
  like pd including indexes,
  primary key (b)
);
"), @"
    error: table `t` has multiple primary keys
      ╭▸ 
    4 │   b int primary key
      ╰╴        ━━━━━━━━━━━
    error: table `u` has multiple primary keys
       ╭▸ 
    10 │   primary key (b)
       ╰╴  ━━━━━━━━━━━━━━━
    error: table `v` has multiple primary keys
       ╭▸ 
    17 │ alter table v add primary key (b);
       ╰╴                  ━━━━━━━━━━━━━━━
    error: table `l2` has multiple primary keys
       ╭▸ 
    41 │   primary key (b)
       ╰╴  ━━━━━━━━━━━━━━━
    error: table `l3` has multiple primary keys
       ╭▸ 
    44 │   primary key (b),
       ╰╴  ━━━━━━━━━━━━━━━
    error: table `l4` has multiple primary keys
       ╭▸ 
    49 │ alter table l4 add primary key (b);
       ╰╴                   ━━━━━━━━━━━━━━━
    error: table `pc` has multiple primary keys
       ╭▸ 
    62 │   partition of pp (primary key (b))
       ╰╴                   ━━━━━━━━━━━━━━━
    error: table `pd` has multiple primary keys
       ╭▸ 
    68 │ alter table pd add primary key (b);
       ╰╴                   ━━━━━━━━━━━━━━━
    error: table `pg` has multiple primary keys
       ╭▸ 
    75 │   partition of pm (primary key (b))
       ╰╴                   ━━━━━━━━━━━━━━━
    error: table `l6` has multiple primary keys
       ╭▸ 
    80 │   primary key (b)
       ╰╴  ━━━━━━━━━━━━━━━
    ");
}

#[test]
fn drop_key_column_drops_constraint() {
    assert_snapshot!(check("
create table d (
  a int primary key,
  b int
);
alter table d drop column a;
alter table d add primary key (b);

create table r (
  a int primary key,
  b int,
  c int
);
alter table r rename column a to x;
alter table r drop column x;
alter table r add primary key (b);

create table l (
  like r including indexes,
  z int
);
alter table l drop column b;
alter table l add primary key (c);

create table u (
  a int,
  b int,
  primary key (a, b)
);
alter table u drop column a;
alter table u add primary key (b);

create table k (
  a int primary key,
  b int
);
begin;
alter table k rename column a to x;
rollback;
alter table k drop column a;
alter table k add primary key (b);

create table w (
  a int,
  b int
);
create unique index w_a on w (a);
alter table w add primary key using index w_a;
alter table w rename column a to x;
alter table w drop column x;
alter table w add primary key (b);

create table pp (
  a int primary key,
  b int
)
  partition by range (a);
create table pc
  partition of pp
  for values from (1) to (2);
create table lp (like pc including indexes);
alter table lp drop column a;
alter table lp add primary key (b);
"), @"no diagnostics");
}

#[test]
fn like_including_indexes_constraint_names() {
    assert_snapshot!(check("
create table a (
  id int,
  x int,
  constraint uq unique (id),
  constraint ex exclude (x with =)
);
create table b (like a including indexes);
alter index b_id_key rename to b1;
alter index b_x_excl rename to b2;
"), @"no diagnostics");
}

#[test]
fn rename_builtin_table_column() {
    assert_snapshot!(check("
create index on information_schema.sql_features (feature_id);
alter table information_schema.sql_features rename column feature_id to x;
"), @"no diagnostics");
}

#[test]
fn conflicting_nullability() {
    assert_snapshot!(check("
create table n1 (a int primary key null);
create table n2 (a int null primary key);
create table n3 (a int null not null);
create table n4 (a int not null null);
create table n5 (a int generated always as identity null);
create table n6 (a int null generated always as identity);
create table n7 (
  a int null null,
  b int not null not null,
  c int primary key not null,
  d int not null unique
);
alter table n7 add column e int not null null;
"), @"
    error: conflicting `null`/`not null` declarations for column `n1.a`
      ╭▸ 
    2 │ create table n1 (a int primary key null);
      ╰╴                                   ━━━━
    error: conflicting `null`/`not null` declarations for column `n2.a`
      ╭▸ 
    3 │ create table n2 (a int null primary key);
      ╰╴                            ━━━━━━━━━━━
    error: conflicting `null`/`not null` declarations for column `n3.a`
      ╭▸ 
    4 │ create table n3 (a int null not null);
      ╰╴                            ━━━━━━━━
    error: conflicting `null`/`not null` declarations for column `n4.a`
      ╭▸ 
    5 │ create table n4 (a int not null null);
      ╰╴                                ━━━━
    error: conflicting `null`/`not null` declarations for column `n5.a`
      ╭▸ 
    6 │ create table n5 (a int generated always as identity null);
      ╰╴                                                    ━━━━
    error: conflicting `null`/`not null` declarations for column `n6.a`
      ╭▸ 
    7 │ create table n6 (a int null generated always as identity);
      ╰╴                            ━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: conflicting `null`/`not null` declarations for column `n7.e`
       ╭▸ 
    14 │ alter table n7 add column e int not null null;
       ╰╴                                         ━━━━
    ");
}

#[test]
fn nullability_transitions() {
    assert_snapshot!(check("
create table n (
  a int primary key not null,
  b int not null generated always as identity,
  c int generated always as identity not null
);
create table m (a int);
alter table m add column b int primary key not null;
"), @"no diagnostics");

    assert_snapshot!(check("
create table n1 (a int primary key not null null);
create table n2 (a int not null primary key null);
create table n3 (a int generated always as identity not null null);
create table n4 (a int not null generated always as identity null);
"), @"
    error: conflicting `null`/`not null` declarations for column `n1.a`
      ╭▸ 
    2 │ create table n1 (a int primary key not null null);
      ╰╴                                            ━━━━
    error: conflicting `null`/`not null` declarations for column `n2.a`
      ╭▸ 
    3 │ create table n2 (a int not null primary key null);
      ╰╴                                            ━━━━
    error: conflicting `null`/`not null` declarations for column `n3.a`
      ╭▸ 
    4 │ create table n3 (a int generated always as identity not null null);
      ╰╴                                                             ━━━━
    error: conflicting `null`/`not null` declarations for column `n4.a`
      ╭▸ 
    5 │ create table n4 (a int not null generated always as identity null);
      ╰╴                                                             ━━━━
    ");
}

#[test]
fn default_column_reference() {
    assert_snapshot!(check("
create table t (
  a int,
  b int default a,
  c int default t.a,
  d int default (t).a,
  e int default t
);
alter table t add column f int default b + 1;
alter table t alter column a set default c;
create view v as
  select a from t;
alter view v alter column a set default a;
create function f(x int, y int default x) returns int
  language sql
  as 'select 1';
create domain dm as int default 1;
create table ok (
  a int default 1,
  b timestamptz default now(),
  c text default current_user
);
create table pt (a int) partition by range (a);
create table pt_1
  partition of pt
  for values from (a) to (10);
"), @"
    error: column references are not allowed in `default` expressions
      ╭▸ 
    4 │   b int default a,
      ╰╴                ━
    error: column references are not allowed in `default` expressions
      ╭▸ 
    5 │   c int default t.a,
      ╰╴                ━━━
    error: column references are not allowed in `default` expressions
      ╭▸ 
    6 │   d int default (t).a,
      ╰╴                ━━━━━
    error: column references are not allowed in `default` expressions
      ╭▸ 
    7 │   e int default t
      ╰╴                ━
    error: column references are not allowed in `default` expressions
      ╭▸ 
    9 │ alter table t add column f int default b + 1;
      ╰╴                                       ━
    error: cannot find column `c`
       ╭▸ 
    10 │ alter table t alter column a set default c;
       ╰╴                                         ━
    error: cannot find column `a`
       ╭▸ 
    13 │ alter view v alter column a set default a;
       ╰╴                                        ━
    error: cannot find column `x`
       ╭▸ 
    14 │ create function f(x int, y int default x) returns int
       ╰╴                                       ━
    error: cannot find column `a`
       ╭▸ 
    26 │   for values from (a) to (10);
       ╰╴                   ━
    ");
}

#[test]
fn generated_column_reference() {
    assert_snapshot!(check("
create table g1 (
  a int,
  b int generated always as (a + 1) stored,
  c int generated always as (b + 1) stored
);
create table g2 (
  a int,
  c int generated always as (b + 1) stored,
  b int generated always as (a + 1) stored
);
create table g3 (a int generated always as (a + 1) stored);
create table g4 (
  a int,
  b int generated always as (a + 1) virtual,
  c int generated always as (g4.b + 1) stored
);
create table g5 (
  a int,
  b int generated always as (a + 1) stored,
  c int generated always as (a + 2) stored
);
alter table g5 add column d int generated always as (b * 2) stored;
alter table g5 alter column c set expression as(b + 2);
create table g6 (
  a int,
  b int generated always as identity,
  c int generated always as (a + b) stored,
  d int default 1,
  e int generated always as (d + 1) stored
);
"), @"
    error: cannot use generated column `b` in a generation expression
      ╭▸ 
    5 │   c int generated always as (b + 1) stored
      ╰╴                             ━
    error: cannot use generated column `b` in a generation expression
      ╭▸ 
    9 │   c int generated always as (b + 1) stored,
      ╰╴                             ━
    error: cannot use generated column `a` in a generation expression
       ╭▸ 
    12 │ create table g3 (a int generated always as (a + 1) stored);
       ╰╴                                            ━
    error: cannot use generated column `b` in a generation expression
       ╭▸ 
    16 │   c int generated always as (g4.b + 1) stored
       ╰╴                                ━
    error: cannot use generated column `b` in a generation expression
       ╭▸ 
    23 │ alter table g5 add column d int generated always as (b * 2) stored;
       ╰╴                                                     ━
    error: cannot use generated column `b` in a generation expression
       ╭▸ 
    24 │ alter table g5 alter column c set expression as(b + 2);
       ╰╴                                                ━
    ");
}

#[test]
fn foreign_key_without_matching_unique_constraint() {
    assert_snapshot!(check("
create table p (
  id int primary key,
  u int unique,
  x int,
  y int,
  z int,
  w int
);
create unique index on p (y, z);
create unique index on p (w) where w > 0;
create table c1 (pid int references p (x));
create table c2 (
  pid int,
  u int,
  foreign key (pid, u) references p (id, u)
);

create table t (a int);
create table c3 (a int references t);
create table c4 (
  a int,
  foreign key (a) references t
);

create table ok1 (pid int references p);
create table ok2 (pid int references p (id));
create table ok3 (pid int references p (u));
create table ok4 (
  a int,
  b int,
  foreign key (a, b) references p (z, y)
);

create table c5 (a int references p (w));

create table s (
  id int,
  parent int references s (id),
  primary key (id)
);

create table s2 (
  parent int references s2,
  id int primary key
);

create table q (id int);
alter table q
  add primary key (id),
  add constraint q_fk foreign key (id) references q;

create table r (
  id int primary key,
  u int
);
alter table r add constraint r_fk foreign key (u) references r (u);
alter table r add unique (u);
alter table r add constraint r_fk2 foreign key (u) references r (u);

create table inc (
  a int,
  b int,
  unique (a) include (b)
);
create table c6 (b int references inc (b));
create table ok5 (a int references inc (a));

create table d (id int primary key);
alter table d drop constraint d_pkey;
create table c7 (id int references d);

create table e (
  a int,
  b int,
  primary key (a, b)
);
create table c8 (a int references e (a));
create table ok6 (
  x int,
  y int,
  foreign key (x, y) references e (b, a)
);
"), @"
    error: referenced table `p` has no unique constraint matching the given keys
       ╭▸ 
    12 │ create table c1 (pid int references p (x));
       ╰╴                                       ━
    error: referenced table `p` has no unique constraint matching the given keys
       ╭▸ 
    16 │   foreign key (pid, u) references p (id, u)
       ╰╴                                    ━━━━━━━
    error: referenced table `t` has no primary key
       ╭▸ 
    20 │ create table c3 (a int references t);
       ╰╴                                  ━
    error: referenced table `t` has no primary key
       ╭▸ 
    23 │   foreign key (a) references t
       ╰╴                             ━
    error: referenced table `p` has no unique constraint matching the given keys
       ╭▸ 
    35 │ create table c5 (a int references p (w));
       ╰╴                                     ━
    error: referenced table `r` has no unique constraint matching the given keys
       ╭▸ 
    57 │ alter table r add constraint r_fk foreign key (u) references r (u);
       ╰╴                                                               ━━━
    error: referenced table `inc` has no unique constraint matching the given keys
       ╭▸ 
    66 │ create table c6 (b int references inc (b));
       ╰╴                                       ━
    error: referenced table `d` has no primary key
       ╭▸ 
    71 │ create table c7 (id int references d);
       ╰╴                                   ━
    error: referenced table `e` has no unique constraint matching the given keys
       ╭▸ 
    78 │ create table c8 (a int references e (a));
       ╰╴                                     ━
    ");
}

#[test]
fn foreign_key_deferrable_key() {
    assert_snapshot!(check("
create table p (
  id int primary key deferrable,
  u int unique deferrable initially deferred,
  v int unique not deferrable,
  w int,
  x int,
  unique (w) deferrable
);
create unique index p_w on p (w);
create table c1 (pid int references p);
create table c2 (u int references p (u));
create table c3 (w int references p (w));
create table ok1 (v int references p (v));
create table p2 (
  id int,
  primary key (id) initially deferred
);
create table c4 (
  id int,
  foreign key (id) references p2
);
create table pa (id int primary key) partition by range (id);
create table pa1 (id int not null);
alter table pa attach partition pa1 for values from (0) to (10);
create table ok2 (id int references pa1 (id));
create table pe (a int);
create unique index on pe ((a));
create table ok3 (a int references pe (a));
"), @"
    error: cannot use a deferrable primary key for referenced table `p`
       ╭▸ 
    11 │ create table c1 (pid int references p);
       ╰╴                                    ━
    error: cannot use a deferrable unique constraint for referenced table `p`
       ╭▸ 
    12 │ create table c2 (u int references p (u));
       ╰╴                                     ━
    error: cannot use a deferrable primary key for referenced table `p2`
       ╭▸ 
    21 │   foreign key (id) references p2
       ╰╴                              ━━
    ");
}

#[test]
fn foreign_key_type_mismatch() {
    assert_snapshot!(check("
create domain dom as text;
create table p (
  i int unique,
  b bigint unique,
  n numeric unique,
  t text unique,
  d date unique,
  ts timestamp unique,
  u uuid unique,
  c char(3) unique
);
create table ok (
  a bigint references p (i),
  b int references p (b),
  g int references p (n),
  h varchar references p (t),
  m timestamp references p (d),
  o date references p (ts),
  r text references p (c),
  s dom references p (t)
);
create table bad (
  e numeric references p (i),
  f float8 references p (i),
  f4 float4 references p (n),
  k int references p (t),
  l text references p (i),
  q text references p (u)
);
create table p2 (
  a int,
  b text,
  primary key (a, b)
);
create table c2 (
  x bigint,
  y int,
  foreign key (x, y) references p2
);
create table pk2 (
  a int,
  b int,
  c int,
  primary key (a, b, c)
);
create table fk2 (
  a text,
  b int,
  c bool,
  foreign key (a, b, c) references pk2
);
"), @"
    error: mismatched types in foreign key constraint `bad_e_fkey`
       ╭▸ 
    24 │   e numeric references p (i),
       │             ━━━━━━━━━━━━━━━━
       │
       ╰ note: column `e` has type `numeric` but referenced column `i` has type `int4`
    error: mismatched types in foreign key constraint `bad_f_fkey`
       ╭▸ 
    25 │   f float8 references p (i),
       │            ━━━━━━━━━━━━━━━━
       │
       ╰ note: column `f` has type `float8` but referenced column `i` has type `int4`
    error: mismatched types in foreign key constraint `bad_f4_fkey`
       ╭▸ 
    26 │   f4 float4 references p (n),
       │             ━━━━━━━━━━━━━━━━
       │
       ╰ note: column `f4` has type `float4` but referenced column `n` has type `numeric`
    error: mismatched types in foreign key constraint `bad_k_fkey`
       ╭▸ 
    27 │   k int references p (t),
       │         ━━━━━━━━━━━━━━━━
       │
       ╰ note: column `k` has type `int4` but referenced column `t` has type `text`
    error: mismatched types in foreign key constraint `bad_l_fkey`
       ╭▸ 
    28 │   l text references p (i),
       │          ━━━━━━━━━━━━━━━━
       │
       ╰ note: column `l` has type `text` but referenced column `i` has type `int4`
    error: mismatched types in foreign key constraint `bad_q_fkey`
       ╭▸ 
    29 │   q text references p (u)
       │          ━━━━━━━━━━━━━━━━
       │
       ╰ note: column `q` has type `text` but referenced column `u` has type `uuid`
    error: mismatched types in foreign key constraint `c2_x_y_fkey`
       ╭▸ 
    39 │   foreign key (x, y) references p2
       │   ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ note: column `y` has type `int4` but referenced column `b` has type `text`
    error: mismatched types in foreign key constraint `fk2_a_b_c_fkey`
       ╭▸ 
    51 │   foreign key (a, b, c) references pk2
       │   ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
       │
       ├ note: column `a` has type `text` but referenced column `a` has type `int4`
       ╰ note: column `c` has type `bool` but referenced column `c` has type `int4`
    ");
}

#[test]
fn foreign_key_type_mismatch_default_class() {
    assert_snapshot!(check("
create type e1 as enum (
  'a'
);
create type e2 as enum (
  'a'
);
create table p (
  v varchar unique,
  ai int[] unique,
  en e1 unique,
  r int4range unique,
  ip inet unique,
  nm name unique
);
create table ok (
  a text references p (v),
  b varchar references p (v),
  c int[] references p (ai),
  d e1 references p (en),
  e int4range references p (r),
  f cidr references p (ip),
  g text references p (nm),
  h varchar references p (nm)
);
create table bad (
  a int references p (v),
  b int8[] references p (ai),
  c text[] references p (ai),
  d e2 references p (en),
  e int8range references p (r)
);
"), @"
    error: mismatched types in foreign key constraint `bad_a_fkey`
       ╭▸ 
    27 │   a int references p (v),
       │         ━━━━━━━━━━━━━━━━
       │
       ╰ note: column `a` has type `int4` but referenced column `v` has type `varchar`
    error: mismatched types in foreign key constraint `bad_b_fkey`
       ╭▸ 
    28 │   b int8[] references p (ai),
       │            ━━━━━━━━━━━━━━━━━
       │
       ╰ note: column `b` has type `int8[]` but referenced column `ai` has type `int4[]`
    error: mismatched types in foreign key constraint `bad_c_fkey`
       ╭▸ 
    29 │   c text[] references p (ai),
       │            ━━━━━━━━━━━━━━━━━
       │
       ╰ note: column `c` has type `text[]` but referenced column `ai` has type `int4[]`
    error: mismatched types in foreign key constraint `bad_d_fkey`
       ╭▸ 
    30 │   d e2 references p (en),
       │        ━━━━━━━━━━━━━━━━━
       │
       ╰ note: column `d` has type `e2` but referenced column `en` has type `e1`
    error: mismatched types in foreign key constraint `bad_e_fkey`
       ╭▸ 
    31 │   e int8range references p (r)
       │               ━━━━━━━━━━━━━━━━
       │
       ╰ note: column `e` has type `int8range` but referenced column `r` has type `int4range`
    ");
}

#[test]
fn foreign_key_type_mismatch_after_alter() {
    assert_snapshot!(check("
create table p1 (
  id int primary key,
  n int
);
create table c1 (
  pid int references p1,
  other int
);
alter table c1 alter pid type text using pid::text;
create table p2 (id int primary key);
create table c2 (pid int references p2);
alter table c2 alter pid type bigint;
alter table p2 alter id type bigint;
create table p3 (id int primary key);
create table c3 (pid int references p3 (id));
alter table p3 alter id type text using id::text;
alter table c1 alter other type text;
alter table p1 alter n type text;
create table r4 (a int primary key);
create table p4 (a int);
create table c4 (foreign key (a) references r4) inherits (p4);
alter table p4 alter column a type text;
create table p5 (a int);
create table c5 (a int primary key) inherits (p5);
create table x5 (a int references c5);
alter table p5 alter column a type text;
create table r6 (a int primary key);
create table p6 (k int, a int references r6) partition by range (k);
create table c6 partition of p6 for values from (1) to (10);
alter table p6 alter column a type text;
"), @"
    error: mismatched types in foreign key constraint `c1_pid_fkey`
       ╭▸ 
    10 │ alter table c1 alter pid type text using pid::text;
       │                ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ note: column `pid` has type `text` but referenced column `id` has type `int4`
    error: mismatched types in foreign key constraint `c3_pid_fkey`
       ╭▸ 
    17 │ alter table p3 alter id type text using id::text;
       │                ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ note: column `pid` has type `int4` but referenced column `id` has type `text`
    error: mismatched types in foreign key constraint `c4_a_fkey`
       ╭▸ 
    23 │ alter table p4 alter column a type text;
       │                ━━━━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ note: column `a` has type `text` but referenced column `a` has type `int4`
    error: mismatched types in foreign key constraint `x5_a_fkey`
       ╭▸ 
    27 │ alter table p5 alter column a type text;
       │                ━━━━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ note: column `a` has type `int4` but referenced column `a` has type `text`
    error: mismatched types in foreign key constraint `p6_a_fkey`
       ╭▸ 
    31 │ alter table p6 alter column a type text;
       │                ━━━━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ note: column `a` has type `text` but referenced column `a` has type `int4`
    ");
}

#[test]
fn check_constraint_name_with_field_selection() {
    assert_snapshot!(check("
create type attbl as (
  a int,
  b int
);
create table atref (b attbl check ((b).a is not null));
alter table atref drop constraint atref_b_check;
create table two (
  b attbl,
  c attbl,
  check ((b).a = (c).a),
  check ((b).a = (b).b)
);
alter table two drop constraint two_check;
alter table two drop constraint two_b_check;
alter table two drop constraint two_c_check;
"), @"
    error: cannot find constraint `two_c_check`
       ╭▸ 
    16 │ alter table two drop constraint two_c_check;
       ╰╴                                ━━━━━━━━━━━
    ");
}

#[test]
fn not_null_constraint_name_collision() {
    assert_snapshot!(check("
create table t (
  col integer not null,
  constraint t_col_not_null check (col is not null)
);
alter table t drop constraint t_col_not_null1;
create table u (
  a int primary key,
  b int,
  constraint u_a_not_null check (a > 0),
  constraint u_pkey check (b > 0)
);
alter index u_pkey1 rename to renamed;
create table v (
  a int references u,
  b int constraint v_a_fkey unique
);
alter table v drop constraint v_a_fkey1;
create table w (
  a int check (a > 0),
  constraint w_a_check check (a > 1)
);
create table x (
  a int not null,
  b int constraint x_a_not_null not null
);
create table y (
  a int not null,
  b int constraint y_a_not_null unique
);
"), @"
    error: constraint `w_a_check` on `w` already exists
       ╭▸ 
    21 │   constraint w_a_check check (a > 1)
       ╰╴             ━━━━━━━━━
    error: constraint `x_a_not_null` on `x` already exists
       ╭▸ 
    25 │   b int constraint x_a_not_null not null
       ╰╴                   ━━━━━━━━━━━━
    error: constraint `y_a_not_null` on `y` already exists
       ╭▸ 
    29 │   b int constraint y_a_not_null unique
       ╰╴                   ━━━━━━━━━━━━
    ");
}

#[test]
fn add_constraint_using_index_in_table_schema() {
    assert_snapshot!(check("
create schema s;
create table s.t (a int);
create unique index i on s.t (a);
alter table s.t add primary key using index i;
"), @"no diagnostics");
}

#[test]
fn add_constraint_using_index_renames_index() {
    assert_snapshot!(check("
create table t (a int);
create unique index i on t (a);
alter table t add constraint c unique using index i;
alter index c rename to d;
alter table t drop constraint d;

create table u (a int);
create unique index i on u (a);
alter table u add constraint pk primary key using index i;
create index i on u (a);
"), @"no diagnostics");
}

#[test]
fn exclusion_constraint_expression_names() {
    assert_snapshot!(check("
create table circles (
  c1 circle,
  c2 box,
  exclude using gist (c1 with &&, (c2::circle) with &&)
);
insert into circles values (null, null)
  on conflict on constraint circles_c1_c2_excl do nothing;
reindex index circles_c1_c2_excl;

create table t (
  r int4range,
  exclude using gist (coalesce(r, 'empty'::int4range) with &&)
);
alter table t drop constraint t_coalesce_excl;

create table u (
  r int4range,
  exclude using gist ((case when isempty(r) then r else r end) with &&)
);
alter table u drop constraint u_r_excl;
"), @"no diagnostics");
}

#[test]
fn create_table_merges_identical_index_constraints() {
    assert_snapshot!(check("
create table t1 (
  a int,
  constraint c1 unique (a),
  constraint c1 unique (a)
);

create table t2 (
  a int,
  constraint c2 unique (a),
  constraint c2 primary key (a)
);

create table t3 (
  a int,
  constraint c3 primary key (a),
  constraint c3 unique (a)
);

create table t4 (
  a int constraint c4 unique,
  constraint c4 unique (a)
);
"), @"no diagnostics");
}

#[test]
fn create_table_index_constraints_with_different_deferral_not_merged() {
    assert_snapshot!(check("
create table t (
  a int,
  constraint c unique (a),
  constraint c unique (a) deferrable
);
"), @"
    error: constraint `c` on `t` already exists
      ╭▸ 
    5 │   constraint c unique (a) deferrable
      ╰╴             ━
    ");
}

#[test]
fn drop_merged_index_constraint() {
    assert_snapshot!(check("
create table t (
  a int unique,
  unique (a)
);
alter table t drop constraint t_a_key1;
alter table t drop constraint t_a_key;
"), @"
    error: cannot find constraint `t_a_key1`
      ╭▸ 
    6 │ alter table t drop constraint t_a_key1;
      ╰╴                              ━━━━━━━━
    ");
}

#[test]
fn unnamed_kept_constraint_takes_merged_name() {
    assert_snapshot!(check("
create table t (
  a int unique,
  constraint c unique (a)
);
alter table t drop constraint c;
"), @"no diagnostics");
}

#[test]
fn foreign_key_between_composites() {
    assert_snapshot!(check("
create type c as (
  x int
);
create type c2 as (
  x int
);
create table t (a c primary key);
create table u (a c2 references t);
"), @"no diagnostics");
}

#[test]
fn foreign_key_nondeterministic_collation() {
    assert_snapshot!(check("
create collation c1 (
  provider = icu,
  locale = 'und',
  deterministic = false
);
create collation c2 from c1;
create table t (a text collate c1 primary key);
create table u (b text references t);
create table v (b text collate c2 references t);

create table w (b text collate c1 references t);
create collation c3 (
  provider = icu,
  locale = 'und'
);
create table x (a text collate c3 primary key);
create table y (b text references x);
"), @"
    error: mismatched collations in foreign key constraint `u_b_fkey`
      ╭▸ 
    9 │ create table u (b text references t);
      │                        ━━━━━━━━━━━━
      │
      ╰ note: column `b` uses collation `default` but referenced column `a` uses collation `c1`, and nondeterministic collations must match
    error: mismatched collations in foreign key constraint `v_b_fkey`
       ╭▸ 
    10 │ create table v (b text collate c2 references t);
       │                                   ━━━━━━━━━━━━
       │
       ╰ note: column `b` uses collation `c2` but referenced column `a` uses collation `c1`, and nondeterministic collations must match
    ");
}

#[test]
fn foreign_key_index_operator_class() {
    assert_snapshot!(check("
create function flt(int4[], int4[]) returns bool
  language internal
  immutable
  strict
  as 'array_lt';
create function fle(int4[], int4[]) returns bool
  language internal
  immutable
  strict
  as 'array_le';
create function feq(int4[], int4[]) returns bool
  language internal
  immutable
  strict
  as 'array_eq';
create function fge(int4[], int4[]) returns bool
  language internal
  immutable
  strict
  as 'array_ge';
create function fgt(int4[], int4[]) returns bool
  language internal
  immutable
  strict
  as 'array_gt';
create function fcmp(int4[], int4[]) returns int
  language internal
  immutable
  strict
  as 'btarraycmp';
create operator <<< (
  leftarg = int4[],
  rightarg = int4[],
  function = flt
);
create operator <<= (
  leftarg = int4[],
  rightarg = int4[],
  function = fle
);
create operator === (
  leftarg = int4[],
  rightarg = int4[],
  function = feq
);
create operator >>= (
  leftarg = int4[],
  rightarg = int4[],
  function = fge
);
create operator >>> (
  leftarg = int4[],
  rightarg = int4[],
  function = fgt
);
create operator class o
  for type int4[]
  using btree as
    operator 1 <<<,
    operator 2 <<=,
    operator 3 ===,
    operator 4 >>=,
    operator 5 >>>,
    function 1 fcmp(int4[], int4[]);
create table t (k int4[]);
create unique index on t (k o);
create table u (a int2[] references t (k));
alter table t rename k to k2;
create table u2 (a int2[] references t (k2));
create table p (k int4[]) partition by list (k o);
create unique index on p (k o);
create table p1
  partition of p default;
create table u3 (a int2[] references p1 (k));
create table l (like t including indexes);
create table u4 (a int2[] references l (k2));

create table v (k int4[] unique);
create table w (a int2[] references v (k));
"), @"
    error: mismatched types in foreign key constraint `w_a_fkey`
       ╭▸ 
    80 │ create table w (a int2[] references v (k));
       │                          ━━━━━━━━━━━━━━━━
       │
       ╰ note: column `a` has type `int2[]` but referenced column `k` has type `int4[]`
    ");
}

#[test]
fn without_overlaps_scalar_column() {
    assert_snapshot!(check("
create table t (
  a int4range,
  b int,
  primary key (b, a without overlaps)
);
create table u (
  a int4range,
  b int,
  unique (b, a without overlaps)
);

create table v (
  a int4range,
  b int4range,
  primary key (b, a without overlaps)
);
create extension btree_gist;
create table w (
  a int4range,
  b int,
  primary key (b, a without overlaps)
);
"), @"
    error: type `int4` has no default operator class for access method `gist`
      ╭▸ 
    5 │   primary key (b, a without overlaps)
      │   ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: specify an operator class
    error: type `int4` has no default operator class for access method `gist`
       ╭▸ 
    10 │   unique (b, a without overlaps)
       │   ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ help: specify an operator class
    ");
}

#[test]
fn generated_check_name_conflict() {
    assert_snapshot!(check("
create table t (
  a int,
  constraint t_a_check unique (a),
  check (a > 0)
);
create table u (
  a int,
  check (a > 0),
  constraint u_a_check unique (a)
);
create table v (
  a int not null,
  constraint v_a_not_null unique (a)
);
create table w (
  a int,
  constraint w_a_check check (a > 0),
  constraint w_a_check unique (a)
);

create table x (
  a int,
  constraint x_a_not_null unique (a),
  b int not null
);
create table y (
  a int,
  constraint y_a_check check (a > 1),
  check (a > 0)
);
"), @"
    error: constraint `t_a_check` on `t` already exists
      ╭▸ 
    4 │   constraint t_a_check unique (a),
      ╰╴             ━━━━━━━━━
    error: constraint `u_a_check` on `u` already exists
       ╭▸ 
    10 │   constraint u_a_check unique (a)
       ╰╴             ━━━━━━━━━
    error: constraint `v_a_not_null` on `v` already exists
       ╭▸ 
    14 │   constraint v_a_not_null unique (a)
       ╰╴             ━━━━━━━━━━━━
    error: constraint `w_a_check` on `w` already exists
       ╭▸ 
    19 │   constraint w_a_check unique (a)
       ╰╴             ━━━━━━━━━
    ");
}

#[test]
fn like_copies_whole_row_check() {
    assert_snapshot!(check("
create table t (
  a int,
  check (t is not null)
);
create table u (like t including constraints);
create table v (like t including all);

create table w (like t);
create table x (like t including all excluding constraints);
create table y (
  a int,
  check (y.a > 0)
);
create table z (like y including constraints);

create table p (
  a int,
  check ((p).a > 0)
);
create table q (like p including constraints);
"), @"
    error: cannot copy constraint `t_check` because it references the whole row of `t`
      ╭▸ 
    6 │ create table u (like t including constraints);
      ╰╴                ━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cannot copy constraint `t_check` because it references the whole row of `t`
      ╭▸ 
    7 │ create table v (like t including all);
      ╰╴                ━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn using_index_in_create_table() {
    assert_snapshot!(check("
create table t (a int, constraint u unique using index i);
create table t2 (a int, primary key using index i);
"), @"
    error: cannot use an existing index in `create table`
      ╭▸ 
    2 │ create table t (a int, constraint u unique using index i);
      │                                            ━━━━━━━━━━━━━
      │
      ╰ help: add the constraint with `alter table` after creating the table
    error: cannot use an existing index in `create table`
      ╭▸ 
    3 │ create table t2 (a int, primary key using index i);
      │                                     ━━━━━━━━━━━━━
      │
      ╰ help: add the constraint with `alter table` after creating the table
    ");
}

#[test]
fn foreign_key_column_count_mismatch() {
    assert_snapshot!(check("
create table p (a int, b int, primary key (a, b));
create table q (a int primary key);

create table t1 (a int, foreign key (a) references p (a, b));
create table t2 (a int, foreign key (a) references p);
create table t3 (a int, b int, foreign key (a, b) references q);
create table t4 (a int, b int, foreign key (a, b) references p);
"), @"
    error: foreign key has 1 referencing column but 2 referenced columns
      ╭▸ 
    5 │ create table t1 (a int, foreign key (a) references p (a, b));
      ╰╴                                                     ━━━━━━
    error: foreign key has 1 referencing column but 2 referenced columns
      ╭▸ 
    6 │ create table t2 (a int, foreign key (a) references p);
      ╰╴                                                   ━
    error: foreign key has 2 referencing columns but 1 referenced column
      ╭▸ 
    7 │ create table t3 (a int, b int, foreign key (a, b) references q);
      ╰╴                                                             ━
    ");
}

#[test]
fn duplicate_key_columns() {
    assert_snapshot!(check("
create table t (a int, primary key (a, a));
create table u (a int, unique (a, A));

create table v (a int, b int, unique (a) include (b, b));
alter table v add primary key (b, b);
"), @"
    error: column `a` appears more than once in primary key
      ╭▸ 
    2 │ create table t (a int, primary key (a, a));
      ╰╴                                       ━
    error: column `a` appears more than once in unique constraint
      ╭▸ 
    3 │ create table u (a int, unique (a, A));
      ╰╴                                  ━
    error: column `b` appears more than once in primary key
      ╭▸ 
    6 │ alter table v add primary key (b, b);
      ╰╴                                  ━
    ");
}

#[test]
fn set_action_column_not_in_key() {
    assert_snapshot!(check("
create table p (a int primary key);

create table t1 (a int, b int, foreign key (a) references p on delete set null (b));
create table t2 (a int references p on delete set default (a), b int);
create table t3 (a int, b int references p on delete set null (a));
create table t4 (a int, b int, foreign key (a) references p on delete set null (a));
"), @"
    error: column `b` is not part of the foreign key
      ╭▸ 
    4 │ create table t1 (a int, b int, foreign key (a) references p on delete set null (b));
      │                                                                                 ━
      │
      ╰ help: only columns of the foreign key can be set by a referential action
    error: column `a` is not part of the foreign key
      ╭▸ 
    6 │ create table t3 (a int, b int references p on delete set null (a));
      │                                                                ━
      │
      ╰ help: only columns of the foreign key can be set by a referential action
    ");
}

#[test]
fn generated_column_foreign_key_action() {
    assert_snapshot!(check("
create table p (a int primary key);

create table t1 (x int, a int generated always as (x) stored references p on delete set null);
create table t2 (x int, a int generated always as (x) stored, foreign key (a) references p on update cascade);
create table t3 (x int, a int generated always as (x) stored);
alter table t3 add foreign key (a) references p on delete set default;

create table t4 (x int, a int generated always as (x) stored, foreign key (a) references p on delete cascade on update restrict);
"), @"
    error: referential action cannot change generated column `a`
      ╭▸ 
    4 │ create table t1 (x int, a int generated always as (x) stored references p on delete set null);
      ╰╴                                                                          ━━━━━━━━━━━━━━━━━━
    error: referential action cannot change generated column `a`
      ╭▸ 
    5 │ create table t2 (x int, a int generated always as (x) stored, foreign key (a) references p on update cascade);
      ╰╴                                                                                           ━━━━━━━━━━━━━━━━━
    error: referential action cannot change generated column `a`
      ╭▸ 
    7 │ alter table t3 add foreign key (a) references p on delete set default;
      ╰╴                                                ━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn without_overlaps_single_column() {
    assert_snapshot!(check("
create table t1 (valid_at daterange, primary key (valid_at without overlaps));
create table t2 (valid_at daterange, unique (valid_at without overlaps));

create table t3 (id int4range, valid_at daterange, primary key (id, valid_at without overlaps));
"), @"
    error: `without overlaps` requires at least one other key column
      ╭▸ 
    2 │ create table t1 (valid_at daterange, primary key (valid_at without overlaps));
      ╰╴                                                           ━━━━━━━━━━━━━━━━
    error: `without overlaps` requires at least one other key column
      ╭▸ 
    3 │ create table t2 (valid_at daterange, unique (valid_at without overlaps));
      ╰╴                                                      ━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn period_foreign_key_action() {
    assert_snapshot!(check("
create table p (id int4range, valid_at daterange, primary key (id, valid_at without overlaps));

create table c1 (id int4range, valid_at daterange,
  foreign key (id, period valid_at) references p (id, period valid_at) on delete cascade);
create table c2 (id int4range, valid_at daterange,
  foreign key (id, period valid_at) references p (id, period valid_at) on update restrict on delete set null);

create table c3 (id int4range, valid_at daterange,
  foreign key (id, period valid_at) references p (id, period valid_at) on update no action);
"), @"
    error: foreign keys using `period` only support `no action`
      ╭▸ 
    5 │   foreign key (id, period valid_at) references p (id, period valid_at) on delete cascade);
      ╰╴                                                                       ━━━━━━━━━━━━━━━━━
    error: foreign keys using `period` only support `no action`
      ╭▸ 
    7 │   foreign key (id, period valid_at) references p (id, period valid_at) on update restrict on delete set null);
      ╰╴                                                                       ━━━━━━━━━━━━━━━━━━
    error: foreign keys using `period` only support `no action`
      ╭▸ 
    7 │   foreign key (id, period valid_at) references p (id, period valid_at) on update restrict on delete set null);
      ╰╴                                                                                          ━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn conflicting_not_null_names() {
    assert_snapshot!(check("
create table t (a int constraint c1 not null constraint c2 not null);
create table u (a int not null, constraint c3 not null a, constraint c4 not null a);

create table v (a int constraint c5 not null, constraint c5 not null a);
create table w (a int not null, b int, constraint c6 not null a, constraint c7 not null b);
"), @"
    error: column `a` has not-null constraints named both `c1` and `c2`
      ╭▸ 
    2 │ create table t (a int constraint c1 not null constraint c2 not null);
      ╰╴                                                        ━━
    error: column `a` has not-null constraints named both `c3` and `c4`
      ╭▸ 
    3 │ create table u (a int not null, constraint c3 not null a, constraint c4 not null a);
      ╰╴                                                                     ━━
    ");
}

#[test]
fn system_column_in_check_constraint() {
    assert_snapshot!(check("
create table t (a int, check (ctid is not null));
alter table t add check (xmin is not null);

create table u (a int, check (tableoid > 0));
"), @"
    error: cannot use system column `ctid` in a check constraint
      ╭▸ 
    2 │ create table t (a int, check (ctid is not null));
      ╰╴                              ━━━━
    error: cannot use system column `xmin` in a check constraint
      ╭▸ 
    3 │ alter table t add check (xmin is not null);
      ╰╴                         ━━━━
    ");
}

#[test]
fn validate_unsupported_constraint() {
    assert_snapshot!(check("
create table t (a int);
alter table t add constraint c unique (a);
alter table t validate constraint c;

alter table t add constraint k check (a > 0) not valid;
alter table t validate constraint k;
"), @"
    error: cannot validate constraint `c`
      ╭▸ 
    4 │ alter table t validate constraint c;
      │                                   ━
      │
      ╰ help: only foreign key, check, and not-null constraints can be validated
    ");
}

#[test]
fn foreign_key_persistence() {
    assert_snapshot!(check("
create temp table p (a int primary key);
create table t (a int references p);

create unlogged table p2 (a int primary key);
create table t2 (a int references p2);

create table p3 (a int primary key);
create temp table c3 (a int references p3);

create temp table p4 (a int primary key);
create unlogged table c4 (a int references p4);

create unlogged table c5 (a int references p3);
create temp table c6 (a int references p);
"), @"
    error: constraints on permanent tables may reference only permanent tables
      ╭▸ 
    3 │ create table t (a int references p);
      ╰╴                                 ━
    error: constraints on permanent tables may reference only permanent tables
      ╭▸ 
    6 │ create table t2 (a int references p2);
      ╰╴                                  ━━
    error: constraints on temporary tables may reference only temporary tables
      ╭▸ 
    9 │ create temp table c3 (a int references p3);
      ╰╴                                       ━━
    error: constraints on unlogged tables may reference only permanent or unlogged tables
       ╭▸ 
    12 │ create unlogged table c4 (a int references p4);
       ╰╴                                           ━━
    ");
}

#[test]
fn alter_constraint_kind() {
    assert_snapshot!(check("
create table p (a int primary key);
create table t (a int references p, constraint c check (a > 0));
alter table t alter constraint c deferrable;

alter table t alter constraint t_a_fkey deferrable initially deferred;
alter table t alter constraint c not enforced;
"), @"
    error: constraint `c` is not a foreign key constraint
      ╭▸ 
    4 │ alter table t alter constraint c deferrable;
      ╰╴                               ━
    ");
}

#[test]
fn set_constraints_not_deferrable() {
    assert_snapshot!(check("
create table p (a int primary key);
create table t (a int references p deferrable, b int, constraint c unique (b), constraint d unique (a) deferrable, constraint k check (b > 0));
begin;
set constraints c deferred;
set constraints k immediate;

set constraints d, t_a_fkey deferred;
"), @"
    error: constraint `c` is not deferrable
      ╭▸ 
    5 │ set constraints c deferred;
      ╰╴                ━
    error: constraint `k` is not deferrable
      ╭▸ 
    6 │ set constraints k immediate;
      ╰╴                ━
    ");
}

#[test]
fn incompatible_not_valid_not_null() {
    assert_snapshot!(check("
create table t (a int);
alter table t add constraint n1 not null a not valid;
alter table t add constraint n2 not null a;

create table u (a int);
alter table u add constraint m1 not null a not valid;
alter table u validate constraint m1;
alter table u alter column a set not null;
"), @"
    error: constraint `n1` conflicts with the `not valid` constraint of the same name
      ╭▸ 
    4 │ alter table t add constraint n2 not null a;
      │                   ━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: validate the existing constraint with `alter table ... validate constraint` first
    ");
}

#[test]
fn validate_not_enforced_constraint() {
    assert_snapshot!(check("
create table t (a int, constraint c check (a > 0) not enforced);
alter table t validate constraint c;

alter table t alter constraint c enforced;
alter table t validate constraint c;
"), @"
    error: cannot validate `not enforced` constraint `c`
      ╭▸ 
    3 │ alter table t validate constraint c;
      ╰╴                                  ━
    ");
}

#[test]
fn exclusion_operator_not_commutative() {
    assert_snapshot!(check("
create table t (a int, exclude using btree (a with <));

create table u (a int, exclude using btree (a with =));
create table v (r int4range, exclude using gist (r with &&));
"), @"
    error: exclusion operator `<` is not commutative
      ╭▸ 
    2 │ create table t (a int, exclude using btree (a with <));
      │                                                    ━
      │
      ╰ help: exclusion constraints require commutative operators
    ");
}

#[test]
fn exclusion_operator_commutator_in_other_schema() {
    assert_snapshot!(check("
create schema other;
create function e(int, int) returns bool
  language sql
  as 'select true';

create operator === (
  function = e,
  leftarg = int,
  rightarg = int,
  commutator = operator(public.===)
);
create operator ==== (
  function = e,
  leftarg = int,
  rightarg = int,
  commutator = operator(other.====)
);

create table t (
  a int,
  exclude (a with ===),
  exclude (a with ====)
);
"), @"
    error: exclusion operator `====` is not commutative
       ╭▸ 
    23 │   exclude (a with ====)
       │                   ━━━━
       │
       ╰ help: exclusion constraints require commutative operators
    ");
}

#[test]
fn without_overlaps_not_range() {
    assert_snapshot!(check("
create extension btree_gist;
create table t (id int, valid_at int, primary key (id, valid_at without overlaps));

create table u (id int, valid_at daterange, primary key (id, valid_at without overlaps));
"), @"
    error: column `valid_at` in `without overlaps` is not a range or multirange type
      ╭▸ 
    3 │ create table t (id int, valid_at int, primary key (id, valid_at without overlaps));
      ╰╴                                      ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn temporal_foreign_key_to_non_temporal_key() {
    assert_snapshot!(check("
create table p (id int4range, valid_at daterange, primary key (id, valid_at));
create table c (id int4range, valid_at daterange,
  foreign key (id, period valid_at) references p (id, period valid_at));

create table q (id int4range, valid_at daterange, primary key (id, valid_at without overlaps));
create table d (id int4range, valid_at daterange,
  foreign key (id, period valid_at) references q (id, period valid_at));
"), @"
    error: referenced table `p` has no unique constraint matching the given keys
      ╭▸ 
    4 │   foreign key (id, period valid_at) references p (id, period valid_at));
      ╰╴                                                 ━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn foreign_key_period_mismatch() {
    assert_snapshot!(check("
create table p (id int4range, valid_at daterange, primary key (id, valid_at without overlaps));
create table c (id int4range, valid_at daterange,
  foreign key (id, period valid_at) references p (id, valid_at));
create table c2 (id int4range, v int, foreign key (id, period v) references p (id, period valid_at));
"), @"
    error: foreign key uses `period` on the referencing table but not the referenced table
      ╭▸ 
    4 │   foreign key (id, period valid_at) references p (id, valid_at));
      ╰╴                   ━━━━━━━━━━━━━━━
    error: foreign key `period` column `v` is not a range or multirange type
      ╭▸ 
    5 │ create table c2 (id int4range, v int, foreign key (id, period v) references p (id, period valid_at));
      ╰╴                                                       ━━━━━━━━
    ");
}
