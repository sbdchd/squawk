use insta::assert_snapshot;

use super::check;

#[test]
fn extension_membership() {
    assert_snapshot!(check("
create extension hstore;
alter extension hstore add function akeys(hstore);
create function some_user_fn() returns int
  language sql
  as $$ select 1 $$;
alter extension hstore drop function some_user_fn();
alter extension hstore add function some_user_fn();
alter extension hstore drop function some_user_fn();
"), @"
    error: `function akeys(hstore)` is already a member of extension `hstore`
      ╭▸ 
    3 │ alter extension hstore add function akeys(hstore);
      ╰╴                           ━━━━━━━━━━━━━━━━━━━━━━
    error: `function some_user_fn()` is not a member of extension `hstore`
      ╭▸ 
    7 │ alter extension hstore drop function some_user_fn();
      ╰╴                            ━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn pgvector_dimensions() {
    assert_snapshot!(check("
create extension vector;

create table t (e vector(3));
insert into t values ('[1,2]');
insert into t values ('[1,x,3]');
update t set e = '[1,2,3,4]';
select '[1,2]'::vector(3);
select '[1,2]'::vector <-> '[1,2,3]'::vector;

create table t0 (e vector(0));

create table tbig (e vector(20000));

create table u (e vector(3000));
create index on u using hnsw (e vector_l2_ops);

create table nodim (e vector);
create index on nodim using hnsw (e vector_l2_ops);
"), @"
    error: expected 3 dimensions, found 2
      ╭▸ 
    5 │ insert into t values ('[1,2]');
      ╰╴                      ━━━━━━━
    error: invalid input value `[1,x,3]` for type `vector`
      ╭▸ 
    6 │ insert into t values ('[1,x,3]');
      ╰╴                      ━━━━━━━━━
    error: expected 3 dimensions, found 4
      ╭▸ 
    7 │ update t set e = '[1,2,3,4]';
      ╰╴                 ━━━━━━━━━━━
    error: expected 3 dimensions, found 2
      ╭▸ 
    8 │ select '[1,2]'::vector(3);
      ╰╴       ━━━━━━━
    error: vectors have different dimensions: 2 and 3
      ╭▸ 
    9 │ select '[1,2]'::vector <-> '[1,2,3]'::vector;
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: dimensions for type `vector` must be between 1 and 16000
       ╭▸ 
    11 │ create table t0 (e vector(0));
       ╰╴                          ━
    error: dimensions for type `vector` must be between 1 and 16000
       ╭▸ 
    13 │ create table tbig (e vector(20000));
       ╰╴                            ━━━━━
    error: `hnsw` index column has 3000 dimensions, but at most 2000 are supported
       ╭▸ 
    16 │ create index on u using hnsw (e vector_l2_ops);
       ╰╴                              ━
    error: `hnsw` index column must have a fixed number of dimensions
       ╭▸ 
    19 │ create index on nodim using hnsw (e vector_l2_ops);
       │                                   ━
       │
       ╰ help: declare the column as `vector(n)`
    ");
}

#[test]
fn extension_missing() {
    assert_snapshot!(check("
create extension e1 schema nope;
alter extension e2 update;
alter extension if_missing set schema public;
drop extension e3;
drop extension if exists e4;
"), @"
    error: cannot find schema `nope`
      ╭▸ 
    2 │ create extension e1 schema nope;
      ╰╴                           ━━━━
    error: cannot find extension `e2`
      ╭▸ 
    3 │ alter extension e2 update;
      ╰╴                ━━
    error: cannot find extension `if_missing`
      ╭▸ 
    4 │ alter extension if_missing set schema public;
      ╰╴                ━━━━━━━━━━
    error: cannot find extension `e3`
      ╭▸ 
    5 │ drop extension e3;
      ╰╴               ━━
    ");
}

#[test]
fn extension_created_and_dropped() {
    assert_snapshot!(check(r#"
create extension if not exists hstore with schema public version '1.8' cascade;
create extension if not exists hstore;
create extension "uuid-ossp";
alter extension hstore update to '1.8';
alter extension hstore set schema public;
drop extension hstore, "uuid-ossp" cascade;
drop extension hstore;
"#), @"
    error: cannot find extension `hstore`
      ╭▸ 
    8 │ drop extension hstore;
      ╰╴               ━━━━━━
    ");
}

#[test]
fn extension_rollback() {
    assert_snapshot!(check("
create extension a;
begin;
create extension b;
drop extension a;
rollback;
alter extension a update;
alter extension b update;
"), @"
    error: cannot find extension `b`
      ╭▸ 
    8 │ alter extension b update;
      ╰╴                ━
    ");
}

#[test]
fn alter_extension_drop_member_rollback() {
    assert_snapshot!(check("
create extension e;
create table t (a int);
alter extension e add table t;
begin;
alter extension e drop table t;
rollback;
drop extension e;
select * from t;
"), @"
    error: cannot find relation `t`
      ╭▸ 
    9 │ select * from t;
      ╰╴              ━
    ");
}

#[test]
fn duplicate_extension() {
    assert_snapshot!(check("
create extension e;
create extension if not exists e;
create extension e;
"), @"
    error: extension `e` already exists
      ╭▸ 
    4 │ create extension e;
      ╰╴                 ━
    ");
}

#[test]
fn index_depends_on_extension() {
    assert_snapshot!(check("
create extension e;
create table t (a int);
create index i on t (a);
alter index i depends on extension e;
alter index i no depends on extension e;
alter index i depends on extension nope;
"), @"
    error: cannot find extension `nope`
      ╭▸ 
    7 │ alter index i depends on extension nope;
      ╰╴                                   ━━━━
    ");
}

#[test]
fn alter_extension_add_drop() {
    assert_snapshot!(check("
create extension citext;
create table t (a int);
create function f(int) returns int language sql as 'select 1';
alter extension citext add table t;
alter extension citext add table nope;
alter extension citext drop function f(int);
alter extension citext drop function f(text);
alter extension citext add schema nope;
alter extension citext add operator + (int, int);
alter extension citext add cast (int as text);
alter extension nope add table t;
"), @"
    error: cannot find relation `nope`
      ╭▸ 
    6 │ alter extension citext add table nope;
      ╰╴                                 ━━━━
    error: `function f(int)` is not a member of extension `citext`
      ╭▸ 
    7 │ alter extension citext drop function f(int);
      ╰╴                            ━━━━━━━━━━━━━━━
    error: cannot find function `f(text)`
      ╭▸ 
    8 │ alter extension citext drop function f(text);
      ╰╴                                     ━
    error: cannot find schema `nope`
      ╭▸ 
    9 │ alter extension citext add schema nope;
      ╰╴                                  ━━━━
    error: cannot find cast from type `int4` to type `text`
       ╭▸ 
    11 │ alter extension citext add cast (int as text);
       ╰╴                                ━━━━━━━━━━━━━
    error: cannot find extension `nope`
       ╭▸ 
    12 │ alter extension nope add table t;
       ╰╴                ━━━━
    ");
}

#[test]
fn extension_objects_resolve() {
    assert_snapshot!(check("
create extension hstore;
create extension citext;
create table t (a hstore, b citext);
select akeys(a), a -> 'k', b = 'x' from t;
"), @"no diagnostics");
}

#[test]
fn extension_objects_in_schema() {
    assert_snapshot!(check("
create schema s;
create extension hstore schema s;
select s.akeys(null::s.hstore);
select akeys(null::hstore);
set search_path = s;
select akeys(null::hstore);
"), @"
    error: cannot find function `akeys`
      ╭▸ 
    5 │ select akeys(null::hstore);
      ╰╴       ━━━━━
    error: cannot find type `hstore`
      ╭▸ 
    5 │ select akeys(null::hstore);
      ╰╴                   ━━━━━━
    ");
}

#[test]
fn extension_objects_unknown_before_create() {
    assert_snapshot!(check("
select akeys(null::hstore);
create extension hstore;
"), @"
    error: cannot find function `akeys`
      ╭▸ 
    2 │ select akeys(null::hstore);
      ╰╴       ━━━━━
    error: cannot find type `hstore`
      ╭▸ 
    2 │ select akeys(null::hstore);
      ╰╴                   ━━━━━━
    ");
}

#[test]
fn drop_extension_drops_members() {
    assert_snapshot!(check("
create extension hstore;
drop extension hstore;
select akeys(null::hstore);
"), @"
    error: cannot find function `akeys`
      ╭▸ 
    4 │ select akeys(null::hstore);
      ╰╴       ━━━━━
    error: cannot find type `hstore`
      ╭▸ 
    4 │ select akeys(null::hstore);
      ╰╴                   ━━━━━━
    ");
}

#[test]
fn alter_extension_set_schema_moves_members() {
    assert_snapshot!(check("
create schema s;
create extension hstore;
alter extension hstore set schema s;
select s.akeys(null::s.hstore);
select akeys(null::hstore);
"), @"
    error: cannot find function `akeys`
      ╭▸ 
    6 │ select akeys(null::hstore);
      ╰╴       ━━━━━
    error: cannot find type `hstore`
      ╭▸ 
    6 │ select akeys(null::hstore);
      ╰╴                   ━━━━━━
    ");
}

#[test]
fn alter_extension_set_schema_rollback() {
    assert_snapshot!(check("
create schema s;
create extension hstore;
begin;
alter extension hstore set schema s;
rollback;
select akeys(null::hstore);
select s.akeys(null::s.hstore);
"), @"
    error: cannot find function `akeys`
      ╭▸ 
    8 │ select s.akeys(null::s.hstore);
      ╰╴         ━━━━━
    error: cannot find type `hstore`
      ╭▸ 
    8 │ select s.akeys(null::s.hstore);
      ╰╴                       ━━━━━━
    ");
}

#[test]
fn create_extension_rollback_drops_members() {
    assert_snapshot!(check("
begin;
create extension hstore;
rollback;
select akeys(null::hstore);
"), @"
    error: cannot find function `akeys`
      ╭▸ 
    5 │ select akeys(null::hstore);
      ╰╴       ━━━━━
    error: cannot find type `hstore`
      ╭▸ 
    5 │ select akeys(null::hstore);
      ╰╴                   ━━━━━━
    ");
}

#[test]
fn create_extension_if_not_exists_lowers_once() {
    assert_snapshot!(check("
create extension hstore;
create extension if not exists hstore;
create extension hstore;
select akeys(null::hstore);
"), @"
    error: extension `hstore` already exists
      ╭▸ 
    4 │ create extension hstore;
      ╰╴                 ━━━━━━
    ");
}

#[test]
fn default_plpgsql_extension() {
    assert_snapshot!(check("
create table t (a int);
comment on extension plpgsql is 'PL/pgSQL procedural language';
alter extension plpgsql update;
alter extension plpgsql add table t;

create function g() returns int
  language plpgsql
  as $$begin return 1; end$$;
drop extension plpgsql cascade;
create function g() returns int language sql return 1;
"), @"no diagnostics");
}

#[test]
fn if_not_exists_skips_existing_object() {
    assert_snapshot!(check("
create extension if not exists plpgsql schema nope;
create extension if not exists plpgsql with schema nope cascade;
create extension plpgsql schema nope2;

create table t (a int);
alter table t add column if not exists a nope3;
alter table t add column if not exists b nope4;
"), @"
    error: extension `plpgsql` already exists
      ╭▸ 
    4 │ create extension plpgsql schema nope2;
      ╰╴                 ━━━━━━━
    error: cannot find schema `nope2`
      ╭▸ 
    4 │ create extension plpgsql schema nope2;
      ╰╴                                ━━━━━
    error: cannot find type `nope4`
      ╭▸ 
    8 │ alter table t add column if not exists b nope4;
      ╰╴                                         ━━━━━
    ");
}

#[test]
fn uuid_ossp_functions() {
    assert_snapshot!(check(r#"
create extension "uuid-ossp";

create table t (id uuid primary key default uuid_generate_v4());
"#), @"no diagnostics");
}

#[test]
fn tablefunc_record_function_in_select_list() {
    assert_snapshot!(check("
create extension tablefunc;

select crosstab('select 1::text, 2::text, 3::text');

select *
from crosstab('select 1::text, 2::text, 3::text') as t (a text, b text);

select max(row(1)), record_larger(row(1), row(2));
"), @"
    error: cannot infer row type for result of `crosstab`
      ╭▸ 
    4 │ select crosstab('select 1::text, 2::text, 3::text');
      │        ━━━━━━━━
      │
      ╰ help: call it in `from` with a column definition list, like `as t(a int)`
    ");
}

#[test]
fn drop_extension_member() {
    assert_snapshot!(check("
create extension hstore;
drop function akeys(hstore);
drop function akeys(hstore) cascade;

drop extension hstore;
"), @"
    error: cannot drop function `akeys` because extension `hstore` requires it
      ╭▸ 
    3 │ drop function akeys(hstore);
      │               ━━━━━
      │
      ╰ help: drop the extension instead
    error: cannot drop function `akeys` because extension `hstore` requires it
      ╭▸ 
    4 │ drop function akeys(hstore) cascade;
      │               ━━━━━
      │
      ╰ help: drop the extension instead
    ");
}

#[test]
fn drop_extension_dependents() {
    assert_snapshot!(check("
create extension hstore;
create table t (h hstore);
drop extension hstore;

drop extension hstore cascade;
create extension hstore;
drop extension hstore;
"), @"
    error: cannot drop extension `hstore` because other objects depend on it
      ╭▸ 
    4 │ drop extension hstore;
      │                ━━━━━━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    4 │ drop extension hstore cascade;
      ╰╴                      +++++++
    ");
}

#[test]
fn drop_extension_without_dependents() {
    assert_snapshot!(check("
create extension hstore;
drop extension hstore;
create extension hstore;
create view v as
  select akeys('a=>1'::hstore);
drop extension hstore;
"), @"
    error: cannot drop extension `hstore` because other objects depend on it
      ╭▸ 
    7 │ drop extension hstore;
      │                ━━━━━━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    7 │ drop extension hstore cascade;
      ╰╴                      +++++++
    ");
}

#[test]
fn extension_missing_requirement() {
    assert_snapshot!(check("
create extension earthdistance;
create extension postgis_topology;

create extension earthdistance cascade;
select cube(1);
create extension hstore;
create extension cube;
"), @"
    error: extension `earthdistance` requires extension `cube`, which is not installed
      ╭▸ 
    2 │ create extension earthdistance;
      │                  ━━━━━━━━━━━━━
      │
      ╰ help: install it first, or add `cascade` to install it too
    error: extension `postgis_topology` requires extension `postgis`, which is not installed
      ╭▸ 
    3 │ create extension postgis_topology;
      │                  ━━━━━━━━━━━━━━━━
      │
      ╰ help: install it first, or add `cascade` to install it too
    error: extension `cube` already exists
      ╭▸ 
    8 │ create extension cube;
      ╰╴                 ━━━━
    ");
}

#[test]
fn unbundled_extension_objects() {
    assert_snapshot!(check("
create extension unaccent;
select unaccent('héllo');

create extension fuzzystrmatch;
select levenshtein('a', 'b');

create extension dict_int;
alter text search dictionary intdict (maxlen = 2);

create extension earthdistance cascade;
select earth_distance(ll_to_earth(0, 0), ll_to_earth(1, 1));
"), @"no diagnostics");
}

#[test]
fn unbundled_extension_dropped() {
    assert_snapshot!(check("
create extension unaccent;
drop extension unaccent;
select unaccent('héllo');

begin;
create extension fuzzystrmatch;
rollback;
select levenshtein('a', 'b');
"), @"
    error: cannot find function `unaccent(unknown)`
      ╭▸ 
    4 │ select unaccent('héllo');
      ╰╴       ━━━━━━━━
    error: cannot find function `levenshtein(unknown, unknown)`
      ╭▸ 
    9 │ select levenshtein('a', 'b');
      ╰╴       ━━━━━━━━━━━
    ");
}
