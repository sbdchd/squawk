use insta::assert_snapshot;

use super::check;

#[test]
fn drop_builtin_function() {
    assert_snapshot!(check("
drop function pg_catalog.now();
drop function lower(text);
create function f() returns int
  language sql
  as 'select 1';
drop function f();
"), @"
    error: cannot drop built-in function `now`
      ╭▸ 
    2 │ drop function pg_catalog.now();
      ╰╴              ━━━━━━━━━━━━━━
    error: cannot drop built-in function `lower`
      ╭▸ 
    3 │ drop function lower(text);
      ╰╴              ━━━━━
    ");
}

#[test]
fn substring_overlay_literals() {
    assert_snapshot!(check("
select substring('abc' from 'x' for 2);
select substring('abc' from 1 for 'x');
select substring('abc', 'x', 2);
select overlay('abc' placing 'x' from 'y');
select overlay(b'101' placing '2' from 1);
select substring('abc' from 1 for 2), overlay('abc' placing 'x' from 1);
"), @"
    error: invalid input value `x` for type `int4`
      ╭▸ 
    2 │ select substring('abc' from 'x' for 2);
      ╰╴                            ━━━
    error: invalid input value `x` for type `int4`
      ╭▸ 
    3 │ select substring('abc' from 1 for 'x');
      ╰╴                                  ━━━
    error: invalid input value `x` for type `int4`
      ╭▸ 
    4 │ select substring('abc', 'x', 2);
      ╰╴                        ━━━
    error: invalid input value `y` for type `int4`
      ╭▸ 
    5 │ select overlay('abc' placing 'x' from 'y');
      ╰╴                                      ━━━
    error: invalid digit `2` in bit string
      ╭▸ 
    6 │ select overlay(b'101' placing '2' from 1);
      ╰╴                               ━
    ");
}

#[test]
fn call_argument_literals() {
    assert_snapshot!(check("
create procedure p(x int)
  language sql
  as $$ select 1 $$;
call p('x');
call p(x => 'y');
call p('1');
"), @"
    error: invalid input value `x` for type `int4`
      ╭▸ 
    5 │ call p('x');
      ╰╴       ━━━
    error: invalid input value `y` for type `int4`
      ╭▸ 
    6 │ call p(x => 'y');
      ╰╴            ━━━
    ");
}

#[test]
fn event_trigger_support_context() {
    assert_snapshot!(check("
select * from pg_event_trigger_ddl_commands();
select * from pg_event_trigger_dropped_objects();
select pg_event_trigger_table_rewrite_oid();
select pg_event_trigger_table_rewrite_reason();

create function helper() returns oid
  language sql
  as 'select pg_event_trigger_table_rewrite_oid()';
"), @"
    error: `pg_event_trigger_ddl_commands` can only be called from an event trigger
      ╭▸ 
    2 │ select * from pg_event_trigger_ddl_commands();
      ╰╴              ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: `pg_event_trigger_dropped_objects` can only be called from an event trigger
      ╭▸ 
    3 │ select * from pg_event_trigger_dropped_objects();
      ╰╴              ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: `pg_event_trigger_table_rewrite_oid` can only be called from an event trigger
      ╭▸ 
    4 │ select pg_event_trigger_table_rewrite_oid();
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: `pg_event_trigger_table_rewrite_reason` can only be called from an event trigger
      ╭▸ 
    5 │ select pg_event_trigger_table_rewrite_reason();
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn alter_function_aggregate() {
    assert_snapshot!(check("
create aggregate ag(int) (
  sfunc = int4pl,
  stype = int
);
alter function ag(int) immutable;
alter function ag rename to other;

alter aggregate ag(int) rename to renamed;
"), @"
    error: `ag` is an aggregate, not a function
      ╭▸ 
    6 │ alter function ag(int) immutable;
      ╰╴               ━━
    error: `ag` is an aggregate, not a function
      ╭▸ 
    7 │ alter function ag rename to other;
      ╰╴               ━━
    ");
}

#[test]
fn unquoted_polymorphic_body() {
    assert_snapshot!(check("
create function f(anyelement) returns int
  language sql
  return 1;
create function g(anycompatible) returns int
  language sql
  begin atomic
    select 1;
  end;
create procedure p(anyelement)
  language sql
  begin atomic
    select 1;
  end;

create function ok(anyelement) returns int
  language sql
  as 'select 1';
"), @"
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    4 │   return 1;
      ╰╴  ━━━━━━━━
    error: unquoted function bodies cannot have polymorphic parameters
      ╭▸ 
    7 │ ┏   begin atomic
    8 │ ┃     select 1;
    9 │ ┃   end;
      ╰╴┗━━━━━┛
    error: unquoted procedure bodies cannot have polymorphic parameters
       ╭▸ 
    12 │ ┏   begin atomic
    13 │ ┃     select 1;
    14 │ ┃   end;
       ╰╴┗━━━━━┛
    ");
}

#[test]
fn sql_trigger_parameter_and_unknown_result() {
    assert_snapshot!(check("
create function f(trigger) returns int
  language sql
  as 'select 1';
create function g() returns unknown
  language sql
  as 'select ''x''';
"), @"
    error: functions cannot have parameters of type `trigger`
      ╭▸ 
    2 │ create function f(trigger) returns int
      ╰╴                  ━━━━━━━
    ");
}

#[test]
fn sql_pseudo_types() {
    assert_snapshot!(check("
create function f1(a cstring) returns int
  language sql
  as 'select 1';
create function f2() returns cstring
  language sql
  as 'select null';
create function f3() returns language_handler
  language sql
  as 'select null';
create function f4() returns internal
  language sql
  as 'select null';

create function ok() returns void
  language sql
  as 'select 1';
create function poly(anyelement) returns anyelement
  language sql
  as 'select $1';
"), @"
    error: functions cannot have parameters of type `cstring`
      ╭▸ 
    2 │ create function f1(a cstring) returns int
      ╰╴                   ━━━━━━━━━
    error: functions cannot return type `cstring`
      ╭▸ 
    5 │ create function f2() returns cstring
      ╰╴                ━━
    error: functions cannot return type `language_handler`
      ╭▸ 
    8 │ create function f3() returns language_handler
      ╰╴                ━━
    error: a result of type `internal` requires an input parameter of type `internal`
       ╭▸ 
    11 │ create function f4() returns internal
       ╰╴                ━━
    error: functions cannot return type `internal`
       ╭▸ 
    11 │ create function f4() returns internal
       ╰╴                ━━
    ");
}

#[test]
fn sql_trigger_result() {
    assert_snapshot!(check("
create function f() returns trigger
  language sql
  as 'select null';
create function inline_trigger() returns trigger
  language sql
  return null;

create function ok() returns trigger
  language plpgsql
  as 'begin return new; end';
"), @"
    error: functions cannot return type `trigger`
      ╭▸ 
    2 │ create function f() returns trigger
      ╰╴                ━
    error: functions cannot return type `trigger`
      ╭▸ 
    5 │ create function inline_trigger() returns trigger
      ╰╴                ━━━━━━━━━━━━━━
    ");
}

#[test]
fn polymorphic_result_parameters() {
    assert_snapshot!(check("
create function f1() returns anyelement
  language sql
  as 'select 1';
create function f2(anycompatible) returns anyelement
  language sql
  as 'select $1';
create function f3(anyelement) returns anyrange
  language sql
  as 'select null';
create function f4(anycompatible) returns anycompatiblerange
  language sql
  as 'select null';

create function ok1(anyarray) returns anyelement
  language sql
  as 'select null';
create function ok2(anymultirange) returns anyrange
  language sql
  as 'select null';
create function ok3(anycompatiblerange) returns anycompatible
  language sql
  as 'select null';
"), @"
    error: result type `anyelement` cannot be determined from the input parameters
      ╭▸ 
    2 │ create function f1() returns anyelement
      ╰╴                ━━
    error: result type `anyelement` cannot be determined from the input parameters
      ╭▸ 
    5 │ create function f2(anycompatible) returns anyelement
      ╰╴                ━━
    error: result type `anyrange` cannot be determined from the input parameters
      ╭▸ 
    8 │ create function f3(anyelement) returns anyrange
      ╰╴                ━━
    error: result type `anycompatiblerange` cannot be determined from the input parameters
       ╭▸ 
    11 │ create function f4(anycompatible) returns anycompatiblerange
       ╰╴                ━━
    ");
}

#[test]
fn replace_routine_kind() {
    assert_snapshot!(check("
create function f() returns int
  language sql
  as 'select 1';
create or replace procedure f()
  language sql
  as 'select 1';
select f();

create procedure p()
  language sql
  as 'select 1';
create or replace function p() returns int
  language sql
  as 'select 1';
call p();

create or replace function f() returns int
  language sql
  as 'select 2';
create or replace procedure p()
  language sql
  as 'select 2';
"), @"
    error: `f` is a function, not a procedure
      ╭▸ 
    5 │ create or replace procedure f()
      ╰╴                            ━
    error: `p` is a procedure, not a function
       ╭▸ 
    13 │ create or replace function p() returns int
       ╰╴                           ━
    ");
}

#[test]
fn direct_trigger_function_call() {
    assert_snapshot!(check("
create function tf() returns trigger
  language plpgsql
  as 'begin return new; end';
select tf();

create function ef() returns event_trigger
  language plpgsql
  as 'begin end';
select ef();

create table t (a int);
create trigger tr
  before insert
  on t
  for each row
  execute function tf();
create event trigger et on ddl_command_start execute function ef();
"), @"
    error: trigger functions cannot be called directly
      ╭▸ 
    5 │ select tf();
      ╰╴       ━━━━
    error: trigger functions cannot be called directly
       ╭▸ 
    10 │ select ef();
       ╰╴       ━━━━
    ");
}

#[test]
fn routine_body_definition() {
    assert_snapshot!(check("
create function f1() returns int
  language sql;
create function f2() returns int
  language sql
  as 'select 1', 'x';
create function f3() returns int
  language internal
  as 'nope';

create function ok(int) returns int
  language internal
  as 'int4abs';
create function int4abs(int) returns int
  language internal;
create function c_function(int) returns int
  language c
  as 'module', 'symbol';
"), @"
    error: routine definition is missing a body
      ╭▸ 
    2 │ create function f1() returns int
      ╰╴                ━━
    error: language `sql` requires a single body string
      ╭▸ 
    6 │   as 'select 1', 'x';
      ╰╴     ━━━━━━━━━━━━━━━
    error: unknown internal function `nope`
      ╭▸ 
    9 │   as 'nope';
      ╰╴     ━━━━━━
    ");
}

#[test]
fn variadic_parameter_type() {
    assert_snapshot!(check("
create function f(variadic a int) returns int
  language sql
  as 'select 1';
create procedure p(variadic a text)
  language sql
  as 'select 1';

create function ok(variadic a int[]) returns int
  language sql
  as 'select 1';
create function poly(variadic a anyarray) returns int
  language sql
  as 'select 1';
create function compatible(variadic a anycompatiblearray) returns int
  language sql
  as 'select 1';
"), @"
    error: variadic parameter must have an array type, found `int4`
      ╭▸ 
    2 │ create function f(variadic a int) returns int
      ╰╴                  ━━━━━━━━━━━━━━
    error: variadic parameter must have an array type, found `text`
      ╭▸ 
    5 │ create procedure p(variadic a text)
      ╰╴                   ━━━━━━━━━━━━━━━
    ");
}

#[test]
fn parameter_default_type() {
    assert_snapshot!(check("
create function f(a int default 'x'::text) returns int
  language sql
  as 'select 1';
create procedure p(a int default 'x'::text)
  language sql
  as 'select 1';

create function g(a int default 'x') returns int
  language sql
  as 'select 1';

create function ok(a smallint default 1) returns int
  language sql
  as 'select 1';
create function ok_literal(a int default '1') returns int
  language sql
  as 'select 1';
"), @"
    error: parameter default has type `text`, expected `int4`
      ╭▸ 
    2 │ create function f(a int default 'x'::text) returns int
      ╰╴                                ━━━━━━━━━
    error: parameter default has type `text`, expected `int4`
      ╭▸ 
    5 │ create procedure p(a int default 'x'::text)
      ╰╴                                 ━━━━━━━━━
    error: invalid input value `x` for type `int4`
      ╭▸ 
    9 │ create function g(a int default 'x') returns int
      ╰╴                                ━━━
    ");
}

#[test]
fn sql_body_result_type() {
    assert_snapshot!(check("
create function f() returns int
  language sql
  as $$select 'x'::text$$;

create table t (
  a int,
  b text
);
create function g() returns setof t
  language sql
  as $$select 1$$;
create function h() returns t
  language sql
  as $$select 1, 2$$;
create function wrong_columns() returns table (a int, b int)
  language sql
  as $$select 1$$;

create function ok() returns int
  language sql
  as $$select '1'$$;
create function ok_table() returns setof t
  language sql
  as $$select 1, 'a'$$;
create function ok_composite() returns t
  language sql
  as $$select row(1, 'a')::t$$;
create function ok_assignment() returns smallint
  language sql
  as $$select 1$$;
create function ok_void() returns void
  language sql
  as $$select 1$$;
create function ok_union() returns int
  language sql
  as $$select 1 union all select 2$$;

set check_function_bodies = off;
create function unchecked() returns int
  language sql
  as $$select 'x'::text$$;
"), @"
    error: mismatched types in function result
      ╭▸ 
    4 │   as $$select 'x'::text$$;
      │        ━━━━━━━━━━━━━━━━
      │
      ╰ note: expected `int4`
    error: mismatched types in function result
       ╭▸ 
    12 │   as $$select 1$$;
       │        ━━━━━━━━
       │
       ╰ note: expected `t`
    error: mismatched types in function result
       ╭▸ 
    18 │   as $$select 1$$;
       │        ━━━━━━━━
       │
       ╰ note: expected `record`
    ");
}

#[test]
fn create_function_params() {
    assert_snapshot!(check("
create function add(a int, b int) returns int
  language sql
  return a + b + c;
"), @"
    error: cannot find column `c`
      ╭▸ 
    4 │   return a + b + c;
      ╰╴                 ━
    ");
}

#[test]
fn create_function_positional_params() {
    assert_snapshot!(check("
create function f(int, int) returns int
  language sql
  return $1 + $2 + $3;
"), @"
    error: cannot find parameter `$3`
      ╭▸ 
    4 │   return $1 + $2 + $3;
      ╰╴                   ━━
    ");
}

#[test]
fn create_function_atomic_body() {
    assert_snapshot!(check("
create table users (id int, name text);
create function user_name(user_id int) returns text
  language sql
begin atomic
  select name from users where id = user_id and email = user_name.user_id;
end;
"), @"
    error: cannot find column `email`
      ╭▸ 
    6 │   select name from users where id = user_id and email = user_name.user_id;
      ╰╴                                                ━━━━━
    ");
}

#[test]
fn create_function_qualified_param() {
    assert_snapshot!(check("
create function f(a int) returns int
  language sql
  return f.a + f.b;
"), @"
    error: cannot find parameter `b`
      ╭▸ 
    4 │   return f.a + f.b;
      ╰╴                 ━
    ");
}

#[test]
fn create_function_column_shadows_param() {
    assert_snapshot!(check("
create table t (a int);
create function f(a int, b int) returns setof int
  language sql
begin atomic
  select a + b from t;
end;
"), @"no diagnostics");
}

#[test]
fn create_function_returns_table() {
    assert_snapshot!(check("
create function f() returns table (x int, y text)
  language sql
  return null;
select x, y, z from f();
select t.x, t.z from f() as t;
"), @"
    error: cannot find column `z`
      ╭▸ 
    5 │ select x, y, z from f();
      │              ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    5 - select x, y, z from f();
    5 + select x, y, x from f();
      ╰╴
    error: cannot find column `t.z`
      ╭▸ 
    6 │ select t.x, t.z from f() as t;
      │               ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    6 - select t.x, t.z from f() as t;
    6 + select t.x, t.x from f() as t;
      ╰╴
    ");
}

#[test]
fn create_function_out_params() {
    assert_snapshot!(check("
create function f(in a int, out x int, inout y int) returns record
  language sql
  return null;
select x, y, a from f(1, 2);
"), @"
    error: cannot find column `a`
      ╭▸ 
    5 │ select x, y, a from f(1, 2);
      │              ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    5 - select x, y, a from f(1, 2);
    5 + select x, y, x from f(1, 2);
      ╰╴
    ");
}

#[test]
fn unknown_function() {
    assert_snapshot!(check("
select foo(1), x from bar(2);
"), @"
    error: cannot find function `foo(int4)`
      ╭▸ 
    2 │ select foo(1), x from bar(2);
      ╰╴       ━━━
    error: cannot find function `bar(int4)`
      ╭▸ 
    2 │ select foo(1), x from bar(2);
      ╰╴                      ━━━
    ");
}

#[test]
fn named_args_are_not_columns() {
    assert_snapshot!(check("
create function f(a int, b int) returns int language sql return a + b;
select f(a => 1, b => x), g(y => 1), f(zz => 1);
"), @"
    error: cannot find column `x`
      ╭▸ 
    3 │ select f(a => 1, b => x), g(y => 1), f(zz => 1);
      ╰╴                      ━
    error: cannot find function `g(y => int4)`
      ╭▸ 
    3 │ select f(a => 1, b => x), g(y => 1), f(zz => 1);
      │                           ━
      ╰╴
    help: a function with a similar name exists
      ╭╴
    3 - select f(a => 1, b => x), g(y => 1), f(zz => 1);
    3 + select f(a => 1, b => x), f(y => 1), f(zz => 1);
      ╰╴
    error: function `f` has no parameter named `zz`
      ╭▸ 
    3 │ select f(a => 1, b => x), g(y => 1), f(zz => 1);
      ╰╴                                       ━━
    ");
}

#[test]
fn named_arg_name_does_not_exist() {
    assert_snapshot!(check("
create function f(a int) returns int language sql return a;
create function g(int) returns int language sql return $1;
select f(z => 1), g(a => 1);
"), @"
    error: function `f` has no parameter named `z`
      ╭▸ 
    4 │ select f(z => 1), g(a => 1);
      ╰╴         ━
    error: function `g` has no parameter named `a`
      ╭▸ 
    4 │ select f(z => 1), g(a => 1);
      ╰╴                    ━
    ");
}

#[test]
fn unknown_schema_function() {
    assert_snapshot!(check("
select myschema.f(1), pg_catalog.nope();
"), @"
    error: cannot find schema `myschema`
      ╭▸ 
    2 │ select myschema.f(1), pg_catalog.nope();
      ╰╴       ━━━━━━━━
    error: cannot find function `myschema.f(int4)`
      ╭▸ 
    2 │ select myschema.f(1), pg_catalog.nope();
      ╰╴                ━
    error: cannot find function `pg_catalog.nope()`
      ╭▸ 
    2 │ select myschema.f(1), pg_catalog.nope();
      ╰╴                                 ━━━━
    ");
}

#[test]
fn create_function_sql_body() {
    assert_snapshot!(check("
create table users (id int, name text);
create function user_name(user_id int) returns text
  language sql
  as $$
    select name from users where id = user_id and email = $1 and id = $2;
  $$;
create function f(a int) returns int
  as 'select a + b + f.c'
  language sql;
"), @"
    error: cannot find column `email`
      ╭▸ 
    6 │     select name from users where id = user_id and email = $1 and id = $2;
      ╰╴                                                  ━━━━━
    error: cannot find parameter `$2`
      ╭▸ 
    6 │     select name from users where id = user_id and email = $1 and id = $2;
      ╰╴                                                                      ━━
    error: cannot find column `b`
      ╭▸ 
    9 │   as 'select a + b + f.c'
      ╰╴                 ━
    error: cannot find parameter `c`
      ╭▸ 
    9 │   as 'select a + b + f.c'
      ╰╴                       ━
    ");
}

#[test]
fn create_function_sql_body_escaped_string() {
    assert_snapshot!(check("
create table t (a text);
create function f() returns text
  as 'select ''x'' || a || b from t'
  language sql;
create function g() returns text
  as E'select\\n''x'' || nope'
  language sql;
"), @r"
    error: cannot find column `b`
      ╭▸ 
    4 │   as 'select ''x'' || a || b from t'
      │                            ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    4 -   as 'select ''x'' || a || b from t'
    4 +   as 'select ''x'' || a || a from t'
      ╰╴
    error: cannot find column `nope`
      ╭▸ 
    7 │   as E'select\n''x'' || nope'
      ╰╴                        ━━━━
    ");
}

#[test]
fn create_function_sql_body_multiple_stmts() {
    assert_snapshot!(check("
create function f() returns int
  language sql
  as $body$
    select x from nope;
    with t as (select 1 a) select a, b from t;
  $body$;
"), @"
    error: cannot find relation `nope`
      ╭▸ 
    5 │     select x from nope;
      ╰╴                  ━━━━
    error: cannot find column `b`
      ╭▸ 
    6 │     with t as (select 1 a) select a, b from t;
      │                                      ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    6 -     with t as (select 1 a) select a, b from t;
    6 +     with t as (select 1 a) select a, a from t;
      ╰╴
    ");
}

#[test]
fn create_function_sql_body_nested() {
    assert_snapshot!(check("
create function f() returns int
  language sql
  as $outer$
    create function g(a int) returns int
      language sql
      as $$ select a + b $$;
  $outer$;
"), @"
    error: cannot find column `b`
      ╭▸ 
    7 │       as $$ select a + b $$;
      ╰╴                       ━
    ");
}

#[test]
fn create_function_sql_body_fixes() {
    assert_snapshot!(check("
-- 🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀
create table t (a int primary key);
create table p (a int) partition by list (a);
create table child (a int references t (a));
create function rec() returns record
  language sql
  as 'select 1';

create function f_fixes() returns void
  language sql
  as $body$
    insert into t values (1) on conflict do select;
    select * from rec() with ordinality as r(a int);
    select * from t, (select t.a) s;
    truncate only (p);
    truncate t;
    truncate t restrict;
    create function inner_f(out a int) returns text language sql as 'select 1';
  $body$;
"), @"
    error: `on conflict do select` requires a conflict target
       ╭▸ 
    13 │     insert into t values (1) on conflict do select;
       │                              ━━━━━━━━━━━
       │
       ╰ help: specify a conflict target, like `on conflict (column_name)`
    error: `on conflict do select` requires a `returning` clause
       ╭▸ 
    13 │     insert into t values (1) on conflict do select;
       │                                          ━━━━━━━━━
       ╰╴
    help: add a `returning` clause to return the conflicting rows
       ╭╴
    13 │     insert into t values (1) on conflict do select returning *;
       ╰╴                                                   +++++++++++
    error: `with ordinality` cannot be used with a column definition list
       ╭▸ 
    14 │     select * from rec() with ordinality as r(a int);
       │                                             ━━━━━━━
       ╰╴
    help: put the column definition list inside `rows from`
       ╭╴
    14 -     select * from rec() with ordinality as r(a int);
    14 +     select * from rows from (rec() as (a int)) with ordinality as r;
       ╰╴
    error: table `t` is not in the `from` clause
       ╭▸ 
    15 │     select * from t, (select t.a) s;
       │                              ━
       ╰╴
    help: to reference table `t`, mark the subquery as `lateral`
       ╭╴
    15 │     select * from t, lateral (select t.a) s;
       ╰╴                     +++++++
    error: cannot use `only` to truncate partitioned table `p`
       ╭▸ 
    16 │     truncate only (p);
       │                    ━
       ╰╴
    help: remove `only` to also truncate the partitions
       ╭╴
    16 -     truncate only (p);
    16 +     truncate p;
       ╰╴
    error: cannot truncate `t` because a foreign key references it
       ╭▸ 
    17 │     truncate t;
       │              ━
       │
       ╰ note: table `child` references `t`
    help: truncate `child` at the same time, or use `cascade`
       ╭╴
    17 │     truncate t cascade;
       ╰╴               +++++++
    error: cannot truncate `t` because a foreign key references it
       ╭▸ 
    18 │     truncate t restrict;
       │              ━
       │
       ╰ note: table `child` references `t`
    help: truncate `child` at the same time, or use `cascade`
       ╭╴
    18 -     truncate t restrict;
    18 +     truncate t cascade;
       ╰╴
    error: function `inner_f` must return `int4` because it has `out` parameters
       ╭▸ 
    19 │     create function inner_f(out a int) returns text language sql as 'select 1';
       │                                                ━━━━
       ╰╴
    help: the `out` parameters already determine the result type
       ╭╴
    19 -     create function inner_f(out a int) returns text language sql as 'select 1';
    19 +     create function inner_f(out a int) language sql as 'select 1';
       ╰╴
    ");
}

#[test]
fn create_function_non_sql_body() {
    assert_snapshot!(check("
create function f() returns int
  language plpgsql
  as $$ select x from nope; $$;
"), @"no diagnostics");
}

#[test]
fn rollback_create_function() {
    assert_snapshot!(check("
begin;
create function f() returns int as 'select 1' language sql;
rollback;
select f();
"), @"
    error: cannot find function `f()`
      ╭▸ 
    5 │ select f();
      ╰╴       ━
    ");
}

#[test]
fn param_default_missing() {
    assert_snapshot!(check("
create function f(a int default nope(), b int = 1) returns int language sql return a;
"), @"
    error: cannot find function `nope()`
      ╭▸ 
    2 │ create function f(a int default nope(), b int = 1) returns int language sql return a;
      ╰╴                                ━━━━
    ");
}

#[test]
fn duplicate_function() {
    assert_snapshot!(check("
create function f(a int) returns int as 'select 1' language sql;
create function f(b int) returns text as 'select 1' language sql;
create function f(a text) returns int as 'select 1' language sql;
create function f(a int, out b int) as 'select 1' language sql;
create or replace function f(a int) returns int as 'select 1' language sql;
create function lower(text) returns text as 'select 1' language sql;
"), @"
    error: function `f` with the same argument types already exists
      ╭▸ 
    3 │ create function f(b int) returns text as 'select 1' language sql;
      ╰╴                ━
    error: function `f` with the same argument types already exists
      ╭▸ 
    5 │ create function f(a int, out b int) as 'select 1' language sql;
      ╰╴                ━
    ");
}

#[test]
fn create_procedure_params() {
    assert_snapshot!(check("
create table t (a int);
create procedure p(x int)
  language sql
begin atomic
  insert into t (a) values (x + y);
end;
"), @"
    error: cannot find column `y`
      ╭▸ 
    6 │   insert into t (a) values (x + y);
      ╰╴                                ━
    ");
}

#[test]
fn create_procedure_string_body() {
    assert_snapshot!(check("
create table t (a int);
create procedure p(x int) language sql as 'insert into t (b) values (x)';
"), @"
    error: cannot find column `t.b`
      ╭▸ 
    3 │ create procedure p(x int) language sql as 'insert into t (b) values (x)';
      │                                                           ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    3 - create procedure p(x int) language sql as 'insert into t (b) values (x)';
    3 + create procedure p(x int) language sql as 'insert into t (a) values (x)';
      ╰╴
    ");
}

#[test]
fn duplicate_procedure() {
    assert_snapshot!(check("
create procedure p(a int) language sql as 'select 1';
create procedure p(b int) language sql as 'select 1';
create function p(a int) returns int language sql as 'select 1';
create procedure p(a text) language sql as 'select 1';
create or replace procedure p(a int) language sql as 'select 1';
"), @"
    error: function `p` with the same argument types already exists
      ╭▸ 
    3 │ create procedure p(b int) language sql as 'select 1';
      ╰╴                 ━
    error: function `p` with the same argument types already exists
      ╭▸ 
    4 │ create function p(a int) returns int language sql as 'select 1';
      ╰╴                ━
    error: `p` is a function, not a procedure
      ╭▸ 
    6 │ create or replace procedure p(a int) language sql as 'select 1';
      ╰╴                            ━
    ");
}

#[test]
fn procedure_not_callable_in_expr() {
    assert_snapshot!(check("
create procedure p(a int) language sql as 'select 1';
select p(1);
select public.p(a => 1);
select p(1) + 1;
select p(1), 2;
select p(1) as x;
select * from p(1);
with c as (select 1) select p(1);
select (select p(1));
select p('a', 'b');
create function f() returns void language sql as $$ select p(1) $$;
"), @"
    error: expected function, found procedure `p(int4)`
      ╭▸ 
    3 │ select p(1);
      │        ━
      ╰╴
    help: use `call` to call a procedure
      ╭╴
    3 - select p(1);
    3 + call p(1);
      ╰╴
    error: expected function, found procedure `public.p(a => int4)`
      ╭▸ 
    4 │ select public.p(a => 1);
      │               ━
      ╰╴
    help: use `call` to call a procedure
      ╭╴
    4 - select public.p(a => 1);
    4 + call public.p(a => 1);
      ╰╴
    error: expected function, found procedure `p(int4)`
      ╭▸ 
    5 │ select p(1) + 1;
      │        ━
      │
      ╰ help: use `call` to call a procedure
    error: expected function, found procedure `p(int4)`
      ╭▸ 
    6 │ select p(1), 2;
      │        ━
      │
      ╰ help: use `call` to call a procedure
    error: expected function, found procedure `p(int4)`
      ╭▸ 
    7 │ select p(1) as x;
      │        ━
      │
      ╰ help: use `call` to call a procedure
    error: expected function, found procedure `p(int4)`
      ╭▸ 
    8 │ select * from p(1);
      │               ━
      │
      ╰ help: use `call` to call a procedure
    error: expected function, found procedure `p(int4)`
      ╭▸ 
    9 │ with c as (select 1) select p(1);
      │                             ━
      │
      ╰ help: use `call` to call a procedure
    error: expected function, found procedure `p(int4)`
       ╭▸ 
    10 │ select (select p(1));
       │                ━
       │
       ╰ help: use `call` to call a procedure
    error: cannot find function `p(unknown, unknown)`
       ╭▸ 
    11 │ select p('a', 'b');
       │        ━
       ╰╴
    help: a function with a similar name exists
       ╭╴
    11 │ select pi('a', 'b');
       ╰╴        +
    error: expected function, found procedure `p(int4)`
       ╭▸ 
    12 │ create function f() returns void language sql as $$ select p(1) $$;
       │                                                            ━
       ╰╴
    help: use `call` to call a procedure
       ╭╴
    12 - create function f() returns void language sql as $$ select p(1) $$;
    12 + create function f() returns void language sql as $$ call p(1) $$;
       ╰╴
    ");
}

#[test]
fn drop_function() {
    assert_snapshot!(check("
create function f(int) returns int language sql return 1;
create function g() returns int language sql return 1;
create procedure p() language sql begin atomic select 1; end;
drop function f(int), g;
select f(1), g();
drop function f(int);
drop function if exists f(int);
drop function p();
drop function nope;
"), @"
    error: cannot find function `f(int4)`
      ╭▸ 
    6 │ select f(1), g();
      ╰╴       ━
    error: cannot find function `g()`
      ╭▸ 
    6 │ select f(1), g();
      ╰╴             ━
    error: cannot find function `f(int4)`
      ╭▸ 
    7 │ drop function f(int);
      ╰╴              ━
    error: `p` is a procedure, not a function
      ╭▸ 
    9 │ drop function p();
      ╰╴              ━
    error: cannot find function `nope`
       ╭▸ 
    10 │ drop function nope;
       ╰╴              ━━━━
    ");
}

#[test]
fn drop_function_rollback() {
    assert_snapshot!(check("
create function f() returns int language sql return 1;
begin;
drop function f;
rollback;
select f();
"), @"no diagnostics");
}

#[test]
fn drop_function_not_unique() {
    assert_snapshot!(check("
create function f(int) returns int language sql return 1;
create function f(text) returns int language sql return 1;
drop function f;
drop function f(text);
drop function f;
select f(1);
"), @"
    error: function `f` is ambiguous
      ╭▸ 
    4 │ drop function f;
      ╰╴              ━
    error: cannot find function `f(int4)`
      ╭▸ 
    7 │ select f(1);
      ╰╴       ━
    ");
}

#[test]
fn drop_procedure_and_routine() {
    assert_snapshot!(check("
create procedure p(int) language sql begin atomic select 1; end;
create function f() returns int language sql return 1;
drop procedure f();
drop procedure p(int);
call p(1);
drop routine f;
select f();
drop routine if exists f;
drop procedure if exists p;
"), @"
    error: `f` is a function, not a procedure
      ╭▸ 
    4 │ drop procedure f();
      ╰╴               ━
    error: cannot find procedure `p(int4)`
      ╭▸ 
    6 │ call p(1);
      ╰╴     ━
    error: cannot find function `f()`
      ╭▸ 
    8 │ select f();
      ╰╴       ━
    ");
}

#[test]
fn create_or_replace_function_then_drop() {
    assert_snapshot!(check("
create function f() returns int language sql return 1;
create or replace function f() returns int language sql return 2;
drop function f();
select f();
"), @"
    error: cannot find function `f()`
      ╭▸ 
    5 │ select f();
      ╰╴       ━
    ");
}

#[test]
fn alter_function_rename() {
    assert_snapshot!(check("
create function f(int) returns int language sql return 1;
create function g(int) returns int language sql return 1;
alter function f(int) rename to h;
select f(1);
select h(1);
alter function h rename to g;
alter function nope(int) rename to x;
"), @"
    error: cannot find function `f(int4)`
      ╭▸ 
    5 │ select f(1);
      │        ━
      ╰╴
    help: a function with a similar name exists
      ╭╴
    5 - select f(1);
    5 + select h(1);
      ╰╴
    error: function `g` with the same argument types already exists in schema `public`
      ╭▸ 
    7 │ alter function h rename to g;
      ╰╴                           ━
    error: cannot find function `nope(int4)`
      ╭▸ 
    8 │ alter function nope(int) rename to x;
      ╰╴               ━━━━
    ");
}

#[test]
fn alter_function_set_schema() {
    assert_snapshot!(check("
create schema s;
create function f() returns int language sql return 1;
alter function f() set schema s;
select f();
select s.f();
alter function s.f() set schema nope;
"), @"
    error: cannot find function `f()`
      ╭▸ 
    5 │ select f();
      │        ━
      │
      ╰ note: a function named `f` exists in schema `s`, which is not in the `search_path`
    help: qualify the call with schema `s`
      ╭╴
    5 │ select s.f();
      ╰╴       ++
    error: cannot find schema `nope`
      ╭▸ 
    7 │ alter function s.f() set schema nope;
      ╰╴                                ━━━━
    ");
}

#[test]
fn alter_function_options() {
    assert_snapshot!(check("
create function f() returns int language sql return 1;
alter function f() owner to nope;
alter function f() depends on extension nope;
alter function f() no depends on extension nope;
alter function f() support nope;
alter function f() immutable strict;
"), @"
    error: cannot find role `nope`
      ╭▸ 
    3 │ alter function f() owner to nope;
      ╰╴                            ━━━━
    error: cannot find extension `nope`
      ╭▸ 
    4 │ alter function f() depends on extension nope;
      ╰╴                                        ━━━━
    error: cannot find extension `nope`
      ╭▸ 
    5 │ alter function f() no depends on extension nope;
      ╰╴                                           ━━━━
    error: cannot find function `nope`
      ╭▸ 
    6 │ alter function f() support nope;
      ╰╴                           ━━━━
    ");
}

#[test]
fn alter_procedure_and_routine() {
    assert_snapshot!(check("
create procedure p() language sql begin atomic select 1; end;
alter procedure p() rename to q;
call p();
call q();
alter routine q rename to r;
call r();
alter procedure nope() security definer;
alter routine nope() security definer;
"), @"
    error: cannot find procedure `p()`
      ╭▸ 
    4 │ call p();
      │      ━
      ╰╴
    help: a procedure with a similar name exists
      ╭╴
    4 - call p();
    4 + call q();
      ╰╴
    error: cannot find procedure `nope()`
      ╭▸ 
    8 │ alter procedure nope() security definer;
      ╰╴                ━━━━
    error: cannot find function `nope()`
      ╭▸ 
    9 │ alter routine nope() security definer;
      ╰╴              ━━━━
    ");
}

#[test]
fn call_procedure() {
    assert_snapshot!(check("
create procedure p(a int, b text default 'x') language sql begin atomic select 1; end;
create function f() returns int language sql return 1;
call p(1);
call p(1, 'y');
call p(a => 1, b => 'y');
call p(c => 1);
call f();
call public.f();
call f(1);
call count(1);
call nope();
call p((select x from nope));
"), @"
    error: procedure `p` has no parameter named `c`
      ╭▸ 
    7 │ call p(c => 1);
      ╰╴       ━
    error: expected procedure, found function `f()`
      ╭▸ 
    8 │ call f();
      │      ━
      ╰╴
    help: use `select` to call a function
      ╭╴
    8 - call f();
    8 + select f();
      ╰╴
    error: expected procedure, found function `public.f()`
      ╭▸ 
    9 │ call public.f();
      │             ━
      ╰╴
    help: use `select` to call a function
      ╭╴
    9 - call public.f();
    9 + select public.f();
      ╰╴
    error: cannot find procedure `f(int4)`
       ╭▸ 
    10 │ call f(1);
       │      ━
       ╰╴
    help: a procedure with a similar name exists
       ╭╴
    10 - call f(1);
    10 + call p(1);
       ╰╴
    error: expected procedure, found function `count(int4)`
       ╭▸ 
    11 │ call count(1);
       │      ━━━━━
       ╰╴
    help: use `select` to call a function
       ╭╴
    11 - call count(1);
    11 + select count(1);
       ╰╴
    error: cannot find procedure `nope()`
       ╭▸ 
    12 │ call nope();
       ╰╴     ━━━━
    error: subqueries are not allowed in `call` arguments
       ╭▸ 
    13 │ call p((select x from nope));
       ╰╴        ━━━━━━━━━━━━━━━━━━
    error: cannot find relation `nope`
       ╭▸ 
    13 │ call p((select x from nope));
       ╰╴                      ━━━━
    ");
}

#[test]
fn call_procedure_out_param() {
    assert_snapshot!(check("
create procedure p(a int, out b int) language sql begin atomic select 1; end;
call p(1, null);
call p(1);
"), @"
    error: procedure `p` takes 2 arguments but 1 argument was supplied
      ╭▸ 
    4 │ call p(1);
      │      ━
      │
      ╰ note: missing `b`
    ");
}

#[test]
fn percent_type_param() {
    assert_snapshot!(check("
create table t (a int, b text);
create function f(x t.a%type) returns t.b%type language sql as 'select null';
drop function f(int);
create function h(x public.t.a%type) returns int language sql as 'select 1';
drop function h(int);
create function k(x t.nope%type) returns int language sql as 'select 1';
create function m(x nope.a%type) returns int language sql as 'select 1';
"), @"
    error: cannot find column `t.nope`
      ╭▸ 
    7 │ create function k(x t.nope%type) returns int language sql as 'select 1';
      ╰╴                      ━━━━
    error: cannot find relation `nope`
      ╭▸ 
    8 │ create function m(x nope.a%type) returns int language sql as 'select 1';
      ╰╴                    ━━━━
    ");
}

#[test]
fn procedure_out_params_in_signature() {
    assert_snapshot!(check("
create procedure p(a int, out b int) language sql as 'select 1';
create procedure p(a int) language sql as 'select 1';
create procedure p(a int, out b int) language sql as 'select 1';
create procedure p(a int, inout b int) language sql as 'select 1';
create function f(a int, out b int) language sql as 'select 1';
create function f(a int) returns int language sql as 'select 1';
"), @"
    error: function `p` with the same argument types already exists
      ╭▸ 
    3 │ create procedure p(a int) language sql as 'select 1';
      ╰╴                 ━
    error: function `p` with the same argument types already exists
      ╭▸ 
    4 │ create procedure p(a int, out b int) language sql as 'select 1';
      ╰╴                 ━
    error: function `f` with the same argument types already exists
      ╭▸ 
    7 │ create function f(a int) returns int language sql as 'select 1';
      ╰╴                ━
    ");
}

#[test]
fn drop_function_with_missing_arg_type() {
    assert_snapshot!(check("
create function add(bigint) returns bigint as $$ select 1 $$ language sql;
drop function add(complex);
"), @"
    error: cannot find type `complex`
      ╭▸ 
    3 │ drop function add(complex);
      ╰╴                  ━━━━━━━
    ");
}

#[test]
fn duplicate_param_name() {
    assert_snapshot!(check("
create function f(a int, a int) returns int language sql as 'select 1';
create function g(inout a int, out a int) language sql as 'select 1, 2';
create function h(a int, out a int) language sql as 'select 1';
create function i(variadic a int[], out a int) language sql as 'select 1';
create function j(a int) returns table (a int) language sql as 'select 1';
create function sfn(int, int, int) returns int language sql as 'select 1';
create aggregate k(a int, a int) (sfunc = sfn, stype = int);
"), @"
    error: parameter `a` defined more than once
      ╭▸ 
    2 │ create function f(a int, a int) returns int language sql as 'select 1';
      ╰╴                         ━
    error: parameter `a` defined more than once
      ╭▸ 
    3 │ create function g(inout a int, out a int) language sql as 'select 1, 2';
      ╰╴                                   ━
    error: parameter `a` defined more than once
      ╭▸ 
    8 │ create aggregate k(a int, a int) (sfunc = sfn, stype = int);
      ╰╴                          ━
    ");
}

#[test]
fn unresolved_function_arg_types() {
    assert_snapshot!(check("
create function foo(x int) returns int as 'select 1' language sql;
create function bar(a int, b int default 1) returns int as 'select 1' language sql;
create procedure p(int) as 'select 1' language sql;
select foo(1.5::float8);
select foo(1, 'a');
select foo();
select bar();
select bar(1, 2, 3);
select bar(1, 'a'::text);
select foo(y => 1);
select public.foo(variadic array[1]);
select nope();
select lower(1);
call p('a'::text);
"), @"
    error: mismatched types for argument `$1` of `foo`
      ╭▸ 
    5 │ select foo(1.5::float8);
      │            ━━━━━━━━━━━
      │
      ╰ note: expected `int4`, found `float8`
    error: function `foo` takes 1 argument but 2 arguments were supplied
      ╭▸ 
    6 │ select foo(1, 'a');
      ╰╴       ━━━
    error: function `foo` takes 1 argument but 0 arguments were supplied
      ╭▸ 
    7 │ select foo();
      │        ━━━
      │
      ╰ note: missing `x`
    error: function `bar` takes at least 1 argument but 0 arguments were supplied
      ╭▸ 
    8 │ select bar();
      │        ━━━
      │
      ╰ note: missing `a`
    error: function `bar` takes at most 2 arguments but 3 arguments were supplied
      ╭▸ 
    9 │ select bar(1, 2, 3);
      ╰╴       ━━━
    error: mismatched types for argument `$2` of `bar`
       ╭▸ 
    10 │ select bar(1, 'a'::text);
       │               ━━━━━━━━━
       │
       ╰ note: expected `int4`, found `text`
    error: function `foo` has no parameter named `y`
       ╭▸ 
    11 │ select foo(y => 1);
       ╰╴           ━
    error: mismatched types for argument `$1` of `public.foo`
       ╭▸ 
    12 │ select public.foo(variadic array[1]);
       │                   ━━━━━━━━━━━━━━━━━
       │
       ╰ note: expected `int4`, found `int4[]`
    error: cannot find function `nope()`
       ╭▸ 
    13 │ select nope();
       ╰╴       ━━━━
    error: cannot find function `lower(int4)`
       ╭▸ 
    14 │ select lower(1);
       │        ━━━━━
       │
       ├ note: candidate `lower(anymultirange)`
       ├ note: candidate `lower(anyrange)`
       ├ note: `lower(text)` expects `text` for argument `$1`, found `int4`
       ╰ help: consider adding explicit type casts
    error: mismatched types for argument `$1` of `p`
       ╭▸ 
    15 │ call p('a'::text);
       │        ━━━━━━━━━
       │
       ╰ note: expected `int4`, found `text`
    ");
}

#[test]
fn unresolved_function_signature() {
    assert_snapshot!(check("
create function g(int) returns int as 'select 1' language sql;
drop function g(text);
drop function g(x int, out y int);
drop function nope(variadic int[]);
drop procedure nope(int);
drop aggregate nope(int order by text);
drop aggregate nope(*);
drop routine nope(int);
alter function g(text) rename to h;
comment on function public.g(text) is 'x';
drop operator === (int, int);
drop operator ~~~ (none, int);
"), @"
    error: cannot find function `g(text)`
      ╭▸ 
    3 │ drop function g(text);
      ╰╴              ━
    error: cannot find function `nope(int4[])`
      ╭▸ 
    5 │ drop function nope(variadic int[]);
      ╰╴              ━━━━
    error: cannot find procedure `nope(int4)`
      ╭▸ 
    6 │ drop procedure nope(int);
      ╰╴               ━━━━
    error: cannot find aggregate `nope(int4, text)`
      ╭▸ 
    7 │ drop aggregate nope(int order by text);
      ╰╴               ━━━━
    error: cannot find aggregate `nope(*)`
      ╭▸ 
    8 │ drop aggregate nope(*);
      ╰╴               ━━━━
    error: cannot find function `nope(int4)`
      ╭▸ 
    9 │ drop routine nope(int);
      ╰╴             ━━━━
    error: cannot find function `g(text)`
       ╭▸ 
    10 │ alter function g(text) rename to h;
       ╰╴               ━
    error: cannot find function `public.g(text)`
       ╭▸ 
    11 │ comment on function public.g(text) is 'x';
       ╰╴                           ━
    error: cannot find operator `int4 === int4`
       ╭▸ 
    12 │ drop operator === (int, int);
       ╰╴              ━━━
    error: cannot find operator `~~~ int4`
       ╭▸ 
    13 │ drop operator ~~~ (none, int);
       ╰╴              ━━━
    ");
}

#[test]
fn similar_qualified_function() {
    assert_snapshot!(check("
create schema app;
create function app.do_thing(int) returns int as 'select 1' language sql;
create procedure app.do_proc() as 'select 1' language sql;
select app.do_thnig(1);
select pg_catalog.json_bild_object('a', 1);
call app.do_proc_();
drop function app.do_thnig(int);
"), @"
    error: cannot find function `app.do_thnig(int4)`
      ╭▸ 
    5 │ select app.do_thnig(1);
      │            ━━━━━━━━
      ╰╴
    help: a function with a similar name exists
      ╭╴
    5 - select app.do_thnig(1);
    5 + select app.do_thing(1);
      ╰╴
    error: cannot find function `pg_catalog.json_bild_object(unknown, int4)`
      ╭▸ 
    6 │ select pg_catalog.json_bild_object('a', 1);
      │                   ━━━━━━━━━━━━━━━━
      ╰╴
    help: a function with a similar name exists
      ╭╴
    6 │ select pg_catalog.json_build_object('a', 1);
      ╰╴                        +
    error: cannot find procedure `app.do_proc_()`
      ╭▸ 
    7 │ call app.do_proc_();
      │          ━━━━━━━━
      ╰╴
    help: a procedure with a similar name exists
      ╭╴
    7 - call app.do_proc_();
    7 + call app.do_proc();
      ╰╴
    error: cannot find function `app.do_thnig(int4)`
      ╭▸ 
    8 │ drop function app.do_thnig(int);
      │                   ━━━━━━━━
      ╰╴
    help: a function with a similar name exists
      ╭╴
    8 - drop function app.do_thnig(int);
    8 + drop function app.do_thing(int);
      ╰╴
    ");
}

#[test]
fn similar_unqualified_function() {
    assert_snapshot!(check("
create function do_thing(int) returns int as 'select 1' language sql;
select do_thnig(1);
"), @"
    error: cannot find function `do_thnig(int4)`
      ╭▸ 
    3 │ select do_thnig(1);
      │        ━━━━━━━━
      ╰╴
    help: a function with a similar name exists
      ╭╴
    3 - select do_thnig(1);
    3 + select do_thing(1);
      ╰╴
    ");
}

#[test]
fn similar_function_skips_existing_name() {
    assert_snapshot!(check("
create schema app;
create function app.do_thing(int) returns int as 'select 1' language sql;
create function app.do_thing2(int, int) returns int as 'select 1' language sql;
select app.do_thing(1, 2);
call app.do_thig();
"), @"
    error: function `app.do_thing` takes 1 argument but 2 arguments were supplied
      ╭▸ 
    5 │ select app.do_thing(1, 2);
      ╰╴           ━━━━━━━━
    error: cannot find procedure `app.do_thig()`
      ╭▸ 
    6 │ call app.do_thig();
      ╰╴         ━━━━━━━
    ");
}

#[test]
fn invalid_named_args() {
    assert_snapshot!(check("
create function foo(x int, y int default 1) returns int language sql return x;
select foo(x => 1, 2);
select foo(x => 1, x => 2);
select nope(a => 1, 2);
"), @"
    error: positional argument cannot follow named argument
      ╭▸ 
    3 │ select foo(x => 1, 2);
      ╰╴                   ━
    error: argument `x` specified more than once
      ╭▸ 
    4 │ select foo(x => 1, x => 2);
      ╰╴                   ━
    error: positional argument cannot follow named argument
      ╭▸ 
    5 │ select nope(a => 1, 2);
      ╰╴                    ━
    ");
}

#[test]
fn named_variadic_requires_label() {
    assert_snapshot!(check("
create function v(a int, variadic b int[]) returns int language sql return a;
select v(a => 1, b => array[1]);
select v(a => 1, variadic b => array[1]);
select v(b => array[1], a => 1);
select v(a => 1, b => 2);
select v(a => 1, b => array['a']);
"), @"
    error: variadic parameter `b` of `v` must be labeled `variadic` when passed by name
      ╭▸ 
    3 │ select v(a => 1, b => array[1]);
      │                  ━━━━━━━━━━━━━
      ╰╴
    help: pass an array labeled `variadic` as the last argument
      ╭╴
    3 │ select v(a => 1, variadic b => array[1]);
      ╰╴                 ++++++++
    error: variadic parameter `b` of `v` must be labeled `variadic` when passed by name
      ╭▸ 
    5 │ select v(b => array[1], a => 1);
      │          ━━━━━━━━━━━━━
      │
      ╰ help: pass an array labeled `variadic` as the last argument
    error: variadic parameter `b` of `v` must be labeled `variadic` when passed by name
      ╭▸ 
    6 │ select v(a => 1, b => 2);
      │                  ━━━━━━
      │
      ╰ help: pass an array labeled `variadic` as the last argument
    error: variadic parameter `b` of `v` must be labeled `variadic` when passed by name
      ╭▸ 
    7 │ select v(a => 1, b => array['a']);
      │                  ━━━━━━━━━━━━━━━
      │
      ╰ help: pass an array labeled `variadic` as the last argument
    ");
}

#[test]
fn unknown_arg_name() {
    assert_snapshot!(check("
create function foo(x int, y int default 1) returns int language sql return x;
select foo(z => 1);
select foo(1, z => 2);
"), @"
    error: function `foo` has no parameter named `z`
      ╭▸ 
    3 │ select foo(z => 1);
      ╰╴           ━
    error: function `foo` has no parameter named `z`
      ╭▸ 
    4 │ select foo(1, z => 2);
      ╰╴              ━
    ");
}

#[test]
fn arg_positional_and_named() {
    assert_snapshot!(check("
create function foo(x int, y int default 1) returns int language sql return x;
select foo(1, x => 2);
select foo(1, 2, y => 3);
"), @"
    error: argument `x` of `foo` was specified both positionally and by name
      ╭▸ 
    3 │ select foo(1, x => 2);
      ╰╴              ━
    error: argument `y` of `foo` was specified both positionally and by name
      ╭▸ 
    4 │ select foo(1, 2, y => 3);
      ╰╴                 ━
    ");
}

#[test]
fn missing_required_args() {
    assert_snapshot!(check("
create function foo(x int, y int default 1) returns int language sql return x;
create function w(int, b int) returns int language sql return 1;
create function z(a int, b int, c int) returns int language sql return 1;
select foo(y => 2);
select w(b => 1);
select z(b => 1);
select z(1, c => 3);
select z(1);
select foo();
"), @"
    error: function `foo` is missing required argument `x`
      ╭▸ 
    5 │ select foo(y => 2);
      ╰╴       ━━━
    error: function `w` is missing required argument `$1`
      ╭▸ 
    6 │ select w(b => 1);
      ╰╴       ━
    error: function `z` is missing required arguments `a`, `c`
      ╭▸ 
    7 │ select z(b => 1);
      ╰╴       ━
    error: function `z` is missing required argument `b`
      ╭▸ 
    8 │ select z(1, c => 3);
      ╰╴       ━
    error: function `z` takes 3 arguments but 1 argument was supplied
      ╭▸ 
    9 │ select z(1);
      │        ━
      │
      ╰ note: missing `b`, `c`
    error: function `foo` takes at least 1 argument but 0 arguments were supplied
       ╭▸ 
    10 │ select foo();
       │        ━━━
       │
       ╰ note: missing `x`
    ");
}

#[test]
fn named_arg_type_mismatch() {
    assert_snapshot!(check("
create function foo(x int, y int default 1) returns int language sql return x;
create table t (a text, b bool);
select foo(y => 'a'::text, x => 1);
select foo(1, y => 'a'::text);
select foo(x => true);
select foo(x => now());
select foo(x => array[1]);
select foo(x => a) from t;
select foo(1, y => b) from t;
"), @"
    error: mismatched types for argument `y` of `foo`
      ╭▸ 
    4 │ select foo(y => 'a'::text, x => 1);
      │            ━━━━━━━━━━━━━━
      │
      ╰ note: expected `int4`, found `text`
    error: mismatched types for argument `y` of `foo`
      ╭▸ 
    5 │ select foo(1, y => 'a'::text);
      │               ━━━━━━━━━━━━━━
      │
      ╰ note: expected `int4`, found `text`
    error: mismatched types for argument `x` of `foo`
      ╭▸ 
    6 │ select foo(x => true);
      │            ━━━━━━━━━
      │
      ╰ note: expected `int4`, found `bool`
    error: mismatched types for argument `x` of `foo`
      ╭▸ 
    7 │ select foo(x => now());
      │            ━━━━━━━━━━
      │
      ╰ note: expected `int4`, found `timestamptz`
    error: mismatched types for argument `x` of `foo`
      ╭▸ 
    8 │ select foo(x => array[1]);
      │            ━━━━━━━━━━━━━
      │
      ╰ note: expected `int4`, found `int4[]`
    error: mismatched types for argument `x` of `foo`
      ╭▸ 
    9 │ select foo(x => a) from t;
      │            ━━━━━━
      │
      ╰ note: expected `int4`, found `text`
    error: mismatched types for argument `y` of `foo`
       ╭▸ 
    10 │ select foo(1, y => b) from t;
       │               ━━━━━━
       │
       ╰ note: expected `int4`, found `bool`
    ");
}

#[test]
fn variadic_call_mismatches() {
    assert_snapshot!(check("
create function v(a int, variadic b int[]) returns int language sql return a;
create table t (x text);
select v(1);
select v(variadic array[1]);
select v(1, 2, 'a'::text);
select v(1, variadic array['a']);
select v(a => 1, variadic b => array['a']);
select v(1, 2, x) from t;
"), @"
    error: function `v` takes at least 2 arguments but 1 argument was supplied
      ╭▸ 
    4 │ select v(1);
      │        ━
      │
      ╰ note: missing `b`
    error: function `v` takes 2 arguments but 1 argument was supplied
      ╭▸ 
    5 │ select v(variadic array[1]);
      │        ━
      │
      ╰ note: missing `b`
    error: mismatched types for argument `$3` of `v`
      ╭▸ 
    6 │ select v(1, 2, 'a'::text);
      │                ━━━━━━━━━
      │
      ╰ note: expected `int4`, found `text`
    error: mismatched types for argument `$2` of `v`
      ╭▸ 
    7 │ select v(1, variadic array['a']);
      │             ━━━━━━━━━━━━━━━━━━━
      │
      ╰ note: expected `int4[]`, found `text[]`
    error: mismatched types for argument `b` of `v`
      ╭▸ 
    8 │ select v(a => 1, variadic b => array['a']);
      │                  ━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ note: expected `int4[]`, found `text[]`
    error: mismatched types for argument `$3` of `v`
      ╭▸ 
    9 │ select v(1, 2, x) from t;
      │                ━
      │
      ╰ note: expected `int4`, found `text`
    ");
}

#[test]
fn variadic_on_non_variadic_param() {
    assert_snapshot!(check("
create function foo(x int) returns int
  language sql
  return x;
create function v(a int, variadic b int[]) returns int
  language sql
  return a;
select foo(variadic array[1]);
select foo(variadic x => array[1]);
select v(variadic a => 1);

create function g(int[]) returns int
  language sql
  as 'select 1';
select g(variadic array[1]);
"), @"
    error: mismatched types for argument `$1` of `foo`
      ╭▸ 
    8 │ select foo(variadic array[1]);
      │            ━━━━━━━━━━━━━━━━━
      │
      ╰ note: expected `int4`, found `int4[]`
    error: mismatched types for argument `x` of `foo`
      ╭▸ 
    9 │ select foo(variadic x => array[1]);
      │            ━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ note: expected `int4`, found `int4[]`
    error: function `v` is missing required argument `b`
       ╭▸ 
    10 │ select v(variadic a => 1);
       ╰╴       ━
    ");
}

#[test]
fn positional_count_names_missing() {
    assert_snapshot!(check("
create function d(a int, b int, c int default 1) returns int language sql return 1;
create function u(int, int) returns int language sql return 1;
select d();
select u(1);
"), @"
    error: function `d` takes at least 2 arguments but 0 arguments were supplied
      ╭▸ 
    4 │ select d();
      │        ━
      │
      ╰ note: missing `a`, `b`
    error: function `u` takes 2 arguments but 1 argument was supplied
      ╭▸ 
    5 │ select u(1);
      │        ━
      │
      ╰ note: missing `$2`
    ");
}

#[test]
fn out_param_result_type() {
    assert_snapshot!(check("
create domain d as int;

create function f1(out x int) returns text
  language sql
  as 'select 1';

create function f2(out x int, out y text) returns int
  language sql
  as 'select 1, null';

create function f3(inout x int) returns text
  language sql
  as 'select 1';

create function f4(out x int) returns record
  language sql
  as 'select 1';

create function f5(out x d) returns int
  language sql
  as 'select 1';

create function f6(variadic a int[], out x int) returns text
  language sql
  as 'select 1';

create function f7(out x int[]) returns int
  language sql
  as 'select 1';

create function f8(out x int) returns setof text
  language sql
  as 'select 1';

create or replace function f9(out x int) returns text
  language sql
  as 'select 1';

create function f10(out x int) returns setof text[]
  language sql
  as 'select 1';

create function ok1(out x int) returns setof int
  language sql
  as 'select 1';

create function ok2(out x int, out y text) returns setof record
  language sql
  as 'select 1, null';

create function ok3(out x varchar(10)) returns varchar
  language sql
  as 'select 1';

create function ok4(a text, out x int) returns int4
  language sql
  as 'select 1';

create function ok5(inout x anyelement) returns anyelement
  language sql
  as 'select x';

create function ok6() returns table (x int)
  language sql
  as 'select 1';

create function ok7(out x int)
  language sql
  as 'select 1';

create procedure ok8(out x int)
  language sql
  as 'select 1';
"), @"
    error: function `f1` must return `int4` because it has `out` parameters
      ╭▸ 
    4 │ create function f1(out x int) returns text
      │                                       ━━━━
      ╰╴
    help: the `out` parameters already determine the result type
      ╭╴
    4 - create function f1(out x int) returns text
    4 + create function f1(out x int)
      ╰╴
    error: function `f2` must return `record` because it has `out` parameters
      ╭▸ 
    8 │ create function f2(out x int, out y text) returns int
      │                                                   ━━━
      ╰╴
    help: the `out` parameters already determine the result type
      ╭╴
    8 - create function f2(out x int, out y text) returns int
    8 + create function f2(out x int, out y text)
      ╰╴
    error: function `f3` must return `int4` because it has `out` parameters
       ╭▸ 
    12 │ create function f3(inout x int) returns text
       │                                         ━━━━
       ╰╴
    help: the `out` parameters already determine the result type
       ╭╴
    12 - create function f3(inout x int) returns text
    12 + create function f3(inout x int)
       ╰╴
    error: function `f4` must return `int4` because it has `out` parameters
       ╭▸ 
    16 │ create function f4(out x int) returns record
       │                                       ━━━━━━
       ╰╴
    help: the `out` parameters already determine the result type
       ╭╴
    16 - create function f4(out x int) returns record
    16 + create function f4(out x int)
       ╰╴
    error: function `f5` must return `d` because it has `out` parameters
       ╭▸ 
    20 │ create function f5(out x d) returns int
       │                                     ━━━
       ╰╴
    help: the `out` parameters already determine the result type
       ╭╴
    20 - create function f5(out x d) returns int
    20 + create function f5(out x d)
       ╰╴
    error: function `f6` must return `int4` because it has `out` parameters
       ╭▸ 
    24 │ create function f6(variadic a int[], out x int) returns text
       │                                                         ━━━━
       ╰╴
    help: the `out` parameters already determine the result type
       ╭╴
    24 - create function f6(variadic a int[], out x int) returns text
    24 + create function f6(variadic a int[], out x int)
       ╰╴
    error: function `f7` must return `int4[]` because it has `out` parameters
       ╭▸ 
    28 │ create function f7(out x int[]) returns int
       │                                         ━━━
       ╰╴
    help: the `out` parameters already determine the result type
       ╭╴
    28 - create function f7(out x int[]) returns int
    28 + create function f7(out x int[])
       ╰╴
    error: function `f8` must return `int4` because it has `out` parameters
       ╭▸ 
    32 │ create function f8(out x int) returns setof text
       ╰╴                                      ━━━━━━━━━━
    error: function `f9` must return `int4` because it has `out` parameters
       ╭▸ 
    36 │ create or replace function f9(out x int) returns text
       │                                                  ━━━━
       ╰╴
    help: the `out` parameters already determine the result type
       ╭╴
    36 - create or replace function f9(out x int) returns text
    36 + create or replace function f9(out x int)
       ╰╴
    error: function `f10` must return `int4` because it has `out` parameters
       ╭▸ 
    40 │ create function f10(out x int) returns setof text[]
       ╰╴                                       ━━━━━━━━━━━━
    ");
}

#[test]
fn function_cycle() {
    assert_snapshot!(check("
create function f() returns int
  language sql
  return 1;
create or replace function f() returns int
  language sql
  return f();
create function g() returns int
  language sql
  return f();
create or replace function f() returns int
  language sql
  return g();
select f(), g();
drop function g cascade;
select f();"), @"
    error: cannot find function `f()`
       ╭▸ 
    16 │ select f();
       ╰╴       ━
    ");
}

#[test]
fn create_or_replace_function_signature_changes() {
    assert_snapshot!(check("
create function f() returns int language sql as 'select 1';
create or replace function f() returns text language sql as 'select 1';
create or replace function f() returns setof int language sql as 'select 1';
create or replace function f() returns int4 language sql as 'select 2';
create function g(a int, b int default 1) returns int language sql return a;
create or replace function g(x int, b int default 1) returns int language sql return x;
create or replace function g(a int, b int) returns int language sql return a;
create or replace function g(a int, b int default 2, out c int) returns int language sql return a;
create function h(int, out a int, out b text) language sql as 'select 1, $$x$$';
create or replace function h(x int, out a int, out b text) language sql as 'select 1, $$x$$';
create or replace function h(x int, out a int) language sql as 'select 1';
create function p(a int) returns table (x int) language sql as 'select 1';
create or replace function p(a int) returns table (x int) language sql as 'select 2';
create or replace function p(a int) returns int language sql as 'select 2';
"), @"
    error: cannot change the return type of function `f` from `int4` to `text`
      ╭▸ 
    3 │ create or replace function f() returns text language sql as 'select 1';
      │                                ━━━━━━━━━━━━
      │
      ╰ help: drop the existing function first, then create it again
    error: cannot change the return type of function `f` from `int4` to `setof int4`
      ╭▸ 
    4 │ create or replace function f() returns setof int language sql as 'select 1';
      │                                ━━━━━━━━━━━━━━━━━
      │
      ╰ help: drop the existing function first, then create it again
    error: cannot rename input parameter `a` of function `g`
      ╭▸ 
    7 │ create or replace function g(x int, b int default 1) returns int language sql return x;
      │                              ━━━━━
      │
      ╰ help: drop the existing function first, then create it again
    error: cannot remove parameter defaults from function `g`
      ╭▸ 
    8 │ create or replace function g(a int, b int) returns int language sql return a;
      │                            ━
      │
      ╰ help: drop the existing function first, then create it again
    error: cannot change the return type of function `h` from `record` to `int4`
       ╭▸ 
    12 │ create or replace function h(x int, out a int) language sql as 'select 1';
       │                            ━
       │
       ╰ help: drop the existing function first, then create it again
    error: cannot change the return type of function `p` from `setof int4` to `int4`
       ╭▸ 
    15 │ create or replace function p(a int) returns int language sql as 'select 2';
       │                                     ━━━━━━━━━━━
       │
       ╰ help: drop the existing function first, then create it again
    ");
}

#[test]
fn string_literal_args() {
    assert_snapshot!(check("
create function f(a int, b bool default true) returns int
  language sql
  return 1;
select f('1'), f('x'), f(1, 'nope'), f(b => 'x', a => '2');
select make_date(2020, 'x', 1), sqrt('x'), round(1.5, 'x'), length('x');
select array_append(array[1], 'x'), num_nulls(1, 'x');
select percentile_cont('x') within group (order by 1);
"), @"
    error: invalid input value `x` for type `int4`
      ╭▸ 
    5 │ select f('1'), f('x'), f(1, 'nope'), f(b => 'x', a => '2');
      ╰╴                 ━━━
    error: invalid input value `nope` for type `bool`
      ╭▸ 
    5 │ select f('1'), f('x'), f(1, 'nope'), f(b => 'x', a => '2');
      │                             ━━━━━━
      │
      ╰ note: expected one of `true`, `false`, `yes`, `no`, `on`, `off`, `1`, or `0`
    error: invalid input value `x` for type `bool`
      ╭▸ 
    5 │ select f('1'), f('x'), f(1, 'nope'), f(b => 'x', a => '2');
      │                                             ━━━
      │
      ╰ note: expected one of `true`, `false`, `yes`, `no`, `on`, `off`, `1`, or `0`
    error: invalid input value `x` for type `int4`
      ╭▸ 
    6 │ select make_date(2020, 'x', 1), sqrt('x'), round(1.5, 'x'), length('x');
      ╰╴                       ━━━
    error: invalid input value `x` for type `float8`
      ╭▸ 
    6 │ select make_date(2020, 'x', 1), sqrt('x'), round(1.5, 'x'), length('x');
      ╰╴                                     ━━━
    error: invalid input value `x` for type `int4`
      ╭▸ 
    6 │ select make_date(2020, 'x', 1), sqrt('x'), round(1.5, 'x'), length('x');
      ╰╴                                                      ━━━
    error: invalid input value `x` for type `int4`
      ╭▸ 
    7 │ select array_append(array[1], 'x'), num_nulls(1, 'x');
      ╰╴                              ━━━
    error: invalid input value `x` for type `float8`
      ╭▸ 
    8 │ select percentile_cont('x') within group (order by 1);
      ╰╴                       ━━━
    ");
}

#[test]
fn sql_function_composite_param_field() {
    assert_snapshot!(check("
create table onek (unique2 int);
create function f(t onek) returns int as $$ select t.unique2; $$ language sql;
create function g(t onek) returns int as $$ select t.nope; $$ language sql;
"), @"
    error: cannot find column `nope`
      ╭▸ 
    4 │ create function g(t onek) returns int as $$ select t.nope; $$ language sql;
      ╰╴                                                     ━━━━
    ");
}

#[test]
fn procedure_signature_lookup() {
    assert_snapshot!(check("
create procedure p(out a int, in b int)
  language sql
  as 'select 1';
create procedure p(in a int, in b int)
  language sql
  as 'select 1';
create or replace procedure p(in b int, out a int)
  language sql
  as 'select 1';
drop procedure p(int, int);
drop procedure p(out int, in int);
drop procedure p(int, int);
drop procedure p(int, int);
create procedure q(out a int, in b int)
  language sql
  as 'select 1';
drop routine q(int, int);
create procedure r(out a int, in b int)
  language sql
  as 'select 1';
drop procedure r(in int, in int);
drop procedure r(int);
create procedure u(out a int, in b int)
  language sql
  as 'select 1';
create function u(b int) returns int
  language sql
  as 'select 1';
"), @"
    error: procedure `p` is ambiguous
       ╭▸ 
    11 │ drop procedure p(int, int);
       ╰╴               ━
    error: cannot find procedure `p(int4, int4)`
       ╭▸ 
    14 │ drop procedure p(int, int);
       ╰╴               ━
    error: cannot find procedure `r(int4, int4)`
       ╭▸ 
    22 │ drop procedure r(in int, in int);
       ╰╴               ━
    error: function `u` with the same argument types already exists
       ╭▸ 
    27 │ create function u(b int) returns int
       ╰╴                ━
    ");
}

#[test]
fn drop_if_exists_missing_arg_type() {
    assert_snapshot!(check("
create function foo(int) returns int
  language sql
  as 'select 1';
drop function if exists foo(no_such_type);
drop function if exists foo(no_such_type[]);
select foo(1);
drop aggregate if exists foo(no_such_type);
drop aggregate if exists foo(int order by no_such_type);
drop procedure if exists foo(no_such_type);
drop routine if exists foo(no_such_type);
drop function foo(no_such_type);
alter function foo(no_such_type) immutable;
"), @"
    error: cannot find type `no_such_type`
       ╭▸ 
    12 │ drop function foo(no_such_type);
       ╰╴                  ━━━━━━━━━━━━
    error: cannot find type `no_such_type`
       ╭▸ 
    13 │ alter function foo(no_such_type) immutable;
       ╰╴                   ━━━━━━━━━━━━
    ");
}

#[test]
fn ambiguous_procedure_out_params() {
    assert_snapshot!(check("
create procedure p(out a int, in b int)
  language sql
  as 'select 1';
create procedure p(in a int, in b int)
  language sql
  as 'select 1';
call p(null, 1);
call p(1, 1);
call p(a => 1, b => 1);
create procedure q(out a int, in b int)
  language sql
  as 'select 1';
create procedure q(in b int, in c int)
  language sql
  as 'select 1';
call q(null, 1);
call q(b => 1, c => 1);
create procedure r(out a text, in b int)
  language sql
  as 'select ''a''';
create procedure r(in a int, in b int)
  language sql
  as 'select 1';
call r(null, 1);
call r(1, 1);
create schema zs;
create procedure zs.s(out a int, in b int)
  language sql
  as 'select 1';
create procedure s(in a int, in b int)
  language sql
  as 'select 1';
set search_path = zs, public;
call s(null, 1);
set search_path = public;
create procedure u(inout a int, in b int)
  language sql
  as 'select 1';
create procedure u(inout a int, out b int)
  language sql
  as 'select 1, 1';
call u(1, 1);
create procedure w(out a int, in b int)
  language sql
  as 'select 1';
create or replace procedure w(in b int, out a int)
  language sql
  as 'select 1';
call w(1, null);
"), @"
    error: procedure `p` is ambiguous
      ╭▸ 
    8 │ call p(null, 1);
      │      ━
      │
      ├ note: candidate `p(out int4, int4)`
      ╰ note: candidate `p(int4, int4)`
    error: procedure `p` is ambiguous
      ╭▸ 
    9 │ call p(1, 1);
      │      ━
      │
      ├ note: candidate `p(out int4, int4)`
      ╰ note: candidate `p(int4, int4)`
    error: procedure `p` is ambiguous
       ╭▸ 
    10 │ call p(a => 1, b => 1);
       │      ━
       │
       ├ note: candidate `p(out int4, int4)`
       ╰ note: candidate `p(int4, int4)`
    error: procedure `q` is ambiguous
       ╭▸ 
    17 │ call q(null, 1);
       │      ━
       │
       ├ note: candidate `q(out int4, int4)`
       ╰ note: candidate `q(int4, int4)`
    error: procedure `u` is ambiguous
       ╭▸ 
    43 │ call u(1, 1);
       │      ━
       │
       ├ note: candidate `u(inout int4, int4)`
       ╰ note: candidate `u(inout int4, out int4)`
    ");
}

#[test]
fn alter_function_set_schema_setting() {
    assert_snapshot!(check("
create function f() returns int language sql as 'select 1';
alter function f() set schema 'public';
"), @"no diagnostics");
}

#[test]
fn drop_function_ignores_out_arg_types() {
    assert_snapshot!(check("
create function f() returns int language sql as 'select 1';
drop function f(out nosuch.a%type);
drop function if exists f(out nosuch.a%type);
"), @"no diagnostics");
}

#[test]
fn normalize_ignores_user_functions() {
    assert_snapshot!(check(r#"
create schema zz;
set search_path = zz, public;
create function zz.normalize(int) returns int
  language sql
  as 'select $1';
create function "normalize"(int, int) returns int
  language sql
  as 'select $1 + $2';
select zz.normalize(1), "normalize"(1), "normalize"(1, 2);
select normalize(1);
"#), @"
    error: cannot find function `normalize`
       ╭▸ 
    11 │ select normalize(1);
       ╰╴       ━━━━━━━━━
    ");
}

#[test]
fn normalize_form() {
    assert_snapshot!(check("
select
  normalize('a', nfc),
  normalize('a', nfd),
  normalize('a', nfkc),
  normalize('a', nfkd);
"), @"no diagnostics");
}

#[test]
fn function_qualified_param_field() {
    assert_snapshot!(check("
create type ht as (
  name text
);
create table equipment (
  name text,
  hobby text
);
create function equipment_named(hobby ht) returns setof equipment
  language sql
  as $$
  select * from equipment eq where eq.hobby = equipment_named.hobby.name
$$;
create function equipment_named_bad(hobby ht) returns setof equipment
  language sql
  as $$
  select * from equipment eq where eq.hobby = equipment_named_bad.hobby.nosuch
$$;
"), @"
    error: cannot find column `nosuch`
       ╭▸ 
    17 │   select * from equipment eq where eq.hobby = equipment_named_bad.hobby.nosuch
       ╰╴                                                                        ━━━━━━
    ");
}

#[test]
fn check_function_bodies_off() {
    assert_snapshot!(check("
set check_function_bodies = false;
create function f1() returns int
  language sql
  as 'select a from t';
create function f2() returns int
  language sql
  return (select a from t);
create procedure p1()
  language sql
  as $$insert into t values (1)$$;
reset check_function_bodies;

create function f3() returns int
  language sql
  as 'select a from t';

begin;
set local check_function_bodies = off;
create function f4() returns int
  language sql
  as 'select a from t';
commit;
create function f5() returns int
  language sql
  as 'select a from t';

set local check_function_bodies = off;
create function f6() returns int
  language sql
  as 'select a from t';

begin;
set check_function_bodies = off;
rollback;
create function f7() returns int
  language sql
  as 'select a from t';

set check_function_bodies = 0;
create function f8() returns int
  language sql
  as 'select a from t';
set check_function_bodies to default;
create function f9() returns int
  language sql
  as 'select a from t';
"), @"
    error: cannot find relation `t`
      ╭▸ 
    8 │   return (select a from t);
      ╰╴                        ━
    error: cannot find relation `t`
       ╭▸ 
    16 │   as 'select a from t';
       ╰╴                    ━
    error: cannot find relation `t`
       ╭▸ 
    26 │   as 'select a from t';
       ╰╴                    ━
    error: cannot find relation `t`
       ╭▸ 
    31 │   as 'select a from t';
       ╰╴                    ━
    error: cannot find relation `t`
       ╭▸ 
    38 │   as 'select a from t';
       ╰╴                    ━
    error: cannot find relation `t`
       ╭▸ 
    47 │   as 'select a from t';
       ╰╴                    ━
    ");
}

#[test]
fn replace_function_out_row_type() {
    assert_snapshot!(check("
create function f1(a int, out b int, out c int)
  language sql
  as $$select a, a$$;
create or replace function f1(a int, out b int, out d int)
  language sql
  as $$select a, a$$;

create function f2(a int, out b int, out c int)
  language sql
  as $$select a, a$$;
create or replace function f2(a int, out b int, out c bigint)
  language sql
  as $$select a, a::bigint$$;

create function f3(a int, out b int)
  language sql
  as $$select a$$;
create or replace function f3(a int, out c int)
  language sql
  as $$select a$$;

create function f4(a int) returns table (b int, c int)
  language sql
  as $$select a, a$$;
create or replace function f4(a int) returns table (b int, d int)
  language sql
  as $$select a, a$$;

create function f5(a int) returns record
  language sql
  as $$select a, a$$;
create or replace function f5(a int, out b int, out c int)
  language sql
  as $$select a, a$$;

create function f6(a int, out b int, out c int)
  language sql
  as $$select a, a$$;
create or replace function f6(a int, out b int, out c int)
  language sql
  as $$select a, a$$;
"), @"
    error: cannot change the row type defined by the `out` parameters of function `f1`
      ╭▸ 
    5 │ create or replace function f1(a int, out b int, out d int)
      │                            ━━
      │
      ╰ help: drop the existing function first, then create it again
    error: cannot change the row type defined by the `out` parameters of function `f2`
       ╭▸ 
    12 │ create or replace function f2(a int, out b int, out c bigint)
       │                            ━━
       │
       ╰ help: drop the existing function first, then create it again
    error: cannot change the row type defined by the `out` parameters of function `f4`
       ╭▸ 
    26 │ create or replace function f4(a int) returns table (b int, d int)
       │                                      ━━━━━━━━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ help: drop the existing function first, then create it again
    error: cannot change the row type defined by the `out` parameters of function `f5`
       ╭▸ 
    33 │ create or replace function f5(a int, out b int, out c int)
       │                            ━━
       │
       ╰ help: drop the existing function first, then create it again
    ");
}

#[test]
fn variadic_any_requires_array() {
    assert_snapshot!(check("
select concat(variadic 1);
select concat(variadic null);
select concat(variadic array[1]);
select format('%s', variadic 1);
"), @"
    error: argument labeled `variadic` must be an array
      ╭▸ 
    2 │ select concat(variadic 1);
      │                        ━
      │
      ╰ note: expected an array, found `int4`
    error: argument labeled `variadic` must be an array
      ╭▸ 
    3 │ select concat(variadic null);
      │                        ━━━━
      │
      ╰ note: expected an array, found `unknown`
    error: argument labeled `variadic` must be an array
      ╭▸ 
    5 │ select format('%s', variadic 1);
      │                              ━
      │
      ╰ note: expected an array, found `int4`
    ");
}

#[test]
fn drop_routine_with_out_arguments() {
    assert_snapshot!(check("
create function f(a int, out b text)
  language sql
  as 'select ''x''';
drop routine f(int, text);
"), @"no diagnostics");
}

#[test]
fn create_function_missing_return_type() {
    assert_snapshot!(check("
create function f()
  language sql
  as 'select 1';

create function g(out x int)
  language sql
  as 'select 1';
create procedure p()
  language sql
  as 'select 1';
"), @"
    error: function is missing a return type
      ╭▸ 
    2 │ create function f()
      │                 ━
      │
      ╰ help: add a `returns` clause, like `returns int`
    ");
}

#[test]
fn create_routine_missing_language() {
    assert_snapshot!(check("
create function f() returns int
  as 'select 1';
create procedure p()
  as 'select 1';

create function g() returns int
  return 1;
create procedure q()
  begin atomic
    select 1;
  end;
"), @"
    error: function is missing a language
      ╭▸ 
    2 │ create function f() returns int
      │                 ━
      │
      ╰ help: add a `language` clause, like `language sql`
    error: procedure is missing a language
      ╭▸ 
    4 │ create procedure p()
      │                  ━
      │
      ╰ help: add a `language` clause, like `language sql`
    ");
}

#[test]
fn inline_body_language() {
    assert_snapshot!(check("
create function f() returns int
  language plpgsql
  return 1;
create procedure p()
  language plpgsql
  begin atomic
    select 1;
  end;

create function g() returns int
  language sql
  return 1;
create function h() returns int
  language plpgsql
  as 'begin return 1; end';
"), @"
    error: inline SQL bodies are only valid for `language sql`
      ╭▸ 
    3 │   language plpgsql
      │   ━━━━━━━━━━━━━━━━
      │
      ╰ help: use `language sql`, or write the body as a string with `as`
    error: inline SQL bodies are only valid for `language sql`
      ╭▸ 
    6 │   language plpgsql
      │   ━━━━━━━━━━━━━━━━
      │
      ╰ help: use `language sql`, or write the body as a string with `as`
    ");
}

#[test]
fn replace_function_default_type() {
    assert_snapshot!(check("
create function f(x anyelement default 1) returns int
  language sql
  as 'select 1';
create or replace function f(x anyelement default 1.5) returns int
  language sql
  as 'select 1';

create function g(x anyelement default 1) returns int
  language sql
  as 'select 1';
create or replace function g(x anyelement default 2) returns int
  language sql
  as 'select 1';
create function h(x numeric default 1) returns int
  language sql
  as 'select 1';
create or replace function h(x numeric default 1.5) returns int
  language sql
  as 'select 1';
"), @"
    error: cannot change the type of a parameter default of function `f` from `int4` to `numeric`
      ╭▸ 
    5 │ create or replace function f(x anyelement default 1.5) returns int
      │                              ━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: drop the existing function first, then create it again
    ");
}

#[test]
fn replace_procedure_output_params() {
    assert_snapshot!(check("
create procedure p(x int)
  language sql
  as 'select 1';
create or replace procedure p(inout x int)
  language sql
  as 'select 1';

create procedure q(inout x int)
  language sql
  as 'select 1';
create or replace procedure q(x int)
  language sql
  as 'select 1';
"), @"
    error: cannot change whether procedure `p` has output parameters
      ╭▸ 
    5 │ create or replace procedure p(inout x int)
      │                             ━
      │
      ╰ help: drop the existing procedure first, then create it again
    error: cannot change whether procedure `q` has output parameters
       ╭▸ 
    12 │ create or replace procedure q(x int)
       │                             ━
       │
       ╰ help: drop the existing procedure first, then create it again
    ");
}

#[test]
fn read_only_function_writes() {
    assert_snapshot!(check("
create table t (a int);
create function f() returns void
  language sql
  stable
  as 'insert into t values (1)';
create function g() returns void
  language sql
  immutable
  begin atomic
    update t set a = 2;
  end;

create function h() returns void
  language sql
  as 'insert into t values (1)';
create function i() returns int
  language sql
  stable
  as 'select a from t';
"), @"
    error: cannot use `insert` in a function marked `stable`
      ╭▸ 
    6 │   as 'insert into t values (1)';
      │       ━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: mark the function `volatile`
    error: cannot use `update` in a function marked `immutable`
       ╭▸ 
    11 │     update t set a = 2;
       │     ━━━━━━━━━━━━━━━━━━━
       │
       ╰ help: mark the function `volatile`
    ");
}

#[test]
fn sql_function_transaction_statements() {
    assert_snapshot!(check("
create procedure p()
  language sql
  as 'commit';
create procedure q()
  language sql
  as 'savepoint a; release savepoint a';

create procedure s()
  language plpgsql
  as 'begin commit; end';
"), @"
    error: cannot use `commit` in an SQL function
      ╭▸ 
    4 │   as 'commit';
      ╰╴      ━━━━━━
    error: cannot use `savepoint` in an SQL function
      ╭▸ 
    7 │   as 'savepoint a; release savepoint a';
      ╰╴      ━━━━━━━━━━━━
    error: cannot use `release savepoint` in an SQL function
      ╭▸ 
    7 │   as 'savepoint a; release savepoint a';
      ╰╴                   ━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn sql_body_column_renamed() {
    assert_snapshot!(check("
create table t (a int);
create function f() returns int
  language sql
  as 'select a from t';
alter table t rename a to b;
select f();

create table u (a int);
create function g() returns int
  language sql
  as 'select a from u';
alter table u rename a to b;
alter table u rename b to a;
select g();
"), @"
    error: cannot find column `a` in table `t`
      ╭▸ 
    7 │ select f();
      │        ━━━
      │
      ╰ note: the body of function `f` refers to it
    ");
}

#[test]
fn wrong_routine_kind() {
    assert_snapshot!(check("
create function f(int) returns int
  language sql
  as $$ select 1 $$;
drop procedure f;

create procedure p()
  language sql
  as $$ select 1 $$;
alter function p() rename to q;
alter function p rename to q;
"), @"
    error: `f` is a function, not a procedure
      ╭▸ 
    5 │ drop procedure f;
      ╰╴               ━
    error: `p` is a procedure, not a function
       ╭▸ 
    10 │ alter function p() rename to q;
       ╰╴               ━
    error: `p` is a procedure, not a function
       ╭▸ 
    11 │ alter function p rename to q;
       ╰╴               ━
    ");
}

#[test]
fn param_after_default() {
    assert_snapshot!(check("
create function f(a int default 1, b int) returns int language sql as $$ select 1 $$;
create procedure p(a int default 1, out b int) language sql as $$ select 1 $$;

create function g(a int default 1, out b int) language sql as $$ select 1 $$;
create function h(a int, b int default 1, variadic c int[] default '{}') returns int language sql as $$ select 1 $$;
"), @"
    error: input parameters after one with a default value must also have defaults
      ╭▸ 
    2 │ create function f(a int default 1, b int) returns int language sql as $$ select 1 $$;
      ╰╴                                   ━━━━━
    error: procedure `out` parameters cannot appear after one with a default value
      ╭▸ 
    3 │ create procedure p(a int default 1, out b int) language sql as $$ select 1 $$;
      ╰╴                                    ━━━━━━━━━
    ");
}

#[test]
fn out_param_default() {
    assert_snapshot!(check("
create function f(out a int default 1) language sql as $$ select 1 $$;
create procedure p(out a int = 1) language sql as $$ select 1 $$;

create function g(inout a int default 1) language sql as $$ select 1 $$;
"), @"
    error: only input parameters can have default values
      ╭▸ 
    2 │ create function f(out a int default 1) language sql as $$ select 1 $$;
      ╰╴                            ━━━━━━━━━
    error: only input parameters can have default values
      ╭▸ 
    3 │ create procedure p(out a int = 1) language sql as $$ select 1 $$;
      ╰╴                             ━━━
    ");
}

#[test]
fn procedure_attributes() {
    assert_snapshot!(check("
create procedure p1() language sql strict as $$ select 1 $$;
create procedure p2() language sql immutable cost 10 as $$ select 1 $$;

create procedure p3() language sql security definer set search_path = public as $$ select 1 $$;
"), @"
    error: procedures do not support `strict`
      ╭▸ 
    2 │ create procedure p1() language sql strict as $$ select 1 $$;
      ╰╴                                   ━━━━━━
    error: procedures do not support `immutable`
      ╭▸ 
    3 │ create procedure p2() language sql immutable cost 10 as $$ select 1 $$;
      ╰╴                                   ━━━━━━━━━
    error: procedures do not support `cost`
      ╭▸ 
    3 │ create procedure p2() language sql immutable cost 10 as $$ select 1 $$;
      ╰╴                                             ━━━━━━━
    ");
}

#[test]
fn function_estimates() {
    assert_snapshot!(check("
create function f1() returns int language sql rows 10 as $$ select 1 $$;
create function f2() returns int language sql cost -1 as $$ select 1 $$;
create function f3() returns int language sql parallel bogus as $$ select 1 $$;
create function f4() returns setof int language sql rows -5 as $$ select 1 $$;

create function f5() returns table (a int) language sql rows 10 cost 5 parallel safe as $$ select 1 $$;
"), @"
    error: `rows` is not applicable when the function does not return a set
      ╭▸ 
    2 │ create function f1() returns int language sql rows 10 as $$ select 1 $$;
      ╰╴                                              ━━━━━━━
    error: `cost` must be positive
      ╭▸ 
    3 │ create function f2() returns int language sql cost -1 as $$ select 1 $$;
      ╰╴                                                   ━━
    error: `parallel` must be `safe`, `restricted`, or `unsafe`
      ╭▸ 
    4 │ create function f3() returns int language sql parallel bogus as $$ select 1 $$;
      ╰╴                                              ━━━━━━━━━━━━━━
    error: `rows` must be positive
      ╭▸ 
    5 │ create function f4() returns setof int language sql rows -5 as $$ select 1 $$;
      ╰╴                                                         ━━
    ");
}

#[test]
fn greatest_least_without_ordering() {
    assert_snapshot!(check("
select greatest(point(1, 1), point(2, 2));
select least(null::json, null::json);

select greatest(1, 2);
select least('a'::text, 'b');
"), @"
    error: `greatest` cannot compare values of type `point`
      ╭▸ 
    2 │ select greatest(point(1, 1), point(2, 2));
      │        ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ note: type `point` has no ordering operator
    error: `least` cannot compare values of type `json`
      ╭▸ 
    3 │ select least(null::json, null::json);
      │        ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ note: type `json` has no ordering operator
    ");
}
