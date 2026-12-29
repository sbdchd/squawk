use insta::assert_snapshot;

use super::check;

#[test]
fn untyped_literal_record_argument() {
    assert_snapshot!(check("
select row_to_json('(1)');
select row_to_json(('(1)'));
select record_eq('(1)', row(1));

select row_to_json(null), row_to_json(row(1));

create type c as (
  a int
);
select row_to_json('(1)'::c);
"), @"
    error: cannot use an untyped literal as an anonymous `record`
      ╭▸ 
    2 │ select row_to_json('(1)');
      │                    ━━━━━
      │
      ╰ help: cast the literal to the composite type
    error: cannot use an untyped literal as an anonymous `record`
      ╭▸ 
    3 │ select row_to_json(('(1)'));
      │                     ━━━━━
      │
      ╰ help: cast the literal to the composite type
    error: cannot use an untyped literal as an anonymous `record`
      ╭▸ 
    4 │ select record_eq('(1)', row(1));
      │                  ━━━━━
      │
      ╰ help: cast the literal to the composite type
    ");
}

#[test]
fn comment_on_column_composite_type_attribute_missing() {
    assert_snapshot!(check("
create type address as (city text, zip text);
create type mood as enum ('happy');
comment on column address.city is 'x';
comment on column address.street is 'x';
comment on column mood.happy is 'x';
"), @"
    error: cannot find column `street`
      ╭▸ 
    5 │ comment on column address.street is 'x';
      ╰╴                          ━━━━━━
    error: cannot find relation `mood`
      ╭▸ 
    6 │ comment on column mood.happy is 'x';
      ╰╴                  ━━━━
    ");
}

#[test]
fn alter_type_attribute_typed_table() {
    assert_snapshot!(check("
create type t as (a int, b text);
create table x of t;
alter type t add attribute c int;
alter type t drop attribute b;
alter type t rename attribute a to a2;
alter type t alter attribute a type bigint;
select a, b from x;
select c from x;
alter type t add attribute c int cascade;
alter type t drop attribute b cascade;
alter type t rename attribute a to a2 cascade;
select a2, c from x;
select a, b from x;
"), @"
    error: cannot alter type `t` because it is the type of a typed table
      ╭▸ 
    4 │ alter type t add attribute c int;
      │            ━
      ╰╴
    help: use `cascade` to alter the typed tables too
      ╭╴
    4 │ alter type t add attribute c int cascade;
      ╰╴                                 +++++++
    error: cannot alter type `t` because it is the type of a typed table
      ╭▸ 
    5 │ alter type t drop attribute b;
      │            ━
      ╰╴
    help: use `cascade` to alter the typed tables too
      ╭╴
    5 │ alter type t drop attribute b cascade;
      ╰╴                              +++++++
    error: cannot alter type `t` because it is the type of a typed table
      ╭▸ 
    6 │ alter type t rename attribute a to a2;
      │            ━
      ╰╴
    help: use `cascade` to alter the typed tables too
      ╭╴
    6 │ alter type t rename attribute a to a2 cascade;
      ╰╴                                      +++++++
    error: cannot alter type `t` because it is the type of a typed table
      ╭▸ 
    7 │ alter type t alter attribute a type bigint;
      │            ━
      ╰╴
    help: use `cascade` to alter the typed tables too
      ╭╴
    7 │ alter type t alter attribute a type bigint cascade;
      ╰╴                                           +++++++
    error: cannot find column `c`
      ╭▸ 
    9 │ select c from x;
      │        ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    9 - select c from x;
    9 + select a from x;
      ╰╴
    error: cannot find column `a`
       ╭▸ 
    14 │ select a, b from x;
       │        ━
       ╰╴
    help: a column with a similar name exists
       ╭╴
    14 │ select a2, b from x;
       ╰╴        +
    error: cannot find column `b`
       ╭▸ 
    14 │ select a, b from x;
       │           ━
       ╰╴
    help: a column with a similar name exists
       ╭╴
    14 - select a, b from x;
    14 + select a, c from x;
       ╰╴
    ");
}

#[test]
fn alter_type_attribute_typed_table_restrict() {
    assert_snapshot!(check("
create type t as (a int, b text);
create table x of t;

alter type t drop attribute b restrict;
alter type t add attribute c int, drop attribute b;
"), @"
    error: cannot alter type `t` because it is the type of a typed table
      ╭▸ 
    5 │ alter type t drop attribute b restrict;
      │            ━
      ╰╴
    help: use `cascade` to alter the typed tables too
      ╭╴
    5 - alter type t drop attribute b restrict;
    5 + alter type t drop attribute b cascade;
      ╰╴
    error: cannot alter type `t` because it is the type of a typed table
      ╭▸ 
    6 │ alter type t add attribute c int, drop attribute b;
      │            ━
      ╰╴
    help: use `cascade` to alter the typed tables too
      ╭╴
    6 │ alter type t add attribute c int cascade, drop attribute b;
      ╰╴                                 +++++++
    error: cannot alter type `t` because it is the type of a typed table
      ╭▸ 
    6 │ alter type t add attribute c int, drop attribute b;
      │            ━
      ╰╴
    help: use `cascade` to alter the typed tables too
      ╭╴
    6 │ alter type t add attribute c int, drop attribute b cascade;
      ╰╴                                                   +++++++
    ");
}

#[test]
fn alter_type_attribute_typed_table_of() {
    assert_snapshot!(check("
create type t as (a int);
create table y (a int);
alter table y of t;
alter type t add attribute b int;
alter table y not of;
alter type t add attribute b int;
select b from y;
alter table y add column b int;
begin;
alter table y of t;
rollback;
alter type t add attribute c int;
"), @"
    error: cannot alter type `t` because it is the type of a typed table
      ╭▸ 
    5 │ alter type t add attribute b int;
      │            ━
      ╰╴
    help: use `cascade` to alter the typed tables too
      ╭╴
    5 │ alter type t add attribute b int cascade;
      ╰╴                                 +++++++
    error: cannot find column `b`
      ╭▸ 
    8 │ select b from y;
      │        ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    8 - select b from y;
    8 + select a from y;
      ╰╴
    ");
}

#[test]
fn alter_type_attribute_type_typed_table() {
    assert_snapshot!(check("
create type t as (a int);
create table x of t;
create function g(int) returns int language sql return 1;
select g(a) from x;
alter type t alter attribute a type text cascade;
select g(a) from x;
"), @"
    error: mismatched types for argument `$1` of `g`
      ╭▸ 
    7 │ select g(a) from x;
      │          ━
      │
      ╰ note: expected `int4`, found `text`
    ");
}

#[test]
fn alter_type_attributes() {
    assert_snapshot!(check("
create type t as (a int, b text);
alter type t add attribute c int, drop attribute b;
select (null::t).a, (null::t).c;
select (null::t).b;
alter type t drop attribute b;
alter type t drop attribute if exists b;
alter type t add attribute a int;
alter type t alter attribute a type text, alter attribute nope type int;
alter type t add attribute d nope_type;
"), @"
    error: cannot find column `b`
      ╭▸ 
    5 │ select (null::t).b;
      ╰╴                 ━
    error: cannot find column `b`
      ╭▸ 
    6 │ alter type t drop attribute b;
      ╰╴                            ━
    error: column `t.a` already exists
      ╭▸ 
    8 │ alter type t add attribute a int;
      ╰╴                           ━
    error: cannot find column `nope`
      ╭▸ 
    9 │ alter type t alter attribute a type text, alter attribute nope type int;
      ╰╴                                                          ━━━━
    error: cannot find type `nope_type`
       ╭▸ 
    10 │ alter type t add attribute d nope_type;
       ╰╴                             ━━━━━━━━━
    ");
}

#[test]
fn alter_type_alter_attribute_type() {
    assert_snapshot!(check("
create type t as (a int);
create function g(text) returns int language sql return 1;
select g((null::t).a);
alter type t alter attribute a set data type text;
select g((null::t).a);
"), @"
    error: mismatched types for argument `$1` of `g`
      ╭▸ 
    4 │ select g((null::t).a);
      │          ━━━━━━━━━━━
      │
      ╰ note: expected `text`, found `int4`
    ");
}

#[test]
fn alter_type_rename_attribute() {
    assert_snapshot!(check("
create type t as (a int, b int);
alter type t rename attribute a to x;
select (null::t).x;
select (null::t).a;
alter type t rename attribute x to b;
alter type t rename attribute nope to y;
"), @"
    error: cannot find column `a`
      ╭▸ 
    5 │ select (null::t).a;
      ╰╴                 ━
    error: column `t.b` already exists
      ╭▸ 
    6 │ alter type t rename attribute x to b;
      ╰╴                                   ━
    error: cannot find column `nope`
      ╭▸ 
    7 │ alter type t rename attribute nope to y;
      ╰╴                              ━━━━
    ");
}

#[test]
fn alter_type_attributes_rollback() {
    assert_snapshot!(check("
create type t as (a int);
begin;
alter type t drop attribute a, add attribute b int;
rollback;
select (null::t).a;
select (null::t).b;
"), @"
    error: cannot find column `b`
      ╭▸ 
    7 │ select (null::t).b;
      ╰╴                 ━
    ");
}

#[test]
fn create_typed_table() {
    assert_snapshot!(check("
create type ty as (x int, y text);
create table t of ty;
select x, y, nope from t;
create table u of ty (x with options default 1, primary key (x));
select x, y from u;
create table v of nope_type;
select z from v;
"), @"
    error: cannot find column `nope`
      ╭▸ 
    4 │ select x, y, nope from t;
      ╰╴             ━━━━
    error: cannot find type `nope_type`
      ╭▸ 
    7 │ create table v of nope_type;
      ╰╴                  ━━━━━━━━━
    ");
}

#[test]
fn alter_type_attribute_on_non_composite() {
    assert_snapshot!(check("
create type c as (a int);
create type e as enum ('x');
create domain d as int;
create type r as range (subtype = int);
create type sh;
alter type c add attribute b text;
alter type c rename attribute a to a2;
alter type e add attribute b text;
alter type d drop attribute a;
alter type r alter attribute a type text;
alter type sh rename attribute a to b;
alter type e rename to e2;
"), @"
    error: `e` is not a composite type
      ╭▸ 
    9 │ alter type e add attribute b text;
      ╰╴           ━
    error: `d` is not a composite type
       ╭▸ 
    10 │ alter type d drop attribute a;
       ╰╴           ━
    error: `r` is not a composite type
       ╭▸ 
    11 │ alter type r alter attribute a type text;
       ╰╴           ━
    error: `sh` is not a composite type
       ╭▸ 
    12 │ alter type sh rename attribute a to b;
       ╰╴           ━━
    ");
}

#[test]
fn alter_type_on_table_row_type() {
    assert_snapshot!(check("
create table t (a int);
create view v as select 1 a;
create sequence s;
alter type t rename to u;
alter type t owner to current_user;
alter type t set schema public;
alter type v owner to current_user;
alter type s owner to current_user;
alter type t add attribute b int;
alter type t rename attribute a to b;
"), @"
    error: `t` is a table's row type
      ╭▸ 
    5 │ alter type t rename to u;
      │            ━
      ╰╴
    help: use `alter table` instead
      ╭╴
    5 - alter type t rename to u;
    5 + alter table t rename to u;
      ╰╴
    error: `t` is a table's row type
      ╭▸ 
    6 │ alter type t owner to current_user;
      │            ━
      ╰╴
    help: use `alter table` instead
      ╭╴
    6 - alter type t owner to current_user;
    6 + alter table t owner to current_user;
      ╰╴
    error: `t` is a table's row type
      ╭▸ 
    7 │ alter type t set schema public;
      │            ━
      ╰╴
    help: use `alter table` instead
      ╭╴
    7 - alter type t set schema public;
    7 + alter table t set schema public;
      ╰╴
    error: `v` is a view's row type
      ╭▸ 
    8 │ alter type v owner to current_user;
      │            ━
      ╰╴
    help: use `alter view` instead
      ╭╴
    8 - alter type v owner to current_user;
    8 + alter view v owner to current_user;
      ╰╴
    error: `s` is a sequence's row type
      ╭▸ 
    9 │ alter type s owner to current_user;
      │            ━
      ╰╴
    help: use `alter sequence` instead
      ╭╴
    9 - alter type s owner to current_user;
    9 + alter sequence s owner to current_user;
      ╰╴
    error: `t` is a table's row type
       ╭▸ 
    10 │ alter type t add attribute b int;
       │            ━
       │
       ╰ help: use `alter table` instead
    ");
}

#[test]
fn alter_table_on_composite_type() {
    assert_snapshot!(check("
create type c as (a int);
create type e as enum ('x');
alter table c owner to current_user;
alter table c rename to d;
alter table if exists c set schema public;
alter table only c owner to current_user;
alter table c add column b int;
alter table c owner to current_user, add column b int;
alter table c rename column a to b;
alter table e owner to current_user;
"), @"
    error: `c` is a composite type
      ╭▸ 
    4 │ alter table c owner to current_user;
      │             ━
      ╰╴
    help: use `alter type` instead
      ╭╴
    4 - alter table c owner to current_user;
    4 + alter type c owner to current_user;
      ╰╴
    error: `c` is a composite type
      ╭▸ 
    5 │ alter table c rename to d;
      │             ━
      ╰╴
    help: use `alter type` instead
      ╭╴
    5 - alter table c rename to d;
    5 + alter type c rename to d;
      ╰╴
    error: `c` is a composite type
      ╭▸ 
    6 │ alter table if exists c set schema public;
      │                       ━
      │
      ╰ help: use `alter type` instead
    error: `c` is a composite type
      ╭▸ 
    7 │ alter table only c owner to current_user;
      │                  ━
      │
      ╰ help: use `alter type` instead
    error: `c` is a composite type
      ╭▸ 
    8 │ alter table c add column b int;
      │             ━
      │
      ╰ help: use `alter type` instead
    error: `c` is a composite type
      ╭▸ 
    9 │ alter table c owner to current_user, add column b int;
      │             ━
      │
      ╰ help: use `alter type` instead
    error: cannot find relation `e`
       ╭▸ 
    11 │ alter table e owner to current_user;
       ╰╴            ━
    ");
}

#[test]
fn alter_type_rename_attribute_on_table_row_type() {
    assert_snapshot!(check("
create table t (a int, b int);
create view v as select 1 a;
alter type t rename attribute a to z;
alter type v rename attribute a to y;
alter type t rename attribute nope to x;
alter type t rename attribute b to z;
select z, b from t;
select y from v;
select a from t;
"), @"
    error: cannot find column `nope`
      ╭▸ 
    6 │ alter type t rename attribute nope to x;
      ╰╴                              ━━━━
    error: column `t.z` already exists
      ╭▸ 
    7 │ alter type t rename attribute b to z;
      ╰╴                                   ━
    error: cannot find column `a`
       ╭▸ 
    10 │ select a from t;
       │        ━
       ╰╴
    help: a column with a similar name exists
       ╭╴
    10 - select a from t;
    10 + select z from t;
       ╰╴
    ");
}

#[test]
fn alter_table_rename_column_on_composite_type() {
    assert_snapshot!(check("
create type c as (a int, b int);
create type d as (a int);
create table x of d;
alter table c rename column a to z;
alter table c rename b to y;
alter table c rename column nope to w;
alter table c rename column z to y;
alter table d rename column a to z;
select (null::c).z, (null::c).y;
select (null::c).a;
"), @"
    error: cannot find column `nope`
      ╭▸ 
    7 │ alter table c rename column nope to w;
      ╰╴                            ━━━━
    error: column `c.y` already exists
      ╭▸ 
    8 │ alter table c rename column z to y;
      ╰╴                                 ━
    error: cannot alter type `d` because it is the type of a typed table
      ╭▸ 
    9 │ alter table d rename column a to z;
      │             ━
      │
      ╰ help: use `alter ... cascade` to alter the typed tables too
    error: cannot find column `a`
       ╭▸ 
    11 │ select (null::c).a;
       ╰╴                 ━
    ");
}

#[test]
fn composite_member_of_itself() {
    assert_snapshot!(check("
create type t as (
  a int
);
alter type t add attribute b t;
alter type t add attribute c t[];
alter type t alter attribute a type t;
create type m1 as (
  a int
);
create type m2 as (
  b m1
);
alter type m1 add attribute c m2;
create domain d as m1;
alter type m1 add attribute e d;
create type r as range (subtype = m1);
alter type m1 add attribute f r;
create type typed as (
  a int
);
create table x
  of typed;
alter type typed add attribute b x cascade;
select (null::t).b, (null::m1).c;"), @"
    error: composite type `t` cannot be made a member of itself
      ╭▸ 
    5 │ alter type t add attribute b t;
      ╰╴                             ━
    error: composite type `t` cannot be made a member of itself
      ╭▸ 
    6 │ alter type t add attribute c t[];
      ╰╴                             ━━━
    error: composite type `t` cannot be made a member of itself
      ╭▸ 
    7 │ alter type t alter attribute a type t;
      ╰╴                                    ━
    error: composite type `m1` cannot be made a member of itself
       ╭▸ 
    14 │ alter type m1 add attribute c m2;
       ╰╴                              ━━
    error: composite type `m1` cannot be made a member of itself
       ╭▸ 
    16 │ alter type m1 add attribute e d;
       ╰╴                              ━
    error: composite type `m1` cannot be made a member of itself
       ╭▸ 
    18 │ alter type m1 add attribute f r;
       ╰╴                              ━
    error: composite type `x` cannot be made a member of itself
       ╭▸ 
    24 │ alter type typed add attribute b x cascade;
       ╰╴                                 ━
    error: cannot find column `b`
       ╭▸ 
    25 │ select (null::t).b, (null::m1).c;
       ╰╴                 ━
    error: cannot find column `c`
       ╭▸ 
    25 │ select (null::t).b, (null::m1).c;
       ╰╴                               ━
    ");
}

#[test]
fn composite_invalid_field_literals() {
    assert_snapshot!(check("
create type c as (
  a numeric(3, 0),
  b bool
);
create table t of c;
create table u (c c);
insert into t values ('1000', 'x');
insert into u values (row('1000', 't'));
select row('1', 'x')::c;
alter type c add attribute d numeric(2, 1) cascade;
select row('1', 't', '9.96')::c;
"), @"
    error: value `1000` is out of range for type `numeric(3, 0)`
      ╭▸ 
    8 │ insert into t values ('1000', 'x');
      │                       ━━━━━━
      │
      ╰ note: a field with precision 3 and scale 0 must round to an absolute value less than `10^3`
    error: invalid input value `x` for type `bool`
      ╭▸ 
    8 │ insert into t values ('1000', 'x');
      │                               ━━━
      │
      ╰ note: expected one of `true`, `false`, `yes`, `no`, `on`, `off`, `1`, or `0`
    error: value `1000` is out of range for type `numeric(3, 0)`
      ╭▸ 
    9 │ insert into u values (row('1000', 't'));
      │                           ━━━━━━
      │
      ╰ note: a field with precision 3 and scale 0 must round to an absolute value less than `10^3`
    error: invalid input value `x` for type `bool`
       ╭▸ 
    10 │ select row('1', 'x')::c;
       │                 ━━━
       │
       ╰ note: expected one of `true`, `false`, `yes`, `no`, `on`, `off`, `1`, or `0`
    error: value `9.96` is out of range for type `numeric(2, 1)`
       ╭▸ 
    12 │ select row('1', 't', '9.96')::c;
       │                      ━━━━━━
       │
       ╰ note: a field with precision 2 and scale 1 must round to an absolute value less than `10^1`
    ");
}

#[test]
fn composite_compared_to_untyped_literal() {
    assert_snapshot!(check("
create type pair as (
  a int,
  b bool
);
create table t (
  p pair,
  i int
);

select * from t where p = '(1,t)';
select * from t where '(1,t)' = p;
select * from t where p <> '(1,t)';
select * from t where p < '(1,t)';
select * from t where p in ('(1,t)');
select * from t where p is distinct from '(1,t)';
select * from t where row(1, true) = '(1,t)';
select * from t where t = '(,)';
select * from t where p = '(1,x)';

select * from t where p in ('(1,t)', '(2,f)');
select * from t where p = '(1,t)'::pair;
select * from t where p = null;
select coalesce(p, '(1,t)') from t;
"), @"
    error: cannot use an untyped literal as an anonymous `record`
       ╭▸ 
    11 │ select * from t where p = '(1,t)';
       │                           ━━━━━━━
       │
       ╰ help: cast the literal to the composite type
    error: cannot use an untyped literal as an anonymous `record`
       ╭▸ 
    12 │ select * from t where '(1,t)' = p;
       │                       ━━━━━━━
       │
       ╰ help: cast the literal to the composite type
    error: cannot use an untyped literal as an anonymous `record`
       ╭▸ 
    13 │ select * from t where p <> '(1,t)';
       │                            ━━━━━━━
       │
       ╰ help: cast the literal to the composite type
    error: cannot use an untyped literal as an anonymous `record`
       ╭▸ 
    14 │ select * from t where p < '(1,t)';
       │                           ━━━━━━━
       │
       ╰ help: cast the literal to the composite type
    error: cannot use an untyped literal as an anonymous `record`
       ╭▸ 
    15 │ select * from t where p in ('(1,t)');
       │                             ━━━━━━━
       │
       ╰ help: cast the literal to the composite type
    error: cannot use an untyped literal as an anonymous `record`
       ╭▸ 
    16 │ select * from t where p is distinct from '(1,t)';
       │                                          ━━━━━━━
       │
       ╰ help: cast the literal to the composite type
    error: cannot use an untyped literal as an anonymous `record`
       ╭▸ 
    17 │ select * from t where row(1, true) = '(1,t)';
       │                                      ━━━━━━━
       │
       ╰ help: cast the literal to the composite type
    error: cannot use an untyped literal as an anonymous `record`
       ╭▸ 
    18 │ select * from t where t = '(,)';
       │                           ━━━━━
       │
       ╰ help: cast the literal to the composite type
    error: cannot use an untyped literal as an anonymous `record`
       ╭▸ 
    19 │ select * from t where p = '(1,x)';
       │                           ━━━━━━━
       │
       ╰ help: cast the literal to the composite type
    ");
}

#[test]
fn composite_array_and_record_array_coercion() {
    assert_snapshot!(check("
create type comp as (
  a int
);
create function takes_records(x record[]) returns int
  language sql
  return 1;
create function takes_comps(x comp[]) returns int
  language sql
  return 1;

select takes_records(array[row(1)::comp]);
select takes_comps(array[row(1)]);
"), @"
    error: functions cannot have parameters of type `record[]`
      ╭▸ 
    5 │ create function takes_records(x record[]) returns int
      ╰╴                              ━━━━━━━━━━
    error: mismatched types for argument `$1` of `takes_comps`
       ╭▸ 
    13 │ select takes_comps(array[row(1)]);
       │                    ━━━━━━━━━━━━━
       │
       ╰ note: expected `comp[]`, found `record[]`
    ");
}

#[test]
fn row_to_composite_coercion() {
    assert_snapshot!(check("
create type ct as (
  x int,
  y text
);
create table t (
  c ct,
  n numeric
);
create function f(ct) returns int
  language sql
  return 1;

insert into t values ((now(), 'a'));
insert into t values ((1, 'a', 2));
update t set c = (now(), 'a');
create table d (c ct default (now(), 'a'));
select f((now(), 'a'));
select f((1, 'a', 3));
select f((1.5, 'a'));

insert into t values ((1, 'a'));
insert into t values ((1, 2));
insert into t values ((1.5, 'a'));
insert into t values ((1::bigint, 'a'));
select f((1, 'a'));
"), @"
    error: cannot cast type `timestamptz` to type `int4`
       ╭▸ 
    14 │ insert into t values ((now(), 'a'));
       ╰╴                       ━━━━━
    error: row has 3 entries but 2 were expected
       ╭▸ 
    15 │ insert into t values ((1, 'a', 2));
       ╰╴                      ━━━━━━━━━━━
    error: cannot cast type `timestamptz` to type `int4`
       ╭▸ 
    16 │ update t set c = (now(), 'a');
       ╰╴                  ━━━━━
    error: cannot cast type `timestamptz` to type `int4`
       ╭▸ 
    17 │ create table d (c ct default (now(), 'a'));
       ╰╴                              ━━━━━
    error: cannot cast type `timestamptz` to type `int4`
       ╭▸ 
    18 │ select f((now(), 'a'));
       ╰╴          ━━━━━
    error: row has 3 entries but 2 were expected
       ╭▸ 
    19 │ select f((1, 'a', 3));
       ╰╴         ━━━━━━━━━━━
    error: cannot cast type `numeric` to type `int4`
       ╭▸ 
    20 │ select f((1.5, 'a'));
       ╰╴          ━━━
    ");
}

#[test]
fn composite_comparison_fields() {
    assert_snapshot!(check("
create type c as (
  x int
);
create type c2 as (
  x text
);
create type c3 as (
  y int
);
create type c4 as (
  x int,
  y text
);

select row(1)::c = row('a')::c2;

select row(1)::c = row(1)::c3;

select row(1)::c = row(1, 'a')::c4;

select row(1, 'a')::c4 < row(1)::c;

select row('a')::c2 = row(1, 'a')::c4;
"), @"
    error: cannot compare records with mismatched types at column 1
       ╭▸ 
    16 │ select row(1)::c = row('a')::c2;
       │        ━━━━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ note: left column is `int4`, right column is `text`
    error: cannot compare records with different numbers of columns
       ╭▸ 
    20 │ select row(1)::c = row(1, 'a')::c4;
       │        ━━━━━━━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ note: left record has 1 column, right record has 2 columns
    error: cannot compare records with different numbers of columns
       ╭▸ 
    22 │ select row(1, 'a')::c4 < row(1)::c;
       │        ━━━━━━━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ note: left record has 2 columns, right record has 1 column
    error: cannot compare records with mismatched types at column 1
       ╭▸ 
    24 │ select row('a')::c2 = row(1, 'a')::c4;
       │        ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ note: left column is `text`, right column is `int4`
    ");
}

#[test]
fn record_expression_cast() {
    assert_snapshot!(check("
create type c as (
  x int
);

select x::c from (select row(1) as x) s;

select s::c, row(1)::c from (select 1 as x) s;
"), @"
    error: cannot cast type `record` to type `c`
      ╭▸ 
    6 │ select x::c from (select row(1) as x) s;
      ╰╴       ━━━━
    ");
}

#[test]
fn row_array_casts() {
    assert_snapshot!(check("
create type c as (
  x int,
  y text
);

select array[row(1)]::int[];

select array[row(1)]::c[];

select array[row(1, 'a')]::c[];
"), @"
    error: cannot cast type `record` to type `int4`
      ╭▸ 
    7 │ select array[row(1)]::int[];
      ╰╴             ━━━━━━
    error: row has 1 entry but 2 were expected
      ╭▸ 
    9 │ select array[row(1)]::c[];
      ╰╴             ━━━━━━
    ");
}

#[test]
fn alter_attribute_type_in_use() {
    assert_snapshot!(check("
create type c as (
  x int,
  y int
);
create view v as
  select null::c as a;
alter type c alter attribute x type text;
create type d as (
  x int
);
create function f() returns d
  language sql
  begin atomic
    select null::d;
  end;
alter type d alter attribute x type text;
create type e as (
  x int
);
create table t (a e[]);
alter type e alter attribute x type text;

create type g as (
  x int
);
create table u
  of g;
alter type g alter attribute x type bigint cascade;
create type h as (
  x int
);
create type i as (
  y h
);
alter type h alter attribute x type text;
"), @"
    error: cannot alter type `c` because view `v` uses it
      ╭▸ 
    8 │ alter type c alter attribute x type text;
      ╰╴             ━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cannot alter type `d` because function `f` uses it
       ╭▸ 
    17 │ alter type d alter attribute x type text;
       ╰╴             ━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cannot alter type `e` because column `t.a` uses it
       ╭▸ 
    22 │ alter type e alter attribute x type text;
       ╰╴             ━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn record_support_functions_field_type() {
    assert_snapshot!(check("
create type c as (
  a json
);
select record_eq(row('1'::json)::c, row('1'::json)::c);
select record_lt(row('1'::json)::c, row('1'::json)::c);
select btrecordcmp(row('1'::json)::c, row('1'::json)::c);
select record_larger(row('1'::json)::c, row('1'::json)::c);
select hash_record(row('1'::json)::c);
select hash_record_extended(row('1'::json)::c, 0);
select record_eq(row(1), row(1)), hash_record(row(1));
"), @"
    error: `record_eq` cannot compare values of type `c`
      ╭▸ 
    5 │ select record_eq(row('1'::json)::c, row('1'::json)::c);
      │        ━━━━━━━━━
      │
      ╰ note: field `a` of type `c` has type `json`, which has no equality operator
    error: `record_lt` cannot compare values of type `c`
      ╭▸ 
    6 │ select record_lt(row('1'::json)::c, row('1'::json)::c);
      │        ━━━━━━━━━
      │
      ╰ note: field `a` of type `c` has type `json`, which has no ordering operator
    error: `btrecordcmp` cannot compare values of type `c`
      ╭▸ 
    7 │ select btrecordcmp(row('1'::json)::c, row('1'::json)::c);
      │        ━━━━━━━━━━━
      │
      ╰ note: field `a` of type `c` has type `json`, which has no ordering operator
    error: `record_larger` cannot compare values of type `c`
      ╭▸ 
    8 │ select record_larger(row('1'::json)::c, row('1'::json)::c);
      │        ━━━━━━━━━━━━━
      │
      ╰ note: field `a` of type `c` has type `json`, which has no ordering operator
    error: `hash_record` cannot hash values of type `c`
      ╭▸ 
    9 │ select hash_record(row('1'::json)::c);
      │        ━━━━━━━━━━━
      │
      ╰ note: field `a` of type `c` has type `json`, which has no hashable equality operator
    error: `hash_record_extended` cannot hash values of type `c`
       ╭▸ 
    10 │ select hash_record_extended(row('1'::json)::c, 0);
       │        ━━━━━━━━━━━━━━━━━━━━
       │
       ╰ note: field `a` of type `c` has type `json`, which has no hashable equality operator
    ");
}

#[test]
fn typed_table_suggests_composite_types() {
    assert_snapshot!(check("
create type c as (a int);
create table t of int;
create table t2 of cc;
"), @"
    error: cannot find type `int`
      ╭▸ 
    3 │ create table t of int;
      ╰╴                  ━━━
    error: cannot find type `cc`
      ╭▸ 
    4 │ create table t2 of cc;
      │                    ━━
      ╰╴
    help: a type with a similar name exists
      ╭╴
    4 - create table t2 of cc;
    4 + create table t2 of c;
      ╰╴
    ");
}

#[test]
fn duplicate_composite_attribute() {
    assert_snapshot!(check("
create type c as (x int, x text);

create type d as (x int, y text);
"), @"
    error: column `x` specified more than once
      ╭▸ 
    2 │ create type c as (x int, x text);
      ╰╴                         ━
    ");
}

#[test]
fn typed_table_generated_columns() {
    assert_snapshot!(check("
create type c as (a int, b int);

create table t of c (b generated always as (a) stored);
create table t2 of c (a generated always as identity);

create table t3 of c (a default 1);
"), @"
    error: generated columns are not supported on typed tables
      ╭▸ 
    4 │ create table t of c (b generated always as (a) stored);
      ╰╴                       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: identity columns are not supported on typed tables
      ╭▸ 
    5 │ create table t2 of c (a generated always as identity);
      ╰╴                        ━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn shell_type_requires_complete_type() {
    assert_snapshot!(check("
create type sh;

create table t1 (a sh);
create table t2 (a sh[]);
select null::sh;
select null::sh[];
create type c as (a sh);
create domain d as sh;
create function f(sh) returns int language sql as 'select 1';
create function g() returns sh language sql as 'select null';
create cast (int as sh) with inout;

create function sh_in(cstring) returns sh language c as 'x', 'y';
"), @"
    error: type `sh` is only a shell
      ╭▸ 
    4 │ create table t1 (a sh);
      │                    ━━
      │
      ╰ help: finish defining the type with `create type ... (input = ..., output = ...)`
    error: type `sh[]` does not exist
      ╭▸ 
    5 │ create table t2 (a sh[]);
      │                    ━━━━
      │
      ╰ help: the array type is only created once the shell type is fully defined
    error: type `sh` is only a shell
      ╭▸ 
    6 │ select null::sh;
      │              ━━
      │
      ╰ help: finish defining the type with `create type ... (input = ..., output = ...)`
    error: type `sh[]` does not exist
      ╭▸ 
    7 │ select null::sh[];
      │              ━━━━
      │
      ╰ help: the array type is only created once the shell type is fully defined
    error: type `sh` is only a shell
      ╭▸ 
    8 │ create type c as (a sh);
      │                     ━━
      │
      ╰ help: finish defining the type with `create type ... (input = ..., output = ...)`
    error: type `sh` is only a shell
      ╭▸ 
    9 │ create domain d as sh;
      │                    ━━
      │
      ╰ help: finish defining the type with `create type ... (input = ..., output = ...)`
    error: type `sh` is only a shell
       ╭▸ 
    10 │ create function f(sh) returns int language sql as 'select 1';
       │                   ━━
       │
       ╰ help: finish defining the type with `create type ... (input = ..., output = ...)`
    error: type `sh` is only a shell
       ╭▸ 
    11 │ create function g() returns sh language sql as 'select null';
       │                             ━━
       │
       ╰ help: finish defining the type with `create type ... (input = ..., output = ...)`
    error: type `sh` is only a shell
       ╭▸ 
    12 │ create cast (int as sh) with inout;
       │                     ━━
       │
       ╰ help: finish defining the type with `create type ... (input = ..., output = ...)`
    ");
}
