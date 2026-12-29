use insta::assert_snapshot;

use super::check;

#[test]
fn indeterminate_stored_collations() {
    assert_snapshot!(check(r#"
create table t (
  a text collate "C",
  b text collate "POSIX"
);

create index on t ((a || b));
create view v as
  select a || b as c from t;
create materialized view m as
  select a || b as c from t;
create table t2 as
  select a || b as c from t;
create table p (
  a text collate "C",
  b text collate "POSIX"
)
  partition by list ((a || b));

create view nested as
  select c from (select a || b as c from t) s;
create view renamed (d) as
  select a || b from t;
create table renamed_table (d) as
  select a || b from t;

select a || b from t;
create index on t (((a || b) collate "C"));
create view ok as
  select (a || b) collate "C" as c from t;
create table ok_table as
  select (a || b) collate "C" as c from t;
create table ok_partition (
  a text collate "C",
  b text collate "POSIX"
)
  partition by list (((a || b) collate "C"));
create view unknown as
  select missing || a as c from t;
"#), @"
    error: cannot determine a collation for index expressions
      ╭▸ 
    7 │ create index on t ((a || b));
      │                    ━━━━━━━━
      │
      ╰ help: use `collate` to choose a collation explicitly
    error: cannot determine a collation for column `c`
      ╭▸ 
    9 │   select a || b as c from t;
      │                    ━
      │
      ╰ help: use `collate` to choose a collation explicitly
    error: cannot determine a collation for column `c`
       ╭▸ 
    11 │   select a || b as c from t;
       │                    ━
       │
       ╰ help: use `collate` to choose a collation explicitly
    error: cannot determine a collation for column `c`
       ╭▸ 
    13 │   select a || b as c from t;
       │                    ━
       │
       ╰ help: use `collate` to choose a collation explicitly
    error: cannot determine a collation for partition key expressions
       ╭▸ 
    18 │   partition by list ((a || b));
       │                      ━━━━━━━━
       │
       ╰ help: use `collate` to choose a collation explicitly
    error: cannot determine a collation for column `c`
       ╭▸ 
    21 │   select c from (select a || b as c from t) s;
       │          ━
       │
       ╰ help: use `collate` to choose a collation explicitly
    error: cannot determine a collation for column `d`
       ╭▸ 
    22 │ create view renamed (d) as
       │                      ━
       │
       ╰ help: use `collate` to choose a collation explicitly
    error: cannot determine a collation for column `d`
       ╭▸ 
    24 │ create table renamed_table (d) as
       │                             ━
       │
       ╰ help: use `collate` to choose a collation explicitly
    error: cannot find column `missing`
       ╭▸ 
    39 │   select missing || a as c from t;
       ╰╴         ━━━━━━━
    ");
}

#[test]
fn collation_unknown() {
    assert_snapshot!(check(r#"
create table t(a text collate "C", b text collate missing);
create type c as (x text collate nope);
create type r as range (subtype = text, collation = "POSIX");
create index i on t (a collate pg_catalog."default");
insert into t values ('a') on conflict (a collate ucs_basic) do nothing;
select a collate "unicode", b collate foo.bar from t;
create collation x from typo;
alter collation y refresh version;
drop collation z;
drop collation if exists w;
"#), @r#"
    error: cannot find collation `missing`
      ╭▸ 
    2 │ create table t(a text collate "C", b text collate missing);
      ╰╴                                                  ━━━━━━━
    error: cannot find collation `nope`
      ╭▸ 
    3 │ create type c as (x text collate nope);
      ╰╴                                 ━━━━
    error: cannot find schema `foo`
      ╭▸ 
    7 │ select a collate "unicode", b collate foo.bar from t;
      ╰╴                                      ━━━
    error: cannot find collation `bar`
      ╭▸ 
    7 │ select a collate "unicode", b collate foo.bar from t;
      ╰╴                                          ━━━
    error: cannot find collation `typo`
      ╭▸ 
    8 │ create collation x from typo;
      ╰╴                        ━━━━
    error: cannot find collation `y`
      ╭▸ 
    9 │ alter collation y refresh version;
      ╰╴                ━
    error: cannot find collation `z`
       ╭▸ 
    10 │ drop collation z;
       ╰╴               ━
    "#);
}

#[test]
fn collation_created_and_dropped() {
    assert_snapshot!(check(r#"
create collation c (provider = icu, locale = 'und');
create collation if not exists c (provider = icu, locale = 'und');
create collation d from c;
select 'a' collate c, 'b' collate public.d;
drop collation c, d;
select 'a' collate c;
"#), @"
    error: cannot find collation `c`
      ╭▸ 
    7 │ select 'a' collate c;
      ╰╴                   ━
    ");
}

#[test]
fn collation_schema_search_path() {
    assert_snapshot!(check(r#"
create schema s;
create collation s.c (locale = 'C');
select 'a' collate c;
set search_path = s;
select 'a' collate c;
"#), @"
    error: cannot find collation `c`
      ╭▸ 
    4 │ select 'a' collate c;
      ╰╴                   ━
    ");
}

#[test]
fn collation_ignores_temp_schema() {
    assert_snapshot!(check(r#"
create collation pg_temp.c (locale = 'C');
select 'a' collate c;
select 'a' collate pg_temp.c;
"#), @"
    error: cannot find collation `c`
      ╭▸ 
    3 │ select 'a' collate c;
      ╰╴                   ━
    ");
}

#[test]
fn collation_dropped_in_rolled_back_transaction() {
    assert_snapshot!(check(r#"
create collation c (locale = 'C');
begin;
drop collation c;
rollback;
select 'a' collate c;
begin;
create collation d (locale = 'C');
rollback;
select 'a' collate d;
"#), @"
    error: cannot find collation `d`
       ╭▸ 
    10 │ select 'a' collate d;
       ╰╴                   ━
    ");
}

#[test]
fn duplicate_collation() {
    assert_snapshot!(check(r#"
create collation c from "C";
create collation c from "C";
create collation if not exists c from "C";
"#), @r#"
    error: collation `c` already exists
      ╭▸ 
    3 │ create collation c from "C";
      ╰╴                 ━
    "#);
}

#[test]
fn alter_collation_rename_and_set_schema() {
    assert_snapshot!(check("
create schema s;
create collation c (locale = 'C');
create collation d (locale = 'C');
create collation s.e (locale = 'C');
alter collation c rename to c2;
create table t (a text collate c);
create table u (a text collate c2);
alter collation c2 rename to d;
alter collation c2 set schema s;
create table v (a text collate c2);
create table w (a text collate s.c2);
alter collation d rename to e;
alter collation e set schema s;
alter collation nope rename to x;
alter collation s.c2 set schema nope;
begin;
alter collation s.c2 rename to c3;
rollback;
drop collation s.c3;
drop collation s.c2;
"), @"
    error: cannot find collation `c`
      ╭▸ 
    7 │ create table t (a text collate c);
      ╰╴                               ━
    error: collation `d` already exists
      ╭▸ 
    9 │ alter collation c2 rename to d;
      ╰╴                             ━
    error: cannot find collation `c2`
       ╭▸ 
    11 │ create table v (a text collate c2);
       ╰╴                               ━━
    error: collation `e` already exists in schema `s`
       ╭▸ 
    14 │ alter collation e set schema s;
       ╰╴                             ━
    error: cannot find collation `nope`
       ╭▸ 
    15 │ alter collation nope rename to x;
       ╰╴                ━━━━
    error: cannot find schema `nope`
       ╭▸ 
    16 │ alter collation s.c2 set schema nope;
       ╰╴                                ━━━━
    error: cannot find collation `c3`
       ╭▸ 
    20 │ drop collation s.c3;
       ╰╴                 ━━
    error: cannot drop collation `c2` because other objects depend on it
       ╭▸ 
    21 │ drop collation s.c2;
       │                ━━━━
       ╰╴
    help: use `cascade` to drop the dependent objects too
       ╭╴
    21 │ drop collation s.c2 cascade;
       ╰╴                    +++++++
    ");
}

#[test]
fn icu_collations() {
    assert_snapshot!(check(r#"
create table t (
  a text collate "en-x-icu",
  b text collate pg_catalog."de-DE-x-icu"
);
create collation c from "sv-x-icu";
select a collate "en-x-icu" < b collate "en-x-icu" from t;
select a collate "en-icu", a collate public."en-x-icu" from t;
"#), @r#"
    error: cannot find collation `en-icu`
      ╭▸ 
    8 │ select a collate "en-icu", a collate public."en-x-icu" from t;
      ╰╴                 ━━━━━━━━
    error: cannot find collation `en-x-icu`
      ╭▸ 
    8 │ select a collate "en-icu", a collate public."en-x-icu" from t;
      ╰╴                                            ━━━━━━━━━━
    "#);
}

#[test]
fn drop_collation_repeated() {
    assert_snapshot!(check("
create collation c (locale = 'C');
drop collation c, c;
"), @"no diagnostics");
}

#[test]
fn drop_collation_cascade_dependents() {
    assert_snapshot!(check("
create collation c (provider = icu, locale = 'und');
create table t (a text collate c, b int);
create table u (a text, b int);
create index i on u ((a collate c));
create view v as select 'x' collate c as x;
create domain d as text collate c;

drop collation c cascade;

alter table t add column a int;
create index i on u (b);
create view v as select 1;
create domain d as int;

create schema s;
create collation s.c (provider = icu, locale = 'und');
create table w (a text collate s.c, b int);
drop schema s cascade;
alter table w add column a int;
"), @"no diagnostics");
}

#[test]
fn collate_expr_not_collatable() {
    assert_snapshot!(check(r#"
create domain dt as text;
create table t (a int);

select 1 collate "C";

select (1 + 1) collate "C";

select array[1] collate "C";

select row(1) collate "C";

select now() collate "C";

select a from t group by a collate "C";

select 'a' collate "C";

select array['a'] collate "C";

select null collate "C";

select 'a'::dt collate "C";

select 1::text collate "C" collate "POSIX";

create function f(anyelement) returns anyelement
  language sql
  as 'select $1 collate "C"';
"#), @r#"
    error: type `int4` does not support collations
      ╭▸ 
    5 │ select 1 collate "C";
      ╰╴         ━━━━━━━━━━━
    error: type `int4` does not support collations
      ╭▸ 
    7 │ select (1 + 1) collate "C";
      ╰╴               ━━━━━━━━━━━
    error: type `int4[]` does not support collations
      ╭▸ 
    9 │ select array[1] collate "C";
      ╰╴                ━━━━━━━━━━━
    error: type `record` does not support collations
       ╭▸ 
    11 │ select row(1) collate "C";
       ╰╴              ━━━━━━━━━━━
    error: type `timestamptz` does not support collations
       ╭▸ 
    13 │ select now() collate "C";
       ╰╴             ━━━━━━━━━━━
    error: type `int4` does not support collations
       ╭▸ 
    15 │ select a from t group by a collate "C";
       ╰╴                           ━━━━━━━━━━━
    "#);
}

#[test]
fn collation_for_not_collatable() {
    assert_snapshot!(check("
select collation for (1);
select collation for (array[1]);

select collation for ('x');
select collation for (array['a'::text]);
"), @"
    error: type `int4` does not support collations
      ╭▸ 
    2 │ select collation for (1);
      ╰╴                      ━
    error: type `int4[]` does not support collations
      ╭▸ 
    3 │ select collation for (array[1]);
      ╰╴                      ━━━━━━━━
    ");
}

#[test]
fn collate_on_non_collatable_column_type() {
    assert_snapshot!(check(r#"
create table t (b int, c int collate "C");

alter table t alter column b type int8 collate "C";

alter table t add column d int collate "C";

create type comp as (x int collate "C");

alter type comp add attribute y int collate "C";

alter type comp alter attribute x type int8 collate "C";

create domain d as int collate "C";

create table ok (s text collate "C");
"#), @r#"
    error: type `int4` does not support collations
      ╭▸ 
    2 │ create table t (b int, c int collate "C");
      ╰╴                             ━━━━━━━━━━━
    error: type `int8` does not support collations
      ╭▸ 
    4 │ alter table t alter column b type int8 collate "C";
      ╰╴                                       ━━━━━━━━━━━
    error: type `int4` does not support collations
      ╭▸ 
    6 │ alter table t add column d int collate "C";
      ╰╴                               ━━━━━━━━━━━
    error: type `int4` does not support collations
      ╭▸ 
    8 │ create type comp as (x int collate "C");
      ╰╴                           ━━━━━━━━━━━
    error: type `int4` does not support collations
       ╭▸ 
    10 │ alter type comp add attribute y int collate "C";
       ╰╴                                    ━━━━━━━━━━━
    error: type `int8` does not support collations
       ╭▸ 
    12 │ alter type comp alter attribute x type int8 collate "C";
       ╰╴                                            ━━━━━━━━━━━
    error: type `int4` does not support collations
       ╭▸ 
    14 │ create domain d as int collate "C";
       ╰╴                       ━━━━━━━━━━━
    "#);
}

#[test]
fn builtin_collation_locale() {
    assert_snapshot!(check("
create collation c (
  provider = builtin,
  locale = 'en_US'
);
create collation d (
  provider = builtin,
  locale = 'c'
);
create collation e (
  provider = builtin
);

create collation f (
  provider = builtin,
  locale = 'C.UTF-8'
);
create collation g (
  provider = builtin,
  locale = 'PG_UNICODE_FAST'
);
create collation h (
  provider = icu,
  locale = 'en_US'
);
"), @"
    error: invalid locale `en_US` for the `builtin` provider
      ╭▸ 
    4 │   locale = 'en_US'
      │            ━━━━━━━
      │
      ╰ help: use `C`, `C.UTF-8`, or `PG_UNICODE_FAST`
    error: invalid locale `c` for the `builtin` provider
      ╭▸ 
    8 │   locale = 'c'
      │            ━━━
      │
      ╰ help: use `C`, `C.UTF-8`, or `PG_UNICODE_FAST`
    error: collations using the `builtin` provider require a `locale`
       ╭▸ 
    11 │   provider = builtin
       ╰╴             ━━━━━━━
    ");
}

#[test]
fn explicit_collation_conflict() {
    assert_snapshot!(check(r#"
select 'a' collate "C" < 'b' collate "POSIX";
select 'a' collate "C" || 'b' collate "POSIX";
select ('a' collate "C" || 'x') = 'b' collate "POSIX";

select 'a' collate "C" < 'b' collate pg_catalog."C";
select 'a' collate "C" < 'b';
"#), @r#"
    error: collation mismatch between explicit collations `C` and `POSIX`
      ╭▸ 
    2 │ select 'a' collate "C" < 'b' collate "POSIX";
      ╰╴                         ━━━━━━━━━━━━━━━━━━━
    error: collation mismatch between explicit collations `C` and `POSIX`
      ╭▸ 
    3 │ select 'a' collate "C" || 'b' collate "POSIX";
      ╰╴                          ━━━━━━━━━━━━━━━━━━━
    error: collation mismatch between explicit collations `C` and `POSIX`
      ╭▸ 
    4 │ select ('a' collate "C" || 'x') = 'b' collate "POSIX";
      ╰╴                                  ━━━━━━━━━━━━━━━━━━━
    "#);
}

#[test]
fn implicit_collation_conflict_in_keys() {
    assert_snapshot!(check(r#"
create table t (x text collate "C", y text collate "POSIX");

select x from t order by x || y;
select x || y as z from t order by z;
select x from t order by coalesce(x, y);
select x || y from t group by x || y;
select distinct x || y from t;
select row_number() over (partition by x || y) from t;
select array_agg(x order by x || y) from t;
select count(distinct x || y) from t;
select x from t union select y from t;
select x from t intersect select y from t;

select x || y from t;
select x from t order by x || y collate "C";
select x from t union all select y from t;
"#), @"
    error: collation mismatch between implicit collations `C` and `POSIX`
      ╭▸ 
    4 │ select x from t order by x || y;
      │                          ━━━━━━
      │
      ╰ help: use `collate` to choose a collation explicitly
    error: collation mismatch between implicit collations `C` and `POSIX`
      ╭▸ 
    6 │ select x from t order by coalesce(x, y);
      │                          ━━━━━━━━━━━━━━
      │
      ╰ help: use `collate` to choose a collation explicitly
    error: collation mismatch between implicit collations `C` and `POSIX`
      ╭▸ 
    7 │ select x || y from t group by x || y;
      │                               ━━━━━━
      │
      ╰ help: use `collate` to choose a collation explicitly
    error: collation mismatch between implicit collations `C` and `POSIX`
      ╭▸ 
    8 │ select distinct x || y from t;
      │                 ━━━━━━
      │
      ╰ help: use `collate` to choose a collation explicitly
    error: collation mismatch between implicit collations `C` and `POSIX`
      ╭▸ 
    9 │ select row_number() over (partition by x || y) from t;
      │                                        ━━━━━━
      │
      ╰ help: use `collate` to choose a collation explicitly
    error: collation mismatch between implicit collations `C` and `POSIX`
       ╭▸ 
    10 │ select array_agg(x order by x || y) from t;
       │                             ━━━━━━
       │
       ╰ help: use `collate` to choose a collation explicitly
    error: collation mismatch between implicit collations `C` and `POSIX`
       ╭▸ 
    11 │ select count(distinct x || y) from t;
       │                       ━━━━━━
       │
       ╰ help: use `collate` to choose a collation explicitly
    error: collation mismatch between implicit collations `C` and `POSIX`
       ╭▸ 
    12 │ select x from t union select y from t;
       │                 ━━━━━
       │
       ╰ help: use `collate` to choose a collation explicitly
    error: collation mismatch between implicit collations `C` and `POSIX`
       ╭▸ 
    13 │ select x from t intersect select y from t;
       │                 ━━━━━━━━━
       │
       ╰ help: use `collate` to choose a collation explicitly
    ");
}
