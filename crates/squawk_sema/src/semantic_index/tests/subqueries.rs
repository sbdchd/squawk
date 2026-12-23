use insta::assert_snapshot;

use super::check;

#[test]
fn subquery_not_allowed() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
);
create procedure p(x int)
  language sql
  as 'select 1';
call p((select 1));
create function f(x int default (select 1)) returns int
  language sql
  as 'select 1';
create table d (a int default (select 1));
create table c (a int check (a > (select 1)));
create table g (
  a int,
  b int generated always as ((select 1)) stored
);
create index on t ((a + (select 1)));
create index on t (a) where exists(select 1);
alter table t alter column b type bigint using (select 1);
prepare s(int) as
  select $1;
execute s((select 1));
create domain dm as int check (value > (select 1));
create table pt (a int) partition by range ((a + (select 1)));
create table pt2 (a int) partition by range (a);
create table pt2_1
  partition of pt2
  for values from ((select 1)) to (10);
create table d2 (a int default (1 + (select (select 1))));
create table d3 (
  a int check (a = any(select 1)),
  b int check (b = any(array(select 1)))
);
select (select 1) from t where a in (select 1) and exists(select 1);
create policy pol on t using (a in (select 1));
"), @"
    error: subqueries are not allowed in `call` arguments
      ╭▸ 
    9 │ call p((select 1));
      ╰╴        ━━━━━━━━
    error: subqueries are not allowed in `default` expressions
       ╭▸ 
    10 │ create function f(x int default (select 1)) returns int
       ╰╴                                 ━━━━━━━━
    error: subqueries are not allowed in `default` expressions
       ╭▸ 
    13 │ create table d (a int default (select 1));
       ╰╴                               ━━━━━━━━
    error: subqueries are not allowed in check constraints
       ╭▸ 
    14 │ create table c (a int check (a > (select 1)));
       ╰╴                                  ━━━━━━━━
    error: subqueries are not allowed in column generation expressions
       ╭▸ 
    17 │   b int generated always as ((select 1)) stored
       ╰╴                              ━━━━━━━━
    error: subqueries are not allowed in index expressions
       ╭▸ 
    19 │ create index on t ((a + (select 1)));
       ╰╴                         ━━━━━━━━
    error: subqueries are not allowed in index predicates
       ╭▸ 
    20 │ create index on t (a) where exists(select 1);
       ╰╴                                   ━━━━━━━━
    error: subqueries are not allowed in transform expressions
       ╭▸ 
    21 │ alter table t alter column b type bigint using (select 1);
       ╰╴                                                ━━━━━━━━
    error: subqueries are not allowed in `execute` parameters
       ╭▸ 
    24 │ execute s((select 1));
       ╰╴           ━━━━━━━━
    error: subqueries are not allowed in check constraints
       ╭▸ 
    25 │ create domain dm as int check (value > (select 1));
       ╰╴                                        ━━━━━━━━
    error: subqueries are not allowed in partition key expressions
       ╭▸ 
    26 │ create table pt (a int) partition by range ((a + (select 1)));
       ╰╴                                                  ━━━━━━━━
    error: subqueries are not allowed in partition bounds
       ╭▸ 
    30 │   for values from ((select 1)) to (10);
       ╰╴                    ━━━━━━━━
    error: subqueries are not allowed in `default` expressions
       ╭▸ 
    31 │ create table d2 (a int default (1 + (select (select 1))));
       ╰╴                                     ━━━━━━━━━━━━━━━━━
    error: subqueries are not allowed in check constraints
       ╭▸ 
    33 │   a int check (a = any(select 1)),
       ╰╴                       ━━━━━━━━
    error: subqueries are not allowed in check constraints
       ╭▸ 
    34 │   b int check (b = any(array(select 1)))
       ╰╴                             ━━━━━━━━
    ");
}

#[test]
fn subquery_column_count() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
);
select (select 1, 2);
select 1 in (select 1, 2);
select 1 not in (select 1, 2);
select 1 = any(select 1, 2);
select 1 < all(select 1, 2);
select (1, 2) in (select 1, 2, 3);
select (1, 2, 3) in (select 1, 2);
select (1, 2) = (select 1, 2, 3);
select (1, 2) = any(select 1);
select array(select 1, 2);
select (select 1, 2) = (1, 2);
select 1 = (select 1, 2);
select (1, 2) is distinct from (select 1, 2);
select row(1) = (select 1, 2);
select 1 in ((select 1, 2), 3);
select a
from t
where
  (a, b) in (select * from t)
  and (a, b) = (select a, b from t)
  and (a, b) < any(select * from t)
  and a in (select a from t);
select (select a from t), array(select b from t), exists(select a, b from t);
update t set (a, b) = (select 1, 2);
select (select * from nope), 1 in (select * from nope);
"), @"
    error: subquery has 2 columns but 1 was expected
      ╭▸ 
    6 │ select (select 1, 2);
      ╰╴        ━━━━━━━━━━━
    error: subquery has 2 columns but 1 was expected
      ╭▸ 
    7 │ select 1 in (select 1, 2);
      ╰╴             ━━━━━━━━━━━
    error: subquery has 2 columns but 1 was expected
      ╭▸ 
    8 │ select 1 not in (select 1, 2);
      ╰╴                 ━━━━━━━━━━━
    error: subquery has 2 columns but 1 was expected
      ╭▸ 
    9 │ select 1 = any(select 1, 2);
      ╰╴               ━━━━━━━━━━━
    error: subquery has 2 columns but 1 was expected
       ╭▸ 
    10 │ select 1 < all(select 1, 2);
       ╰╴               ━━━━━━━━━━━
    error: subquery has 3 columns but 2 were expected
       ╭▸ 
    11 │ select (1, 2) in (select 1, 2, 3);
       ╰╴                  ━━━━━━━━━━━━━━
    error: subquery has 2 columns but 3 were expected
       ╭▸ 
    12 │ select (1, 2, 3) in (select 1, 2);
       ╰╴                     ━━━━━━━━━━━
    error: subquery has 3 columns but 2 were expected
       ╭▸ 
    13 │ select (1, 2) = (select 1, 2, 3);
       ╰╴                 ━━━━━━━━━━━━━━
    error: subquery has 1 column but 2 were expected
       ╭▸ 
    14 │ select (1, 2) = any(select 1);
       ╰╴                    ━━━━━━━━
    error: subquery has 2 columns but 1 was expected
       ╭▸ 
    15 │ select array(select 1, 2);
       ╰╴             ━━━━━━━━━━━
    error: subquery has 2 columns but 1 was expected
       ╭▸ 
    16 │ select (select 1, 2) = (1, 2);
       ╰╴        ━━━━━━━━━━━
    error: subquery has 2 columns but 1 was expected
       ╭▸ 
    17 │ select 1 = (select 1, 2);
       ╰╴            ━━━━━━━━━━━
    error: subquery has 2 columns but 1 was expected
       ╭▸ 
    18 │ select (1, 2) is distinct from (select 1, 2);
       ╰╴                                ━━━━━━━━━━━
    error: subquery has 2 columns but 1 was expected
       ╭▸ 
    19 │ select row(1) = (select 1, 2);
       ╰╴                 ━━━━━━━━━━━
    error: subquery has 2 columns but 1 was expected
       ╭▸ 
    20 │ select 1 in ((select 1, 2), 3);
       ╰╴              ━━━━━━━━━━━
    error: cannot find relation `nope`
       ╭▸ 
    30 │ select (select * from nope), 1 in (select * from nope);
       ╰╴                      ━━━━
    error: cannot find relation `nope`
       ╭▸ 
    30 │ select (select * from nope), 1 in (select * from nope);
       ╰╴                                                 ━━━━
    ");
}

#[test]
fn star_subquery_output_name() {
    assert_snapshot!(check("
create table u (c int);

select s.c from (select (select * from u)) as s;

select s.c from (select (table u)) as s;

select s.c from (select (table u order by c limit 1)) as s;

select s.c from (select (select * from u)::text) as s;

select s.c from (select (select * from u union select 1)) as s;
"), @"no diagnostics");
}

#[test]
fn star_subquery_from_expr_name() {
    assert_snapshot!(check("
create table u (c int);

select c.c from cast((select * from u) as int);

select c.c from cast((select * from u union select 1) as int);
"), @"no diagnostics");
}

#[test]
fn quantified_parenthesized_subquery() {
    assert_snapshot!(check("
create table t (a int);

select * from t where a = any((select 1));

select * from t where a = any((select array[1]));
"), @"
    error: cannot find operator `int4 = int4[]`
      ╭▸ 
    6 │ select * from t where a = any((select array[1]));
      │                         ━
      │
      ╰ help: consider adding explicit type casts
    ");
}

#[test]
fn quantified_anyarray_value() {
    assert_snapshot!(check("
select * from pg_stats where 'x' = any(most_common_vals);

create function f(a anyelement, b anyarray) returns bool
  language sql
  as 'select a = any (b)';
"), @"
    error: mismatched types for argument of `any`
      ╭▸ 
    2 │ select * from pg_stats where 'x' = any(most_common_vals);
      │                                        ━━━━━━━━━━━━━━━━
      │
      ╰ note: expected an array, found `anyarray`
    ");
}

#[test]
fn subquery_whole_row_reference() {
    assert_snapshot!(check("
select s + 1 from (select 1 as a) s;

select (s).a + 1, row_to_json(s), s = s, s is null, s::text
from (select 1 as a) s;

select count(s), array_agg(s) from (select 1 as a) s;

select s from (select 1 as a) s order by s;
"), @"
    error: cannot find operator `record + int4`
      ╭▸ 
    2 │ select s + 1 from (select 1 as a) s;
      │          ━
      │
      ╰ help: consider adding explicit type casts
    ");
}

#[test]
fn row_subquery_field_types() {
    assert_snapshot!(check("
create table t (
  a int,
  b text
);

select * from t where (a, b) in (select a, a from t);

select * from t where (a, b) in (select a, b from t);
"), @"
    error: cannot find operator `text = int4`
      ╭▸ 
    7 │ select * from t where (a, b) in (select a, a from t);
      │                                 ━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: consider adding explicit type casts
    ");
}
