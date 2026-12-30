use insta::assert_snapshot;

use super::check;

#[test]
fn create_aggregate_function_checks() {
    assert_snapshot!(check("
create function s(int, int) returns bigint
  language sql
  as $$ select 1::bigint $$;
create aggregate a(int) (
  sfunc = s,
  stype = int
);

create function s2(bigint, int) returns bigint
  language sql
  strict
  as $$ select $1 + $2 $$;
create aggregate a2(int) (
  sfunc = s2,
  stype = bigint
);
create aggregate a2b(int) (
  sfunc = s2,
  stype = bigint,
  initcond = '0'
);

create function s3(anyelement, int) returns anyelement
  language sql
  as $$ select $1 $$;
create aggregate a3(int) (
  sfunc = s3,
  stype = anyelement
);

create function fin(int) returns setof int
  language sql
  as $$ select $1 $$;
create aggregate a4(int) (
  sfunc = int4pl,
  stype = int,
  finalfunc = fin
);

create aggregate ok(int) (
  sfunc = int4pl,
  stype = int
);
"), @"
    error: transition function `s` returns `int8`, but the state type is `int4`
      ╭▸ 
    6 │   sfunc = s,
      ╰╴          ━
    error: strict transition function `s2` has no `initcond`, but the state type differs from the input type
       ╭▸ 
    15 │   sfunc = s2,
       │           ━━
       │
       ╰ help: add an `initcond`
    error: cannot determine the transition type from the aggregate inputs
       ╭▸ 
    29 │   stype = anyelement
       ╰╴  ━━━━━━━━━━━━━━━━━━
    error: final function `fin` cannot return a set
       ╭▸ 
    38 │   finalfunc = fin
       ╰╴              ━━━
    ");
}

#[test]
fn percentile_out_of_range() {
    assert_snapshot!(check("
create table t (a int);
select percentile_cont(1.5) within group (order by a) from t;
select percentile_disc(-0.1) within group (order by a) from t;
select percentile_cont(array[0.5, 2]) within group (order by a) from t;
select
  percentile_cont(0.5) within group (order by a),
  percentile_cont(1) within group (order by a)
from t;
"), @"
    error: percentile `1.5` is not between 0 and 1
      ╭▸ 
    3 │ select percentile_cont(1.5) within group (order by a) from t;
      ╰╴                       ━━━
    error: percentile `-0.1` is not between 0 and 1
      ╭▸ 
    4 │ select percentile_disc(-0.1) within group (order by a) from t;
      ╰╴                       ━━━━
    error: percentile `2` is not between 0 and 1
      ╭▸ 
    5 │ select percentile_cont(array[0.5, 2]) within group (order by a) from t;
      ╰╴                                  ━
    ");
}

#[test]
fn aggregate_syntax_on_plain_function() {
    assert_snapshot!(check("
select lower('a' order by 1);
select lower(distinct 'a');
select lower('a') filter (where true);
select lower('a') over ();

select count(distinct 1);
select sum(1) over ();
select row_number() over ();
"), @"
    error: cannot use `order by` with `lower` because it is not an aggregate function
      ╭▸ 
    2 │ select lower('a' order by 1);
      ╰╴                 ━━━━━━━━━━
    error: cannot use `distinct` with `lower` because it is not an aggregate function
      ╭▸ 
    3 │ select lower(distinct 'a');
      ╰╴             ━━━━━━━━
    error: cannot use `filter` with `lower` because it is not an aggregate function
      ╭▸ 
    4 │ select lower('a') filter (where true);
      ╰╴                  ━━━━━━━━━━━━━━━━━━━
    error: cannot use `over` with `lower` because it is not an aggregate or window function
      ╭▸ 
    5 │ select lower('a') over ();
      ╰╴                  ━━━━━━━
    ");
}

#[test]
fn create_aggregate_attributes() {
    assert_snapshot!(check("
create function add(int, int) returns int language sql return $1 + $2;
create function fin(int) returns numeric language sql return $1;
create aggregate s(int) (sfunc = add, stype = int, finalfunc = fin, combinefunc = add, initcond = '0');
create aggregate bad(int) (sfunc = nope, stype = nope_type, finalfunc = add, sortop = <);
create aggregate old (basetype = int, sfunc = add, stype = int);
select s(1);
"), @"
    error: cannot find function `nope`
      ╭▸ 
    5 │ create aggregate bad(int) (sfunc = nope, stype = nope_type, finalfunc = add, sortop = <);
      ╰╴                                   ━━━━
    error: cannot find type `nope_type`
      ╭▸ 
    5 │ create aggregate bad(int) (sfunc = nope, stype = nope_type, finalfunc = add, sortop = <);
      ╰╴                                                 ━━━━━━━━━
    error: cannot find function `add`
      ╭▸ 
    5 │ create aggregate bad(int) (sfunc = nope, stype = nope_type, finalfunc = add, sortop = <);
      ╰╴                                                                        ━━━
    ");
}

#[test]
fn create_aggregate_finalfunc_extra_false() {
    assert_snapshot!(check("
create aggregate a1(int) (
  sfunc = int4pl,
  stype = int,
  finalfunc = abs,
  finalfunc_extra = false,
  initcond = '0'
);
create aggregate a2(int) (
  sfunc = int4pl,
  stype = int,
  finalfunc = abs,
  finalfunc_extra = 'false',
  initcond = '0'
);
create aggregate a3(int) (
  sfunc = int4pl,
  stype = int,
  finalfunc = abs,
  finalfunc_extra = off,
  initcond = '0'
);
create aggregate a4(int) (
  sfunc = int4pl,
  stype = int,
  msfunc = int4pl,
  minvfunc = int4mi,
  mstype = int,
  mfinalfunc = abs,
  mfinalfunc_extra = false,
  initcond = '0',
  minitcond = '0'
);
create aggregate a5(int) (
  sfunc = int4pl,
  stype = int,
  finalfunc = abs,
  finalfunc_extra = true,
  initcond = '0'
);
"), @"
    error: cannot find function `abs`
       ╭▸ 
    37 │   finalfunc = abs,
       ╰╴              ━━━
    ");
}

#[test]
fn create_aggregate_finalfunc_extra() {
    assert_snapshot!(check("
create function sfn(internal, int) returns internal language c as 'x';
create function ffn(internal, int) returns int language c as 'x';
create aggregate a(int) (sfunc = sfn, stype = internal, finalfunc = ffn, finalfunc_extra);
create aggregate b(int) (sfunc = sfn, stype = internal, finalfunc = ffn);
"), @"
    error: cannot find function `ffn`
      ╭▸ 
    5 │ create aggregate b(int) (sfunc = sfn, stype = internal, finalfunc = ffn);
      ╰╴                                                                    ━━━
    ");
}

#[test]
fn create_ordered_set_aggregate() {
    assert_snapshot!(check("
create function sfn(internal, text) returns internal language c as 'x';
create function ffn(internal, float8) returns text language c as 'x';
create aggregate pct(float8 order by text) (sfunc = sfn, stype = internal, finalfunc = ffn);
"), @"no diagnostics");
}

#[test]
fn ordered_set_aggregate_identity() {
    assert_snapshot!(check("
create function sfn(internal, text) returns internal language c as 'x';
create function sfn1(internal, float8) returns internal language c as 'x';
create function sfn2(internal, float8, text) returns internal language c as 'x';
create function ffn(internal, float8) returns text language c as 'x';
create aggregate pct(float8 order by text) (sfunc = sfn, stype = internal, finalfunc = ffn);
create aggregate pct(float8) (sfunc = sfn1, stype = internal);
create aggregate pct(float8, text) (sfunc = sfn2, stype = internal);
"), @"
    error: function `pct` with the same argument types already exists
      ╭▸ 
    8 │ create aggregate pct(float8, text) (sfunc = sfn2, stype = internal);
      ╰╴                 ━━━
    ");
}

#[test]
fn drop_ordered_set_aggregate() {
    assert_snapshot!(check("
create function sfn(internal, text) returns internal language c as 'x';
create function ffn(internal, float8) returns text language c as 'x';
create aggregate pct(float8 order by text) (sfunc = sfn, stype = internal, finalfunc = ffn);
drop aggregate pct(float8);
drop aggregate pct(float8 order by text);
drop aggregate pct(float8 order by text);
create aggregate pct(float8 order by text) (sfunc = sfn, stype = internal, finalfunc = ffn);
alter aggregate pct(float8, text) rename to pct2;
drop aggregate pct2(float8, text);
"), @"
    error: cannot find aggregate `pct(float8)`
      ╭▸ 
    5 │ drop aggregate pct(float8);
      ╰╴               ━━━
    error: cannot find aggregate `pct(float8, text)`
      ╭▸ 
    7 │ drop aggregate pct(float8 order by text);
      ╰╴               ━━━
    ");
}

#[test]
fn ordered_set_aggregate_call() {
    assert_snapshot!(check("
create function sfn(internal, text) returns internal language c as 'x';
create function ffn(internal, float8) returns text language c as 'x';
create aggregate pct(float8 order by text) (sfunc = sfn, stype = internal, finalfunc = ffn);
create table t (a text, b int);
select pct(0.5) within group (order by a) from t;
select pct(0.5) within group (order by nope) from t;
"), @"
    error: cannot find column `nope`
      ╭▸ 
    7 │ select pct(0.5) within group (order by nope) from t;
      ╰╴                                       ━━━━
    ");
}

#[test]
fn old_style_aggregate_params() {
    assert_snapshot!(check(r#"
create function add(int, int) returns int language sql return $1 + $2;
create aggregate old (basetype = int, sfunc = add, stype = int);
create aggregate cnt (basetype = "any", sfunc = int8inc, stype = int8);
select old(1), cnt(*);
select old(1, 2);
drop aggregate old(int);
drop aggregate cnt(*);
select old(1), cnt(*);
create aggregate old (basetype = int, sfunc = add, stype = int);
create aggregate old(int) (sfunc = add, stype = int);
"#), @"
    error: function `old` takes 1 argument but 2 arguments were supplied
      ╭▸ 
    6 │ select old(1, 2);
      ╰╴       ━━━
    error: cannot find function `old(int4)`
      ╭▸ 
    9 │ select old(1), cnt(*);
      │        ━━━
      ╰╴
    help: a function with a similar name exists
      ╭╴
    9 - select old(1), cnt(*);
    9 + select oid(1), cnt(*);
      ╰╴
    error: cannot find function `cnt()`
      ╭▸ 
    9 │ select old(1), cnt(*);
      │                ━━━
      ╰╴
    help: a function with a similar name exists
      ╭╴
    9 - select old(1), cnt(*);
    9 + select old(1), cot(*);
      ╰╴
    error: function `old` with the same argument types already exists
       ╭▸ 
    11 │ create aggregate old(int) (sfunc = add, stype = int);
       ╰╴                 ━━━
    ");
}

#[test]
fn drop_aggregate() {
    assert_snapshot!(check("
create function add(int, int) returns int language sql return $1 + $2;
create aggregate s(int) (sfunc = add, stype = int);
create aggregate c(*) (sfunc = int8inc, stype = int8);
drop function s(int);
drop aggregate s(int), c(*);
select s(1), c();
drop aggregate s(int);
drop aggregate if exists s(int);
drop aggregate add(int, int);
"), @"
    error: `s` is an aggregate
      ╭▸ 
    5 │ drop function s(int);
      │               ━
      ╰╴
    help: use `drop aggregate` to drop an aggregate
      ╭╴
    5 - drop function s(int);
    5 + drop aggregate s(int);
      ╰╴
    error: cannot find function `s(int4)`
      ╭▸ 
    7 │ select s(1), c();
      ╰╴       ━
    error: cannot find function `c()`
      ╭▸ 
    7 │ select s(1), c();
      ╰╴             ━
    error: cannot find aggregate `s(int4)`
      ╭▸ 
    8 │ drop aggregate s(int);
      ╰╴               ━
    error: `add` is a function, not an aggregate
       ╭▸ 
    10 │ drop aggregate add(int, int);
       ╰╴               ━━━
    ");
}

#[test]
fn alter_aggregate() {
    assert_snapshot!(check("
create schema x;
create function add(int, int) returns int language sql return $1 + $2;
create aggregate s(int) (sfunc = add, stype = int);
alter aggregate s(int) rename to t;
select s(1);
select t(1);
alter aggregate t(int) set schema x;
select x.t(1);
alter aggregate x.t(int) owner to nope;
alter aggregate add(int, int) rename to y;
"), @"
    error: cannot find function `s(int4)`
      ╭▸ 
    6 │ select s(1);
      │        ━
      ╰╴
    help: a function with a similar name exists
      ╭╴
    6 - select s(1);
    6 + select t(1);
      ╰╴
    error: cannot find role `nope`
       ╭▸ 
    10 │ alter aggregate x.t(int) owner to nope;
       ╰╴                                  ━━━━
    error: `add` is a function, not an aggregate
       ╭▸ 
    11 │ alter aggregate add(int, int) rename to y;
       ╰╴                ━━━
    ");
}

#[test]
fn aggregate_not_allowed() {
    assert_snapshot!(check("
create table t (a int);
select 1 from t where count(*) > 1;
select 1 from t join t u on count(*) > 1;
select 1 from t group by count(*);
select count(*) filter (where count(*) > 1) from t;
select sum(1) over (rows between count(*) preceding and current row) from t;
select 1 from t limit count(*);
select 1 from t offset count(*);
values (count(*));
insert into t values (count(*));
insert into t values (1) returning count(*);
update t set a = count(*);
delete from t where count(*) > 1;
select * from t, generate_series(1, count(*));
merge into t using t u on t.a = u.a when matched and count(*) > 1 then do nothing;
merge into t using t u on count(*) > 1 when matched then do nothing;
merge into t using t u on t.a = u.a when matched then update set a = count(*);
merge into t using t u on t.a = u.a when not matched then insert values (count(*));
select 1 from t where exists (select 1 from t u where count(u.a) > 1);
select * from t tablesample bernoulli (count(*));
select * from t tablesample bernoulli (1) repeatable (count(*));
prepare pp(bigint) as select $1;
execute pp(count(*));
"), @"
    error: aggregates are not allowed in `where`
      ╭▸ 
    3 │ select 1 from t where count(*) > 1;
      ╰╴                      ━━━━━━━━
    error: aggregates are not allowed in `join` conditions
      ╭▸ 
    4 │ select 1 from t join t u on count(*) > 1;
      ╰╴                            ━━━━━━━━
    error: aggregates are not allowed in `group by`
      ╭▸ 
    5 │ select 1 from t group by count(*);
      ╰╴                         ━━━━━━━━
    error: aggregates are not allowed in `filter`
      ╭▸ 
    6 │ select count(*) filter (where count(*) > 1) from t;
      ╰╴                              ━━━━━━━━
    error: aggregates are not allowed in window `rows`
      ╭▸ 
    7 │ select sum(1) over (rows between count(*) preceding and current row) from t;
      ╰╴                                 ━━━━━━━━
    error: aggregates are not allowed in `limit`
      ╭▸ 
    8 │ select 1 from t limit count(*);
      ╰╴                      ━━━━━━━━
    error: aggregates are not allowed in `offset`
      ╭▸ 
    9 │ select 1 from t offset count(*);
      ╰╴                       ━━━━━━━━
    error: aggregates are not allowed in `values`
       ╭▸ 
    10 │ values (count(*));
       ╰╴        ━━━━━━━━
    error: aggregates are not allowed in `values`
       ╭▸ 
    11 │ insert into t values (count(*));
       ╰╴                      ━━━━━━━━
    error: aggregates are not allowed in `returning`
       ╭▸ 
    12 │ insert into t values (1) returning count(*);
       ╰╴                                   ━━━━━━━━
    error: aggregates are not allowed in `update`
       ╭▸ 
    13 │ update t set a = count(*);
       ╰╴                 ━━━━━━━━
    error: aggregates are not allowed in `where`
       ╭▸ 
    14 │ delete from t where count(*) > 1;
       ╰╴                    ━━━━━━━━
    error: aggregates are not allowed in functions in `from`
       ╭▸ 
    15 │ select * from t, generate_series(1, count(*));
       ╰╴                                    ━━━━━━━━
    error: aggregates are not allowed in `merge when` conditions
       ╭▸ 
    16 │ merge into t using t u on t.a = u.a when matched and count(*) > 1 then do nothing;
       ╰╴                                                     ━━━━━━━━
    error: aggregates are not allowed in `join` conditions
       ╭▸ 
    17 │ merge into t using t u on count(*) > 1 when matched then do nothing;
       ╰╴                          ━━━━━━━━
    error: aggregates are not allowed in `update`
       ╭▸ 
    18 │ merge into t using t u on t.a = u.a when matched then update set a = count(*);
       ╰╴                                                                     ━━━━━━━━
    error: aggregates are not allowed in `merge insert` values
       ╭▸ 
    19 │ merge into t using t u on t.a = u.a when not matched then insert values (count(*));
       ╰╴                                                                         ━━━━━━━━
    error: aggregates are not allowed in `where`
       ╭▸ 
    20 │ select 1 from t where exists (select 1 from t u where count(u.a) > 1);
       ╰╴                                                      ━━━━━━━━━━
    error: aggregates are not allowed in functions in `from`
       ╭▸ 
    21 │ select * from t tablesample bernoulli (count(*));
       ╰╴                                       ━━━━━━━━
    error: aggregates are not allowed in functions in `from`
       ╭▸ 
    22 │ select * from t tablesample bernoulli (1) repeatable (count(*));
       ╰╴                                                      ━━━━━━━━
    error: aggregates are not allowed in `execute` parameters
       ╭▸ 
    24 │ execute pp(count(*));
       ╰╴           ━━━━━━━━
    ");
}

#[test]
fn aggregate_allowed() {
    assert_snapshot!(check("
create table t (a int);
select count(*) from t having count(*) > 1;
select count(*) from t order by count(*);
select distinct on (count(*)) 1 from t;
select row_number() over (partition by count(*)) from t;
select 1 from t where (select count(*) from t u) > 1;
select 1 from t where t.a in (select count(*) from t u);
insert into t select count(*) from t;
select array_agg(a) filter (where a > 1) from t;
select 1 from t group by a having exists (select 1 from t u where count(t.a) > 1);
select sum(count(*)) over () from t;
select sum((select sum(a) from t u)) from t;
"), @"no diagnostics");
}

#[test]
fn nested_aggregate() {
    assert_snapshot!(check("
create table t (a int);
select sum(sum(1)) from t;
select string_agg(a::text, ',' order by count(*)) from t;
select percentile_cont(0.5) within group (order by count(*)) from t;
select sum(row_number() over ()) from t;
select max(sum(count(*)) over ()) from t;
select sum(abs(sum(1))) from t;
select 1 from t having sum(sum(1)) > 1;
select sum(sum(sum(1))) from t;
select sum(sum(1) + sum(2)) from t;
"), @"
    error: aggregates cannot be nested
      ╭▸ 
    3 │ select sum(sum(1)) from t;
      ╰╴           ━━━━━━
    error: aggregates cannot be nested
      ╭▸ 
    4 │ select string_agg(a::text, ',' order by count(*)) from t;
      ╰╴                                        ━━━━━━━━
    error: aggregates cannot be nested
      ╭▸ 
    5 │ select percentile_cont(0.5) within group (order by count(*)) from t;
      ╰╴                                                   ━━━━━━━━
    error: aggregates cannot contain window functions
      ╭▸ 
    6 │ select sum(row_number() over ()) from t;
      ╰╴           ━━━━━━━━━━━━━━━━━━━━
    error: aggregates cannot contain window functions
      ╭▸ 
    7 │ select max(sum(count(*)) over ()) from t;
      ╰╴           ━━━━━━━━━━━━━━━━━━━━━
    error: aggregates cannot be nested
      ╭▸ 
    8 │ select sum(abs(sum(1))) from t;
      ╰╴               ━━━━━━
    error: aggregates cannot be nested
      ╭▸ 
    9 │ select 1 from t having sum(sum(1)) > 1;
      ╰╴                           ━━━━━━
    error: aggregates cannot be nested
       ╭▸ 
    10 │ select sum(sum(sum(1))) from t;
       ╰╴               ━━━━━━
    error: aggregates cannot be nested
       ╭▸ 
    11 │ select sum(sum(1) + sum(2)) from t;
       ╰╴           ━━━━━━
    ");
}

#[test]
fn aggregate_not_allowed_in_targets() {
    assert_snapshot!(check("
create table t (a int primary key default 0, b int[]);
insert into t (b[count(*)]) values (array[1]);
update t set b[count(*)] = 1;
merge into t using t u on t.a = u.a when matched then update set b[count(*)] = 1;
merge into t using t u on t.a = u.a when not matched then insert (b[count(*)]) values (1);
insert into t values (1) on conflict (a) do update set b[count(*)] = 1;
insert into t values (1) on conflict ((a + count(*))) do nothing;
insert into t values (1) on conflict (a) where count(*) > 1 do nothing;
"), @"
    error: aggregates are not allowed in `insert`
      ╭▸ 
    3 │ insert into t (b[count(*)]) values (array[1]);
      ╰╴                 ━━━━━━━━
    error: mismatched types for column `b`
      ╭▸ 
    3 │ insert into t (b[count(*)]) values (array[1]);
      │                                     ━━━━━━━━
      │
      ╰ note: expected `int4`, found `int4[]`
    error: aggregates are not allowed in `update`
      ╭▸ 
    4 │ update t set b[count(*)] = 1;
      ╰╴               ━━━━━━━━
    error: aggregates are not allowed in `update`
      ╭▸ 
    5 │ merge into t using t u on t.a = u.a when matched then update set b[count(*)] = 1;
      ╰╴                                                                   ━━━━━━━━
    error: aggregates are not allowed in `insert`
      ╭▸ 
    6 │ merge into t using t u on t.a = u.a when not matched then insert (b[count(*)]) values (1);
      ╰╴                                                                    ━━━━━━━━
    error: aggregates are not allowed in `update`
      ╭▸ 
    7 │ insert into t values (1) on conflict (a) do update set b[count(*)] = 1;
      ╰╴                                                         ━━━━━━━━
    error: aggregates are not allowed in index expressions
      ╭▸ 
    8 │ insert into t values (1) on conflict ((a + count(*))) do nothing;
      ╰╴                                           ━━━━━━━━
    error: aggregates are not allowed in index predicates
      ╭▸ 
    9 │ insert into t values (1) on conflict (a) where count(*) > 1 do nothing;
      ╰╴                                               ━━━━━━━━
    ");
}

#[test]
fn aggregate_not_allowed_in_ddl() {
    assert_snapshot!(check("
create table t (a int);
create table c1 (a int check (count(*) > 1));
create table c2 (a int default count(*));
create table c3 (a int generated always as (count(*)) stored);
create index on t ((count(*)));
create index on t (a) where count(*) > 1;
create table p (a int) partition by range ((count(*)));
create table p2 partition of p for values from (count(*)) to (2);
create policy pol on t using (count(*) > 1);
create domain d as int check (count(*) > 1);
alter table t alter column a type bigint using count(*);
create statistics s on (count(*)) from t;
copy t from stdin where count(*) > 1;
create procedure pr(bigint) language sql as 'select 1';
call pr(count(*));
create function tf() returns trigger language plpgsql as 'begin return new; end';
create trigger tr before insert on t for each row when (count(*) > 1) execute function tf();
create function fd(x bigint default count(*)) returns int language sql as 'select 1';
alter domain d set default count(*);
create table e (a int, exclude ((count(*)) with =));
alter table t add constraint ex exclude (a with =) where (count(*) > 1);
create rule r as on insert to t where count(*) > 1 do nothing;
"), @"
    error: aggregates are not allowed in check constraints
      ╭▸ 
    3 │ create table c1 (a int check (count(*) > 1));
      ╰╴                              ━━━━━━━━
    error: aggregates are not allowed in `default` expressions
      ╭▸ 
    4 │ create table c2 (a int default count(*));
      ╰╴                               ━━━━━━━━
    error: aggregates are not allowed in column generation expressions
      ╭▸ 
    5 │ create table c3 (a int generated always as (count(*)) stored);
      ╰╴                                            ━━━━━━━━
    error: aggregates are not allowed in index expressions
      ╭▸ 
    6 │ create index on t ((count(*)));
      ╰╴                    ━━━━━━━━
    error: aggregates are not allowed in index predicates
      ╭▸ 
    7 │ create index on t (a) where count(*) > 1;
      ╰╴                            ━━━━━━━━
    error: aggregates are not allowed in partition key expressions
      ╭▸ 
    8 │ create table p (a int) partition by range ((count(*)));
      ╰╴                                            ━━━━━━━━
    error: aggregates are not allowed in partition bounds
      ╭▸ 
    9 │ create table p2 partition of p for values from (count(*)) to (2);
      ╰╴                                                ━━━━━━━━
    error: aggregates are not allowed in policy expressions
       ╭▸ 
    10 │ create policy pol on t using (count(*) > 1);
       ╰╴                              ━━━━━━━━
    error: aggregates are not allowed in check constraints
       ╭▸ 
    11 │ create domain d as int check (count(*) > 1);
       ╰╴                              ━━━━━━━━
    error: aggregates are not allowed in transform expressions
       ╭▸ 
    12 │ alter table t alter column a type bigint using count(*);
       ╰╴                                               ━━━━━━━━
    error: aggregates are not allowed in statistics expressions
       ╭▸ 
    13 │ create statistics s on (count(*)) from t;
       ╰╴                        ━━━━━━━━
    error: aggregates are not allowed in `copy from where` conditions
       ╭▸ 
    14 │ copy t from stdin where count(*) > 1;
       ╰╴                        ━━━━━━━━
    error: aggregates are not allowed in `call` arguments
       ╭▸ 
    16 │ call pr(count(*));
       ╰╴        ━━━━━━━━
    error: aggregates are not allowed in trigger `when` conditions
       ╭▸ 
    18 │ create trigger tr before insert on t for each row when (count(*) > 1) execute function tf();
       ╰╴                                                        ━━━━━━━━
    error: aggregates are not allowed in `default` expressions
       ╭▸ 
    19 │ create function fd(x bigint default count(*)) returns int language sql as 'select 1';
       ╰╴                                    ━━━━━━━━
    error: aggregates are not allowed in `default` expressions
       ╭▸ 
    20 │ alter domain d set default count(*);
       ╰╴                           ━━━━━━━━
    error: aggregates are not allowed in index expressions
       ╭▸ 
    21 │ create table e (a int, exclude ((count(*)) with =));
       ╰╴                                 ━━━━━━━━
    error: aggregates are not allowed in index predicates
       ╭▸ 
    22 │ alter table t add constraint ex exclude (a with =) where (count(*) > 1);
       ╰╴                                                          ━━━━━━━━
    error: aggregates are not allowed in `where`
       ╭▸ 
    23 │ create rule r as on insert to t where count(*) > 1 do nothing;
       ╰╴                                      ━━━━━━━━
    ");
}

#[test]
fn parameterless_aggregate_without_star() {
    assert_snapshot!(check("
select count();
select count() over ();
select pg_catalog.count();
select count(*), count(*) over (), now(), rank() over (order by 1);
"), @"
    error: parameterless aggregate `count` must be called as `count(*)`
      ╭▸ 
    2 │ select count();
      │        ━━━━━
      ╰╴
    help: use `*` to call an aggregate with no arguments
      ╭╴
    2 │ select count(*);
      ╰╴             +
    error: parameterless aggregate `count` must be called as `count(*)`
      ╭▸ 
    3 │ select count() over ();
      │        ━━━━━
      ╰╴
    help: use `*` to call an aggregate with no arguments
      ╭╴
    3 │ select count(*) over ();
      ╰╴             +
    error: parameterless aggregate `count` must be called as `count(*)`
      ╭▸ 
    4 │ select pg_catalog.count();
      │        ━━━━━━━━━━━━━━━━
      ╰╴
    help: use `*` to call an aggregate with no arguments
      ╭╴
    4 │ select pg_catalog.count(*);
      ╰╴                        +
    ");
}

#[test]
fn misplaced_aggregate_order_by() {
    assert_snapshot!(check("
create table t (
  a int,
  b text
);
select string_agg(a order by a, ',') from t;
select string_agg(b, ',' order by a, b) from t;
call p(1 order by 1, 2);
create function f() returns text
  language sql
  as $$
  select string_agg(b order by b, ',') from t
$$;
"), @"
    error: cannot find function `string_agg(int4)`
      ╭▸ 
    6 │ select string_agg(a order by a, ',') from t;
      │        ━━━━━━━━━━
      │
      ╰ help: move `order by` after all regular arguments of the aggregate
    error: cannot find procedure `p(int4)`
      ╭▸ 
    8 │ call p(1 order by 1, 2);
      │      ━
      │
      ╰ help: move `order by` after all regular arguments of the aggregate
    error: cannot find function `string_agg(text)`
       ╭▸ 
    12 │   select string_agg(b order by b, ',') from t
       │          ━━━━━━━━━━
       │
       ╰ help: move `order by` after all regular arguments of the aggregate
    ");
}

#[test]
fn drop_function_on_aggregate() {
    assert_snapshot!(check("
create schema s;
create aggregate a(int) (
  sfunc = int4pl,
  stype = int
);
create aggregate s.b(int) (
  sfunc = int4pl,
  stype = int
);
drop function a(int);
drop function if exists a(int) cascade;
drop function a;
drop function s.b(int);
drop function a(int), s.b(int);
drop aggregate a(int);
"), @"
    error: `a` is an aggregate
       ╭▸ 
    11 │ drop function a(int);
       │               ━
       ╰╴
    help: use `drop aggregate` to drop an aggregate
       ╭╴
    11 - drop function a(int);
    11 + drop aggregate a(int);
       ╰╴
    error: `a` is an aggregate
       ╭▸ 
    12 │ drop function if exists a(int) cascade;
       │                         ━
       ╰╴
    help: use `drop aggregate` to drop an aggregate
       ╭╴
    12 - drop function if exists a(int) cascade;
    12 + drop aggregate if exists a(int) cascade;
       ╰╴
    error: `a` is an aggregate
       ╭▸ 
    13 │ drop function a;
       │               ━
       │
       ╰ help: use `drop aggregate` to drop an aggregate
    error: `s.b` is an aggregate
       ╭▸ 
    14 │ drop function s.b(int);
       │                 ━
       ╰╴
    help: use `drop aggregate` to drop an aggregate
       ╭╴
    14 - drop function s.b(int);
    14 + drop aggregate s.b(int);
       ╰╴
    error: `a` is an aggregate
       ╭▸ 
    15 │ drop function a(int), s.b(int);
       │               ━
       │
       ╰ help: use `drop aggregate` to drop an aggregate
    error: `s.b` is an aggregate
       ╭▸ 
    15 │ drop function a(int), s.b(int);
       │                         ━
       │
       ╰ help: use `drop aggregate` to drop an aggregate
    ");
}

#[test]
fn ordered_set_aggregate_without_within_group() {
    assert_snapshot!(check("
create function sfn(internal, int) returns internal
  language c
  as 'x';
create function ffn(internal, int, int) returns int
  language c
  as 'x';
create aggregate a2(int, int order by int) (
  sfunc = sfn,
  stype = internal,
  finalfunc = ffn
);
select a2(1, 2, 3);
select a2(1, 2, 3) filter (where true);
select a2(1, 2, 3) over ();
select percentile_cont(0.5, 1.0);
select mode(1);
select rank(1, 2);
select rank(1, 2, 3);
"), @"
    error: ordered-set aggregate `a2` requires a `within group` clause
       ╭▸ 
    13 │ select a2(1, 2, 3);
       │        ━━
       ╰╴
    help: move the aggregated arguments into `within group (order by ...)`
       ╭╴
    13 - select a2(1, 2, 3);
    13 + select a2(1, 2) within group (order by 3);
       ╰╴
    error: ordered-set aggregate `a2` requires a `within group` clause
       ╭▸ 
    14 │ select a2(1, 2, 3) filter (where true);
       │        ━━
       ╰╴
    help: move the aggregated arguments into `within group (order by ...)`
       ╭╴
    14 - select a2(1, 2, 3) filter (where true);
    14 + select a2(1, 2) within group (order by 3) filter (where true);
       ╰╴
    error: ordered-set aggregate `a2` requires a `within group` clause
       ╭▸ 
    15 │ select a2(1, 2, 3) over ();
       │        ━━
       │
       ╰ help: move the aggregated arguments into `within group (order by ...)`
    error: ordered-set aggregate `a2` cannot be used as a window function
       ╭▸ 
    15 │ select a2(1, 2, 3) over ();
       ╰╴                   ━━━━━━━
    error: ordered-set aggregate `percentile_cont` requires a `within group` clause
       ╭▸ 
    16 │ select percentile_cont(0.5, 1.0);
       │        ━━━━━━━━━━━━━━━
       ╰╴
    help: move the aggregated arguments into `within group (order by ...)`
       ╭╴
    16 - select percentile_cont(0.5, 1.0);
    16 + select percentile_cont(0.5) within group (order by 1.0);
       ╰╴
    error: ordered-set aggregate `mode` requires a `within group` clause
       ╭▸ 
    17 │ select mode(1);
       │        ━━━━
       ╰╴
    help: move the aggregated arguments into `within group (order by ...)`
       ╭╴
    17 │ select mode() within group (order by 1);
       ╰╴            ++++++++++++++++++++++++
    error: ordered-set aggregate `rank` requires a `within group` clause
       ╭▸ 
    18 │ select rank(1, 2);
       │        ━━━━
       ╰╴
    help: move the aggregated arguments into `within group (order by ...)`
       ╭╴
    18 - select rank(1, 2);
    18 + select rank(1) within group (order by 2);
       ╰╴
    error: ordered-set aggregate `rank` requires a `within group` clause
       ╭▸ 
    19 │ select rank(1, 2, 3);
       │        ━━━━
       │
       ╰ help: move the aggregated arguments into `within group (order by ...)`
    ");
}

#[test]
fn ordered_set_aggregate_arg_counts() {
    assert_snapshot!(check("
create function sfn(internal, int) returns internal
  language c
  as 'x';
create function ffn(internal, int, int) returns int
  language c
  as 'x';
create aggregate a2(int, int order by int) (
  sfunc = sfn,
  stype = internal,
  finalfunc = ffn
);
select a2(1) within group (order by 1, 2);
select rank(1, 2) within group (order by 1);
select rank(1) within group (order by 1, 2);
select percentile_disc(0.5) within group (order by 1, 2);
select
  a2(1, 2) within group (order by 3),
  rank(1, 2) within group (order by 1, 2),
  mode() within group (order by 1);
"), @"
    error: ordered-set aggregate `a2` takes 2 direct arguments but 1 direct argument was supplied
       ╭▸ 
    13 │ select a2(1) within group (order by 1, 2);
       ╰╴       ━━
    error: hypothetical-set aggregate `rank` has 2 hypothetical arguments but 1 ordering column
       ╭▸ 
    14 │ select rank(1, 2) within group (order by 1);
       │        ━━━━
       │
       ╰ note: each hypothetical argument must have a matching ordering column
    error: hypothetical-set aggregate `rank` has 1 hypothetical argument but 2 ordering columns
       ╭▸ 
    15 │ select rank(1) within group (order by 1, 2);
       │        ━━━━
       │
       ╰ note: each hypothetical argument must have a matching ordering column
    error: cannot find function `percentile_disc(numeric, int4, int4)`
       ╭▸ 
    16 │ select percentile_disc(0.5) within group (order by 1, 2);
       │        ━━━━━━━━━━━━━━━
       │
       ├ note: `percentile_disc(float8, anyelement)` takes 2 arguments but 3 arguments were supplied
       ╰ note: `percentile_disc(float8[], anyelement)` takes 2 arguments but 3 arguments were supplied
    ");
}

#[test]
fn quoted_hypothetical_attribute_is_case_sensitive() {
    assert_snapshot!(check(r#"
create function sfn(internal, variadic "any") returns internal
  language c
  as 'x';
create function ffn(internal, variadic "any") returns int
  language c
  as 'x';
create aggregate h1(variadic "any" order by variadic "any") (
  sfunc = sfn,
  stype = internal,
  finalfunc = ffn,
  finalfunc_extra,
  HYPOTHETICAL
);
create aggregate h2(variadic "any" order by variadic "any") (
  sfunc = sfn,
  stype = internal,
  finalfunc = ffn,
  finalfunc_extra,
  "HYPOTHETICAL"
);
select h1(1) within group (order by 1, 2);
select h2(1) within group (order by 1, 2);
"#), @"
    error: hypothetical-set aggregate `h1` has 1 hypothetical argument but 2 ordering columns
       ╭▸ 
    22 │ select h1(1) within group (order by 1, 2);
       │        ━━
       │
       ╰ note: each hypothetical argument must have a matching ordering column
    ");
}

#[test]
fn json_aggregate_placement() {
    assert_snapshot!(check("
create table t (a int);
select json_arrayagg(a), json_objectagg(a: 1) from t;
select json_arrayagg(a) over () from t;
select 1 from t having json_arrayagg(a) is not null;
select * from json_objectagg('a': 1) as t (a int);
select * from rows from (json_arrayagg(1) as (a int));
select * from sum(1) as t (a int);
select 1 from t where json_arrayagg(1) is null;
select json_arrayagg(sum(1));
select json_objectagg('a': json_arrayagg(1));
select json_arrayagg(generate_series(1, 2));
select json_arrayagg(a) filter (where json_arrayagg(1) is null) from t;
"), @"
    error: aggregates are not allowed in functions in `from`
      ╭▸ 
    6 │ select * from json_objectagg('a': 1) as t (a int);
      ╰╴              ━━━━━━━━━━━━━━━━━━━━━━
    error: aggregates are not allowed in functions in `from`
      ╭▸ 
    7 │ select * from rows from (json_arrayagg(1) as (a int));
      ╰╴                         ━━━━━━━━━━━━━━━━
    error: aggregates are not allowed in functions in `from`
      ╭▸ 
    8 │ select * from sum(1) as t (a int);
      ╰╴              ━━━━━━
    error: aggregates are not allowed in `where`
      ╭▸ 
    9 │ select 1 from t where json_arrayagg(1) is null;
      ╰╴                      ━━━━━━━━━━━━━━━━
    error: aggregates cannot be nested
       ╭▸ 
    10 │ select json_arrayagg(sum(1));
       ╰╴                     ━━━━━━
    error: aggregates cannot be nested
       ╭▸ 
    11 │ select json_objectagg('a': json_arrayagg(1));
       ╰╴                           ━━━━━━━━━━━━━━━━
    error: aggregates cannot contain set-returning functions
       ╭▸ 
    12 │ select json_arrayagg(generate_series(1, 2));
       │                      ━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ help: move the set-returning function into a `lateral` `from` item
    error: aggregates are not allowed in `filter`
       ╭▸ 
    13 │ select json_arrayagg(a) filter (where json_arrayagg(1) is null) from t;
       ╰╴                                      ━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn outer_aggregate_placement() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
);
create table u (x int);
select (select sum(t.a) from u) from t;
select 1 from t having (select sum(t.a)) > 1;
select * from t where (select sum(t.a) filter (where x > 1) from u) = 1;
select (select sum(a) from u) from t full join t as t2 using (a);
select * from t where (select sum(t.a) from u) is null;
select * from t where (select json_arrayagg(t.a)) is null;
select * from t, lateral (select sum(t.a) from u) as s;
update t set a = (select sum(t.a));
select sum((select sum(t.a))) from t;
"), @"
    error: aggregates are not allowed in `where`
       ╭▸ 
    11 │ select * from t where (select sum(t.a) from u) is null;
       ╰╴                              ━━━━━━━━
    error: aggregates are not allowed in `where`
       ╭▸ 
    12 │ select * from t where (select json_arrayagg(t.a)) is null;
       ╰╴                              ━━━━━━━━━━━━━━━━━━
    error: aggregates are not allowed in `from`
       ╭▸ 
    13 │ select * from t, lateral (select sum(t.a) from u) as s;
       ╰╴                                 ━━━━━━━━
    error: aggregates are not allowed in `update`
       ╭▸ 
    14 │ update t set a = (select sum(t.a));
       ╰╴                         ━━━━━━━━
    error: aggregates cannot be nested
       ╭▸ 
    15 │ select sum((select sum(t.a))) from t;
       ╰╴                   ━━━━━━━━
    ");
}

#[test]
fn grant_on_function_aggregate() {
    assert_snapshot!(check("
create aggregate agg1(int) (
  sfunc = int4pl,
  stype = int
);
create procedure p(int)
  language sql
  as 'select 1';
grant all privileges on function agg1(int) to public;
revoke execute on function agg1 from public;
grant execute on function p(int) to public;
drop function agg1(int);
"), @"
    error: `p` is a procedure, not a function
       ╭▸ 
    11 │ grant execute on function p(int) to public;
       ╰╴                          ━
    error: `agg1` is an aggregate
       ╭▸ 
    12 │ drop function agg1(int);
       │               ━━━━
       ╰╴
    help: use `drop aggregate` to drop an aggregate
       ╭╴
    12 - drop function agg1(int);
    12 + drop aggregate agg1(int);
       ╰╴
    ");
}

#[test]
fn ordered_set_variadic_must_be_any() {
    assert_snapshot!(check(r#"
create function sf(int, variadic int[]) returns int
  language sql
  as 'select 1';

create aggregate a1(variadic int[] order by variadic int[]) (
  sfunc = sf,
  stype = int
);
create aggregate a2(int order by variadic int[]) (
  sfunc = sf,
  stype = int
);
create aggregate a3(variadic "any" order by variadic "any") (
  sfunc = sf,
  stype = int
);
"#), @r#"
    error: a variadic ordered-set aggregate must use `variadic "any"`
      ╭▸ 
    6 │ create aggregate a1(variadic int[] order by variadic int[]) (
      ╰╴                    ━━━━━━━━━━━━━━
    error: a variadic ordered-set aggregate must use `variadic "any"`
       ╭▸ 
    10 │ create aggregate a2(int order by variadic int[]) (
       ╰╴                                 ━━━━━━━━━━━━━━
    error: cannot find function `sf`
       ╭▸ 
    15 │   sfunc = sf,
       ╰╴          ━━
    "#);
}

#[test]
fn any_input_transition_function() {
    assert_snapshot!(check(r#"
create function sf(int, variadic int[]) returns int
  language sql
  as 'select 1';
create function sh(int, text) returns int
  language sql
  as 'select 1';
create function sk(int, variadic "any") returns int
  language internal
  as 'int4inc';

create aggregate a1(variadic "any" order by variadic "any") (
  sfunc = sf,
  stype = int
);
create aggregate a2("any") (
  sfunc = sh,
  stype = int
);
create aggregate a3(variadic "any" order by variadic "any") (
  sfunc = sk,
  stype = int
);
create aggregate a4(variadic "any") (
  sfunc = sk,
  stype = int
);
"#), @"
    error: cannot find function `sf`
       ╭▸ 
    13 │   sfunc = sf,
       ╰╴          ━━
    error: cannot find function `sh`
       ╭▸ 
    17 │   sfunc = sh,
       ╰╴          ━━
    ");
}

#[test]
fn aggregate_named_arguments() {
    assert_snapshot!(check("
select string_agg('a'::text, delimiter => ',');
select string_agg('a'::text, delimiter => ',') over ();
"), @"
    error: aggregates cannot use named arguments
      ╭▸ 
    2 │ select string_agg('a'::text, delimiter => ',');
      ╰╴                             ━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn within_group_unsortable_key() {
    assert_snapshot!(check("
select mode() within group (order by '{}'::json);
"), @"
    error: cannot order by type `json`
      ╭▸ 
    2 │ select mode() within group (order by '{}'::json);
      │                                      ━━━━━━━━━━
      │
      ╰ note: type `json` has no ordering operator
    ");
}

#[test]
fn distinct_aggregate_hash_only_input() {
    assert_snapshot!(check("
select count(distinct '1'::xid);
select count(distinct 1);
"), @"
    error: cannot use `distinct` in an aggregate with type `xid`
      ╭▸ 
    2 │ select count(distinct '1'::xid);
      │                       ━━━━━━━━
      │
      ╰ note: type `xid` has no ordering operator
    ");
}

#[test]
fn outer_level_aggregate_direct_args() {
    assert_snapshot!(check("
create table t (a int);
create table u (b int);

select (select percentile_cont(u.b) within group (order by t.a) from u) from t;

select (select percentile_cont(0.5) within group (order by t.a) from u) from t;
"), @"
    error: direct arguments of an outer-level aggregate cannot reference the inner query
      ╭▸ 
    5 │ select (select percentile_cont(u.b) within group (order by t.a) from u) from t;
      ╰╴               ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn combine_function_return_type() {
    assert_snapshot!(check("
create aggregate a(int) (
  sfunc = int4pl,
  stype = int,
  combinefunc = int4eq
);

create aggregate b(int) (
  sfunc = int4pl,
  stype = int,
  combinefunc = int4pl
);
"), @"
    error: mismatched return type for combine function `int4eq`
      ╭▸ 
    5 │   combinefunc = int4eq
      │                 ━━━━━━
      │
      ╰ note: expected `int4`, found `bool`
    ");
}

#[test]
fn support_function_polymorphic_lookup() {
    assert_snapshot!(check("
create aggregate a(anyelement) (
  sfunc = array_append,
  stype = anyarray,
  initcond = '{}'
);

create aggregate b(anycompatible) (
  sfunc = array_append,
  stype = anycompatiblearray,
  initcond = '{}'
);
create aggregate c(int) (
  sfunc = array_append,
  stype = int[],
  initcond = '{}'
);
"), @"
    error: cannot find function `array_append`
      ╭▸ 
    3 │   sfunc = array_append,
      ╰╴          ━━━━━━━━━━━━
    ");
}

#[test]
fn variadic_any_support_function() {
    assert_snapshot!(check(r#"
create aggregate a(variadic "any") (
  sfunc = int8inc_any,
  stype = int8,
  initcond = '0'
);

create function s(int8, variadic "any") returns int8
  language internal
  as 'int8inc_any';
create aggregate b(variadic "any") (
  sfunc = s,
  stype = int8,
  initcond = '0'
);
create aggregate c("any") (
  sfunc = int8inc_any,
  stype = int8,
  initcond = '0'
);
"#), @r#"
    error: function `int8inc_any` must accept `variadic "any"` to be used in this aggregate
      ╭▸ 
    3 │   sfunc = int8inc_any,
      ╰╴          ━━━━━━━━━━━
    "#);
}

#[test]
fn serialfunc_without_deserialfunc() {
    assert_snapshot!(check("
create aggregate a(int) (
  sfunc = int4pl,
  stype = internal,
  serialfunc = numeric_avg_serialize
);

create aggregate b(int) (
  sfunc = int4pl,
  stype = int,
  deserialfunc = numeric_avg_deserialize
);
"), @"
    error: `serialfunc` and `deserialfunc` must be specified together
      ╭▸ 
    5 │   serialfunc = numeric_avg_serialize
      ╰╴  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: `serialfunc` and `deserialfunc` must be specified together
       ╭▸ 
    11 │   deserialfunc = numeric_avg_deserialize
       ╰╴  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn aggregate_definitions() {
    assert_snapshot!(check("
create aggregate a1(int) (sfunc = int4pl);
create aggregate a2(int) (stype = int);
create aggregate a3(int) (sfunc = int4pl, stype = int, msfunc = int4pl);
create aggregate a4(int) (sfunc = int4pl, stype = int, mstype = int);
create function s3(int, int, int) returns int language sql as $$ select 1 $$;
create aggregate a5(int, int) (sfunc = s3, stype = int, sortop = <);
create aggregate a6(int) (sfunc = int4pl, stype = int, hypothetical);
create aggregate a7(int) (basetype = int, sfunc = int4pl, stype = int);
create aggregate a8(int) (sfunc = int4pl, stype = int, finalfunc_modify = nope);

create aggregate ok1(int) (sfunc = int4pl, stype = int, finalfunc_modify = read_write);
create aggregate ok2(int) (sfunc = int4larger, stype = int, sortop = >);
"), @"
    error: aggregate is missing `stype`
      ╭▸ 
    2 │ create aggregate a1(int) (sfunc = int4pl);
      ╰╴                         ━━━━━━━━━━━━━━━━
    error: aggregate is missing `sfunc`
      ╭▸ 
    3 │ create aggregate a2(int) (stype = int);
      ╰╴                         ━━━━━━━━━━━━━
    error: `msfunc` is specified without `mstype`
      ╭▸ 
    4 │ create aggregate a3(int) (sfunc = int4pl, stype = int, msfunc = int4pl);
      ╰╴                                                       ━━━━━━━━━━━━━━━
    error: `mstype` is specified without `msfunc`
      ╭▸ 
    5 │ create aggregate a4(int) (sfunc = int4pl, stype = int, mstype = int);
      ╰╴                                                       ━━━━━━━━━━━━
    error: `sortop` can only be specified for single-argument aggregates
      ╭▸ 
    7 │ create aggregate a5(int, int) (sfunc = s3, stype = int, sortop = <);
      ╰╴                                                        ━━━━━━━━━━
    error: only ordered-set aggregates can be hypothetical
      ╭▸ 
    8 │ create aggregate a6(int) (sfunc = int4pl, stype = int, hypothetical);
      ╰╴                                                       ━━━━━━━━━━━━
    error: `basetype` is redundant with the aggregate argument list
      ╭▸ 
    9 │ create aggregate a7(int) (basetype = int, sfunc = int4pl, stype = int);
      ╰╴                          ━━━━━━━━━━━━━━
    error: `finalfunc_modify` must be `read_only`, `shareable`, or `read_write`
       ╭▸ 
    10 │ create aggregate a8(int) (sfunc = int4pl, stype = int, finalfunc_modify = nope);
       ╰╴                                                       ━━━━━━━━━━━━━━━━━━━━━━━
    ");
}
