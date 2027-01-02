use insta::assert_snapshot;

use super::check;

#[test]
fn comment_on_sequence_column() {
    assert_snapshot!(check("
create sequence s;
comment on column s.last_value is 'x';
create table t (a int);
comment on column t.a is 'x';
"), @"
    error: cannot comment on a column of sequence `s`
      ╭▸ 
    3 │ comment on column s.last_value is 'x';
      ╰╴                  ━━━━━━━━━━━━
    ");
}

#[test]
fn comment_on_missing_cast() {
    assert_snapshot!(check("
comment on cast (int as point) is 'x';
comment on cast (int as bigint) is 'x';
"), @"
    error: cannot find cast from type `int4` to type `point`
      ╭▸ 
    2 │ comment on cast (int as point) is 'x';
      ╰╴                ━━━━━━━━━━━━━━
    ");
}

#[test]
fn comment_on() {
    assert_snapshot!(check("
create table t (a int constraint c check (a > 0));
create view v as select 1 a;
create materialized view m as select 1 a;
create sequence s;
create index i on t (a);
create type ty as (x int);
create domain d as int constraint dc check (value > 0);
create function f(int) returns int language sql as 'select 1';
create procedure p() language sql as 'select 1';
create schema sc;
create role r;
create policy pol on t;
create function tf() returns trigger language plpgsql as 'begin return new; end';
create trigger tr before insert on t for each row execute function tf();
create rule ru as on insert to t do nothing;
create collation co (locale = 'C');
comment on table t is 'x';
comment on table nope is 'x';
comment on table v is 'x';
comment on view v is 'x';
comment on view nope is 'x';
comment on materialized view m is 'x';
comment on materialized view nope is 'x';
comment on sequence s is 'x';
comment on sequence nope is 'x';
comment on index i is 'x';
comment on index nope is 'x';
comment on column t.a is 'x';
comment on column t.nope is 'x';
comment on column v.a is null;
comment on column nope.a is 'x';
comment on constraint c on t is 'x';
comment on constraint nope on t is 'x';
comment on constraint dc on domain d is 'x';
comment on constraint nope on domain d is 'x';
comment on type ty is 'x';
comment on type nope is 'x';
comment on domain d is 'x';
comment on domain nope is 'x';
comment on function f(int) is 'x';
comment on function f(text) is 'x';
comment on procedure p() is 'x';
comment on procedure nope() is 'x';
comment on routine f(int) is 'x';
comment on schema sc is 'x';
comment on schema nope is 'x';
comment on role r is 'x';
comment on role nope is 'x';
comment on policy pol on t is 'x';
comment on policy nope on t is 'x';
comment on trigger tr on t is 'x';
comment on trigger nope on t is 'x';
comment on rule ru on t is 'x';
comment on rule nope on t is 'x';
comment on collation co is 'x';
comment on collation nope is 'x';
comment on operator + (int, int) is 'x';
comment on operator + (int, nope) is 'x';
comment on cast (int as text) is 'x';
comment on language sql is 'x';
comment on language nope is 'x';
comment on extension nope is 'x';
comment on access method btree is 'x';
comment on access method nope is 'x';
comment on text search configuration english is 'x';
comment on text search configuration nope is 'x';
"), @"
    error: cannot find relation `nope`
       ╭▸ 
    19 │ comment on table nope is 'x';
       ╰╴                 ━━━━
    error: `v` is not a table
       ╭▸ 
    20 │ comment on table v is 'x';
       ╰╴                 ━
    error: cannot find relation `nope`
       ╭▸ 
    22 │ comment on view nope is 'x';
       ╰╴                ━━━━
    error: cannot find relation `nope`
       ╭▸ 
    24 │ comment on materialized view nope is 'x';
       ╰╴                             ━━━━
    error: cannot find relation `nope`
       ╭▸ 
    26 │ comment on sequence nope is 'x';
       ╰╴                    ━━━━
    error: cannot find index `nope`
       ╭▸ 
    28 │ comment on index nope is 'x';
       ╰╴                 ━━━━
    error: cannot find column `t.nope`
       ╭▸ 
    30 │ comment on column t.nope is 'x';
       ╰╴                    ━━━━
    error: cannot find relation `nope`
       ╭▸ 
    32 │ comment on column nope.a is 'x';
       ╰╴                  ━━━━
    error: cannot find constraint `nope`
       ╭▸ 
    34 │ comment on constraint nope on t is 'x';
       ╰╴                      ━━━━
    error: cannot find constraint `nope`
       ╭▸ 
    36 │ comment on constraint nope on domain d is 'x';
       ╰╴                      ━━━━
    error: cannot find type `nope`
       ╭▸ 
    38 │ comment on type nope is 'x';
       ╰╴                ━━━━
    error: cannot find type `nope`
       ╭▸ 
    40 │ comment on domain nope is 'x';
       ╰╴                  ━━━━
    error: cannot find function `f(text)`
       ╭▸ 
    42 │ comment on function f(text) is 'x';
       ╰╴                    ━
    error: cannot find procedure `nope()`
       ╭▸ 
    44 │ comment on procedure nope() is 'x';
       ╰╴                     ━━━━
    error: cannot find schema `nope`
       ╭▸ 
    47 │ comment on schema nope is 'x';
       ╰╴                  ━━━━
    error: cannot find role `nope`
       ╭▸ 
    49 │ comment on role nope is 'x';
       ╰╴                ━━━━
    error: cannot find policy `nope`
       ╭▸ 
    51 │ comment on policy nope on t is 'x';
       ╰╴                  ━━━━
    error: cannot find trigger `nope`
       ╭▸ 
    53 │ comment on trigger nope on t is 'x';
       ╰╴                   ━━━━
    error: cannot find rule `nope`
       ╭▸ 
    55 │ comment on rule nope on t is 'x';
       ╰╴                ━━━━
    error: cannot find collation `nope`
       ╭▸ 
    57 │ comment on collation nope is 'x';
       ╰╴                     ━━━━
    error: cannot find type `nope`
       ╭▸ 
    59 │ comment on operator + (int, nope) is 'x';
       ╰╴                            ━━━━
    error: cannot find cast from type `int4` to type `text`
       ╭▸ 
    60 │ comment on cast (int as text) is 'x';
       ╰╴                ━━━━━━━━━━━━━
    error: cannot find language `nope`
       ╭▸ 
    62 │ comment on language nope is 'x';
       ╰╴                    ━━━━
    error: cannot find extension `nope`
       ╭▸ 
    63 │ comment on extension nope is 'x';
       ╰╴                     ━━━━
    error: cannot find access method `nope`
       ╭▸ 
    65 │ comment on access method nope is 'x';
       ╰╴                         ━━━━
    error: cannot find text search configuration `nope`
       ╭▸ 
    67 │ comment on text search configuration nope is 'x';
       ╰╴                                     ━━━━
    ");
}

#[test]
fn security_label() {
    assert_snapshot!(check("
create table t (a int);
create role r;
security label on table t is 'x';
security label for selinux on table nope is 'x';
security label on column t.a is null;
security label on column t.nope is 'x';
security label on role r is 'x';
security label on role nope is 'x';
security label on schema nope is 'x';
"), @"
    error: cannot find relation `nope`
      ╭▸ 
    5 │ security label for selinux on table nope is 'x';
      ╰╴                                    ━━━━
    error: cannot find column `t.nope`
      ╭▸ 
    7 │ security label on column t.nope is 'x';
      ╰╴                           ━━━━
    error: cannot find role `nope`
      ╭▸ 
    9 │ security label on role nope is 'x';
      ╰╴                       ━━━━
    error: cannot find schema `nope`
       ╭▸ 
    10 │ security label on schema nope is 'x';
       ╰╴                         ━━━━
    ");
}

#[test]
fn comment_on_table_row_type() {
    assert_snapshot!(check("
create table t (a int);
comment on type t is 'x';
create sequence s;
comment on type s is 'x';
"), @"
    error: cannot find type `s`
      ╭▸ 
    5 │ comment on type s is 'x';
      ╰╴                ━
    ");
}

#[test]
fn comment_on_standard_type_name() {
    assert_snapshot!(check("
comment on type boolean is 'x';
comment on type smallint is 'x';
comment on type double precision is 'x';
comment on type character varying(3) is 'x';
comment on type int[] is 'x';
comment on type nosuch is 'x';
"), @"
    error: cannot find type `nosuch`
      ╭▸ 
    7 │ comment on type nosuch is 'x';
      ╰╴                ━━━━━━
    ");
}

#[test]
fn comment_on_missing_database() {
    assert_snapshot!(check("
comment on database nosuch is 'x';
"), @"no diagnostics");
}

#[test]
fn comment_on_prefix_operator_and_array_types() {
    assert_snapshot!(check("
comment on operator - (none, interval) is 'c';
comment on type _int4 is 'array';

create type e as enum ('x');
comment on type _e is 'array';

create table t (a int);
comment on type _t is 'x';

create domain d as int;
comment on type _d is 'x';

create type _f as enum ('y');
create type f as enum ('z');
comment on type __f is 'x';
"), @"no diagnostics");
}

#[test]
fn comment_on_column_target() {
    assert_snapshot!(check("
comment on column a is 'x';
"), @"
    error: column name must be qualified
      ╭▸ 
    2 │ comment on column a is 'x';
      │                   ━
      │
      ╰ help: include the table name, like `comment on column t.a is '...'`
    ");
}
