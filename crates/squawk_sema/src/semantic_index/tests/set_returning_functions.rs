use insta::assert_snapshot;

use super::check;

#[test]
fn set_returning_in_bool_test() {
    assert_snapshot!(check("
select not (generate_series(1, 2) > 0);
select (generate_series(1, 2) > 0) is true;
select (generate_series(1, 2) > 0) is not false;
select (generate_series(1, 2) > 0) is unknown;
select generate_series(1, 2) is null;
"), @"
    error: set-returning functions are not allowed in the operand of `not`
      ╭▸ 
    2 │ select not (generate_series(1, 2) > 0);
      ╰╴            ━━━━━━━━━━━━━━━━━━━━━
    error: set-returning functions are not allowed in the operand of `is true`
      ╭▸ 
    3 │ select (generate_series(1, 2) > 0) is true;
      ╰╴        ━━━━━━━━━━━━━━━━━━━━━
    error: set-returning functions are not allowed in the operand of `is not false`
      ╭▸ 
    4 │ select (generate_series(1, 2) > 0) is not false;
      ╰╴        ━━━━━━━━━━━━━━━━━━━━━
    error: set-returning functions are not allowed in the operand of `is unknown`
      ╭▸ 
    5 │ select (generate_series(1, 2) > 0) is unknown;
      ╰╴        ━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn set_returning_function_placement() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
);
create function f() returns setof int
  language sql
  as 'select 1';
create function g() returns table (x int)
  language sql
  as 'select 1';

select a from t where generate_series(1, 2) > 0;
select 1 from t join t u on generate_series(1, 2) > 0;
select 1 from t group by a having generate_series(1, 2) > 0;
select a from t limit generate_series(1, 2);
select a from t offset generate_series(1, 2);
select count(*) filter (where generate_series(1, 2) > 0) from t;
select count(*) over (
  order by a rows between generate_series(1, 2) preceding and current row
)
from t;
values (generate_series(1, 2));
insert into t (a) values (generate_series(1, 2)), (3);
insert into t (a) values (1) returning generate_series(1, 2);
update t set a = generate_series(1, 2);
delete from t where f() > 0;
select a from t where g() > 0;
select a from t where unnest(array[1]) > 0;
create table c (a int check (a > generate_series(1, 2)));
create table d (a int default generate_series(1, 2));
create index on t ((generate_series(1, a)));

select generate_series(1, 2) from t;
select generate_series(1, generate_series(1, 2)) from t;
select generate_series(1, 2) + 1 from t;
select 1 from t group by generate_series(1, 2);
select a from t order by generate_series(1, 2);
select distinct on (generate_series(1, 2)) a from t;
select count(*) over (partition by generate_series(1, 2)) from t;
insert into t (a) values (generate_series(1, 2));
insert into t (a) select generate_series(1, 2);
select a from t where (select generate_series(1, 1)) > 0;
"), @"
    error: set-returning functions are not allowed in `where`
       ╭▸ 
    13 │ select a from t where generate_series(1, 2) > 0;
       ╰╴                      ━━━━━━━━━━━━━━━━━━━━━
    error: set-returning functions are not allowed in `join` conditions
       ╭▸ 
    14 │ select 1 from t join t u on generate_series(1, 2) > 0;
       ╰╴                            ━━━━━━━━━━━━━━━━━━━━━
    error: set-returning functions are not allowed in `having`
       ╭▸ 
    15 │ select 1 from t group by a having generate_series(1, 2) > 0;
       ╰╴                                  ━━━━━━━━━━━━━━━━━━━━━
    error: set-returning functions are not allowed in `limit`
       ╭▸ 
    16 │ select a from t limit generate_series(1, 2);
       ╰╴                      ━━━━━━━━━━━━━━━━━━━━━
    error: set-returning functions are not allowed in `offset`
       ╭▸ 
    17 │ select a from t offset generate_series(1, 2);
       ╰╴                       ━━━━━━━━━━━━━━━━━━━━━
    error: set-returning functions are not allowed in `filter`
       ╭▸ 
    18 │ select count(*) filter (where generate_series(1, 2) > 0) from t;
       ╰╴                              ━━━━━━━━━━━━━━━━━━━━━
    error: set-returning functions are not allowed in window definitions
       ╭▸ 
    20 │   order by a rows between generate_series(1, 2) preceding and current row
       ╰╴                          ━━━━━━━━━━━━━━━━━━━━━
    error: set-returning functions are not allowed in `values`
       ╭▸ 
    23 │ values (generate_series(1, 2));
       ╰╴        ━━━━━━━━━━━━━━━━━━━━━
    error: set-returning functions are not allowed in `values`
       ╭▸ 
    24 │ insert into t (a) values (generate_series(1, 2)), (3);
       ╰╴                          ━━━━━━━━━━━━━━━━━━━━━
    error: set-returning functions are not allowed in `returning`
       ╭▸ 
    25 │ insert into t (a) values (1) returning generate_series(1, 2);
       ╰╴                                       ━━━━━━━━━━━━━━━━━━━━━
    error: set-returning functions are not allowed in `update`
       ╭▸ 
    26 │ update t set a = generate_series(1, 2);
       ╰╴                 ━━━━━━━━━━━━━━━━━━━━━
    error: set-returning functions are not allowed in `where`
       ╭▸ 
    27 │ delete from t where f() > 0;
       ╰╴                    ━━━
    error: set-returning functions are not allowed in `where`
       ╭▸ 
    28 │ select a from t where g() > 0;
       ╰╴                      ━━━
    error: set-returning functions are not allowed in `where`
       ╭▸ 
    29 │ select a from t where unnest(array[1]) > 0;
       ╰╴                      ━━━━━━━━━━━━━━━━
    error: set-returning functions are not allowed in check constraints
       ╭▸ 
    30 │ create table c (a int check (a > generate_series(1, 2)));
       ╰╴                                 ━━━━━━━━━━━━━━━━━━━━━
    error: set-returning functions are not allowed in `default` expressions
       ╭▸ 
    31 │ create table d (a int default generate_series(1, 2));
       ╰╴                              ━━━━━━━━━━━━━━━━━━━━━
    error: set-returning functions are not allowed in index expressions
       ╭▸ 
    32 │ create index on t ((generate_series(1, a)));
       ╰╴                    ━━━━━━━━━━━━━━━━━━━━━
    error: set-returning functions are not allowed in window definitions
       ╭▸ 
    40 │ select count(*) over (partition by generate_series(1, 2)) from t;
       ╰╴                                   ━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn set_returning_function_in_expression() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
);

select sum(generate_series(1, 2)) from t;
select sum(a order by generate_series(1, 2)) from t;
select sum(generate_series(1, 2)) over () from t;
select case when a > 0 then generate_series(1, 2) end from t;
select case generate_series(1, 2) when 1 then a end from t;
select coalesce(generate_series(1, 2), 0) from t;
select coalesce(case when a > 0 then generate_series(1, 2) end, 0) from t;

select sum((select generate_series(1, 1))) from t;
select case when a > 0 then (select generate_series(1, 1)) end from t;
select count(*) over (partition by generate_series(1, 2)) from t;
select nullif(generate_series(1, 2), 0) from t;
select greatest(generate_series(1, 2), 0) from t;
"), @"
    error: aggregates cannot contain set-returning functions
      ╭▸ 
    7 │ select sum(generate_series(1, 2)) from t;
      │            ━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: move the set-returning function into a `lateral` `from` item
    error: aggregates cannot contain set-returning functions
      ╭▸ 
    8 │ select sum(a order by generate_series(1, 2)) from t;
      │                       ━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: move the set-returning function into a `lateral` `from` item
    error: window functions cannot contain set-returning functions
      ╭▸ 
    9 │ select sum(generate_series(1, 2)) over () from t;
      │            ━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: move the set-returning function into a `lateral` `from` item
    error: set-returning functions are not allowed in `case`
       ╭▸ 
    10 │ select case when a > 0 then generate_series(1, 2) end from t;
       │                             ━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ help: move the set-returning function into a `lateral` `from` item
    error: set-returning functions are not allowed in `case`
       ╭▸ 
    11 │ select case generate_series(1, 2) when 1 then a end from t;
       │             ━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ help: move the set-returning function into a `lateral` `from` item
    error: set-returning functions are not allowed in `coalesce`
       ╭▸ 
    12 │ select coalesce(generate_series(1, 2), 0) from t;
       │                 ━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ help: move the set-returning function into a `lateral` `from` item
    error: set-returning functions are not allowed in `case`
       ╭▸ 
    13 │ select coalesce(case when a > 0 then generate_series(1, 2) end, 0) from t;
       │                                      ━━━━━━━━━━━━━━━━━━━━━
       │
       ╰ help: move the set-returning function into a `lateral` `from` item
    error: set-returning functions are not allowed in window definitions
       ╭▸ 
    17 │ select count(*) over (partition by generate_series(1, 2)) from t;
       ╰╴                                   ━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn set_returning_function_in_from() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
);

select * from generate_series(generate_series(1, 2), 3);
select * from abs(generate_series(1, 2));
select *
from rows from (
  generate_series(1, 2),
  generate_series(generate_series(1, 2), 3)
);
select * from unnest(array[1], array[generate_series(1, 2)]);
select * from t tablesample bernoulli (generate_series(1, 2));

select * from generate_series(1, 2);
select * from t, lateral generate_series(1, t.a);
select * from rows from (generate_series(1, 2), generate_series(1, 3));
select * from generate_series(1, (select max(x) from generate_series(1, 2) x));
"), @"
    error: set-returning functions must appear at the top level of `from`
      ╭▸ 
    7 │ select * from generate_series(generate_series(1, 2), 3);
      ╰╴                              ━━━━━━━━━━━━━━━━━━━━━
    error: set-returning functions must appear at the top level of `from`
      ╭▸ 
    8 │ select * from abs(generate_series(1, 2));
      ╰╴                  ━━━━━━━━━━━━━━━━━━━━━
    error: set-returning functions must appear at the top level of `from`
       ╭▸ 
    12 │   generate_series(generate_series(1, 2), 3)
       ╰╴                  ━━━━━━━━━━━━━━━━━━━━━
    error: set-returning functions must appear at the top level of `from`
       ╭▸ 
    14 │ select * from unnest(array[1], array[generate_series(1, 2)]);
       ╰╴                                     ━━━━━━━━━━━━━━━━━━━━━
    error: set-returning functions are not allowed in `tablesample`
       ╭▸ 
    15 │ select * from t tablesample bernoulli (generate_series(1, 2));
       ╰╴                                       ━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn record_function_column_types() {
    assert_snapshot!(check("
create function f() returns record
  language sql
  as 'select 1, 2';
select * from f() as (a int);

create function g() returns record
  language sql
  as 'select 1, now()';
select * from g() as (a int, b int);

select * from f() as (a int, b text);
"), @"
    error: column definition list does not match the result of `f`
      ╭▸ 
    5 │ select * from f() as (a int);
      │                      ━━━━━━━
      │
      ╰ note: `f` returns 2 columns, but 1 column is defined
    error: column definition list does not match the result of `g`
       ╭▸ 
    10 │ select * from g() as (a int, b int);
       │                      ━━━━━━━━━━━━━━
       │
       ╰ note: column 2 of `g` is `timestamptz`, but is defined as `int4`
    ");
}

#[test]
fn unnest_record_column_types() {
    assert_snapshot!(check("
select * from unnest(array[row(1, 'a'::text)]) as t (a int, b int);

select * from unnest(array[row(1, 'a'::text)]) as t (a int, b text);
"), @"
    error: column definition list does not match the result of `unnest`
      ╭▸ 
    2 │ select * from unnest(array[row(1, 'a'::text)]) as t (a int, b int);
      │                                                     ━━━━━━━━━━━━━━
      │
      ╰ note: column 2 of `unnest` is `text`, but is defined as `int4`
    ");
}

#[test]
fn unnest_record_column_types_from_any_element() {
    assert_snapshot!(check("
create table u (
  a int,
  b text
);

select * from unnest(array[row(1, 'a'::text), row(2, 3)]) as t (a int, b text);

select * from unnest(array(select row(a, b) from u)) as t (a int, b int);

select * from unnest(array(select row(a, b) from u)) as t (a int, b text);
"), @"
    error: column definition list does not match the result of `unnest`
      ╭▸ 
    7 │ select * from unnest(array[row(1, 'a'::text), row(2, 3)]) as t (a int, b text);
      │                                                                ━━━━━━━━━━━━━━━
      │
      ╰ note: column 2 of `unnest` is `int4`, but is defined as `text`
    error: column definition list does not match the result of `unnest`
      ╭▸ 
    9 │ select * from unnest(array(select row(a, b) from u)) as t (a int, b int);
      │                                                           ━━━━━━━━━━━━━━
      │
      ╰ note: column 2 of `unnest` is `text`, but is defined as `int4`
    ");
}

#[test]
fn set_returning_boolean_operand() {
    assert_snapshot!(check("
select generate_series(1, 2) > 1 and true;
select false or generate_series(1, 2) > 1;
select generate_series(1, 2) > 1;
select (select true and exists(select generate_series(1, 2)));
"), @"
    error: set-returning functions are not allowed in `and` operands
      ╭▸ 
    2 │ select generate_series(1, 2) > 1 and true;
      │        ━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: move the set-returning function into a `lateral` `from` item
    error: set-returning functions are not allowed in `or` operands
      ╭▸ 
    3 │ select false or generate_series(1, 2) > 1;
      │                 ━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: move the set-returning function into a `lateral` `from` item
    ");
}

#[test]
fn set_returning_in_list() {
    assert_snapshot!(check("
select 1 in (generate_series(1, 2));
select generate_series(1, 2) in (1);
select generate_series(1, 2) in (1, 2);
select 1 in (generate_series(1, 2), 2);

select row(generate_series(1, 2), 1) = row(1, 1);
select (generate_series(1, 2), 1) in ((1, 1), (2, 2));
"), @"
    error: set-returning functions are not allowed in this `in` comparison
      ╭▸ 
    2 │ select 1 in (generate_series(1, 2));
      │              ━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: move the set-returning function into a `lateral` `from` item
    error: set-returning functions are not allowed in this `in` comparison
      ╭▸ 
    3 │ select generate_series(1, 2) in (1);
      │        ━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: move the set-returning function into a `lateral` `from` item
    error: set-returning functions are not allowed in row comparisons
      ╭▸ 
    7 │ select row(generate_series(1, 2), 1) = row(1, 1);
      │            ━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: move the set-returning function into a `lateral` `from` item
    error: set-returning functions are not allowed in row comparisons
      ╭▸ 
    8 │ select (generate_series(1, 2), 1) in ((1, 1), (2, 2));
      │         ━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: move the set-returning function into a `lateral` `from` item
    ");
}

#[test]
fn set_returning_operator_placement() {
    assert_snapshot!(check("
create function f(int, int) returns setof bool
  language sql
  as 'select true';
create operator @@@ (
  leftarg = int,
  rightarg = int,
  function = f
);
select 1 where 1 @@@ 2;
select 1 @@@ 2;
"), @"
    error: set-returning functions are not allowed in `where`
       ╭▸ 
    10 │ select 1 where 1 @@@ 2;
       ╰╴               ━━━━━━━
    ");
}

#[test]
fn set_returning_equality_operator() {
    assert_snapshot!(check("
create function f(json, json) returns setof bool
  language sql
  as 'select true';
create operator = (
  leftarg = json,
  rightarg = json,
  function = f
);
select nullif('1'::json, '1'::json);
"), @"
    error: `nullif` cannot use a set-returning `=` operator
       ╭▸ 
    10 │ select nullif('1'::json, '1'::json);
       ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn set_returning_xml_argument() {
    assert_snapshot!(check("
select xmlparse(content unnest(array['a']));
select xmlserialize(content unnest(array['<a/>'::xml]) as text);
select xmlpi(name x, unnest(array['a']));
select xmlroot(unnest(array['<a/>'::xml]), version '1.0');
"), @"
    error: set-returning functions are not allowed in `xmlparse`
      ╭▸ 
    2 │ select xmlparse(content unnest(array['a']));
      │                         ━━━━━━━━━━━━━━━━━━
      │
      ╰ help: move the set-returning function into a `lateral` `from` item
    error: set-returning functions are not allowed in `xmlserialize`
      ╭▸ 
    3 │ select xmlserialize(content unnest(array['<a/>'::xml]) as text);
      │                             ━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: move the set-returning function into a `lateral` `from` item
    error: set-returning functions are not allowed in `xmlpi`
      ╭▸ 
    4 │ select xmlpi(name x, unnest(array['a']));
      │                      ━━━━━━━━━━━━━━━━━━
      │
      ╰ help: move the set-returning function into a `lateral` `from` item
    error: set-returning functions are not allowed in `xmlroot`
      ╭▸ 
    5 │ select xmlroot(unnest(array['<a/>'::xml]), version '1.0');
      │                ━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: move the set-returning function into a `lateral` `from` item
    ");
}
