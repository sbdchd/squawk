use insta::assert_snapshot;

use super::hover;

#[track_caller]
fn hover_title(sql: &str) -> String {
    hover(sql)
        .split('\n')
        .next()
        .unwrap_or_default()
        .to_string()
}

#[test]
fn sema_type_nullif_promotes() {
    assert_snapshot!(hover_title("select nullif('01:00'::time, '1 day'::interval) x$0;"), @"hover: column x interval");
    assert_snapshot!(hover_title("select nullif(1::int8, 'pg_class'::regclass) x$0;"), @"hover: column x oid");
    assert_snapshot!(hover_title("select nullif('x'::char(3), 'a'::name) x$0;"), @"hover: column x text");
    assert_snapshot!(hover_title("select nullif(array[1], array[2]) x$0;"), @"hover: column x int4[]");
    assert_snapshot!(hover_title("
create domain d as int;
select nullif(1::d, 1::d) x$0;
"), @"hover: column x int4");
}

#[test]
fn sema_type_domain_common_type_with_unknown() {
    assert_snapshot!(hover_title("
create domain d as int;
select coalesce(1::d, null) x$0;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create domain d as int;
select greatest(1::d, null) x$0;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create domain d as int;
select array[1::d, null] x$0;
"), @"hover: column x int4[]");
    assert_snapshot!(hover_title("
create domain d as int;
select case when true then 1::d else null end x$0;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create domain d as int;
select case when true then 1::d end x$0;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create domain d as int;
select (select 1::d union all select null) x$0;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create domain d as int;
select (values (1::d), (null)) x$0;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create domain d as text;
select coalesce('x'::d, 'y') x$0;
"), @"hover: column x text");
    assert_snapshot!(hover_title("
create domain d as int;
select coalesce(1::d, 2::d) x$0;
"), @"hover: column x d");
}

#[test]
fn sema_type_json_constructor_jsonb() {
    assert_snapshot!(hover_title("select json_object('foo': '{}'::jsonb) x$0;"), @"hover: column x jsonb");
    assert_snapshot!(hover_title("select json_array('{}'::jsonb format json) x$0;"), @"hover: column x jsonb");
    assert_snapshot!(hover_title("select json_array(select '{}'::jsonb) x$0;"), @"hover: column x jsonb");
    assert_snapshot!(hover_title("select json_arrayagg(v) x$0 from (select '{}'::jsonb v) t;"), @"hover: column x jsonb");
    assert_snapshot!(hover_title("select json_objectagg('k': v) x$0 from (select '{}'::jsonb v) t;"), @"hover: column x jsonb");
    assert_snapshot!(hover_title("select json_object('foo': 1) x$0;"), @"hover: column x json");
    assert_snapshot!(hover_title("select json_object('foo': '{}'::jsonb returning json) x$0;"), @"hover: column x json");
}

#[test]
fn sema_type_polymorphic_default_arguments() {
    assert_snapshot!(hover_title("
create function f(a anyelement default 1) returns anyelement
  as 'select a'
  language sql;
select f() x$0;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create function f(a anyarray default array[1]) returns anyarray
  as 'select a'
  language sql;
select f() x$0;
"), @"hover: column x int4[]");
    assert_snapshot!(hover_title("
create function f(a anyrange default int4range(1, 3)) returns anyrange
  as 'select a'
  language sql;
select f() x$0;
"), @"hover: column x int4range");
    assert_snapshot!(hover_title("
create function f(variadic a anyarray default array[1]) returns anyarray
  as 'select a'
  language sql;
select f() x$0;
"), @"hover: column x int4[]");
    assert_snapshot!(hover_title("
create function f(
  a anycompatible default 1,
  b anycompatible default 1.5
) returns anycompatible
  as 'select a'
  language sql;
select f() x$0;
"), @"hover: column x numeric");
    assert_snapshot!(hover_title("
create function f(
  a anycompatible default 1,
  b anycompatible default 1.5
) returns anycompatible
  as 'select a'
  language sql;
select f(2) x$0;
"), @"hover: column x numeric");
}

#[test]
fn sema_type_polymorphic_out_params() {
    assert_snapshot!(hover_title("
create function duplic(in i anyelement, out j anyelement, out k anyarray)
  as 'select $1, array[$1]'
  language sql;
select j$0 from duplic(42);
"), @"hover: column public.duplic.j int4");
    assert_snapshot!(hover_title("
create function duplic(in i anyelement, out j anyelement, out k anyarray)
  as 'select $1, array[$1]'
  language sql;
select k$0 from duplic(42);
"), @"hover: column public.duplic.k int4[]");
    assert_snapshot!(hover_title("
create function dr(inout r anyrange)
  as 'select $1'
  language sql;
select r$0 from dr(int4range(1, 2));
"), @"hover: column public.dr.r int4range");
}

#[test]
fn sema_type_polymorphic_field_selection() {
    assert_snapshot!(hover_title("
create function g(x anyelement) returns table(a anyelement, b anyelement)
  as $$ select $1, $1 $$
  language sql;
create view v as select (g(1)).a;
select a$0 from v;
"), @"hover: column public.v.a int4");
    assert_snapshot!(hover_title("
create function g(x anyelement) returns table(a anyelement, b anyelement)
  as $$ select $1, $1 $$
  language sql;
create view v as select (g(1)).*;
select a$0 from v;
"), @"hover: column public.v.a int4");
    assert_snapshot!(hover_title("
create function g(x anyelement) returns table(a anyelement, b anyelement)
  as $$ select $1, $1 $$
  language sql;
select (r).a x$0 from (select g(1) r) s;
"), @"hover: column x int4");
}

#[test]
fn sema_type_polymorphic_table_output_only_types() {
    assert_snapshot!(hover_title("
create function f(x anyelement) returns table (a anyelement, b anyarray)
  language sql
  as $$ select $1, array[$1] $$;

select (f(1)).b x$0;
"), @"hover: column x int4[]");
    assert_snapshot!(hover_title("
create function f(x anyelement) returns table (a anyelement, b anyarray)
  language sql
  as $$ select $1, array[$1] $$;

select b x$0 from f(1);
"), @"hover: column x int4[]");
    assert_snapshot!(hover_title("
create function f(x anyelement) returns table (a anyelement, b anyarray)
  language sql
  as $$ select $1, array[$1] $$;

select b x$0 from (select (f(1)).*) s;
"), @"hover: column x int4[]");
    assert_snapshot!(hover_title("
create function f(x anyelement) returns table (a anyelement, b anyarray)
  language sql
  as $$ select $1, array[$1] $$;

select (r).b x$0 from (select f(1) r) s;
"), @"hover: column x int4[]");
    assert_snapshot!(hover_title("
create function f(x anyarray) returns table (a anyelement, b anyarray)
  language sql
  as $$ select $1[1], $1 $$;

select (f(array[1])).a x$0;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create function f(
  x anycompatible,
  y anycompatible
) returns table (a anycompatible, b anycompatiblearray)
  language sql
  as $$ select $1, array[$1, $2] $$;

select (f(1, 1.5)).b x$0;
"), @"hover: column x numeric[]");
    assert_snapshot!(hover_title("
create function f(
  x anycompatiblearray
) returns table (a anycompatiblenonarray, b anycompatiblearray)
  language sql
  as $$ select $1[1], $1 $$;

select (f(array[1])).a x$0;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create function f(x anyrange) returns table (a anyelement, b anyrange)
  language sql
  as $$ select lower($1), $1 $$;

select (f(int4range(1, 3))).a x$0;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create function f(x anymultirange) returns table (a anyrange, b anymultirange)
  language sql
  as $$ select range_merge($1), $1 $$;

select (f(int4multirange(int4range(1, 3)))).a x$0;
"), @"hover: column x int4range");
    assert_snapshot!(hover_title("
create function f(
  x anycompatiblerange
) returns table (a anycompatiblemultirange, b anycompatiblerange)
  language sql
  as $$ select multirange($1), $1 $$;

select (f(int4range(1, 3))).a x$0;
"), @"hover: column x int4multirange");
}

#[test]
fn sema_type_single_output_composite() {
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);
create function f(x anyelement, out y anyelement)
  language sql
  as $$ select $1 $$;

select (f(null::pair)).a x$0;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);
create function f(x anyelement, out y anyelement)
  language sql
  as $$ select $1 $$;

select a x$0 from f(null::pair);
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);
create function f(x anyelement, out y anyelement)
  language sql
  as $$ select $1 $$;

select a x$0 from (select (f(null::pair)).*) s;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);
create function f(x anyelement, out y anyelement)
  language sql
  as $$ select $1 $$;

select (select r from f(null::pair) r) x$0;
"), @"hover: column x pair");
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);
create function f(out y pair)
  language sql
  as $$ select null::pair $$;

select (f()).a x$0;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);
create function f(out y pair)
  language sql
  as $$ select null::pair $$;

select a x$0 from f();
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);
create function f(inout y anyelement)
  language sql
  as $$ select $1 $$;

select (f(null::pair)).a x$0;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);
create function f(x anyelement) returns table (y anyelement)
  language sql
  as $$ select $1 $$;

select a x$0 from f(null::pair);
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);
create domain dp as pair;
create function f(x anyelement, out y anyelement)
  language sql
  as $$ select $1 $$;

select (f(null::dp)).a x$0;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);
create domain dp as pair;
create function f(x anyelement, out y anyelement)
  language sql
  as $$ select $1 $$;

select (select r from f(null::dp) r) x$0;
"), @"hover: column x dp");
}

#[test]
fn sema_type_single_output_scalar() {
    assert_snapshot!(hover_title("
create function f(x anyelement, out y anyelement)
  language sql
  as $$ select $1 $$;

select y$0 from f(1) r;
"), @"hover: column public.f.y int4");
    assert_snapshot!(hover_title("
create function f(x anyelement, out y anyelement)
  language sql
  as $$ select $1 $$;

select (select r from f(1) r) x$0;
"), @"hover: column x int4");
}

#[test]
fn sema_type_functional_record_projection() {
    assert_snapshot!(hover_title("
create function g(x anyelement) returns table (a anyelement, b anyelement)
  language sql
  as $$ select $1, $1 $$;

select a(g(1)) x$0;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create function g(x anyelement) returns table (a anyelement, b anyelement)
  language sql
  as $$ select $1, $1 $$;

select a((g(1))) x$0;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create function g(x anyelement) returns table (a anyelement, b anyelement)
  language sql
  as $$ select $1, $1 $$;

select a(r) x$0 from (select g(1) r) s;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create function g(x anyelement) returns table (a anyelement, b anyelement)
  language sql
  as $$ select $1, $1 $$;

select a(s.r) x$0 from (select g(1) r) s;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create function g(x anyelement) returns table (a anyelement, b anyelement)
  language sql
  as $$ select $1, $1 $$;

with t as (
  select g(1) r
)
select a(r) x$0 from t;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create function g(x anyelement, out a anyelement, out b anyarray)
  language sql
  as $$ select $1, array[$1] $$;

select b(g(1)) x$0;
"), @"hover: column x int4[]");
    assert_snapshot!(hover_title("
create function g(x anyelement) returns table (a anyelement, b anyarray)
  language sql
  as $$ select $1, array[$1] $$;

select b(g(1)) x$0;
"), @"hover: column x int4[]");
    assert_snapshot!(hover_title("
create function g(x anyelement) returns table (a anyelement, b anyelement)
  language sql
  as $$ select $1, $1 $$;
create function a(anyelement) returns text
  language sql
  as $$ select 'function'::text $$;

select a(g(1)) x$0;
"), @"hover: column x text");
}

#[test]
fn sema_type_record_cast_preserves_columns() {
    assert_snapshot!(hover_title("
create function g(x anyelement) returns table (a anyelement, b anyelement)
  language sql
  as $$ select $1, $1 $$;

select (cast(g(1) as record)).a x$0;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create function g(x anyelement) returns table (a anyelement, b anyelement)
  language sql
  as $$ select $1, $1 $$;

select (g(1)::record).a x$0;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create function g(x anyelement) returns table (a anyelement, b anyelement)
  language sql
  as $$ select $1, $1 $$;

select (r).a x$0 from (select cast(g(1) as record) r) s;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create function g(x anyelement) returns table (a anyelement, b anyelement)
  language sql
  as $$ select $1, $1 $$;

select (cast(r as record)).a x$0 from (select g(1) r) s;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create function g(x anyelement) returns table (a anyelement, b anyelement)
  language sql
  as $$ select $1, $1 $$;

select a x$0 from (select (g(1)::record).*) s;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create function g(x anyelement) returns table (a anyelement, b anyarray)
  language sql
  as $$ select $1, array[$1] $$;

select b((g(1)::record)::record) x$0;
"), @"hover: column x int4[]");
    assert_snapshot!(hover_title("
select (cast(s as record)).a x$0 from (select 1 a) s;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);

select (cast(null::pair as record)).a x$0;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);

select cast(null::pair as record) x$0;
"), @"hover: column x pair");
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);
create domain dp as pair;

select cast(null::dp as record) x$0;
"), @"hover: column x dp");
}

#[test]
fn sema_type_dotted_record_function() {
    assert_snapshot!(hover_title("
create function dup(x anyelement, out a anyelement, out b anyarray)
  language sql
  as $$ select $1, array[$1] $$;

select ((1).dup).a x$0;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create function dup(x anyelement, out a anyelement, out b anyarray)
  language sql
  as $$ select $1, array[$1] $$;

select ((1).dup).b x$0;
"), @"hover: column x int4[]");
    assert_snapshot!(hover_title("
create function dup(x anyelement, out a anyelement, out b anyarray)
  language sql
  as $$ select $1, array[$1] $$;

select (r).a x$0 from (select (1).dup r) s;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create function dup(x anyelement, out a anyelement, out b anyarray)
  language sql
  as $$ select $1, array[$1] $$;

select b x$0 from (select ((1).dup).*) s;
"), @"hover: column x int4[]");
    assert_snapshot!(hover_title("
create function dup(x anyelement, out a anyelement, out b anyarray)
  language sql
  as $$ select $1, array[$1] $$;

select (((1).dup)::record).a x$0;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
select (treat(null::regclass as pg_partition_tree)).relid x$0;
"), @"hover: column x regclass");
    assert_snapshot!(hover_title("
select (r).relid x$0 from (select treat(null::regclass as pg_partition_tree) r) s;
"), @"hover: column x regclass");
}

#[test]
fn sema_type_field_function_source_type() {
    assert_snapshot!(hover_title("select r.array_agg x$0 from generate_series(1, 1) r;"), @"hover: column x int4[]");
    assert_snapshot!(hover_title("select r.abs x$0 from generate_series(-1, -1) r;"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create function f(x anyelement, out y anyelement)
  language sql
  as $$ select $1 $$;

select r.abs x$0 from f(-1) r;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);
create function f() returns pair
  language sql
  as $$ select null::pair $$;

select r.array_agg x$0 from f() r;
"), @"hover: column x pair[]");
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);
create domain dp as pair;
create function f() returns dp
  language sql
  as $$ select null::dp $$;

select r.array_agg x$0 from f() r;
"), @"hover: column x dp[]");
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);
create function ident(x anyelement) returns anyelement
  language sql
  as $$ select $1 $$;

select r.ident x$0 from ident(null::pair) r;
"), @"hover: column x pair");
}

#[test]
fn sema_type_row_constructor_projection_and_cast() {
    assert_snapshot!(hover_title("select f1(row(1)) x$0;"), @"hover: column x int4");
    assert_snapshot!(hover_title("select f2(row(1, 'x'::text)) x$0;"), @"hover: column x text");
    assert_snapshot!(hover_title("select (row(1)::record).f1 x$0;"), @"hover: column x int4");
    assert_snapshot!(hover_title("select ((row(1)::record)::record).f1 x$0;"), @"hover: column x int4");
    assert_snapshot!(hover_title("select f1 x$0 from (select (row(1)::record).*) s;"), @"hover: column x int4");
    assert_snapshot!(hover_title("select (r).f1 x$0 from (select row(1)::record r) s;"), @"hover: column x int4");
    assert_snapshot!(hover_title("select f1(r) x$0 from (select row(1)::record r) s;"), @"hover: column x int4");
    assert_snapshot!(hover_title("select f1(row(s.*)) x$0 from (select 1 a, 2 b) s;"), @"hover: column x int4");
}

#[test]
fn sema_type_rows_from_composite_whole_row() {
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);
create function mono() returns pair
  language sql
  as $$ select null::pair $$;

select array_agg(r) x$0 from rows from (mono()) r;
"), @"hover: column x pair[]");
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);
create function ident(x anyelement) returns anyelement
  language sql
  as $$ select $1 $$;

select ident(r) x$0 from rows from (ident(null::pair)) r;
"), @"hover: column x pair");
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);
create function f(x anyelement, out y anyelement)
  language sql
  as $$ select $1 $$;

select array_agg(r) x$0 from rows from (f(null::pair)) r;
"), @"hover: column x pair[]");
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);
create domain dp as pair;
create function f() returns dp
  language sql
  as $$ select null::dp $$;

select array_agg(r) x$0 from rows from (f()) r;
"), @"hover: column x dp[]");
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);

select array_agg(r) x$0 from rows from (unnest(array[null::pair])) r;
"), @"hover: column x pair[]");
}

#[test]
fn sema_type_functional_projection_from() {
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);

select a x$0 from a(null::pair);
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create function dup(x anyelement, out a anyelement, out b anyarray)
  language sql
  as $$ select $1, array[$1] $$;

select a x$0 from a(dup(1));
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create function dup(x anyelement, out a anyelement, out b anyarray)
  language sql
  as $$ select $1, array[$1] $$;

select r x$0 from a(dup(1)) r;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create function dup(x anyelement, out a anyelement, out b anyarray)
  language sql
  as $$ select $1, array[$1] $$;

select t.v x$0 from a(dup(1)) t (v);
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create function dup(x anyelement, out a anyelement, out b anyarray)
  language sql
  as $$ select $1, array[$1] $$;

select b x$0 from rows from (b(dup(1)));
"), @"hover: column x int4[]");
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);
create type holder as (
  v pair
);

select array_agg(r) x$0 from v(null::holder) r;
"), @"hover: column x pair[]");
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);
create type holder as (
  v pair
);

select array_agg(r) x$0 from rows from (v(null::holder)) r;
"), @"hover: column x pair[]");
}

#[test]
fn sema_type_unknown_view_column_is_text() {
    assert_snapshot!(hover_title("
create view v as select null as x;
select x$0 from v;
"), @"hover: column public.v.x text");
    assert_snapshot!(hover_title("select 'foo'::unknown x$0;"), @"hover: column x text");
    assert_snapshot!(hover_title("select (select v from (values (null)) t(v)) x$0;"), @"hover: column x text");
    assert_snapshot!(hover_title("select (select array_agg(v) from (values (null)) t(v)) x$0;"), @"hover: column x text[]");
    assert_snapshot!(hover_title("select x$0 from (select 'a' x) s;"), @"hover: column x text");
    assert_snapshot!(hover_title("
create table t (a int);
insert into t select null x$0;
"), @"hover: column x");
}

#[test]
fn sema_type_unknown_set_operation() {
    assert_snapshot!(hover_title("select x$0 from (select null x union select null) s;"), @"hover: column x text");
    assert_snapshot!(hover_title("select x$0 from (select null x union all select '1') s;"), @"hover: column x text");
    assert_snapshot!(hover_title("select x$0 from (select null x intersect select null) s;"), @"hover: column x text");
    assert_snapshot!(hover_title("select x$0 from (select null x except select '1') s;"), @"hover: column x text");
}

#[test]
fn sema_type_all_null_array() {
    assert_snapshot!(hover_title("select x$0 from (select array[null] x) s;"), @"hover: column x text[]");
    assert_snapshot!(hover_title("select x$0 from (select array[null, null] x) s;"), @"hover: column x text[]");
    assert_snapshot!(hover_title("select x$0 from (select array[array[null]] x) s;"), @"hover: column x text[]");
    assert_snapshot!(hover_title("select x$0 from (select array[null] = array[null] x) s;"), @"hover: column x bool");
}

#[test]
fn sema_type_collated_null() {
    assert_snapshot!(hover_title(r#"select x$0 from (select null collate "C" x) s;"#), @"hover: column x text");
    assert_snapshot!(hover_title(r#"select x$0 from (select length(null collate "C") x) s;"#), @"hover: column x int4");
    assert_snapshot!(hover_title(r#"select x$0 from (select array_prepend(1, null collate "C") x) s;"#), @"hover: column x int4[]");
    assert_snapshot!(hover_title(r#"select x$0 from (select (null collate "C") + 1 x) s;"#), @"hover: column x int4");
}

#[test]
fn sema_type_case_else_priority() {
    assert_snapshot!(hover_title("
create type a as enum ('x');
create type b as enum ('x');
create cast (a as b) with inout as implicit;
create cast (b as a) with inout as implicit;
select case when true then 'x'::a else 'x'::b end x$0;
"), @"hover: column x b");
    assert_snapshot!(hover_title("
create type a as enum ('x');
create type b as enum ('x');
create cast (a as b) with inout as implicit;
create cast (b as a) with inout as implicit;
select case when true then 'x'::b else 'x'::a end x$0;
"), @"hover: column x a");
    assert_snapshot!(hover_title("
create type a as enum ('x');
create type b as enum ('x');
create cast (a as b) with inout as implicit;
create cast (b as a) with inout as implicit;
create function f(a) returns int
  language sql
  return 1;
create function f(b) returns text
  language sql
  return 'b';
select f(case when true then 'x'::a else 'x'::b end) x$0;
"), @"hover: column x text");
}

#[test]
fn sema_type_nullif_composite_domain() {
    assert_snapshot!(hover_title("
create type pair as (a int);
create domain d as pair;
select nullif(row(1)::d, row(2)::d) x$0;
"), @"hover: column x d");
    assert_snapshot!(hover_title("
create type pair as (a int);
create domain d as pair;
select nullif(row(1)::d, row(2)::pair) x$0;
"), @"hover: column x d");
    assert_snapshot!(hover_title("
create type pair as (a int);
create domain d as pair;
select nullif(row(1)::d, null) x$0;
"), @"hover: column x d");
    assert_snapshot!(hover_title("
create type pair as (a int);
create domain d as pair;
create function f(d) returns text
  language sql
  return 'domain';
create function f(pair) returns int
  language sql
  return 1;
select f(nullif(row(1)::d, row(2)::d)) x$0;
"), @"hover: column x text");
}

#[test]
fn sema_type_aggregate_finalfunc_extra_false() {
    assert_snapshot!(hover_title("
create function f(int) returns int
  language sql
  return $1;
create function f(int, int) returns text
  language sql
  return 'extra';
create aggregate agg(int) (
  sfunc = int4pl,
  stype = int,
  finalfunc = f,
  finalfunc_extra = false,
  initcond = '0'
);
select agg(1) x$0;
"), @"hover: column x int4");
}

#[test]
fn sema_type_multiple_subscripts() {
    assert_snapshot!(hover_title("select ('{{1,2},{3,4}}'::int[])[1][1] x$0;"), @"hover: column x int4");
    assert_snapshot!(hover_title("select ('{{1,2},{3,4}}'::int[])[1:1][2] x$0;"), @"hover: column x int4[]");
    assert_snapshot!(hover_title("select ('{{1,2},{3,4}}'::int[])[1][1:2] x$0;"), @"hover: column x int4[]");
}

#[test]
fn sema_type_composite_function_whole_row_alias() {
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);
create function f() returns pair
  as 'select 1, ''a'''
  language sql;
select (select r from f() r) x$0;
"), @"hover: column x pair");
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);
create function f() returns setof pair
  as 'select 1, ''a'''
  language sql;
select (select r from f() r) x$0;
"), @"hover: column x pair");
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);
create domain dp as pair;
create function f() returns dp
  as 'select 1, ''a'''
  language sql;
select (select r from f() r) x$0;
"), @"hover: column x dp");
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);
create function f() returns pair
  as 'select 1, ''a'''
  language sql;
select (select quote_literal(r) from f() r) x$0;
"), @"hover: column x text");
    assert_snapshot!(hover_title("
create type pair as (
  a int,
  b text
);
create function f() returns pair
  as 'select 1, ''a'''
  language sql;
select (select array_agg(r) from f() r) x$0;
"), @"hover: column x pair[]");
}

#[test]
fn sema_type_ordered_set_aggregates() {
    assert_snapshot!(hover_title("select percentile_disc(0.5) within group (order by x) y$0 from (select 1 x) t;"), @"hover: column y int4");
    assert_snapshot!(hover_title("select percentile_disc(array[0.5]) within group (order by x) y$0 from (select 1 x) t;"), @"hover: column y int4[]");
    assert_snapshot!(hover_title("select mode() within group (order by x) y$0 from (select 1 x) t;"), @"hover: column y int4");
}

#[test]
fn sema_type_row_argument_to_polymorphic() {
    assert_snapshot!(hover_title("select quote_literal(row(1, 'a')) x$0;"), @"hover: column x text");
    assert_snapshot!(hover_title("select quote_nullable(row(1, 'a')) x$0;"), @"hover: column x text");
    assert_snapshot!(hover_title("select 'a'::text || row(1, 'a') x$0;"), @"hover: column x text");
    assert_snapshot!(hover_title("select row(1, 'a') || 'x'::char(3) x$0;"), @"hover: column x text");
}

#[test]
fn sema_type_functional_notation_field() {
    assert_snapshot!(hover_title("
create table fullname (first text, last text);
create function longname(fullname) returns text
  as 'select $1.first'
  language sql;
select f.longname x$0 from fullname f;
"), @"hover: column x text");
    assert_snapshot!(hover_title("
create table fullname (first text, last text);
create function longname(fullname) returns text
  as 'select $1.first'
  language sql;
select fullname.longname x$0 from fullname;
"), @"hover: column x text");
}

#[test]
fn sema_type_aggregate_polymorphic_finalfunc() {
    assert_snapshot!(hover_title("
create function ffp(anyarray) returns anyarray
  as 'select $1'
  language sql;
create function sfp(int[], int) returns int[]
  as 'select $1'
  language sql;
create aggregate agg(int) (
  sfunc = sfp,
  stype = int[],
  finalfunc = ffp
);
select agg(1) x$0;
"), @"hover: column x int4[]");
}

#[test]
fn sema_type_unnamed_out_param() {
    assert_snapshot!(hover_title("
create function f(in f1 int, out f2 int, out text)
  as 'select 1, ''a'''
  language sql;
select column2$0 from f(42);
"), @"hover: column public.f.column2 text");
}

#[test]
fn sema_type_json_table_ordinality() {
    assert_snapshot!(hover_title("
select a$0
from json_table('[1]', '$[*]' columns (a for ordinality, b int path '$')) jt;
"), @"hover: column a int4");
    assert_snapshot!(hover_title("
select a$0
from json_table(
  '[1]',
  '$[*]'
  columns (nested path '$' columns (a for ordinality))
) jt;
"), @"hover: column a int4");
}

#[test]
fn hover_type_name_before_rename() {
    assert_snapshot!(hover_title("
create type bogus as enum ('a');
create view v as select null::bogus as x;
select x$0 from v;
alter type bogus rename to bogon;
"), @"hover: column public.v.x bogus");
    assert_snapshot!(hover_title("
create domain bogus as int;
create view v as select null::bogus as x;
select x$0 from v;
alter domain bogus rename to bogon;
"), @"hover: column public.v.x bogus");
    assert_snapshot!(hover_title("
create type bogus as enum ('a');
select null::bogus$0;
alter type bogus rename to bogon;
"), @"hover: type public.bogus as enum ('a')");
    assert_snapshot!(hover_title("
create table t (a int);
select a from t$0;
alter table t rename to u;
"), @"hover: table public.t(a int4)");
    assert_snapshot!(hover_title("
create table t (a int);
select a$0 from t;
alter table t rename to u;
"), @"hover: column public.t.a int4");
    assert_snapshot!(hover_title("
create table t (a int);
select a from t$0;
alter table t add column b int;
"), @"hover: table public.t(a int4)");
    assert_snapshot!(hover_title("
create schema s;
create table t (a int);
select a from t$0;
alter table t set schema s;
"), @"hover: table public.t(a int4)");
    assert_snapshot!(hover_title("
create table t (a int);
alter table t rename to u;
select a from u$0;
"), @"hover: table public.u(a int4)");
    assert_snapshot!(hover_title("
create table t (a int);
begin;
alter table t rename to u;
rollback;
select a from t$0;
"), @"hover: table public.t(a int4)");
}
