use insta::assert_snapshot;

use super::check;

#[test]
fn untyped_param_deduction() {
    assert_snapshot!(check("
create table t (
  a int,
  b text,
  c int[],
  d date
);

prepare p1 as
  select * from t where a = $1 and b = $1;
prepare p2 as
  select * from t where a = $1 and d = $1;
prepare p3 as
  select $1 + 1, $1 + now();
prepare p4 as
  select * from t where c = $1 and a = $1;
prepare p5 as
  select * from t where b = $1 limit $1;
prepare p6 as
  select coalesce($1, 1), coalesce($1, 'x'::text);
prepare p7 as
  select length($1), abs($1);
prepare p8 as
  select * from t where (a, b) = ($1, $1);
prepare p9 as
  select $1 + $2;

prepare ok1 as
  select * from t where a = $1 and a > $1;
prepare ok2 as
  select length($1), upper($1);
"), @"
    error: cannot find operator `text = int4`
       ╭▸ 
    10 │   select * from t where a = $1 and b = $1;
       │                                      ━
       │
       ╰ help: consider adding explicit type casts
    error: cannot find operator `date = int4`
       ╭▸ 
    12 │   select * from t where a = $1 and d = $1;
       │                                      ━
       │
       ╰ help: consider adding explicit type casts
    error: cannot find operator `int4 + timestamptz`
       ╭▸ 
    14 │   select $1 + 1, $1 + now();
       │                     ━
       │
       ╰ help: consider adding explicit type casts
    error: cannot find operator `int4 = int4[]`
       ╭▸ 
    16 │   select * from t where c = $1 and a = $1;
       │                                      ━
       │
       ╰ help: consider adding explicit type casts
    error: `limit` must be of type `int8`, found `text`
       ╭▸ 
    18 │   select * from t where b = $1 limit $1;
       ╰╴                                     ━━
    error: mismatched types in `coalesce`
       ╭▸ 
    20 │   select coalesce($1, 1), coalesce($1, 'x'::text);
       │                                        ━━━━━━━━━
       │
       ╰ note: expected `int4`, found `text`
    error: cannot find function `abs(text)`
       ╭▸ 
    22 │   select length($1), abs($1);
       │                      ━━━
       │
       ├ note: `abs(float8)` expects `float8` for argument `$1`, found `text`
       ├ note: `abs(int4)` expects `int4` for argument `$1`, found `text`
       ├ note: `abs(numeric)` expects `numeric` for argument `$1`, found `text`
       ├ note: `abs(float4)` expects `float4` for argument `$1`, found `text`
       ├ note: `abs(int2)` expects `int2` for argument `$1`, found `text`
       ├ note: and 1 other candidate
       ╰ help: consider adding explicit type casts
    error: mismatched types for parameter `$1`
       ╭▸ 
    24 │   select * from t where (a, b) = ($1, $1);
       │                                       ━━
       │
       ╰ note: `$1` is used as both `int4` and `text`
    error: operator `unknown + unknown` is ambiguous
       ╭▸ 
    26 │   select $1 + $2;
       │             ━
       ╰╴
    help: use `||` to concatenate strings
       ╭╴
    26 -   select $1 + $2;
    26 +   select $1 || $2;
       ╰╴
    ");
}

#[test]
fn execute_arguments() {
    assert_snapshot!(check("
prepare q(int) as
  select $1;
execute q(1, 2);
prepare q2(int, int) as
  select $1 + $2;
execute q2(1);
execute q('x'::text);
execute q('abc');
execute q(1);
execute q2(1, 2);
execute q('5');
"), @"
    error: prepared statement `q` takes 1 parameter, but 2 were supplied
      ╭▸ 
    4 │ execute q(1, 2);
      ╰╴         ━━━━━━
    error: prepared statement `q2` takes 2 parameters, but 1 was supplied
      ╭▸ 
    7 │ execute q2(1);
      ╰╴          ━━━
    error: cannot cast type `text` to type `int4`
      ╭▸ 
    8 │ execute q('x'::text);
      ╰╴          ━━━━━━━━━
    error: invalid input value `abc` for type `int4`
      ╭▸ 
    9 │ execute q('abc');
      ╰╴          ━━━━━
    ");
}

#[test]
fn unresolved_prepared_statement() {
    assert_snapshot!(check("
create table t (a int);
execute p;
prepare p (int) as select a from t where a = $1;
prepare q as select $1;
execute p(1);
execute q('a');
deallocate p;
execute p(1);
deallocate prepare q;
deallocate q;
prepare r as insert into t values ($1);
prepare s as delete from t where a = $1;
deallocate all;
execute r(1);
execute s(1);
"), @"
    error: cannot find prepared statement `p`
      ╭▸ 
    3 │ execute p;
      ╰╴        ━
    error: cannot find prepared statement `p`
      ╭▸ 
    9 │ execute p(1);
      ╰╴        ━
    error: cannot find prepared statement `q`
       ╭▸ 
    11 │ deallocate q;
       ╰╴           ━
    error: cannot find prepared statement `r`
       ╭▸ 
    15 │ execute r(1);
       ╰╴        ━
    error: cannot find prepared statement `s`
       ╭▸ 
    16 │ execute s(1);
       ╰╴        ━
    ");
}

#[test]
fn duplicate_prepared_statement() {
    assert_snapshot!(check("
prepare p as select 1;
prepare p as select 2;
execute p;
deallocate p;
prepare p as select 3;
"), @"
    error: prepared statement `p` already exists
      ╭▸ 
    3 │ prepare p as select 2;
      ╰╴        ━
    ");
}

#[test]
fn prepared_statement_not_transactional() {
    assert_snapshot!(check("
begin;
prepare p as select 1;
rollback;
execute p;
"), @"no diagnostics");
}

#[test]
fn prepared_statement_unresolved_body() {
    assert_snapshot!(check("
prepare p (int, text) as select b from t where a = $1;
"), @"
    error: cannot find relation `t`
      ╭▸ 
    2 │ prepare p (int, text) as select b from t where a = $1;
      ╰╴                                       ━
    ");
}

#[test]
fn create_table_as_execute() {
    assert_snapshot!(check("
prepare p as select 1 a, 'x' b;
create table t as execute p;
select a, b, c from t;
create table u as execute q;
"), @"
    error: cannot find column `c`
      ╭▸ 
    4 │ select a, b, c from t;
      │              ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    4 - select a, b, c from t;
    4 + select a, b, a from t;
      ╰╴
    error: cannot find prepared statement `q`
      ╭▸ 
    5 │ create table u as execute q;
      ╰╴                          ━
    ");
}

#[test]
fn current_of_cursor_at_run_time() {
    assert_snapshot!(check("
create table t (a int);
prepare p as delete from t where current of c;
create function f() returns void
  language sql
  as $$delete from t where current of c$$;
"), @"no diagnostics");
}

#[test]
fn unknown_parameter_type() {
    assert_snapshot!(check("
create table road (name text, thepath path);
prepare q7(unknown) as select * from road where thepath = $1;
"), @"no diagnostics");
}

#[test]
fn execute_prepared_select_into() {
    assert_snapshot!(check("
prepare q as select 1 a into t;
execute q;
select a from t;
deallocate q;

prepare q2(int) as select $1 a into temp t2;
execute q2(1);
select a from t2;

prepare q3 as select 1 a into t3 union all select 2;
execute q3;
select a from t3;
"), @"no diagnostics");
}

#[test]
fn prepare_parameter_inference() {
    assert_snapshot!(check("
create table t (
  a int,
  b text
);

prepare p1 as
  insert into t values ($1, $1);
prepare p2 as
  select $2::int;
prepare p3(int, unknown) as
  select $1;
prepare p4 as
  update t set a = $1, b = $1;
prepare p5 as
  insert into t values ($1, $1::text);

prepare p6 as
  insert into t values ($1, $2);
prepare p7 as
  select $1;
prepare p8(unknown) as
  insert into t (a) values ($1);
prepare p9 as
  select $1::int, $1::text;
prepare p10 as
  update t set a = $1 where a = $1;
prepare p11 as
  update t set b = $1 where a = $1;
prepare p12 as
  insert into t values (1, $1), (2, $1);
"), @"
    error: mismatched types for parameter `$1`
      ╭▸ 
    8 │   insert into t values ($1, $1);
      │                             ━━
      │
      ╰ note: `$1` is used as both `int4` and `text`
    error: cannot infer type for parameter `$1`
      ╭▸ 
    9 │ prepare p2 as
      │         ━━
      │
      ╰ help: declare the parameter's type in the `prepare` statement
    error: cannot infer type for parameter `$2`
       ╭▸ 
    11 │ prepare p3(int, unknown) as
       │         ━━
       │
       ╰ help: declare the parameter's type in the `prepare` statement
    error: mismatched types for parameter `$1`
       ╭▸ 
    14 │   update t set a = $1, b = $1;
       │                            ━━
       │
       ╰ note: `$1` is used as both `int4` and `text`
    error: mismatched types for parameter `$1`
       ╭▸ 
    16 │   insert into t values ($1, $1::text);
       │                         ━━
       │
       ╰ note: `$1` is used as both `text` and `int4`
    ");
}

#[test]
fn create_table_as_execute_non_select() {
    assert_snapshot!(check("
create table t (a int);
prepare p as
  delete from t;
create table x as
  execute p;
prepare q as
  insert into t values (1) returning a;
create table y as
  execute q;
prepare r as
  select 1 as a into z;
create table w as
  execute r;

prepare s as
  values (1);
create table v as
  execute s;
prepare u as
  table t;
create table u2 as
  execute u;
"), @"
    error: prepared statement `p` is not a `select`
      ╭▸ 
    6 │   execute p;
      ╰╴  ━━━━━━━━━
    error: prepared statement `q` is not a `select`
       ╭▸ 
    10 │   execute q;
       ╰╴  ━━━━━━━━━
    error: prepared statement `r` is not a `select`
       ╭▸ 
    14 │   execute r;
       ╰╴  ━━━━━━━━━
    ");
}
