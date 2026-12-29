use insta::assert_snapshot;

use super::check;

#[test]
fn validate_domain_not_null() {
    assert_snapshot!(check("
create domain d as int not null constraint c check (value > 0);
alter domain d validate constraint d_not_null;
alter domain d validate constraint c;
"), @"
    error: cannot validate constraint `d_not_null` of domain `d` because it is not a check constraint
      ╭▸ 
    3 │ alter domain d validate constraint d_not_null;
      ╰╴                                   ━━━━━━━━━━
    ");
}

#[test]
fn pseudo_type_domain() {
    assert_snapshot!(check("
create domain d as anyelement;
create domain d2 as record;
create domain d3 as int;
"), @"
    error: domain cannot be based on pseudo-type `anyelement`
      ╭▸ 
    2 │ create domain d as anyelement;
      ╰╴                   ━━━━━━━━━━
    error: domain cannot be based on pseudo-type `record`
      ╭▸ 
    3 │ create domain d2 as record;
      ╰╴                    ━━━━━━
    ");
}

#[test]
fn domain_default_type() {
    assert_snapshot!(check("
create domain d0 as int default 'x'::text;
create domain d1 as int default 'x';
create domain d2 as int default 1;
create domain d3 as text default 1;
alter domain d2 set default now();
"), @"
    error: mismatched types for default of domain `d0`
      ╭▸ 
    2 │ create domain d0 as int default 'x'::text;
      │                                 ━━━━━━━━━
      │
      ╰ note: expected `int4`, found `text`
    help: cast the expression to the column's type
      ╭╴
    2 │ create domain d0 as int default 'x'::text::int4;
      ╰╴                                         ++++++
    error: invalid input value `x` for type `int4`
      ╭▸ 
    3 │ create domain d1 as int default 'x';
      ╰╴                                ━━━
    error: mismatched types for default of domain `d2`
      ╭▸ 
    6 │ alter domain d2 set default now();
      │                             ━━━━━
      │
      ╰ note: expected `int4`, found `timestamptz`
    ");
}

#[test]
fn domain_args_use_base_type() {
    assert_snapshot!(check("
create domain posint as int;
create domain small as posint;
create function f(x int) returns int language sql return 1;
create function f(x bigint) returns int language sql return 2;
create function g(x text) returns int language sql return 1;
create function h(x posint) returns int language sql return 1;
create function h(x int) returns int language sql return 2;
create table t (a posint, b small, c int, d text);
select f(a), f(b), g(a), g(b), h(a), h(c), h(d) from t;
"), @"
    error: mismatched types for argument `$1` of `g`
       ╭▸ 
    10 │ select f(a), f(b), g(a), g(b), h(a), h(c), h(d) from t;
       │                      ━
       │
       ╰ note: expected `text`, found `posint`
    error: mismatched types for argument `$1` of `g`
       ╭▸ 
    10 │ select f(a), f(b), g(a), g(b), h(a), h(c), h(d) from t;
       │                            ━
       │
       ╰ note: expected `text`, found `small`
    error: cannot find function `h(text)`
       ╭▸ 
    10 │ select f(a), f(b), g(a), g(b), h(a), h(c), h(d) from t;
       │                                            ━
       │
       ├ note: `h(posint)` expects `posint` for argument `$1`, found `text`
       ├ note: `h(int4)` expects `int4` for argument `$1`, found `text`
       ╰ help: consider adding explicit type casts
    ");
}

#[test]
fn domain_params() {
    assert_snapshot!(check("
create domain dtext as text;
create function f(x dtext) returns int language sql return 1;
create function f(x int) returns int language sql return 2;
create function g(x dtext) returns int language sql return 1;
create table t (a int, b varchar, c text);
select f('x'), g(a), g(b), g(c) from t;
"), @"
    error: mismatched types for argument `$1` of `g`
      ╭▸ 
    7 │ select f('x'), g(a), g(b), g(c) from t;
      │                  ━
      │
      ╰ note: expected `dtext`, found `int4`
    ");
}

#[test]
fn create_domain_qualifiers() {
    assert_snapshot!(check(r#"
create domain d as int constraint positive check (value > 0) not null default 1 collate "C";
create domain e as int check (nope > 0) default nope() collate nope;
create domain f as int primary key;
create domain g as int references t(a);
"#), @r#"
    error: type `int4` does not support collations
      ╭▸ 
    2 │ create domain d as int constraint positive check (value > 0) not null default 1 collate "C";
      ╰╴                                                                                ━━━━━━━━━━━
    error: cannot find column `nope`
      ╭▸ 
    3 │ create domain e as int check (nope > 0) default nope() collate nope;
      ╰╴                              ━━━━
    error: cannot find function `nope()`
      ╭▸ 
    3 │ create domain e as int check (nope > 0) default nope() collate nope;
      ╰╴                                                ━━━━
    error: cannot find collation `nope`
      ╭▸ 
    3 │ create domain e as int check (nope > 0) default nope() collate nope;
      ╰╴                                                               ━━━━
    error: domains cannot have primary key constraints
      ╭▸ 
    4 │ create domain f as int primary key;
      ╰╴                       ━━━━━━━━━━━
    error: domains cannot have foreign key constraints
      ╭▸ 
    5 │ create domain g as int references t(a);
      ╰╴                       ━━━━━━━━━━━━━━━
    "#);
}

#[test]
fn domain_duplicate_constraint() {
    assert_snapshot!(check("
create domain d as int constraint c check (value > 0) constraint c check (value < 10);
alter domain d add constraint c check (value <> 5);
create table t (a int constraint c check (a > 0));
"), @"
    error: constraint `c` on domain `d` already exists
      ╭▸ 
    2 │ create domain d as int constraint c check (value > 0) constraint c check (value < 10);
      ╰╴                                                                 ━
    error: constraint `c` on domain `d` already exists
      ╭▸ 
    3 │ alter domain d add constraint c check (value <> 5);
      ╰╴                              ━
    ");
}

#[test]
fn alter_domain_constraints() {
    assert_snapshot!(check("
create domain d as int check (value > 0) not null;
alter domain d drop constraint d_check;
alter domain d drop constraint d_check;
alter domain d drop constraint if exists d_check;
alter domain d drop constraint d_not_null;
alter domain d add constraint c check (value > 1) not valid;
alter domain d validate constraint c;
alter domain d validate constraint nope;
alter domain d rename constraint c to c2;
alter domain d drop constraint c;
alter domain d drop constraint c2;
alter domain nope drop constraint c;
"), @"
    error: cannot find constraint `d_check`
      ╭▸ 
    4 │ alter domain d drop constraint d_check;
      ╰╴                               ━━━━━━━
    error: cannot find constraint `nope`
      ╭▸ 
    9 │ alter domain d validate constraint nope;
      ╰╴                                   ━━━━
    error: cannot find constraint `c`
       ╭▸ 
    11 │ alter domain d drop constraint c;
       ╰╴                               ━
    error: cannot find type `nope`
       ╭▸ 
    13 │ alter domain nope drop constraint c;
       ╰╴             ━━━━
    ");
}

#[test]
fn alter_domain_not_null() {
    assert_snapshot!(check("
create domain d as int;
alter domain d set not null;
alter domain d drop constraint d_not_null;
alter domain d set not null;
alter domain d drop not null;
alter domain d drop constraint d_not_null;
"), @"
    error: cannot find constraint `d_not_null`
      ╭▸ 
    7 │ alter domain d drop constraint d_not_null;
      ╰╴                               ━━━━━━━━━━
    ");
}

#[test]
fn alter_domain_rename() {
    assert_snapshot!(check("
create domain d as int;
create table t (a d);
alter domain d rename to e;
select 1::d;
select 1::e, a from t;
create domain f as int;
alter domain e rename to f;
alter domain e set schema nope;
alter domain e owner to nope;
alter domain e set default nope();
alter domain e drop default;
"), @"
    error: cannot find type `d`
      ╭▸ 
    5 │ select 1::d;
      │           ━
      ╰╴
    help: a type with a similar name exists
      ╭╴
    5 - select 1::d;
    5 + select 1::e;
      ╰╴
    error: type `f` already exists
      ╭▸ 
    8 │ alter domain e rename to f;
      ╰╴                         ━
    error: cannot find schema `nope`
      ╭▸ 
    9 │ alter domain e set schema nope;
      ╰╴                          ━━━━
    error: cannot find role `nope`
       ╭▸ 
    10 │ alter domain e owner to nope;
       ╰╴                        ━━━━
    error: cannot find function `nope()`
       ╭▸ 
    11 │ alter domain e set default nope();
       ╰╴                           ━━━━
    ");
}

#[test]
fn alter_domain_set_schema() {
    assert_snapshot!(check("
create schema s;
create domain d as int;
alter domain d set schema s;
select 1::d;
select 1::s.d;
"), @"
    error: cannot find type `d`
      ╭▸ 
    5 │ select 1::d;
      ╰╴          ━
    ");
}

#[test]
fn alter_domain_rename_rollback() {
    assert_snapshot!(check("
create domain d as int;
begin;
alter domain d rename to e;
rollback;
select 1::d;
select 1::e;
"), @"
    error: cannot find type `e`
      ╭▸ 
    7 │ select 1::e;
      │           ━
      ╰╴
    help: a type with a similar name exists
      ╭╴
    7 - select 1::e;
    7 + select 1::d;
      ╰╴
    ");
}

#[test]
fn alter_domain_on_non_domain() {
    assert_snapshot!(check("
create type t as (a int);
alter domain t add check (value > 0);
"), @"
    error: `t` is not a domain
      ╭▸ 
    3 │ alter domain t add check (value > 0);
      ╰╴             ━
    ");
}

#[test]
fn domain_statements_on_non_domain() {
    assert_snapshot!(check("
create type t as (a int);
drop domain t;
drop domain if exists t;
comment on domain t is 'x';
drop type t;
"), @"
    error: `t` is not a domain
      ╭▸ 
    3 │ drop domain t;
      ╰╴            ━
    error: `t` is not a domain
      ╭▸ 
    4 │ drop domain if exists t;
      ╰╴                      ━
    error: `t` is not a domain
      ╭▸ 
    5 │ comment on domain t is 'x';
      ╰╴                  ━
    ");
}

#[test]
fn drop_type_cascade_column_dependents() {
    assert_snapshot!(check("
create type e as enum ('a');
create table t (a e, c int);
create index i on t (a);
drop type e cascade;
create index i on t ((1));

create domain d as int check (value > 0);
create table u (a d, c int);
create index j on u (a);
create table w (b d);
create view v as select b from w;
drop domain d cascade;
create index j on u ((1));
create view v as select 1;
"), @"no diagnostics");
}

#[test]
fn alter_domain_used_inside_container() {
    assert_snapshot!(check("
create domain d as int;
create table t (a d[]);
alter domain d add check (value > 0);
alter domain d set not null;
create type c as (
  x d
);
create table u (a c);
create domain e as d;
alter domain e add check (value > 0);

alter domain d add check (value > 0) not valid;
create domain f as int;
create table v (a f);
alter domain f add check (value > 0);
"), @"
    error: cannot alter type `d` because column `t.a` uses it
      ╭▸ 
    4 │ alter domain d add check (value > 0);
      │                    ━━━━━━━━━━━━━━━━━
      │
      ╰ note: values of the domain stored inside another type cannot be checked
    error: cannot alter type `d` because column `t.a` uses it
      ╭▸ 
    5 │ alter domain d set not null;
      │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ note: values of the domain stored inside another type cannot be checked
    ");
}

#[test]
fn table_altered_as_domain() {
    assert_snapshot!(check("
create table t (a int);
alter domain t set not null;
drop domain t;
"), @"
    error: `t` is not a domain
      ╭▸ 
    3 │ alter domain t set not null;
      ╰╴             ━
    error: `t` is not a domain
      ╭▸ 
    4 │ drop domain t;
      ╰╴            ━
    ");
}

#[test]
fn domain_constraint_clauses() {
    assert_snapshot!(check("
create domain d1 as int check (value > 0) no inherit;
create domain d2 as int not null no inherit;
create domain d3 as int default 1 default 2;
create domain d4 as int not null not null;
create domain d6 as int not null null;

create domain d5 as int not null default 1 check (value > 0);
"), @"
    error: check constraints for domains cannot be `no inherit`
      ╭▸ 
    2 │ create domain d1 as int check (value > 0) no inherit;
      ╰╴                        ━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: not-null constraints for domains cannot be `no inherit`
      ╭▸ 
    3 │ create domain d2 as int not null no inherit;
      ╰╴                        ━━━━━━━━━━━━━━━━━━━
    error: domains cannot have multiple defaults
      ╭▸ 
    4 │ create domain d3 as int default 1 default 2;
      ╰╴                                  ━━━━━━━━━
    error: redundant `not null` constraint
      ╭▸ 
    5 │ create domain d4 as int not null not null;
      ╰╴                                 ━━━━━━━━
    error: conflicting `null` and `not null` constraints
      ╭▸ 
    6 │ create domain d6 as int not null null;
      ╰╴                                 ━━━━
    ");
}
