use insta::assert_snapshot;

use super::check;

#[test]
fn partition_column_options_missing_column() {
    assert_snapshot!(check("
create table p (a int) partition by list (a);
create table c
  partition of p (b default 1)
  for values in (1);
create table d
  partition of p (a default 1)
  for values in (2);

create type ty as (
  a int
);
create table t
  of ty (b default 1);
create table u
  of ty (a default 1);
"), @"
    error: cannot find column `b`
      ╭▸ 
    4 │   partition of p (b default 1)
      ╰╴                  ━
    error: cannot find column `b`
       ╭▸ 
    14 │   of ty (b default 1);
       ╰╴         ━
    ");
}

#[test]
fn detach_non_partition() {
    assert_snapshot!(check("
create table p (a int) partition by list (a);
create table c (a int);
alter table p detach partition c;

create table p1
  partition of p
  for values in (1);
alter table p detach partition p1;
alter table p detach partition p1;
"), @"
    error: table `c` is not a partition of `p`
      ╭▸ 
    4 │ alter table p detach partition c;
      ╰╴                               ━
    error: table `p1` is not a partition of `p`
       ╭▸ 
    10 │ alter table p detach partition p1;
       ╰╴                               ━━
    ");
}

#[test]
fn attach_existing_partition() {
    assert_snapshot!(check("
create table p (a int) partition by list (a);
create table p1
  partition of p
  for values in (1);
create table q (a int) partition by list (a);
alter table q attach partition p1 for values in (2);

alter table p detach partition p1;
alter table q attach partition p1 for values in (2);
"), @"
    error: table `p1` is already a partition
      ╭▸ 
    7 │ alter table q attach partition p1 for values in (2);
      │                                ━━
      │
      ╰ help: detach it from its current parent first
    ");
}

#[test]
fn partition_persistence_mismatch() {
    assert_snapshot!(check("
create table p (a int) partition by list (a);
create temp table c (a int);
alter table p attach partition c for values in (1);

create temp table tp (a int) partition by list (a);
create table permanent_table (a int);
alter table tp attach partition permanent_table for values in (1);
create temp table tp1
  partition of tp
  for values in (2);

create temp table p1
  partition of p
  for values in (1);
"), @"
    error: cannot attach temporary table `c` as a partition of permanent table `p`
      ╭▸ 
    4 │ alter table p attach partition c for values in (1);
      ╰╴                               ━
    error: cannot attach permanent table `permanent_table` as a partition of temporary table `tp`
      ╭▸ 
    8 │ alter table tp attach partition permanent_table for values in (1);
      ╰╴                                ━━━━━━━━━━━━━━━
    error: cannot create temporary table `p1` as a partition of permanent table `p`
       ╭▸ 
    14 │   partition of p
       ╰╴               ━
    ");
}

#[test]
fn only_foreign_key_on_partitioned() {
    assert_snapshot!(check("
create table x (a int primary key);
create table p (a int) partition by list (a);
alter table only p add foreign key (a) references x;
alter table p add foreign key (a) references x;

create table t (a int);
alter table only t add foreign key (a) references x;
"), @"
    error: cannot add a foreign key to only partitioned table `p`
      ╭▸ 
    4 │ alter table only p add foreign key (a) references x;
      │                        ━━━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: remove `only`
    ");
}

#[test]
fn drop_column_only_partitioned() {
    assert_snapshot!(check("
create table p (
  a int,
  b int,
  c int
)
  partition by list (a);
create table p1
  partition of p
  for values in (1);
alter table only p drop column b;
alter table p drop column c;

create table q (
  a int,
  b int
)
  partition by list (a);
alter table only q drop column b;
"), @"
    error: cannot drop a column from only partitioned table `p` while it has partitions
       ╭▸ 
    11 │ alter table only p drop column b;
       │                    ━━━━━━━━━━━━━
       │
       ╰ help: remove `only`
    ");
}

#[test]
fn add_column_to_partition() {
    assert_snapshot!(check("
create table p (a int) partition by list (a);
create table p1
  partition of p
  for values in (1);
alter table p1 add column b int;
alter table p add column c int;
"), @"
    error: cannot add a column to partition `p1`
      ╭▸ 
    6 │ alter table p1 add column b int;
      │                ━━━━━━━━━━━━━━━━
      │
      ╰ help: add the column to the partitioned table instead
    ");
}

#[test]
fn mutable_partition_key() {
    assert_snapshot!(check("
create table t (a int) partition by list ((random()));
create table u (a timestamptz) partition by list ((a < now()));
create table v (a text) partition by list ((lower(a)));
"), @"
    error: partition key expression calls volatile function `random`
      ╭▸ 
    2 │ create table t (a int) partition by list ((random()));
      │                                            ━━━━━━
      │
      ╰ help: partition key expressions can only call immutable functions
    error: partition key expression calls stable function `now`
      ╭▸ 
    3 │ create table u (a timestamptz) partition by list ((a < now()));
      │                                                        ━━━
      │
      ╰ help: partition key expressions can only call immutable functions
    ");
}

#[test]
fn hash_default_partition() {
    assert_snapshot!(check("
create table p (a int) partition by hash (a);
create table c (a int);
create table pd
  partition of p default;
alter table p attach partition c default;
"), @"
    error: a hash-partitioned table cannot have a default partition
      ╭▸ 
    5 │   partition of p default;
      ╰╴                 ━━━━━━━
    error: a hash-partitioned table cannot have a default partition
      ╭▸ 
    6 │ alter table p attach partition c default;
      ╰╴                                 ━━━━━━━
    ");
}

#[test]
fn alter_partition_key_column_type() {
    assert_snapshot!(check("
create table p (
  a int,
  b int
)
  partition by range (a);
alter table p alter column a type bigint;
alter table p alter column b type bigint;

create table q (
  a int,
  b int
)
  partition by list ((a + b));
alter table q alter column b type bigint;
"), @"
    error: cannot change type of column `p.a` because it is part of the partition key
      ╭▸ 
    7 │ alter table p alter column a type bigint;
      ╰╴                             ━━━━━━━━━━━
    error: cannot change type of column `q.b` because it is part of the partition key
       ╭▸ 
    15 │ alter table q alter column b type bigint;
       ╰╴                             ━━━━━━━━━━━
    ");
}

#[test]
fn attach_partition_column_mismatch() {
    assert_snapshot!(check("
create table p (
  a int,
  b int
)
  partition by list (a);
create table c (a int);
alter table p attach partition c for values in (1);

create table q (a int) partition by list (a);
create table d (
  a int,
  b int
);
alter table q attach partition d for values in (1);

create table e (a bigint);
alter table q attach partition e for values in (1);

create table r (
  a int,
  b varchar(10)
)
  partition by list (a);
create table f (
  b varchar(20),
  a int
);
alter table r attach partition f for values in (1);
create table g (
  b varchar(10),
  a int
);
alter table r attach partition g for values in (1);
"), @"
    error: partition `c` is missing column `b`
      ╭▸ 
    8 │ alter table p attach partition c for values in (1);
      ╰╴                               ━
    error: partition `d` has column `b`, which is not in `q`
       ╭▸ 
    15 │ alter table q attach partition d for values in (1);
       ╰╴                               ━
    error: column `a` of partition `e` has type `int8` but the parent requires `int4`
       ╭▸ 
    18 │ alter table q attach partition e for values in (1);
       ╰╴                               ━
    error: column `b` of partition `f` has type `varchar(20)` but the parent requires `varchar(10)`
       ╭▸ 
    29 │ alter table r attach partition f for values in (1);
       ╰╴                               ━
    ");
}

#[test]
fn hash_partition_bounds() {
    assert_snapshot!(check("
create table p (a int) partition by hash (a);
create table p0
  partition of p
  for values with (modulus 2, remainder 2);

create table q (a int) partition by hash (a);
create table q1
  partition of q
  for values with (modulus 2, remainder 0);
create table q2
  partition of q
  for values with (modulus 3, remainder 1);
create table q3
  partition of q
  for values with (modulus 4, remainder 1);
create table q4
  partition of q
  for values with (modulus 8, remainder 3);
"), @"
    error: hash partition remainder 2 must be less than its modulus 2
      ╭▸ 
    5 │   for values with (modulus 2, remainder 2);
      ╰╴  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: hash partition modulus 3 and modulus 2 of partition `q1` do not divide each other
       ╭▸ 
    13 │   for values with (modulus 3, remainder 1);
       │   ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ help: each modulus must be a factor of the next larger modulus
    ");
}

#[test]
fn partition_of_unpartitioned_table() {
    assert_snapshot!(check("
create table p (a int);
create table c (a int);
create table p1
  partition of p
  for values from (0) to (1);
alter table p attach partition c for values in (1);
"), @"
    error: table `p` is not partitioned
      ╭▸ 
    5 │   partition of p
      ╰╴               ━
    error: table `p` is not partitioned
      ╭▸ 
    7 │ alter table p attach partition c for values in (1);
      ╰╴              ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn partition_key_checks() {
    assert_snapshot!(check("
create table p1 (
  a int,
  b int
)
  partition by list (a, b);
create table p2 (a point) partition by range (a);
create table p3 (a int) partition by range (xmin);
create table p4 (a int) partition by range ((1));
create table p5 (a int) partition by list ((null::anyelement));
create table p6 (a int) partition by list ((a + xmin::text::int));
create table p7 (a bit) partition by hash (a);

create table ok1 (
  a int,
  b text
)
  partition by range (a, (lower(b)));
create table ok2 (a int) partition by hash (a);
create table ok3 (
  a int,
  b int
)
  partition by list ((a + b));
"), @"
    error: `list` partitioning cannot use more than one column
      ╭▸ 
    6 │   partition by list (a, b);
      │                     ━━━━━━
      │
      ╰ help: use `range` or `hash` partitioning for multiple columns
    error: type `point` has no default operator class for access method `btree`
      ╭▸ 
    7 │ create table p2 (a point) partition by range (a);
      │                                               ━
      │
      ╰ help: specify an operator class
    error: cannot use system column `xmin` in a partition key
      ╭▸ 
    8 │ create table p3 (a int) partition by range (xmin);
      ╰╴                                            ━━━━
    error: cannot use a constant expression as a partition key
      ╭▸ 
    9 │ create table p4 (a int) partition by range ((1));
      ╰╴                                            ━━━
    error: partition key cannot have pseudo-type `anyelement`
       ╭▸ 
    10 │ create table p5 (a int) partition by list ((null::anyelement));
       ╰╴                                           ━━━━━━━━━━━━━━━━━━
    error: cannot use system column `xmin` in a partition key
       ╭▸ 
    11 │ create table p6 (a int) partition by list ((a + xmin::text::int));
       ╰╴                                                ━━━━
    error: type `bit` has no default operator class for access method `hash`
       ╭▸ 
    12 │ create table p7 (a bit) partition by hash (a);
       │                                            ━
       │
       ╰ help: specify an operator class
    ");
}

#[test]
fn partition_bound_type_mismatch() {
    assert_snapshot!(check("
create table p (a int) partition by list (a);
create table p1
  partition of p
  for values in (now());
create table p2
  partition of p
  for values in (true);
create table p3
  partition of p
  for values in (1.5, '3', length('ab'));

create table q (a int) partition by range (a);
create table q1
  partition of q
  for values from ('x'::text) to (3);
create table q2
  partition of q
  for values from (minvalue) to (3);
create table q3
  partition of q
  for values from ('x') to ('y');

create table r (a uuid) partition by list (a);
create table r1
  partition of r
  for values in ('nope');

create table s (a int) partition by list (a);
create table s1
  partition of s
  for values in ('x');
create table s2 (a int);
alter table s attach partition s2 for values in (now());
"), @"
    error: mismatched types for partition bound of column `a`
      ╭▸ 
    5 │   for values in (now());
      │                  ━━━━━
      │
      ╰ note: expected `int4`, found `timestamptz`
    error: mismatched types for partition bound of column `a`
      ╭▸ 
    8 │   for values in (true);
      │                  ━━━━
      │
      ╰ note: expected `int4`, found `bool`
    help: cast the expression to the column's type
      ╭╴
    8 │   for values in (true::int4);
      ╰╴                     ++++++
    error: mismatched types for partition bound of column `a`
       ╭▸ 
    16 │   for values from ('x'::text) to (3);
       │                    ━━━━━━━━━
       │
       ╰ note: expected `int4`, found `text`
    help: cast the expression to the column's type
       ╭╴
    16 │   for values from ('x'::text::int4) to (3);
       ╰╴                            ++++++
    error: invalid input value `x` for type `int4`
       ╭▸ 
    22 │   for values from ('x') to ('y');
       ╰╴                   ━━━
    error: invalid input value `y` for type `int4`
       ╭▸ 
    22 │   for values from ('x') to ('y');
       ╰╴                            ━━━
    error: invalid input value `nope` for type `uuid`
       ╭▸ 
    27 │   for values in ('nope');
       ╰╴                 ━━━━━━
    error: invalid input value `x` for type `int4`
       ╭▸ 
    32 │   for values in ('x');
       ╰╴                 ━━━
    error: mismatched types for partition bound of column `a`
       ╭▸ 
    34 │ alter table s attach partition s2 for values in (now());
       │                                                  ━━━━━
       │
       ╰ note: expected `int4`, found `timestamptz`
    ");
}

#[test]
fn partition_bound_strategy_mismatch() {
    assert_snapshot!(check("
create table p (a int) partition by list (a);
create table p1
  partition of p
  for values from (0) to (1);
create table p2
  partition of p
  for values with (modulus 2, remainder 0);
create table p3
  partition of p
  for values in (1);

create table r (
  a int,
  b int
)
  partition by range (a, b);
create table r1
  partition of r
  for values from (0) to (1);
create table r2
  partition of r
  for values from (0, 0) to (1, 1, 1);
create table r3
  partition of r
  for values in (1);
create table r4
  partition of r
  for values from (0, 0) to (1, 1);

create table h (a int) partition by hash (a);
create table h1
  partition of h
  for values in (1);
create table c (a int);
alter table h attach partition c for values from (1) to (2);
"), @"
    error: invalid bound for a `list` partition
      ╭▸ 
    5 │   for values from (0) to (1);
      │   ━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: use `for values in (...)`
    error: invalid bound for a `list` partition
      ╭▸ 
    8 │   for values with (modulus 2, remainder 0);
      │   ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: use `for values in (...)`
    error: `from` has 1 value, but the partition key has 2 columns
       ╭▸ 
    20 │   for values from (0) to (1);
       ╰╴  ━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: `to` has 3 values, but the partition key has 2 columns
       ╭▸ 
    23 │   for values from (0, 0) to (1, 1, 1);
       ╰╴  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: invalid bound for a `range` partition
       ╭▸ 
    26 │   for values in (1);
       │   ━━━━━━━━━━━━━━━━━
       │
       ╰ help: use `for values from (...) to (...)`
    error: invalid bound for a `hash` partition
       ╭▸ 
    34 │   for values in (1);
       │   ━━━━━━━━━━━━━━━━━
       │
       ╰ help: use `for values with (modulus ..., remainder ...)`
    error: invalid bound for a `hash` partition
       ╭▸ 
    36 │ alter table h attach partition c for values from (1) to (2);
       │                                  ━━━━━━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ help: use `for values with (modulus ..., remainder ...)`
    ");
}

#[test]
fn empty_partition_range() {
    assert_snapshot!(check("
create table p (a int) partition by range (a);
create table p1
  partition of p
  for values from (5) to (5);
create table p2
  partition of p
  for values from (5) to (3);

create table p3
  partition of p
  for values from (3) to (5);
"), @"
    error: partition `p1` has an empty range bound
      ╭▸ 
    5 │   for values from (5) to (5);
      ╰╴  ━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: partition `p2` has an empty range bound
      ╭▸ 
    8 │   for values from (5) to (3);
      ╰╴  ━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn null_numeric_and_text_partition_overlap() {
    assert_snapshot!(check("
create table p1 (a int) partition by list (a);
create table p1a
  partition of p1
  for values in (null);
create table p1b
  partition of p1
  for values in (null);

create table p2 (a int) partition by list (a);
create table p2a
  partition of p2
  for values in (1.0);
create table p2b
  partition of p2
  for values in (1);
create table p2c
  partition of p2
  for values in (1.4);

create table p3 (a text) partition by range (a);
create table p3a
  partition of p3
  for values from ('a') to ('m');
create table p3b
  partition of p3
  for values from ('l') to ('z');
create table p3c
  partition of p3
  for values from ('m') to ('z');
"), @"
    error: partition `p1b` would overlap partition `p1a`
      ╭▸ 
    8 │   for values in (null);
      ╰╴  ━━━━━━━━━━━━━━━━━━━━
    error: partition `p2b` would overlap partition `p2a`
       ╭▸ 
    16 │   for values in (1);
       ╰╴  ━━━━━━━━━━━━━━━━━
    error: partition `p2c` would overlap partition `p2a`
       ╭▸ 
    19 │   for values in (1.4);
       ╰╴  ━━━━━━━━━━━━━━━━━━━
    error: partition `p3b` would overlap partition `p3a`
       ╭▸ 
    27 │   for values from ('l') to ('z');
       ╰╴  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn partition_of() {
    assert_snapshot!(check("
create function h() returns fdw_handler
  language c
  as 'h';
create foreign data wrapper w handler h;
create server s foreign data wrapper w;
create table p (
  a int,
  b text
)
  partition by range (a);
create table c
  partition of p
  for values from (minvalue) to (10);
select a, b, nope from c;
create table d
  partition of p (b)
  for values from (10) to (20);
select a, b, nope2 from d;
create table e
  partition of nope3 default;
select x from e;
create table l (a int) partition by list (a);
create table l1
  partition of l
  for values in (1, 2, nope4);
create foreign table f
  partition of p
  for values from (20) to (30)
  server s;
select a, b, nope5 from f;
"), @"
    error: cannot find column `nope`
       ╭▸ 
    15 │ select a, b, nope from c;
       ╰╴             ━━━━
    error: cannot find column `nope2`
       ╭▸ 
    19 │ select a, b, nope2 from d;
       ╰╴             ━━━━━
    error: cannot find relation `nope3`
       ╭▸ 
    21 │   partition of nope3 default;
       ╰╴               ━━━━━
    error: cannot find column `nope4`
       ╭▸ 
    26 │   for values in (1, 2, nope4);
       ╰╴                       ━━━━━
    error: cannot find column `nope5`
       ╭▸ 
    31 │ select a, b, nope5 from f;
       ╰╴             ━━━━━
    ");
}

#[test]
fn partition_by() {
    assert_snapshot!(check(r#"
create table r (a int, b text) partition by range (a, (b || 'x'), missing);
create table l (a int, b text) partition by list (b collate "C");
create table l2 (a int, b text) partition by list (b collate missing_collation);
create table h (a int) partition by hash (a int4_ops);
create table h2 (a int) partition by hash (a int4_minmax_ops);
create table r2 (a text) partition by range (a text_pattern_ops);
create table r3 (a int) partition by range (a missing_ops);
create table c partition of r for values from (1, 'a', 1) to (2, 'b', 2) partition by list (b);
"#), @"
    error: cannot find column `missing`
      ╭▸ 
    2 │ create table r (a int, b text) partition by range (a, (b || 'x'), missing);
      ╰╴                                                                  ━━━━━━━
    error: cannot find collation `missing_collation`
      ╭▸ 
    4 │ create table l2 (a int, b text) partition by list (b collate missing_collation);
      ╰╴                                                             ━━━━━━━━━━━━━━━━━
    error: cannot find operator class `int4_minmax_ops`
      ╭▸ 
    6 │ create table h2 (a int) partition by hash (a int4_minmax_ops);
      ╰╴                                             ━━━━━━━━━━━━━━━
    error: cannot find operator class `missing_ops`
      ╭▸ 
    8 │ create table r3 (a int) partition by range (a missing_ops);
      ╰╴                                              ━━━━━━━━━━━
    ");
}

#[test]
fn alter_table_attach_detach_partition() {
    assert_snapshot!(check("
create table p (a int) partition by range (a);
create table p1 (a int);
create table p2 (a int);
create foreign data wrapper w;
create server s foreign data wrapper w;
create foreign table pf (a int) server s;
alter table p attach partition p1 for values from (1) to (10);
alter table p attach partition p2 default;
alter table p attach partition pf for values from (10) to (minvalue);
alter table p attach partition nope for values from (1) to (nope2);
alter table p detach partition p1;
alter table p detach partition p2 concurrently;
alter table p detach partition nope3 finalize;
"), @"
    error: partition `pf` has an empty range bound
       ╭▸ 
    10 │ alter table p attach partition pf for values from (10) to (minvalue);
       ╰╴                                  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cannot find relation `nope`
       ╭▸ 
    11 │ alter table p attach partition nope for values from (1) to (nope2);
       ╰╴                               ━━━━
    error: cannot find column `nope2`
       ╭▸ 
    11 │ alter table p attach partition nope for values from (1) to (nope2);
       ╰╴                                                            ━━━━━
    error: cannot find relation `nope3`
       ╭▸ 
    14 │ alter table p detach partition nope3 finalize;
       ╰╴                               ━━━━━
    ");
}

#[test]
fn alter_table_merge_partitions() {
    assert_snapshot!(check("
create table p (a int, b text) partition by range (a);
create table p1 partition of p for values from (1) to (10);
create table p2 partition of p for values from (10) to (20);
create table other (x int);
alter table p merge partitions (p1, p2) into p12;
select a, b from p12;
select a from p1;
begin;
alter table p merge partitions (p12) into p_rolled_back;
rollback;
select a from p_rolled_back;
select a from p12;
alter table p merge partitions (p12) into p12;
select a from p12;
alter table p merge partitions (p12, nope) into other;
"), @"
    error: cannot find relation `p1`
      ╭▸ 
    8 │ select a from p1;
      │               ━━
      ╰╴
    help: a relation with a similar name exists
      ╭╴
    8 │ select a from p12;
      ╰╴                +
    error: cannot find relation `p_rolled_back`
       ╭▸ 
    12 │ select a from p_rolled_back;
       ╰╴              ━━━━━━━━━━━━━
    error: cannot find relation `nope`
       ╭▸ 
    16 │ alter table p merge partitions (p12, nope) into other;
       ╰╴                                     ━━━━
    error: relation `other` already exists
       ╭▸ 
    16 │ alter table p merge partitions (p12, nope) into other;
       ╰╴                                                ━━━━━
    ");
}

#[test]
fn alter_table_split_partition() {
    assert_snapshot!(check("
create table p (a int) partition by range (a);
create table p12 partition of p for values from (1) to (20);
alter table p split partition p12 into (
  partition p1 for values from (1) to (10),
  partition p2 for values from (10) to (nope)
);
select a from p1;
select a from p2;
select a from p12;
alter table p split partition nope into (partition p3 for values from (20) to (30));
"), @"
    error: cannot find column `nope`
      ╭▸ 
    6 │   partition p2 for values from (10) to (nope)
      ╰╴                                        ━━━━
    error: cannot find relation `p12`
       ╭▸ 
    10 │ select a from p12;
       │               ━━━
       ╰╴
    help: a relation with a similar name exists
       ╭╴
    10 - select a from p12;
    10 + select a from p2;
       ╰╴
    error: cannot find relation `nope`
       ╭▸ 
    11 │ alter table p split partition nope into (partition p3 for values from (20) to (30));
       ╰╴                              ━━━━
    ");
}

#[test]
fn attach_partition_circular() {
    assert_snapshot!(check("
create table p (a int) partition by list (a);
create table c partition of p for values in (1) partition by list (a);
alter table c attach partition p for values in (2);
alter table p attach partition p for values in (3);
alter table c add primary key (a);
"), @"
    error: `p` cannot inherit from `c`
      ╭▸ 
    4 │ alter table c attach partition p for values in (2);
      │                                ━
      │
      ╰ note: `c` is already a child of `p`
    error: `p` cannot inherit from `p`
      ╭▸ 
    5 │ alter table p attach partition p for values in (3);
      │                                ━
      │
      ╰ note: `p` is already a child of `p`
    ");
}

#[test]
fn truncate_only_partitioned_table() {
    assert_snapshot!(check("
create table p (a int) partition by range (a);
create table c
  partition of p
  for values from (0) to (10);
create table l (a int);
truncate only p;
truncate table only (p), c;
truncate only c, l;
truncate p;
truncate p, only p;
"), @"
    error: cannot use `only` to truncate partitioned table `p`
      ╭▸ 
    7 │ truncate only p;
      │               ━
      ╰╴
    help: remove `only` to also truncate the partitions
      ╭╴
    7 - truncate only p;
    7 + truncate p;
      ╰╴
    error: cannot use `only` to truncate partitioned table `p`
      ╭▸ 
    8 │ truncate table only (p), c;
      │                      ━
      ╰╴
    help: remove `only` to also truncate the partitions
      ╭╴
    8 - truncate table only (p), c;
    8 + truncate table p, c;
      ╰╴
    ");
}

#[test]
fn unique_index_on_partitioned_table_missing_partition_key() {
    assert_snapshot!(check("
create table pt (
  k int,
  v int
)
  partition by range (k);
create unique index on pt (v);
create unique index on only pt (v);
"), @"
    error: unique index on partitioned table `pt` must include partition key column `k`
      ╭▸ 
    7 │ create unique index on pt (v);
      ╰╴                          ━━━
    error: unique index on partitioned table `pt` must include partition key column `k`
      ╭▸ 
    8 │ create unique index on only pt (v);
      ╰╴                               ━━━
    ");
}

#[test]
fn unique_index_on_partitioned_table_include_does_not_cover_partition_key() {
    assert_snapshot!(check("
create table pt (
  k int,
  v int
)
  partition by range (k);
create unique index on pt (v) include (k);
"), @"
    error: unique index on partitioned table `pt` must include partition key column `k`
      ╭▸ 
    7 │ create unique index on pt (v) include (k);
      ╰╴                          ━━━
    ");
}

#[test]
fn unique_index_on_partitioned_table_expression_does_not_cover_partition_key() {
    assert_snapshot!(check("
create table pt (
  k int,
  v int
)
  partition by range (k);
create unique index on pt ((k + 1), v);
"), @"
    error: unique index on partitioned table `pt` must include partition key column `k`
      ╭▸ 
    7 │ create unique index on pt ((k + 1), v);
      ╰╴                          ━━━━━━━━━━━━
    ");
}

#[test]
fn partial_unique_index_on_partitioned_table() {
    assert_snapshot!(check("
create table pt (
  k int,
  v int
)
  partition by hash (k);
create unique index on pt (k) where v > 0;
"), @"no diagnostics");
}

#[test]
fn primary_key_on_partitioned_table_missing_partition_key() {
    assert_snapshot!(check("
create table pt (
  k int,
  v int
)
  partition by range (k);
alter table pt add primary key (v);
create table pt2 (
  k int,
  v int,
  primary key (v)
)
  partition by list (k);
"), @"
    error: primary key on partitioned table `pt` must include partition key column `k`
      ╭▸ 
    7 │ alter table pt add primary key (v);
      ╰╴                   ━━━━━━━━━━━━━━━
    error: primary key on partitioned table `pt2` must include partition key column `k`
       ╭▸ 
    11 │   primary key (v)
       ╰╴  ━━━━━━━━━━━━━━━
    ");
}

#[test]
fn unique_constraint_on_partitioned_table_missing_partition_key() {
    assert_snapshot!(check("
create table pt (
  k int,
  v int unique
)
  partition by range (k);
"), @"
    error: unique constraint on partitioned table `pt` must include partition key column `k`
      ╭▸ 
    4 │   v int unique
      ╰╴        ━━━━━━
    ");
}

#[test]
fn unique_constraint_on_partitioned_table_with_partition_key() {
    assert_snapshot!(check("
create table pt (
  k int,
  v int
)
  partition by range (k);
alter table pt add unique (v, k);
create table plain (k int unique);
"), @"no diagnostics");
}

#[test]
fn unique_constraint_on_partitioned_table_with_multi_column_key() {
    assert_snapshot!(check("
create table pt (
  k int,
  j int,
  v int
)
  partition by range (k, j);
alter table pt add unique (k);
alter table pt add unique (j, v, k);
"), @"
    error: unique constraint on partitioned table `pt` must include partition key column `j`
      ╭▸ 
    8 │ alter table pt add unique (k);
      ╰╴                   ━━━━━━━━━━
    ");
}

#[test]
fn unique_constraint_on_partitioned_table_with_expression_key() {
    assert_snapshot!(check("
create table pt (
  k int,
  v int
)
  partition by range ((k + 1));
alter table pt add unique (k);
"), @"
    error: unique constraint is not supported on `pt` because its partition key has expressions
      ╭▸ 
    7 │ alter table pt add unique (k);
      ╰╴                   ━━━━━━━━━━
    ");
}

#[test]
fn unique_constraint_on_partitioned_table_after_partition_key_rename() {
    assert_snapshot!(check("
create table pt (
  k int,
  v int
)
  partition by hash (k);
alter table pt rename column k to kk;
alter table pt add primary key (kk);
begin;
alter table pt rename column kk to k2;
rollback;
alter table pt add unique (kk, v);
"), @"no diagnostics");
}

#[test]
fn range_bound_negating_i128_min() {
    assert_snapshot!(check("
create table p (a int) partition by range (a);
create table c
  partition of p
  for values from (-'-170141183460469231731687303715884105728') to (0);
"), @"
    error: operator `- unknown` is ambiguous
      ╭▸ 
    5 │   for values from (-'-170141183460469231731687303715884105728') to (0);
      │                    ━
      │
      ╰ help: consider adding explicit type casts
    ");
}

#[test]
fn overlapping_partitions() {
    assert_snapshot!(check("
create table pt (k int) partition by range (k);
create table pc partition of pt for values from (1) to (10);
create table pc2 partition of pt for values from (5) to (15);
create table pc3 partition of pt for values from (10) to (20);
create table pc4 partition of pt for values from (minvalue) to (1);
create table pc5 partition of pt for values from (-5) to (0);
create table pd partition of pt default;
create table pd2 partition of pt default;
create table pl (k int) partition by list (k);
create table pl1 partition of pl for values in (1, 2);
create table pl2 partition of pl for values in (2, '3');
create table pl3 partition of pl for values in ('3');
create table ph (k int) partition by hash (k);
create table ph1 partition of ph for values with (modulus 4, remainder 1);
create table ph2 partition of ph for values with (modulus 8, remainder 5);
create table ph3 partition of ph for values with (modulus 8, remainder 3);
create table ph4 partition of ph for values with (modulus 4, remainder 1);
create table pt2 (k text) partition by list (k);
create table pt2a partition of pt2 for values in ('a');
create table pt2b partition of pt2 for values in ('a');
create table pm (a int, b int) partition by range (a, b);
create table pm1 partition of pm for values from (1, 1) to (1, 10);
create table pm2 partition of pm for values from (1, 10) to (2, 0);
create table pm3 partition of pm for values from (1, 5) to (1, 6);
create table loose (k int);
alter table pt attach partition loose for values from (12) to (13);
alter table pt detach partition pc;
create table pc6 partition of pt for values from (1) to (10);
create table pr (k text) partition by range (k);
create table pr1 partition of pr for values from ('a') to ('m');
create table pr2 partition of pr for values from ('b') to ('c');
"), @"
    error: partition `pc2` would overlap partition `pc`
      ╭▸ 
    4 │ create table pc2 partition of pt for values from (5) to (15);
      ╰╴                                 ━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: partition `pc5` would overlap partition `pc4`
      ╭▸ 
    7 │ create table pc5 partition of pt for values from (-5) to (0);
      ╰╴                                 ━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: partition `pd2` conflicts with existing default partition `pd`
      ╭▸ 
    9 │ create table pd2 partition of pt default;
      ╰╴                                 ━━━━━━━
    error: partition `pl2` would overlap partition `pl1`
       ╭▸ 
    12 │ create table pl2 partition of pl for values in (2, '3');
       ╰╴                                 ━━━━━━━━━━━━━━━━━━━━━━
    error: partition `ph2` would overlap partition `ph1`
       ╭▸ 
    16 │ create table ph2 partition of ph for values with (modulus 8, remainder 5);
       ╰╴                                 ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: partition `ph4` would overlap partition `ph1`
       ╭▸ 
    18 │ create table ph4 partition of ph for values with (modulus 4, remainder 1);
       ╰╴                                 ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: partition `pt2b` would overlap partition `pt2a`
       ╭▸ 
    21 │ create table pt2b partition of pt2 for values in ('a');
       ╰╴                                   ━━━━━━━━━━━━━━━━━━━
    error: partition `pm3` would overlap partition `pm1`
       ╭▸ 
    25 │ create table pm3 partition of pm for values from (1, 5) to (1, 6);
       ╰╴                                 ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: partition `loose` would overlap partition `pc3`
       ╭▸ 
    27 │ alter table pt attach partition loose for values from (12) to (13);
       ╰╴                                      ━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: partition `pr2` would overlap partition `pr1`
       ╭▸ 
    32 │ create table pr2 partition of pr for values from ('b') to ('c');
       ╰╴                                 ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn overlapping_text_list_partitions() {
    assert_snapshot!(check("
create table tl (k text) partition by list (k);
create table tl1
  partition of tl
  for values in (
    'a'
    'b'
  );
create table tl2
  partition of tl
  for values in ('a');
create table tl3
  partition of tl
  for values in ('it''s');
create table tl4
  partition of tl
  for values in ('it''s');
create table tl5
  partition of tl
  for values in (e'x');
create table tl6
  partition of tl
  for values in ('x');
"), @"
    error: partition `tl4` would overlap partition `tl3`
       ╭▸ 
    17 │   for values in ('it''s');
       ╰╴  ━━━━━━━━━━━━━━━━━━━━━━━
    error: partition `tl6` would overlap partition `tl5`
       ╭▸ 
    23 │   for values in ('x');
       ╰╴  ━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn partition_indexes() {
    assert_snapshot!(check("
create table p (
  a int,
  b int,
  primary key (a),
  unique (a, b)
)
  partition by range (a);
create table p1
  partition of p
  for values from (0) to (10)
  partition by range (a);
create table p2 (
  a int not null,
  b int
);
create unique index mine on p2 (a, b);
alter table p attach partition p2 for values from (10) to (20);
create index named on p (b, (a + 1));
create index on only p (b);
create table p11
  partition of p1
  for values from (0) to (5);
alter index p1_pkey rename to x1;
alter index p11_pkey rename to x2;
alter index p2_pkey rename to x3;
alter index p11_a_b_key rename to x4;
alter index p2_a_b_key rename to x5;
alter index p11_b_expr_idx rename to x6;
alter index p2_b_idx rename to x7;
begin;
drop index named;
alter index x6 rename to x8;
rollback;
alter index x6 rename to x8;
alter table p detach partition p2;
alter table p drop constraint p_pkey;
alter index x1 rename to y1;
alter index x3 rename to y3;
"), @"
    error: cannot find index `p2_b_idx`
       ╭▸ 
    30 │ alter index p2_b_idx rename to x7;
       ╰╴            ━━━━━━━━
    error: cannot find index `x6`
       ╭▸ 
    33 │ alter index x6 rename to x8;
       ╰╴            ━━
    error: cannot find index `x1`
       ╭▸ 
    38 │ alter index x1 rename to y1;
       ╰╴            ━━
    ");
}

#[test]
fn drop_column_cascade_detached_partition_generated() {
    assert_snapshot!(check("
create table p (
  a int,
  b int,
  g int generated always as (b * 2) stored
)
  partition by range (a);
create table p1 partition of p for values from (0) to (10);
alter table p detach partition p1;
alter table p1 drop column b cascade;
alter table p1 add column g int;
"), @"no diagnostics");
}

#[test]
fn alter_table_only_partitioned_primary_key() {
    assert_snapshot!(check("
create table p (id int not null) partition by range (id);
create table p1 partition of p for values from (0) to (10);
alter table only p add constraint p_pkey primary key (id);
alter table only p1 add constraint p1_pkey primary key (id);
"), @"no diagnostics");
}

#[test]
fn drop_partitioned_with_referenced_table() {
    assert_snapshot!(check("
create table pk (a int primary key);
create table fk (a int) partition by range (a);
create table fk1 partition of fk for values from (0) to (10);
alter table fk1 add foreign key (a) references pk;
drop table pk, fk;
"), @"no diagnostics");
}

#[test]
fn drop_domain_cascade_partition_key() {
    assert_snapshot!(check("
create domain d as int;
create table t (a d, b text) partition by range (a);
drop domain d cascade;
create table t (c int);
"), @"no diagnostics");
}

#[test]
fn overlapping_date_range_partitions() {
    assert_snapshot!(check("
create table t (a date) partition by range (a);
create table t1
  partition of t
  for values from ('2020-01-01') to ('2020-02-01');
create table t2
  partition of t
  for values from ('2020-01-15') to ('2020-03-01');

create table t3
  partition of t
  for values from ('2020-02-01') to ('2020-03-01');
create table t4
  partition of t
  for values from (minvalue) to ('2019-12-31');
create table t5
  partition of t
  for values from ('2019-12-31') to ('2020-01-01');
"), @"
    error: partition `t2` would overlap partition `t1`
      ╭▸ 
    8 │   for values from ('2020-01-15') to ('2020-03-01');
      ╰╴  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn overlapping_enum_list_partitions() {
    assert_snapshot!(check("
create type e as enum (
  'a',
  'b',
  'c'
);
create table t (a e) partition by list (a);
create table t1
  partition of t
  for values in ('a');
create table t2
  partition of t
  for values in ('a', 'b');

create table t3
  partition of t
  for values in ('b');
create table t4
  partition of t
  for values in ('c');
"), @"
    error: partition `t2` would overlap partition `t1`
       ╭▸ 
    13 │   for values in ('a', 'b');
       ╰╴  ━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn overlapping_expression_key_partitions() {
    assert_snapshot!(check("
create table t (a int) partition by range ((a + 1));
create table t1
  partition of t
  for values from (1) to (3);
create table t2
  partition of t
  for values from (2) to (4);

create table t3
  partition of t
  for values from (3) to (5);
"), @"
    error: partition `t2` would overlap partition `t1`
      ╭▸ 
    8 │   for values from (2) to (4);
      ╰╴  ━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn partition_bound_after_infinite() {
    assert_snapshot!(check("
create table t (
  a int,
  b int,
  c int
)
  partition by range (a, b, c);
create table t1
  partition of t
  for values from (minvalue, 1, 2) to (1, 1, 1);
create table t2
  partition of t
  for values from (2, 2, 2) to (maxvalue, maxvalue, 3);
create table t3
  partition of t
  for values from (3, minvalue, maxvalue) to (4, 0, 0);

create table t4
  partition of t
  for values from (10, minvalue, minvalue) to (11, maxvalue, maxvalue);

create table t5
  partition of t
  for values from ((minvalue), 1, 2) to (20, 1, 1);
"), @"
    error: every bound after `minvalue` must also be `minvalue`
       ╭▸ 
    10 │   for values from (minvalue, 1, 2) to (1, 1, 1);
       ╰╴                             ━
    error: every bound after `maxvalue` must also be `maxvalue`
       ╭▸ 
    13 │   for values from (2, 2, 2) to (maxvalue, maxvalue, 3);
       ╰╴                                                    ━
    error: every bound after `minvalue` must also be `minvalue`
       ╭▸ 
    16 │   for values from (3, minvalue, maxvalue) to (4, 0, 0);
       ╰╴                                ━━━━━━━━
    error: every bound after `minvalue` must also be `minvalue`
       ╭▸ 
    24 │   for values from ((minvalue), 1, 2) to (20, 1, 1);
       ╰╴                               ━
    ");
}

#[test]
fn attach_partition_referenced_by_parent() {
    assert_snapshot!(check("
create table u (a int primary key);
create table t (a int primary key references u) partition by list (a);
alter table t attach partition u for values in (1);

alter table t drop constraint t_a_fkey;
alter table t attach partition u for values in (1);
"), @"
    error: cannot attach table `u` as a partition because foreign key `t_a_fkey` references it
      ╭▸ 
    4 │ alter table t attach partition u for values in (1);
      ╰╴                               ━
    ");
}

#[test]
fn attach_partition_other_primary_key() {
    assert_snapshot!(check("
create table t (
  a int primary key,
  b int not null
)
  partition by list (a);
create table t1 (
  a int not null,
  b int primary key
);
alter table t attach partition t1 default;

create table t2 (
  a int primary key,
  b int not null
);
alter table t attach partition t2 for values in (1);
"), @"
    error: cannot attach table `t1` because its primary key differs from the primary key of `t`
       ╭▸ 
    11 │ alter table t attach partition t1 default;
       ╰╴                               ━━
    ");
}

#[test]
fn attach_partition_transition_trigger() {
    assert_snapshot!(check("
create table t (a int) partition by list (a);
create table t1 (a int);
create function g() returns trigger
  language plpgsql
  as 'begin return new; end';
create trigger g
  after insert
  on t1
  referencing new table as n
  for each row
  execute function g();
alter table t attach partition t1 default;

create table t2 (a int);
create trigger g
  after insert
  on t2
  referencing new table as n
  for each statement
  execute function g();
alter table t attach partition t2 for values in (1);

drop trigger g on t1;
alter table t attach partition t1 for values in (2);
"), @"
    error: cannot attach table `t1` as a partition because trigger `g` uses transition tables
       ╭▸ 
    13 │ alter table t attach partition t1 default;
       │                                ━━
       │
       ╰ help: drop the trigger or remove its `referencing` clause
    ");
}

#[test]
fn drop_partition_key_column() {
    assert_snapshot!(check("
create table t (
  a int,
  b int,
  c int
)
  partition by range (a);
alter table t drop column a;
alter table t drop column b;

create table u (
  a int,
  b int
)
  partition by range ((a + b));
alter table u drop column a cascade;

create table v (
  a int,
  b int
)
  partition by range (a);
alter table v rename column a to x;
alter table v drop column x;
"), @"
    error: cannot drop column `t.a` because it is part of the partition key
      ╭▸ 
    8 │ alter table t drop column a;
      ╰╴                          ━
    error: cannot drop column `u.a` because it is part of the partition key
       ╭▸ 
    16 │ alter table u drop column a cascade;
       ╰╴                          ━
    error: cannot drop column `v.x` because it is part of the partition key
       ╭▸ 
    24 │ alter table v drop column x;
       ╰╴                          ━
    ");
}

#[test]
fn null_range_bound() {
    assert_snapshot!(check("
create table p (a int) partition by range (a);

create table p1 partition of p for values from (null) to (1);

create table p2 partition of p for values from (minvalue) to (1);
"), @"
    error: cannot specify `null` in a range bound
      ╭▸ 
    4 │ create table p1 partition of p for values from (null) to (1);
      │                                                 ━━━━
      │
      ╰ help: use `minvalue` or `maxvalue` for an unbounded range
    ");
}

#[test]
fn generated_partition_key() {
    assert_snapshot!(check("
create table t1 (a int, b int generated always as (a * 2) stored) partition by range (b);
create table t2 (a int, b int generated always as (a * 2) stored) partition by range ((b + 1));

create table t3 (a int, b int generated always as (a * 2) stored) partition by list (a);
"), @"
    error: cannot use generated column `b` in a partition key
      ╭▸ 
    2 │ create table t1 (a int, b int generated always as (a * 2) stored) partition by range (b);
      ╰╴                                                                                      ━
    error: cannot use generated column `b` in a partition key
      ╭▸ 
    3 │ create table t2 (a int, b int generated always as (a * 2) stored) partition by range ((b + 1));
      ╰╴                                                                                       ━
    ");
}

#[test]
fn identity_on_partition() {
    assert_snapshot!(check("
create table p (a int, b int) partition by list (a);

create table p1 partition of p (b generated always as identity) for values in (1);

create table p2 partition of p (b default 1) for values in (2);
"), @"
    error: identity columns are not supported on partitions
      ╭▸ 
    4 │ create table p1 partition of p (b generated always as identity) for values in (1);
      ╰╴                                  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn no_inherit_on_partitioned_table() {
    assert_snapshot!(check("
create table p (a int, check (a > 0) no inherit) partition by range (a);
create table q (a int not null no inherit) partition by list (a);

create table r (a int, check (a > 0) no inherit);
"), @"
    error: constraints on partitioned tables cannot be `no inherit`
      ╭▸ 
    2 │ create table p (a int, check (a > 0) no inherit) partition by range (a);
      ╰╴                       ━━━━━━━━━━━━━━━━━━━━━━━━
    error: constraints on partitioned tables cannot be `no inherit`
      ╭▸ 
    3 │ create table q (a int not null no inherit) partition by list (a);
      ╰╴                      ━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn partitioned_inheritance_child() {
    assert_snapshot!(check("
create table p (a int);
create table c (a int) inherits (p) partition by range (a);
"), @"
    error: cannot create a partitioned table as an inheritance child
      ╭▸ 
    3 │ create table c (a int) inherits (p) partition by range (a);
      ╰╴                                    ━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn partitioned_default_tablespace() {
    assert_snapshot!(check("
create table p (a int) partition by list (a) tablespace pg_default;

create table q (a int) tablespace pg_default;
"), @"
    error: cannot specify the default tablespace for a partitioned table
      ╭▸ 
    2 │ create table p (a int) partition by list (a) tablespace pg_default;
      │                                                         ━━━━━━━━━━
      │
      ╰ help: remove the `tablespace` clause
    ");
}

#[test]
fn partition_key_non_equality_exclusion() {
    assert_snapshot!(check("
create table t (a int, b int4range, exclude using gist (b with &&)) partition by range (b);

create table u (a int4range, b int4range, exclude using gist (a with =, b with &&)) partition by range (a);
"), @"
    error: cannot match partition key column `b` using non-equality operator `&&`
      ╭▸ 
    2 │ create table t (a int, b int4range, exclude using gist (b with &&)) partition by range (b);
      ╰╴                                                               ━━
    ");
}
