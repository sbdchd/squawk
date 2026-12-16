use insta::assert_snapshot;

use super::check;

#[test]
fn missing_grouping_equality() {
    assert_snapshot!(check("
select '(0,0),(2,1)'::box group by 1;

create table shapes (
  b box,
  j json
);

select b as shape from shapes group by shape;

select b from shapes group by b;

select 1 from shapes group by b::box;

select 1 from shapes group by rollup (b);

select 1 from shapes group by cube (b);

select 1 from shapes group by grouping sets ((b), ());

select 1 from shapes group by (b, j);

select array[b] from shapes group by 1;

create domain shape as box;

select null::shape group by 1;
"), @"
    error: cannot group by type `box`
      ╭▸ 
    2 │ select '(0,0),(2,1)'::box group by 1;
      │                                    ━
      │
      ╰ note: type `box` has no equality operator
    error: cannot group by type `box`
      ╭▸ 
    9 │ select b as shape from shapes group by shape;
      │                                        ━━━━━
      │
      ╰ note: type `box` has no equality operator
    error: cannot group by type `box`
       ╭▸ 
    11 │ select b from shapes group by b;
       │                               ━
       │
       ╰ note: type `box` has no equality operator
    error: cannot group by type `box`
       ╭▸ 
    13 │ select 1 from shapes group by b::box;
       │                               ━━━━━━
       │
       ╰ note: type `box` has no equality operator
    error: cannot group by type `box`
       ╭▸ 
    15 │ select 1 from shapes group by rollup (b);
       │                                       ━
       │
       ╰ note: type `box` has no equality operator
    error: cannot group by type `box`
       ╭▸ 
    17 │ select 1 from shapes group by cube (b);
       │                                     ━
       │
       ╰ note: type `box` has no equality operator
    error: cannot group by type `box`
       ╭▸ 
    19 │ select 1 from shapes group by grouping sets ((b), ());
       │                                              ━━━
       │
       ╰ note: type `box` has no equality operator
    error: cannot group by type `box`
       ╭▸ 
    21 │ select 1 from shapes group by (b, j);
       │                                ━
       │
       ╰ note: type `box` has no equality operator
    error: cannot group by type `json`
       ╭▸ 
    21 │ select 1 from shapes group by (b, j);
       │                                   ━
       │
       ╰ note: type `json` has no equality operator
    error: cannot group by type `box[]`
       ╭▸ 
    23 │ select array[b] from shapes group by 1;
       │                                      ━
       │
       ╰ note: type `box` has no equality operator
    error: cannot group by type `shape`
       ╭▸ 
    27 │ select null::shape group by 1;
       │                             ━
       │
       ╰ note: type `box` has no equality operator
    ");
}

#[test]
fn supported_grouping_equality() {
    assert_snapshot!(check("
select 1 group by 1;

select 'a'::varchar group by 1;

select '{}'::jsonb group by 1;

select null::aclitem group by 1;

select array[1] group by 1;

create type mood as enum (
  'happy',
  'sad'
);

select 'happy'::mood group by 1;

select null::int4range group by 1;

create domain number as int;

select 1::number group by 1;

create table t (
  a int,
  b text
);

select t from t group by 1;

select a, b from t group by (a, b);

select 1 from t group by rollup ((a, b));

select a as b from t group by b;
"), @"no diagnostics");
}

#[test]
fn missing_composite_grouping_equality() {
    assert_snapshot!(check("
create type payload as (
  data json
);
create type nested_payload as (
  items payload[]
);
create domain wrapped_payload as nested_payload;
create table documents (
  id int,
  payload wrapped_payload
);

select null::payload group by 1;

select null::nested_payload group by 1;

select null::wrapped_payload group by 1;

select array[null::payload] group by 1;

select documents from documents group by 1;

select payload as p from documents group by p;

alter table documents drop column payload;

select documents from documents group by 1;

alter type payload drop attribute data;

select null::wrapped_payload group by 1;
"), @"
    error: cannot group by type `payload`
       ╭▸ 
    14 │ select null::payload group by 1;
       │                               ━
       │
       ╰ note: field `data` of type `payload` has type `json`, which has no equality operator
    error: cannot group by type `nested_payload`
       ╭▸ 
    16 │ select null::nested_payload group by 1;
       │                                      ━
       │
       ╰ note: field `data` of type `payload` has type `json`, which has no equality operator
    error: cannot group by type `wrapped_payload`
       ╭▸ 
    18 │ select null::wrapped_payload group by 1;
       │                                       ━
       │
       ╰ note: field `data` of type `payload` has type `json`, which has no equality operator
    error: cannot group by type `payload[]`
       ╭▸ 
    20 │ select array[null::payload] group by 1;
       │                                      ━
       │
       ╰ note: field `data` of type `payload` has type `json`, which has no equality operator
    error: cannot group by type `documents`
       ╭▸ 
    22 │ select documents from documents group by 1;
       │                                          ━
       │
       ╰ note: field `data` of type `payload` has type `json`, which has no equality operator
    error: cannot group by type `wrapped_payload`
       ╭▸ 
    24 │ select payload as p from documents group by p;
       │                                             ━
       │
       ╰ note: field `data` of type `payload` has type `json`, which has no equality operator
    ");
}

#[test]
fn supported_composite_grouping_equality() {
    assert_snapshot!(check("
create type payload as (
  id int,
  data jsonb
);
create type nested_payload as (
  items payload[]
);
create domain wrapped_payload as nested_payload;
create table documents (payload wrapped_payload);

select null::payload group by 1;

select null::wrapped_payload group by 1;

select array[null::wrapped_payload] group by 1;

select documents from documents group by 1;

select row(null::json) group by 1;

create type custom_payload as (
  data json
);
create function payload_eq(custom_payload, custom_payload) returns bool
  language sql
  as 'select true';
create operator = (
  leftarg = custom_payload,
  rightarg = custom_payload,
  function = payload_eq
);
create operator class payload_ops
  default for type custom_payload
  using btree as operator 3 = (custom_payload, custom_payload);

select null::custom_payload group by 1;

select array[null::custom_payload] group by 1;
"), @"no diagnostics");
}

#[test]
fn aggregate_and_window_outputs_in_group_by() {
    assert_snapshot!(check("
create table t (a int);

select count(*) from t group by 1;

select count(*) as n from t group by n;

select count(*) + 1 as n from t group by ((n));

select row_number() over () from t group by 1;

select rank() over () as n from t group by n;

select row_number() over () + 1 as n from t group by cube (n);

select count(*) as n, rank() over () as r
from t
group by grouping sets ((n), (r));

select a, (select sum(t.a)) as n from t group by n;

select count(*) from t group by rollup (1);

create table pair (
  a int,
  b int
);

select (any_value(pair)).* from pair group by 2;

select (any_value(pair) over ()).* from pair group by 1;
"), @"
    error: aggregates are not allowed in `group by`
      ╭▸ 
    4 │ select count(*) from t group by 1;
      ╰╴                                ━
    error: aggregates are not allowed in `group by`
      ╭▸ 
    6 │ select count(*) as n from t group by n;
      ╰╴                                     ━
    error: aggregates are not allowed in `group by`
      ╭▸ 
    8 │ select count(*) + 1 as n from t group by ((n));
      ╰╴                                           ━
    error: window functions are not allowed in `group by`
       ╭▸ 
    10 │ select row_number() over () from t group by 1;
       ╰╴                                            ━
    error: window functions are not allowed in `group by`
       ╭▸ 
    12 │ select rank() over () as n from t group by n;
       ╰╴                                           ━
    error: window functions are not allowed in `group by`
       ╭▸ 
    14 │ select row_number() over () + 1 as n from t group by cube (n);
       ╰╴                                                           ━
    error: aggregates are not allowed in `group by`
       ╭▸ 
    18 │ group by grouping sets ((n), (r));
       ╰╴                         ━
    error: window functions are not allowed in `group by`
       ╭▸ 
    18 │ group by grouping sets ((n), (r));
       ╰╴                              ━
    error: aggregates are not allowed in `group by`
       ╭▸ 
    20 │ select a, (select sum(t.a)) as n from t group by n;
       ╰╴                                                 ━
    error: aggregates are not allowed in `group by`
       ╭▸ 
    22 │ select count(*) from t group by rollup (1);
       ╰╴                                        ━
    error: aggregates are not allowed in `group by`
       ╭▸ 
    29 │ select (any_value(pair)).* from pair group by 2;
       ╰╴                                              ━
    error: window functions are not allowed in `group by`
       ╭▸ 
    31 │ select (any_value(pair) over ()).* from pair group by 1;
       ╰╴                                                      ━
    ");
}

#[test]
fn valid_grouping_output_references() {
    assert_snapshot!(check("
create table t (a int);

select count(*) from t order by 1;

select row_number() over () as n from t order by n;

select count(*) as a from t group by a;

select rank() over () as a from t group by a;

select (select count(*) from t) as n group by n;

select (select rank() over () from t limit 1) as n group by 1;

select n from (select count(*) as n from t) s group by 1;

select s.* from (select count(*) as n from t) s group by 1;

select s.* from (select rank() over () as n from t) s group by n;

select a, count(*) from t group by 1;

select a, count(*) from t group by a;

select distinct on (1) count(*) from t order by 1;
"), @"no diagnostics");
}
