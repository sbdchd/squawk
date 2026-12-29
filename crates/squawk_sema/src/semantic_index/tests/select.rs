use insta::assert_snapshot;

use super::check;

#[test]
fn star_expansion() {
    assert_snapshot!(check("
with t as (select 1 a), u as (select * from t)
select a, z from u;
"), @"
    error: cannot find column `z`
      ╭▸ 
    3 │ select a, z from u;
      │           ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    3 - select a, z from u;
    3 + select a, a from u;
      ╰╴
    ");
}

#[test]
fn qualified_column_unknown() {
    assert_snapshot!(check("
with t as (select 1 a)
select t.a, t.b, x.a from t;
"), @"
    error: cannot find column `t.b`
      ╭▸ 
    3 │ select t.a, t.b, x.a from t;
      │               ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    3 - select t.a, t.b, x.a from t;
    3 + select t.a, t.a, x.a from t;
      ╰╴
    error: table `x` is not in the `from` clause
      ╭▸ 
    3 │ select t.a, t.b, x.a from t;
      │                  ━
      ╰╴
    help: a relation with a similar name exists
      ╭╴
    3 - select t.a, t.b, x.a from t;
    3 + select t.a, t.b, t.a from t;
      ╰╴
    ");
}

#[test]
fn undefined_table_columns_are_not_reported() {
    assert_snapshot!(check("
select a, b, foo.c from foo join bar on foo.id = bar.id;
"), @"
    error: cannot find relation `foo`
      ╭▸ 
    2 │ select a, b, foo.c from foo join bar on foo.id = bar.id;
      ╰╴                        ━━━
    error: cannot find relation `bar`
      ╭▸ 
    2 │ select a, b, foo.c from foo join bar on foo.id = bar.id;
      ╰╴                                 ━━━
    ");
}

#[test]
fn undefined_table() {
    assert_snapshot!(check("
select * from t;
"), @"
    error: cannot find relation `t`
      ╭▸ 
    2 │ select * from t;
      ╰╴              ━
    ");
}

#[test]
fn ambiguous_column() {
    assert_snapshot!(check("
with a as (select 1 id), b as (select 2 id)
select id from a, b;
"), @"
    error: column `id` is ambiguous
      ╭▸ 
    3 │ select id from a, b;
      │        ━━
      │
      ├ note: `id` could refer to `a.id`
      ╰ note: `id` could also refer to `b.id`
    ");
}

#[test]
fn subquery_in_from() {
    assert_snapshot!(check("
select s.a, s.b from (select 1 a) s;
"), @"
    error: cannot find column `s.b`
      ╭▸ 
    2 │ select s.a, s.b from (select 1 a) s;
      │               ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    2 - select s.a, s.b from (select 1 a) s;
    2 + select s.a, s.a from (select 1 a) s;
      ╰╴
    ");
}

#[test]
fn from_alias_column_list() {
    assert_snapshot!(check("
with t as (select 1 a, 2 b)
select x.c, x.b, x.a from t as x(c);
"), @"
    error: cannot find column `x.a`
      ╭▸ 
    3 │ select x.c, x.b, x.a from t as x(c);
      │                    ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    3 - select x.c, x.b, x.a from t as x(c);
    3 + select x.c, x.b, x.c from t as x(c);
      ╰╴
    ");
}

#[test]
fn correlated_subquery() {
    assert_snapshot!(check("
with t as (select 1 a), u as (select 2 b)
select a from t where exists (select 1 from u where u.b = t.a and c = 1);
"), @"
    error: cannot find column `c`
      ╭▸ 
    3 │ select a from t where exists (select 1 from u where u.b = t.a and c = 1);
      │                                                                   ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    3 - select a from t where exists (select 1 from u where u.b = t.a and c = 1);
    3 + select a from t where exists (select 1 from u where u.b = t.a and b = 1);
      ╰╴
    ");
}

#[test]
fn order_by_output_name() {
    assert_snapshot!(check("
with t as (select 1 a)
select a as x from t order by x, a, y;
"), @"
    error: cannot find column `y`
      ╭▸ 
    3 │ select a as x from t order by x, a, y;
      │                                     ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    3 - select a as x from t order by x, a, y;
    3 + select a as x from t order by x, a, a;
      ╰╴
    ");
}

#[test]
fn distinct_on() {
    assert_snapshot!(check("
with t as (select 1 a, 2 b)
select distinct on (x, b, y) a as x from t order by x;
"), @"
    error: cannot find column `y`
      ╭▸ 
    3 │ select distinct on (x, b, y) a as x from t order by x;
      │                           ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    3 - select distinct on (x, b, y) a as x from t order by x;
    3 + select distinct on (x, b, a) a as x from t order by x;
      ╰╴
    ");
}

#[test]
fn compound_select_shares_with() {
    assert_snapshot!(check("
with t as (select 1 a)
select a from t union select b from t order by a;
"), @"
    error: cannot find column `b`
      ╭▸ 
    3 │ select a from t union select b from t order by a;
      │                              ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    3 - select a from t union select b from t order by a;
    3 + select a from t union select a from t order by a;
      ╰╴
    ");
}

#[test]
fn values_columns() {
    assert_snapshot!(check("
select column1, column3 from (values (1, 2)) v;
"), @"
    error: cannot find column `column3`
      ╭▸ 
    2 │ select column1, column3 from (values (1, 2)) v;
      │                 ━━━━━━━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    2 - select column1, column3 from (values (1, 2)) v;
    2 + select column1, column1 from (values (1, 2)) v;
      ╰╴
    ");
}

#[test]
fn function_names_are_not_columns() {
    assert_snapshot!(check("
with t as (select 1 a)
select count(a), now(), current_user from t;
"), @"no diagnostics");
}

#[test]
fn keyword_column_names() {
    assert_snapshot!(check("
create table users (name text, type text);
select name, type, value from users;
"), @"
    error: cannot find column `value`
      ╭▸ 
    3 │ select name, type, value from users;
      ╰╴                   ━━━━━
    ");
}

#[test]
fn from_alias_partial_column_list_unqualified() {
    assert_snapshot!(check("
with t as (
  select 1 a, 2 b, 3 c
)
select a, b, c, x, y from t as u (x, y);
"), @"
    error: cannot find column `a`
      ╭▸ 
    5 │ select a, b, c, x, y from t as u (x, y);
      │        ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    5 - select a, b, c, x, y from t as u (x, y);
    5 + select x, b, c, x, y from t as u (x, y);
      ╰╴
    error: cannot find column `b`
      ╭▸ 
    5 │ select a, b, c, x, y from t as u (x, y);
      │           ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    5 - select a, b, c, x, y from t as u (x, y);
    5 + select a, x, c, x, y from t as u (x, y);
      ╰╴
    ");
}

#[test]
fn select_for_update_of_unknown_relation() {
    assert_snapshot!(check("
create table t (a int);
select a from t as x for update of t;
"), @"
    error: table `t` is not in the `from` clause
      ╭▸ 
    3 │ select a from t as x for update of t;
      ╰╴                                   ━
    ");
}

#[test]
fn select_for_update_of_outer_relation() {
    assert_snapshot!(check("
create table t (a int);
create table u (b int);
select (select b from u for update of t) from t;
"), @"
    error: table `t` is not in the `from` clause
      ╭▸ 
    4 │ select (select b from u for update of t) from t;
      ╰╴                                      ━
    ");
}

#[test]
fn duplicate_from_source() {
    assert_snapshot!(check("
create schema s1;
create schema s2;
create table s1.t (a int);
create table s2.t (a int);
create table t (a int, b int);
select 1 from t, t;
select 1 from t x, t x;
select 1 from t join t using (a);
select 1 from s1.t, s2.t;
select 1 from (select 1) s, (select 2) s;
select 1 from (select 1), (select 2);
select 1 from generate_series(1, 2), generate_series(1, 2);
select 1 from (t x join t y using (a)) j, t j;
select 1 from (t x join t y using (a)) j, t x;
select 1 from t, lateral (select 1 from t) s;
with c as (select 1) select 1 from c, c;
"), @"
    error: table `t` specified more than once
      ╭▸ 
    7 │ select 1 from t, t;
      ╰╴                 ━
    error: table `x` specified more than once
      ╭▸ 
    8 │ select 1 from t x, t x;
      ╰╴                     ━
    error: table `t` specified more than once
      ╭▸ 
    9 │ select 1 from t join t using (a);
      ╰╴                     ━
    error: table `s` specified more than once
       ╭▸ 
    11 │ select 1 from (select 1) s, (select 2) s;
       ╰╴                                       ━
    error: table `generate_series` specified more than once
       ╭▸ 
    13 │ select 1 from generate_series(1, 2), generate_series(1, 2);
       ╰╴                                     ━━━━━━━━━━━━━━━━━━━━━
    error: table `j` specified more than once
       ╭▸ 
    14 │ select 1 from (t x join t y using (a)) j, t j;
       ╰╴                                            ━
    error: table `c` specified more than once
       ╭▸ 
    17 │ with c as (select 1) select 1 from c, c;
       ╰╴                                      ━
    ");
}

#[test]
fn values_lists_different_lengths() {
    assert_snapshot!(check("
values (1), (1, 2), (3);
values (1, 2), (3, 4);
"), @"
    error: `values` list has 2 entries but 1 was expected
      ╭▸ 
    2 │ values (1), (1, 2), (3);
      ╰╴            ━━━━━━
    ");
}

#[test]
fn compound_column_count_mismatch() {
    assert_snapshot!(check("
select 1 union select 1, 2;
select 1 intersect select 1, 2;
select 1, 2 except select 1;
select 1 union select 1 union all select 1, 2;
select 1 union (select 1, 2);
select 1 union values (1, 2);
select 1 union select 2;
select * from missing union select 1, 2;
"), @"
    error: `union` branch has 2 columns but 1 was expected
      ╭▸ 
    2 │ select 1 union select 1, 2;
      ╰╴               ━━━━━━━━━━━
    error: `intersect` branch has 2 columns but 1 was expected
      ╭▸ 
    3 │ select 1 intersect select 1, 2;
      ╰╴                   ━━━━━━━━━━━
    error: `except` branch has 1 column but 2 were expected
      ╭▸ 
    4 │ select 1, 2 except select 1;
      ╰╴                   ━━━━━━━━
    error: `union` branch has 2 columns but 1 was expected
      ╭▸ 
    5 │ select 1 union select 1 union all select 1, 2;
      ╰╴                                  ━━━━━━━━━━━
    error: `union` branch has 2 columns but 1 was expected
      ╭▸ 
    6 │ select 1 union (select 1, 2);
      ╰╴               ━━━━━━━━━━━━━
    error: `union` branch has 2 columns but 1 was expected
      ╭▸ 
    7 │ select 1 union values (1, 2);
      ╰╴               ━━━━━━━━━━━━━
    error: cannot find relation `missing`
      ╭▸ 
    9 │ select * from missing union select 1, 2;
      ╰╴              ━━━━━━━
    ");
}

#[test]
fn from_alias_column_count_mismatch() {
    assert_snapshot!(check("
create table t (a int, b int);
select * from t x (p, q, r);
select * from (select 1) x (p, q);
select * from (values (1)) x (p, q);
select * from (t join t u using (a)) j (p, q, r, s);
select * from generate_series(1, 2) g (a, b);
select * from json_each('{}') j (k, v, extra);
select * from t x (p, q);
select * from t x (p);
select * from generate_series(1, 2) with ordinality g (a, b);
select * from unnest(array[1], array[2]) u (a, b);
select * from (t join t u using (a)) j (p, q, r);
select * from missing x (p, q, r);
"), @"
    error: table `x` has 2 columns but 3 column names were specified
      ╭▸ 
    3 │ select * from t x (p, q, r);
      ╰╴                         ━
    error: table `x` has 1 column but 2 column names were specified
      ╭▸ 
    4 │ select * from (select 1) x (p, q);
      ╰╴                               ━
    error: table `x` has 1 column but 2 column names were specified
      ╭▸ 
    5 │ select * from (values (1)) x (p, q);
      ╰╴                                 ━
    error: join expression `j` has 3 columns but 4 column names were specified
      ╭▸ 
    6 │ select * from (t join t u using (a)) j (p, q, r, s);
      ╰╴                                                 ━
    error: table `g` has 1 column but 2 column names were specified
      ╭▸ 
    7 │ select * from generate_series(1, 2) g (a, b);
      ╰╴                                          ━
    error: table `j` has 2 columns but 3 column names were specified
      ╭▸ 
    8 │ select * from json_each('{}') j (k, v, extra);
      ╰╴                                       ━━━━━
    error: cannot find relation `missing`
       ╭▸ 
    14 │ select * from missing x (p, q, r);
       ╰╴              ━━━━━━━
    ");
}

#[test]
fn unresolved_qualified_column() {
    assert_snapshot!(check("
create table t (a int);
select t.nope from t;
select x.nope from t as x;
select public.t.nope from t;
select s.nope from (select 1 as a) as s;
with c as (select 1 as a) select c.nope from c;
comment on column t.nope is 'x';
update t as u set nope = 1;
insert into t (nope) values (1);
alter table t drop column nope;
alter table t drop column if exists nope;
"), @"
    error: cannot find column `t.nope`
      ╭▸ 
    3 │ select t.nope from t;
      ╰╴         ━━━━
    error: cannot find column `x.nope`
      ╭▸ 
    4 │ select x.nope from t as x;
      ╰╴         ━━━━
    error: cannot find column `t.nope`
      ╭▸ 
    5 │ select public.t.nope from t;
      ╰╴                ━━━━
    error: cannot find column `s.nope`
      ╭▸ 
    6 │ select s.nope from (select 1 as a) as s;
      ╰╴         ━━━━
    error: cannot find column `c.nope`
      ╭▸ 
    7 │ with c as (select 1 as a) select c.nope from c;
      ╰╴                                   ━━━━
    error: cannot find column `t.nope`
      ╭▸ 
    8 │ comment on column t.nope is 'x';
      ╰╴                    ━━━━
    error: cannot find column `t.nope`
      ╭▸ 
    9 │ update t as u set nope = 1;
      ╰╴                  ━━━━
    error: cannot find column `t.nope`
       ╭▸ 
    10 │ insert into t (nope) values (1);
       ╰╴               ━━━━
    error: cannot find column `t.nope`
       ╭▸ 
    11 │ alter table t drop column nope;
       ╰╴                          ━━━━
    ");
}

#[test]
fn unresolved_column_suggestion() {
    assert_snapshot!(check("
create table t (apple int, banana int, created_at int);
create table u (cherry int);
select app from t;
select appel from t;
select bananna from t;
select at_created from t;
select cheery from t, u;
select zzz from t;
select app from t as x;
select appl from t, t as t2;
"), @"
    error: cannot find column `app`
      ╭▸ 
    4 │ select app from t;
      │        ━━━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    4 │ select apple from t;
      ╰╴          ++
    error: cannot find column `appel`
      ╭▸ 
    5 │ select appel from t;
      │        ━━━━━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    5 - select appel from t;
    5 + select apple from t;
      ╰╴
    error: cannot find column `bananna`
      ╭▸ 
    6 │ select bananna from t;
      │        ━━━━━━━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    6 - select bananna from t;
    6 + select banana from t;
      ╰╴
    error: cannot find column `at_created`
      ╭▸ 
    7 │ select at_created from t;
      │        ━━━━━━━━━━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    7 - select at_created from t;
    7 + select created_at from t;
      ╰╴
    error: cannot find column `cheery`
      ╭▸ 
    8 │ select cheery from t, u;
      │        ━━━━━━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    8 - select cheery from t, u;
    8 + select cherry from t, u;
      ╰╴
    error: cannot find column `zzz`
      ╭▸ 
    9 │ select zzz from t;
      ╰╴       ━━━
    error: cannot find column `app`
       ╭▸ 
    10 │ select app from t as x;
       │        ━━━
       ╰╴
    help: a column with a similar name exists
       ╭╴
    10 │ select apple from t as x;
       ╰╴          ++
    error: cannot find column `appl`
       ╭▸ 
    11 │ select appl from t, t as t2;
       │        ━━━━
       ╰╴
    help: a column with a similar name exists
       ╭╴
    11 - select appl from t, t as t2;
    11 + select t.apple from t, t as t2;
       ╰╴
    ");
}

#[test]
fn similar_qualified_column() {
    assert_snapshot!(check("
create table users (id int, name text, email text);
select users.nme from users;
select u.emial from users u;
insert into users (id, emial) values (1, 'a');
update users set nme = 'b';
comment on column users.emial is 'x';
alter table users drop column name, drop column nme;
"), @"
    error: cannot find column `users.nme`
      ╭▸ 
    3 │ select users.nme from users;
      │              ━━━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    3 │ select users.name from users;
      ╰╴              +
    error: cannot find column `u.emial`
      ╭▸ 
    4 │ select u.emial from users u;
      │          ━━━━━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    4 - select u.emial from users u;
    4 + select u.email from users u;
      ╰╴
    error: cannot find column `users.emial`
      ╭▸ 
    5 │ insert into users (id, emial) values (1, 'a');
      │                        ━━━━━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    5 - insert into users (id, emial) values (1, 'a');
    5 + insert into users (id, email) values (1, 'a');
      ╰╴
    error: cannot find column `users.nme`
      ╭▸ 
    6 │ update users set nme = 'b';
      │                  ━━━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    6 │ update users set name = 'b';
      ╰╴                  +
    error: cannot find column `users.emial`
      ╭▸ 
    7 │ comment on column users.emial is 'x';
      │                         ━━━━━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    7 - comment on column users.emial is 'x';
    7 + comment on column users.email is 'x';
      ╰╴
    error: cannot find column `users.nme`
      ╭▸ 
    8 │ alter table users drop column name, drop column nme;
      ╰╴                                                ━━━
    ");
}

#[test]
fn common_type_mismatch() {
    assert_snapshot!(check("
create table t (
  a int,
  d date,
  m money
);

select case when true then a else 'x'::text end from t;
select case when true then 1 when false then now() else 2 end;
select case when true then 1 when false then 2 else 'x'::text end;
select case a when 1 then 1 else 'x'::text end from t;
select coalesce(a, 'x'::text) from t;
select greatest(1, true);
select least(1, 2.5, 'x'::text);
values (1), ('x'::text);
select array[1, 'x'::text];
select coalesce(m, 1) from t;
select coalesce('{}'::int[], array['x'::text]);
select array[[1], ['x'::text]];
select coalesce(1, row(1));
select case when true then t else row(1) end from t;

select coalesce(a, null, 'x') from t;
select case when true then 1 else 2.5 end;
select coalesce(1::int, 1::bigint);
select case when true then d else now() end from t;
select array[1, '2'];
insert into t values (1, now()), (2, null);
"), @"
    error: mismatched types in `case`
      ╭▸ 
    8 │ select case when true then a else 'x'::text end from t;
      │                                   ━━━━━━━━━
      │
      ╰ note: expected `int4`, found `text`
    error: mismatched types in `case`
      ╭▸ 
    9 │ select case when true then 1 when false then now() else 2 end;
      │                                              ━━━━━
      │
      ╰ note: expected `int4`, found `timestamptz`
    error: mismatched types in `case`
       ╭▸ 
    10 │ select case when true then 1 when false then 2 else 'x'::text end;
       │                                                     ━━━━━━━━━
       │
       ╰ note: expected `int4`, found `text`
    error: mismatched types in `case`
       ╭▸ 
    11 │ select case a when 1 then 1 else 'x'::text end from t;
       │                                  ━━━━━━━━━
       │
       ╰ note: expected `int4`, found `text`
    error: mismatched types in `coalesce`
       ╭▸ 
    12 │ select coalesce(a, 'x'::text) from t;
       │                    ━━━━━━━━━
       │
       ╰ note: expected `int4`, found `text`
    error: mismatched types in `greatest`
       ╭▸ 
    13 │ select greatest(1, true);
       │                    ━━━━
       │
       ╰ note: expected `int4`, found `bool`
    error: mismatched types in `least`
       ╭▸ 
    14 │ select least(1, 2.5, 'x'::text);
       │                      ━━━━━━━━━
       │
       ╰ note: expected `numeric`, found `text`
    error: mismatched types in `values`
       ╭▸ 
    15 │ values (1), ('x'::text);
       │              ━━━━━━━━━
       │
       ╰ note: expected `int4`, found `text`
    error: mismatched types in `array`
       ╭▸ 
    16 │ select array[1, 'x'::text];
       │                 ━━━━━━━━━
       │
       ╰ note: expected `int4`, found `text`
    error: mismatched types in `coalesce`
       ╭▸ 
    17 │ select coalesce(m, 1) from t;
       │                    ━
       │
       ╰ note: expected `money`, found `int4`
    error: mismatched types in `coalesce`
       ╭▸ 
    18 │ select coalesce('{}'::int[], array['x'::text]);
       │                              ━━━━━━━━━━━━━━━━
       │
       ╰ note: expected `int4[]`, found `text[]`
    error: mismatched types in `array`
       ╭▸ 
    19 │ select array[[1], ['x'::text]];
       │                   ━━━━━━━━━━━
       │
       ╰ note: expected `int4[]`, found `text[]`
    error: mismatched types in `coalesce`
       ╭▸ 
    20 │ select coalesce(1, row(1));
       │                    ━━━━━━
       │
       ╰ note: expected `int4`, found `record`
    error: mismatched types in `case`
       ╭▸ 
    21 │ select case when true then t else row(1) end from t;
       │                                   ━━━━━━
       │
       ╰ note: expected `t`, found `record`
    error: invalid input value `x` for type `int4`
       ╭▸ 
    23 │ select coalesce(a, null, 'x') from t;
       ╰╴                         ━━━
    ");
}

#[test]
fn set_operation_type_mismatch() {
    assert_snapshot!(check("
create table t (
  a int,
  n text
);
select a from t union select n from t;
select 1 union select 'a'::text;
select 'a' union select 1;
select null union select 1;
select 1 union select now();
select 1::int union select 1::bigint union select 'x'::text;
select 1 intersect select true;
select 1 except select 1.5;
select 'a'::varchar union select 'b'::text;
select '{}'::int[] union select array['x'::text];
select 1 union select row(1);
select x + 1 from (select 1 as x union select 1.5) s;
values (1) union values ('a'::text);
(select 1) union (select 'x'::text);
select 1, 'a' union select 2, 3;
"), @"
    error: mismatched types in `union`
      ╭▸ 
    6 │ select a from t union select n from t;
      │                              ━
      │
      ╰ note: expected `int4`, found `text`
    error: mismatched types in `union`
      ╭▸ 
    7 │ select 1 union select 'a'::text;
      │                       ━━━━━━━━━
      │
      ╰ note: expected `int4`, found `text`
    error: invalid input value `a` for type `int4`
      ╭▸ 
    8 │ select 'a' union select 1;
      ╰╴       ━━━
    error: mismatched types in `union`
       ╭▸ 
    10 │ select 1 union select now();
       │                       ━━━━━
       │
       ╰ note: expected `int4`, found `timestamptz`
    error: mismatched types in `union`
       ╭▸ 
    11 │ select 1::int union select 1::bigint union select 'x'::text;
       │                                                   ━━━━━━━━━
       │
       ╰ note: expected `int8`, found `text`
    error: mismatched types in `intersect`
       ╭▸ 
    12 │ select 1 intersect select true;
       │                           ━━━━
       │
       ╰ note: expected `int4`, found `bool`
    error: mismatched types in `union`
       ╭▸ 
    15 │ select '{}'::int[] union select array['x'::text];
       │                                 ━━━━━━━━━━━━━━━━
       │
       ╰ note: expected `int4[]`, found `text[]`
    error: mismatched types in `union`
       ╭▸ 
    16 │ select 1 union select row(1);
       │                       ━━━━━━
       │
       ╰ note: expected `int4`, found `record`
    error: mismatched types in `union`
       ╭▸ 
    18 │ values (1) union values ('a'::text);
       │                          ━━━━━━━━━
       │
       ╰ note: expected `int4`, found `text`
    error: mismatched types in `union`
       ╭▸ 
    19 │ (select 1) union (select 'x'::text);
       │                          ━━━━━━━━━
       │
       ╰ note: expected `int4`, found `text`
    error: invalid input value `a` for type `int4`
       ╭▸ 
    20 │ select 1, 'a' union select 2, 3;
       ╰╴          ━━━
    ");
}

#[test]
fn set_operation_unknown_literals_resolve_to_text() {
    assert_snapshot!(check("
select null union select null union select 1;
select null intersect select null union select 1;
select null except select null union select 1;
select null union select '1' union select 1;
select null union select null;

create view v as
  select null as x union select null;
select x + 1 from v;
"), @"
    error: mismatched types in `union`
      ╭▸ 
    2 │ select null union select null union select 1;
      │                                            ━
      │
      ╰ note: expected `text`, found `int4`
    error: mismatched types in `union`
      ╭▸ 
    3 │ select null intersect select null union select 1;
      │                                                ━
      │
      ╰ note: expected `text`, found `int4`
    error: mismatched types in `union`
      ╭▸ 
    4 │ select null except select null union select 1;
      │                                             ━
      │
      ╰ note: expected `text`, found `int4`
    error: mismatched types in `union`
      ╭▸ 
    5 │ select null union select '1' union select 1;
      │                                           ━
      │
      ╰ note: expected `text`, found `int4`
    error: cannot find operator `text + int4`
       ╭▸ 
    10 │ select x + 1 from v;
       │          ━
       ╰╴
    help: use `||` to concatenate strings
       ╭╴
    10 - select x + 1 from v;
    10 + select x || 1 from v;
       ╰╴
    ");
}

#[test]
fn all_null_array_is_text_array() {
    assert_snapshot!(check("
select array[null] = array[1];
select array[null] || array[1];
select array[null] = array[null];
select array[null] || array['a'];
"), @"
    error: cannot find operator `text[] = int4[]`
      ╭▸ 
    2 │ select array[null] = array[1];
      │                    ━
      │
      ╰ help: consider adding explicit type casts
    error: cannot find operator `text[] || int4[]`
      ╭▸ 
    3 │ select array[null] || array[1];
      │                    ━━
      │
      ╰ help: consider adding explicit type casts
    ");
}

#[test]
fn set_operation_values_literals_are_text() {
    assert_snapshot!(check("
values ('a') union select 1;
select 1 union values ('2');
select 1 union values ('2'), ('3');
with recursive r(n) as (
  values ('a') union all select 1 from r
)
select n from r;
select 1 union (select '2');
select 1 union select ('2');
"), @"
    error: mismatched types in `union`
      ╭▸ 
    2 │ values ('a') union select 1;
      │                           ━
      │
      ╰ note: expected `text`, found `int4`
    error: mismatched types in `union`
      ╭▸ 
    3 │ select 1 union values ('2');
      │                        ━━━
      │
      ╰ note: expected `int4`, found `text`
    error: mismatched types in `union`
      ╭▸ 
    4 │ select 1 union values ('2'), ('3');
      │                        ━━━
      │
      ╰ note: expected `int4`, found `text`
    error: mismatched types in `union`
      ╭▸ 
    6 │   values ('a') union all select 1 from r
      │                                 ━
      │
      ╰ note: expected `text`, found `int4`
    ");
}

#[test]
fn locking_clause_after_table_values_and_compound() {
    assert_snapshot!(check("
create table t (a int);
table t for update of t;
values (1) for update of t;
select union select for no key update of f;
"), @"
    error: `for update` cannot be applied to `values`
      ╭▸ 
    4 │ values (1) for update of t;
      ╰╴               ━━━━━━
    error: `for no key update` cannot be used with `union`
      ╭▸ 
    5 │ select union select for no key update of f;
      ╰╴                        ━━━━━━━━━━━━━
    error: table `f` is not in the `from` clause
      ╭▸ 
    5 │ select union select for no key update of f;
      ╰╴                                         ━
    ");
}

#[test]
fn locking_clause_values() {
    assert_snapshot!(check("
values (1) for update;

(values (1)) for share;

values (1) for read only;

select * from (values (1)) v for update;
"), @"
    error: `for update` cannot be applied to `values`
      ╭▸ 
    2 │ values (1) for update;
      ╰╴               ━━━━━━
    error: `for share` cannot be applied to `values`
      ╭▸ 
    4 │ (values (1)) for share;
      ╰╴                 ━━━━━
    ");
}

#[test]
fn locking_clause_unsupported_source() {
    assert_snapshot!(check("
create table c (y int, k int);
create table d (z int, k int);
select * from (c join d on true) as i for update of i;
select * from (c join d using (k) as u) for no key update of u;
select * from generate_series(1, 2) g for share of g;
with w as (select 1) select * from w for key share of w;
select * from (c join d on true) as i, (select 1) s for update of c, s;
"), @"
    error: `for update` cannot be applied to a join
      ╭▸ 
    4 │ select * from (c join d on true) as i for update of i;
      ╰╴                                                    ━
    error: `for no key update` cannot be applied to a join
      ╭▸ 
    5 │ select * from (c join d using (k) as u) for no key update of u;
      ╰╴                                                             ━
    error: `for share` cannot be applied to a function
      ╭▸ 
    6 │ select * from generate_series(1, 2) g for share of g;
      ╰╴                                                   ━
    error: `for key share` cannot be applied to a `with` query
      ╭▸ 
    7 │ with w as (select 1) select * from w for key share of w;
      ╰╴                                                      ━
    ");
}

#[test]
fn locking_clause_special_function_source() {
    assert_snapshot!(check("
create table t (a int);

select * from t, current_date x for update of x;

select * from t, current_user x for share of x;

select * from t, rows from (generate_series(1, 2)) x for update of x;

select *
from t,
  xmltable(
    '/r' passing '<r/>'
    columns
      a int
  ) x
for update of x;

select * from t, current_date x for update;
"), @"
    error: `for update` cannot be applied to a function
      ╭▸ 
    4 │ select * from t, current_date x for update of x;
      ╰╴                                              ━
    error: `for share` cannot be applied to a function
      ╭▸ 
    6 │ select * from t, current_user x for share of x;
      ╰╴                                             ━
    error: `for update` cannot be applied to a function
      ╭▸ 
    8 │ select * from t, rows from (generate_series(1, 2)) x for update of x;
      ╰╴                                                                   ━
    error: `for update` cannot be applied to a table function
       ╭▸ 
    17 │ for update of x;
       ╰╴              ━
    ");
}

#[test]
fn locking_clause_graph_table() {
    assert_snapshot!(check("
create table person (id int primary key);
create property graph g vertex tables (person);

select *
from person,
  graph_table(g match (p is person) columns (p.id as pid)) x
for update of x;

select *
from person,
  graph_table(g match (p is person) columns (p.id as pid)) x
for update;
"), @"
    error: `for update` cannot be applied to `graph_table`
      ╭▸ 
    8 │ for update of x;
      ╰╴              ━
    ");
}

#[test]
fn locking_clause_nullable_side() {
    assert_snapshot!(check("
create table t (a int);
create table u (b int);

select * from t left join u on a = b for update;

select * from t left join u on a = b for update of t;

select * from t left join u on a = b for update of u;

select * from t full join u on a = b for share of t;

select * from t right join u on a = b for no key update of u;

select * from t left join (select * from u) s on true for key share;

select * from t left join u on a = b for read only;

select * from t left join lateral (select * from u for update) s on true;
"), @"
    error: `for update` cannot be applied to the nullable side of an outer join
      ╭▸ 
    5 │ select * from t left join u on a = b for update;
      ╰╴                                         ━━━━━━
    error: `for update` cannot be applied to the nullable side of an outer join
      ╭▸ 
    9 │ select * from t left join u on a = b for update of u;
      ╰╴                                                   ━
    error: `for share` cannot be applied to the nullable side of an outer join
       ╭▸ 
    11 │ select * from t full join u on a = b for share of t;
       ╰╴                                                  ━
    error: `for key share` cannot be applied to the nullable side of an outer join
       ╭▸ 
    15 │ select * from t left join (select * from u) s on true for key share;
       ╰╴                                                          ━━━━━━━━━
    ");
}

#[test]
fn locking_clause_nullable_side_in_subquery() {
    assert_snapshot!(check("
create table t (a int);
create table u (b int);

select * from (select * from t left join u on true) s for update;

select *
from (select * from (select * from t left join u on true) s) x
for share;

select *
from (select * from t left join u on true limit 1) s,
t t3
for update of s;

select *
from (select * from t left join u on true limit 1) s,
t t3
for update of t3;

select * from (select * from t join u on true) s for update;
"), @"
    error: `for update` cannot be applied to the nullable side of an outer join
      ╭▸ 
    5 │ select * from (select * from t left join u on true) s for update;
      │                                                           ━━━━━━
      │
      ╰ note: the lock also applies to subqueries and views in `from`
    error: `for share` cannot be applied to the nullable side of an outer join
      ╭▸ 
    9 │ for share;
      │     ━━━━━
      │
      ╰ note: the lock also applies to subqueries and views in `from`
    error: `for update` cannot be applied to the nullable side of an outer join
       ╭▸ 
    14 │ for update of s;
       │               ━
       │
       ╰ note: the lock also applies to subqueries and views in `from`
    ");
}

#[test]
fn locking_clause_view() {
    assert_snapshot!(check("
create table t (a int);
create view vd as
  select distinct a from t;
create view vc as
  select count(*) from t;
create view vv as
  select * from vd;
create view vu as
  select a from t union select 1;
create view vp as
  select a from t;
create view vj as
  select * from t left join t t2 using (a);

select * from vd for update;

select * from vd x for update of x;

select * from vv for share;

select * from (select * from vc) s for update;

select * from vj for update;

select * from vu for update;

select * from vp for update;

select * from vd, t for update of t;
"), @"
    error: `for update` cannot be used with `distinct`
       ╭▸ 
    16 │ select * from vd for update;
       │                      ━━━━━━
       │
       ╰ note: the lock also applies to subqueries and views in `from`
    error: `for update` cannot be used with `distinct`
       ╭▸ 
    18 │ select * from vd x for update of x;
       │                                  ━
       │
       ╰ note: the lock also applies to subqueries and views in `from`
    error: `for share` cannot be used with `distinct`
       ╭▸ 
    20 │ select * from vv for share;
       │                      ━━━━━
       │
       ╰ note: the lock also applies to subqueries and views in `from`
    error: `for update` cannot be used with aggregate functions
       ╭▸ 
    22 │ select * from (select * from vc) s for update;
       │                                        ━━━━━━
       │
       ╰ note: the lock also applies to subqueries and views in `from`
    error: `for update` cannot be applied to the nullable side of an outer join
       ╭▸ 
    24 │ select * from vj for update;
       │                      ━━━━━━
       │
       ╰ note: the lock also applies to subqueries and views in `from`
    ");
}

#[test]
fn locking_clause_compound() {
    assert_snapshot!(check("
create table t (a int);

select a from t
union
select 1
for update;

select a from t
intersect
select 1
for share;

(select a from t except select 1) for update;

select * from (select a from t union all select 1) x for update;

select a from t union (select a from t for update);

select a from t
union
select 1
for read only;
"), @"
    error: `for update` cannot be used with `union`
      ╭▸ 
    7 │ for update;
      ╰╴    ━━━━━━
    error: `for share` cannot be used with `intersect`
       ╭▸ 
    12 │ for share;
       ╰╴    ━━━━━
    error: `for update` cannot be used with `except`
       ╭▸ 
    14 │ (select a from t except select 1) for update;
       ╰╴                                      ━━━━━━
    error: `for update` cannot be used with `union`
       ╭▸ 
    16 │ select * from (select a from t union all select 1) x for update;
       │                                                          ━━━━━━
       │
       ╰ note: the lock also applies to subqueries and views in `from`
    error: `for update` cannot be used with `union`
       ╭▸ 
    18 │ select a from t union (select a from t for update);
       ╰╴                                           ━━━━━━
    ");
}

#[test]
fn locking_clause_function_conflict() {
    assert_snapshot!(check("
create table t (a int);

select count(*) from t for update;

select row_number() over () from t for share;

select generate_series(1, 2) from t for update;

select a from t order by row_number() over () for update;

select * from (select count(*) from t) x for update;

select * from (select generate_series(1, 2) g from t) x for update;

select a, (select count(*) from t) from t for update;

select * from t, generate_series(1, 2) g for update of t;

select a from t where a in (select generate_series(1, 2)) for update;

select count(*) from t for read only;
"), @"
    error: `for update` cannot be used with aggregate functions
      ╭▸ 
    4 │ select count(*) from t for update;
      ╰╴                           ━━━━━━
    error: `for share` cannot be used with window functions
      ╭▸ 
    6 │ select row_number() over () from t for share;
      ╰╴                                       ━━━━━
    error: `for update` cannot be used with set-returning functions
      ╭▸ 
    8 │ select generate_series(1, 2) from t for update;
      ╰╴                                        ━━━━━━
    error: `for update` cannot be used with window functions
       ╭▸ 
    10 │ select a from t order by row_number() over () for update;
       ╰╴                                                  ━━━━━━
    error: `for update` cannot be used with aggregate functions
       ╭▸ 
    12 │ select * from (select count(*) from t) x for update;
       │                                              ━━━━━━
       │
       ╰ note: the lock also applies to subqueries and views in `from`
    error: `for update` cannot be used with set-returning functions
       ╭▸ 
    14 │ select * from (select generate_series(1, 2) g from t) x for update;
       │                                                             ━━━━━━
       │
       ╰ note: the lock also applies to subqueries and views in `from`
    ");
}

#[test]
fn locking_clause_conflict_in_subquery() {
    assert_snapshot!(check("
create table t (a int);
create table u (b int);

select * from (select distinct a from t) x for update;

select * from (select distinct a from t) x for update of x;

select * from (select * from (select a from t group by a) y) x for share;

select * from (select distinct a from t) x, u for update of u;

select * from (select a from t limit 1) x for update;

select * from (values (1)) v for update;

select * from (select distinct a from t) x for read only;

with w as (
  select distinct a from t
)
select * from w for update;
"), @"
    error: `for update` cannot be used with `distinct`
      ╭▸ 
    5 │ select * from (select distinct a from t) x for update;
      │                                                ━━━━━━
      │
      ╰ note: the lock also applies to subqueries and views in `from`
    error: `for update` cannot be used with `distinct`
      ╭▸ 
    7 │ select * from (select distinct a from t) x for update of x;
      │                                                          ━
      │
      ╰ note: the lock also applies to subqueries and views in `from`
    error: `for share` cannot be used with `group by`
      ╭▸ 
    9 │ select * from (select * from (select a from t group by a) y) x for share;
      │                                                                    ━━━━━
      │
      ╰ note: the lock also applies to subqueries and views in `from`
    ");
}

#[test]
fn locking_clause_conflict() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
);

select distinct a from t for update;

select distinct on (a) a from t for share;

select a from t group by a for no key update;

select count(*) from t having true for key share;

select a from t group by a for read only;

select a from t for update;
"), @"
    error: `for update` cannot be used with `distinct`
      ╭▸ 
    7 │ select distinct a from t for update;
      ╰╴                             ━━━━━━
    error: `for share` cannot be used with `distinct`
      ╭▸ 
    9 │ select distinct on (a) a from t for share;
      ╰╴                                    ━━━━━
    error: `for no key update` cannot be used with `group by`
       ╭▸ 
    11 │ select a from t group by a for no key update;
       ╰╴                               ━━━━━━━━━━━━━
    error: `for key share` cannot be used with `having`
       ╭▸ 
    13 │ select count(*) from t having true for key share;
       ╰╴                                       ━━━━━━━━━
    ");
}

#[test]
fn column_reference_in_limit() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
);
create table u (
  a int,
  c int
);

select a from t limit b;

select a from t offset t.b;

select a from t fetch first b rows only;

select a from t limit ctid::text::int;

select a from t join u using (a) limit a;

select a from t limit (select u.c from u where u.a = t.a);

select a from t limit (select count(*) from u);

select a from t where exists(select 1 from u limit t.b);
"), @"
    error: column references are not allowed in `limit`
       ╭▸ 
    11 │ select a from t limit b;
       ╰╴                      ━
    error: column references are not allowed in `offset`
       ╭▸ 
    13 │ select a from t offset t.b;
       ╰╴                         ━
    error: column references are not allowed in `limit`
       ╭▸ 
    15 │ select a from t fetch first b rows only;
       ╰╴                            ━
    error: column references are not allowed in `limit`
       ╭▸ 
    17 │ select a from t limit ctid::text::int;
       ╰╴                      ━━━━
    error: column references are not allowed in `limit`
       ╭▸ 
    19 │ select a from t join u using (a) limit a;
       ╰╴                                       ━
    error: column references are not allowed in `limit`
       ╭▸ 
    21 │ select a from t limit (select u.c from u where u.a = t.a);
       ╰╴                                                       ━
    ");
}

#[test]
fn values_star_expansion() {
    assert_snapshot!(check("
create table t (a int, b int);
select v.column3 from t, lateral (values (t.*, 5), (1, 2, 3)) v;
select * from t, lateral (values (t.*), (1)) v;
"), @"
    error: `values` list has 1 entry but 2 were expected
      ╭▸ 
    4 │ select * from t, lateral (values (t.*), (1)) v;
      ╰╴                                        ━━━
    ");
}

#[test]
fn system_columns() {
    assert_snapshot!(check("
create table t (a int);
create view v as
  select 1 a;
select tableoid, ctid, xmin, xmax, cmin, cmax from t;
select t.ctid, ctid = '(0,1)'::tid from t;
update t set a = 1 returning old.ctid, new.xmin, ctid;
select ctid from v;
select v.xmin from v;
select t.nosuch from t;
"), @"
    error: cannot find column `ctid`
      ╭▸ 
    8 │ select ctid from v;
      ╰╴       ━━━━
    error: cannot find column `v.xmin`
      ╭▸ 
    9 │ select v.xmin from v;
      ╰╴         ━━━━
    error: cannot find column `t.nosuch`
       ╭▸ 
    10 │ select t.nosuch from t;
       ╰╴         ━━━━━━
    ");
}

#[test]
fn table_order_by_collate() {
    assert_snapshot!(check(r#"
create table t (a text);
table t order by a collate "C";
"#), @"no diagnostics");
}

#[test]
fn schema_qualified_column_reference() {
    assert_snapshot!(check("
create schema s;
create table public.t (f1 int);
create table s.t (y1 int);
select * from s.t where exists (select 1 from t where s.t.y1 = t.f1);

create table s.u (a int);
create table public.u (b int);
select public.u.b from s.u, public.u;
select s.u.a from public.u, s.u;
select 1
from s.u
join public.u on public.u.b = s.u.a
where s.u.a = public.u.b;
"), @"no diagnostics");
}

#[test]
fn schema_qualified_column_unresolved_table() {
    assert_snapshot!(check("
select s.cpu.pc from s.cpu;

create schema s;
select s.cpu.pc from s.cpu;

insert into s.t values (1) returning s.t.*;
update s.t set a = 1 returning s.t.a;

create table s.u (a int);
insert into s.u values (1) returning s.u.*;
update s.u set a = 1 returning s.u.a;
"), @"
    error: cannot find schema `s`
      ╭▸ 
    2 │ select s.cpu.pc from s.cpu;
      ╰╴       ━
    error: cannot find schema `s`
      ╭▸ 
    2 │ select s.cpu.pc from s.cpu;
      ╰╴                     ━
    error: cannot find relation `cpu`
      ╭▸ 
    2 │ select s.cpu.pc from s.cpu;
      ╰╴                       ━━━
    error: cannot find relation `cpu`
      ╭▸ 
    5 │ select s.cpu.pc from s.cpu;
      ╰╴                       ━━━
    error: cannot find relation `t`
      ╭▸ 
    7 │ insert into s.t values (1) returning s.t.*;
      ╰╴              ━
    error: cannot find relation `t`
      ╭▸ 
    8 │ update s.t set a = 1 returning s.t.a;
      ╰╴         ━
    ");
}

#[test]
fn select_into_before_set_operation() {
    assert_snapshot!(check("
select 1 a into t union select 2;
select a from t;

select 1 a into t2 union all select 2 order by 1 limit 5;
select a from t2;

select 1 a into t3 except select 2;
select a from t3;

select 1 a into t4 intersect select 2;
select a from t4;
"), @"no diagnostics");
}

#[test]
fn qualifier_references_aliased_table() {
    assert_snapshot!(check("
create table users (id int);

select users.id from users u;
select users.id from users u, users v;
select usres.id from users u;
"), @"
    error: table `users` is not in the `from` clause
      ╭▸ 
    4 │ select users.id from users u;
      │        ━━━━━
      ╰╴
    help: reference the table alias instead
      ╭╴
    4 - select users.id from users u;
    4 + select u.id from users u;
      ╰╴
    error: table `users` is not in the `from` clause
      ╭▸ 
    5 │ select users.id from users u, users v;
      ╰╴       ━━━━━
    error: table `usres` is not in the `from` clause
      ╭▸ 
    6 │ select usres.id from users u;
      ╰╴       ━━━━━
    ");
}

#[test]
fn common_type_two_phase_and_in_unknowns() {
    assert_snapshot!(check("
create table parent (id int);
create table child1 () inherits (parent);
create table child2 () inherits (parent);

select case when true then child1 when false then child2 else parent end
from child1,
  child2,
  parent;
select case when true then child1 when false then parent else child2 end
from child1,
  child2,
  parent;
select coalesce(child1, child2, parent) from child1, child2, parent;
select array[child1, child2, parent] from child1, child2, parent;
select case when true then child1 else child2 end from child1, child2;

create type ca as (x int);
create type cb as (x int);
create type cc as (x int);
create function ca_to_cb(ca) returns cb
  language sql
  return row(1)::cb;
create function cb_to_cc(cb) returns cc
  language sql
  return row(1)::cc;
create cast (ca as cb) with function ca_to_cb(ca) as implicit;
create cast (cb as cc) with function cb_to_cc(cb) as implicit;
create table ct (
  a ca,
  b cb,
  c cc
);
select coalesce(a, b, c) from ct;

create function eq_pt_text(point, text) returns bool
  language sql
  return true;
create operator = (
  leftarg = point,
  rightarg = text,
  function = eq_pt_text
);
select point(1, 2) in ('(1,2)', '(3,4)');
"), @"
    error: mismatched types in `case`
       ╭▸ 
    16 │ select case when true then child1 else child2 end from child1, child2;
       │                            ━━━━━━
       │
       ╰ note: expected `child2`, found `child1`
    error: mismatched types in `coalesce`
       ╭▸ 
    34 │ select coalesce(a, b, c) from ct;
       │                 ━
       │
       ╰ note: expected `cc`, found `ca`
    error: cannot find operator `point = point`
       ╭▸ 
    44 │ select point(1, 2) in ('(1,2)', '(3,4)');
       │                    ━━
       │
       ╰ help: consider adding explicit type casts
    ");
}

#[test]
fn anyarray_sort_and_group() {
    assert_snapshot!(check("
select most_common_vals from pg_stats order by most_common_vals;

select most_common_vals from pg_stats group by most_common_vals;
"), @"
    error: cannot order by type `anyarray`
      ╭▸ 
    2 │ select most_common_vals from pg_stats order by most_common_vals;
      │                                                ━━━━━━━━━━━━━━━━
      │
      ╰ note: type `anyarray` has no ordering operator
    error: cannot group by type `anyarray`
      ╭▸ 
    4 │ select most_common_vals from pg_stats group by most_common_vals;
      │                                                ━━━━━━━━━━━━━━━━
      │
      ╰ note: type `anyarray` has no equality operator
    ");
}

#[test]
fn row_star_comparison_width() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
);

select * from t where row(t.*) = (1, 2);

select * from t where row(t.*) = (1, 2, 3);
"), @"
    error: row has 3 entries but 2 were expected
      ╭▸ 
    9 │ select * from t where row(t.*) = (1, 2, 3);
      ╰╴                                 ━━━━━━━━━
    ");
}

#[test]
fn misplaced_row_expansion() {
    assert_snapshot!(check("
create table t (
  a int,
  b text
);

select concat((t).*) from t;

select concat(t.*), (t).*, ((t).*), row((t).*) from t;

select row(((t).*)) from t;

values (((row(1, 'x')::t).*));

update t set (a, b) = row(((row(1, 'x')::t).*));
"), @"
    error: row expansion with `.*` is not allowed here
      ╭▸ 
    7 │ select concat((t).*) from t;
      ╰╴              ━━━━━
    ");
}

#[test]
fn misplaced_nested_row_expansion() {
    assert_snapshot!(check("
create type c as (
  x int,
  y text
);
create table t (a c);

select concat((t).a.*) from t;

select (t).a.* from t;
"), @"
    error: row expansion with `.*` is not allowed here
      ╭▸ 
    8 │ select concat((t).a.*) from t;
      ╰╴              ━━━━━━━
    ");
}

#[test]
fn qualified_special_keyword() {
    assert_snapshot!(check("
create table t (a int);
select t.current_date from t;
"), @"
    error: cannot find column `t.current_date`
      ╭▸ 
    3 │ select t.current_date from t;
      ╰╴         ━━━━━━━━━━━━
    ");
}

#[test]
fn star_without_from() {
    assert_snapshot!(check("
select *;
select * from generate_series(1, 2);
"), @"
    error: `select *` requires a `from` clause
      ╭▸ 
    2 │ select *;
      ╰╴       ━
    ");
}

#[test]
fn values_order_by_expression() {
    assert_snapshot!(check(r#"
values (1), (2) order by column1 + 1;
values (1), (2) order by -column1;
values (1), (2) order by abs(column1);
values (1, 'a'), (2, 'b') order by column2 || 'x';
values ('a'), ('b') order by column1 collate "C";
select * from (values (1), (2) order by column1 + 1) v;

create table t (a int);
insert into t values (1), (2) order by column1 + 1;

values (1) order by column2 + 1;
"#), @"
    error: cannot find column `column2`
       ╭▸ 
    12 │ values (1) order by column2 + 1;
       │                     ━━━━━━━
       ╰╴
    help: a column with a similar name exists
       ╭╴
    12 - values (1) order by column2 + 1;
    12 + values (1) order by column1 + 1;
       ╰╴
    ");
}

#[test]
fn compound_order_by_expression() {
    assert_snapshot!(check("
create table t (a int);

select a from t union select a from t order by a, (a), 1;

select a from t union select a from t order by a + 1;
select a from t except select a from t order by abs(a);
"), @"
    error: cannot order the result of a set operation by an expression
      ╭▸ 
    6 │ select a from t union select a from t order by a + 1;
      │                                                ━━━━━
      │
      ╰ help: order by an output column name or position instead
    error: cannot order the result of a set operation by an expression
      ╭▸ 
    7 │ select a from t except select a from t order by abs(a);
      │                                                 ━━━━━━
      │
      ╰ help: order by an output column name or position instead
    ");
}

#[test]
fn schema_qualified_reference_to_aliased_table() {
    assert_snapshot!(check("
create schema s;
create table s.cpu (pc int);
select s.cpu.pc from s.cpu as c;
"), @"
    error: table `cpu` is not in the `from` clause
      ╭▸ 
    4 │ select s.cpu.pc from s.cpu as c;
      │          ━━━
      ╰╴
    help: reference the table alias instead
      ╭╴
    4 - select s.cpu.pc from s.cpu as c;
    4 + select c.pc from s.cpu as c;
      ╰╴
    ");
}

#[test]
fn similar_qualifier_needs_column() {
    assert_snapshot!(check("
create table u (x int);
create table t (a int check (u.x > 0));
"), @"
    error: table `u` is not in the `from` clause
      ╭▸ 
    3 │ create table t (a int check (u.x > 0));
      ╰╴                             ━
    ");
}

#[test]
fn negative_limit() {
    assert_snapshot!(check("
select 1 limit -1;
select 1 offset -1;
select 1 fetch first -1 rows only;
select 1 limit (-2.5);

select 1 limit -0;
select 1 offset 0 limit 1;
"), @"
    error: `limit` must not be negative
      ╭▸ 
    2 │ select 1 limit -1;
      ╰╴               ━━
    error: `offset` must not be negative
      ╭▸ 
    3 │ select 1 offset -1;
      ╰╴                ━━
    error: `limit` must not be negative
      ╭▸ 
    4 │ select 1 fetch first -1 rows only;
      ╰╴                     ━━
    error: `limit` must not be negative
      ╭▸ 
    5 │ select 1 limit (-2.5);
      ╰╴               ━━━━━━
    ");
}

#[test]
fn ambiguous_table_reference() {
    assert_snapshot!(check("
create schema s;
create table t (a int);
create table s.t (a int);

select t.a from public.t, s.t;

select t.a from public.t, s.t x;
select s.t.a from public.t, s.t;
"), @"
    error: table reference `t` is ambiguous
      ╭▸ 
    6 │ select t.a from public.t, s.t;
      │        ━
      │
      ╰ help: give the tables distinct aliases
    ");
}

#[test]
fn limit_outside_bigint() {
    assert_snapshot!(check("
select 1 limit 1e30;
select 1 limit 9223372036854775808;
select 1 offset 1e19;

select 1 limit 9223372036854775807;
select 1 limit 1e18;
"), @"
    error: value `1e30` is out of range for type `int8`
      ╭▸ 
    2 │ select 1 limit 1e30;
      │                ━━━━
      │
      ╰ note: `int8` values range from -9223372036854775808 to 9223372036854775807
    error: value `9223372036854775808` is out of range for type `int8`
      ╭▸ 
    3 │ select 1 limit 9223372036854775808;
      │                ━━━━━━━━━━━━━━━━━━━
      │
      ╰ note: `int8` values range from -9223372036854775808 to 9223372036854775807
    error: value `1e19` is out of range for type `int8`
      ╭▸ 
    4 │ select 1 offset 1e19;
      │                 ━━━━
      │
      ╰ note: `int8` values range from -9223372036854775808 to 9223372036854775807
    ");
}

#[test]
fn qualified_lock_target() {
    assert_snapshot!(check("
create table t (a int);

select a from t for update of t.a;
select a from t for share of public.t;

select a from t for update of t;
"), @"
    error: `for update` must name unqualified tables
      ╭▸ 
    4 │ select a from t for update of t.a;
      │                               ━━━
      │
      ╰ help: use the table name or alias without a qualifier
    error: `for share` must name unqualified tables
      ╭▸ 
    5 │ select a from t for share of public.t;
      │                              ━━━━━━━━
      │
      ╰ help: use the table name or alias without a qualifier
    ");
}

#[test]
fn null_with_ties_count() {
    assert_snapshot!(check("
select 1 order by 1 fetch first null rows with ties;

select 1 order by 1 fetch first null rows only;
"), @"
    error: row count cannot be `null` with `with ties`
      ╭▸ 
    2 │ select 1 order by 1 fetch first null rows with ties;
      ╰╴                                ━━━━
    ");
}

#[test]
fn duplicate_xml_attributes() {
    assert_snapshot!(check("
select xmlelement(name x, xmlattributes(1 as a, 2 as a));
create table t (a int);
select xmlelement(name x, xmlattributes(t.a, 2 as a)) from t;

select xmlelement(name x, xmlattributes(1 as a, 2 as b));
"), @"
    error: xml attribute name `a` appears more than once
      ╭▸ 
    2 │ select xmlelement(name x, xmlattributes(1 as a, 2 as a));
      ╰╴                                                     ━
    error: xml attribute name `a` appears more than once
      ╭▸ 
    4 │ select xmlelement(name x, xmlattributes(t.a, 2 as a)) from t;
      ╰╴                                                  ━
    ");
}

#[test]
fn unnamed_xml_values() {
    assert_snapshot!(check("
select xmlforest(1 + 1);
select xmlelement(name x, xmlattributes(1 + 1));

create table t (a int);
select xmlforest(a, t.a as b, 1 as c), xmlelement(name x, xmlattributes(a)) from t;
"), @"
    error: unnamed xml element value must be a column reference
      ╭▸ 
    2 │ select xmlforest(1 + 1);
      │                  ━━━━━
      │
      ╰ help: name the value with `as`
    error: unnamed xml attribute value must be a column reference
      ╭▸ 
    3 │ select xmlelement(name x, xmlattributes(1 + 1));
      │                                         ━━━━━
      │
      ╰ help: name the value with `as`
    ");
}

#[test]
fn limit_offset_fetch_types() {
    assert_snapshot!(check("
select 1 limit true;
select 1 offset 'a'::text;
select 1 fetch first true rows only;

select 1 offset 1.5::numeric;
select 1 limit 1::int2;
select 1 limit '5';
select 1 limit null;
select 1 offset 2::int8;
"), @"
    error: `limit` must be of type `int8`, found `bool`
      ╭▸ 
    2 │ select 1 limit true;
      ╰╴               ━━━━
    error: `offset` must be of type `int8`, found `text`
      ╭▸ 
    3 │ select 1 offset 'a'::text;
      ╰╴                ━━━━━━━━━
    error: `limit` must be of type `int8`, found `bool`
      ╭▸ 
    4 │ select 1 fetch first true rows only;
      ╰╴                     ━━━━
    ");
}

#[test]
fn order_by_using_operator() {
    assert_snapshot!(check("
select g from generate_series(1, 3) g order by g using @>;
select g from generate_series(1, 3) g order by g using =;

select g from generate_series(1, 3) g order by g using <;
select g from generate_series(1, 3) g order by g using >;
select g from generate_series(1, 3) g order by g using operator(pg_catalog.<);
"), @"
    error: cannot find operator `int4 @> int4`
      ╭▸ 
    2 │ select g from generate_series(1, 3) g order by g using @>;
      │                                                        ━━
      │
      ╰ help: consider adding explicit type casts
    error: operator `=` is not a valid ordering operator
      ╭▸ 
    3 │ select g from generate_series(1, 3) g order by g using =;
      │                                                        ━
      │
      ╰ help: ordering operators must be the `<` or `>` member of a btree operator family
    ");
}

#[test]
fn tablesample_on_view_or_cte() {
    assert_snapshot!(check("
create view v as select 1 as a;
select * from v tablesample system (10);
with c as (select 1) select * from c tablesample system (10);

create table t (a int);
select * from t tablesample system (10);
"), @"
    error: `tablesample` can only be applied to tables and materialized views
      ╭▸ 
    3 │ select * from v tablesample system (10);
      ╰╴                ━━━━━━━━━━━━━━━━━━━━━━━
    error: `tablesample` can only be applied to tables and materialized views
      ╭▸ 
    4 │ with c as (select 1) select * from c tablesample system (10);
      ╰╴                                     ━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn except_intersect_all_without_equality() {
    assert_snapshot!(check("
select null::point except all select null::point;
select null::json except all select null::json;
select null::point intersect all select null::point;

select null::point union all select null::point;
"), @"
    error: cannot use `except` with type `point`
      ╭▸ 
    2 │ select null::point except all select null::point;
      │                    ━━━━━━━━━━
      │
      ╰ note: type `point` has no equality operator
    error: cannot use `except` with type `json`
      ╭▸ 
    3 │ select null::json except all select null::json;
      │                   ━━━━━━━━━━
      │
      ╰ note: type `json` has no equality operator
    error: cannot use `intersect` with type `point`
      ╭▸ 
    4 │ select null::point intersect all select null::point;
      │                    ━━━━━━━━━━━━━
      │
      ╰ note: type `point` has no equality operator
    ");
}
