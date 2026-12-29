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
"), @"
    error: `group by` cannot be implemented for these types
       ╭▸ 
    37 │ select null::custom_payload group by 1;
       │                                      ━
       │
       ├ note: grouping needs every key to be sortable or every key to be hashable
       ╰ note: `custom_payload` can neither be sorted nor hashed
    error: `group by` cannot be implemented for these types
       ╭▸ 
    39 │ select array[null::custom_payload] group by 1;
       │                                             ━
       │
       ├ note: grouping needs every key to be sortable or every key to be hashable
       ╰ note: `custom_payload[]` can neither be sorted nor hashed
    ");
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

#[test]
fn missing_equality_and_ordering_operators() {
    assert_snapshot!(check(r#"
create table t (
  a json,
  b int,
  c box,
  d json[],
  p point
);
create type pr as (
  x int,
  j json
);
create table r (v pr);

select distinct a from t;
select distinct on (a) a from t;
select distinct c, d from t;
select distinct * from r;
select a from t union select a from t;
select b, a from t intersect select b, a from t;
select a from t except distinct select a from t;
select count(*) over (partition by a) from t;
select count(*) over (order by a) from t;
select a from t order by a;
select b from t order by a desc;
select a from t order by 1;
select v from r order by v;
select p from t order by p nulls first;
select array_agg(a order by a) from t;

select distinct on (b) a from t order by b;
select a from t union all select a from t;
select a from t order by a using <;
select distinct b, 'x' from t;
select 'a' as x order by x;
select 'a' union select 'b';
select distinct array[b] from t order by 1;
select (b, b) from t order by 1;
"#), @"
    error: cannot use `distinct` with type `json`
       ╭▸ 
    15 │ select distinct a from t;
       │                 ━
       │
       ╰ note: type `json` has no equality operator
    error: cannot use `distinct` with type `json`
       ╭▸ 
    16 │ select distinct on (a) a from t;
       │                     ━
       │
       ╰ note: type `json` has no equality operator
    error: cannot use `distinct` with type `box`
       ╭▸ 
    17 │ select distinct c, d from t;
       │                 ━
       │
       ╰ note: type `box` has no equality operator
    error: cannot use `distinct` with type `json[]`
       ╭▸ 
    17 │ select distinct c, d from t;
       │                    ━
       │
       ╰ note: type `json` has no equality operator
    error: cannot use `distinct` with type `pr`
       ╭▸ 
    18 │ select distinct * from r;
       │        ━━━━━━━━
       │
       ╰ note: field `j` of type `pr` has type `json`, which has no equality operator
    error: cannot use `union` with type `json`
       ╭▸ 
    19 │ select a from t union select a from t;
       │                 ━━━━━
       │
       ╰ note: type `json` has no equality operator
    error: cannot use `intersect` with type `json`
       ╭▸ 
    20 │ select b, a from t intersect select b, a from t;
       │                    ━━━━━━━━━
       │
       ╰ note: type `json` has no equality operator
    error: cannot use `except` with type `json`
       ╭▸ 
    21 │ select a from t except distinct select a from t;
       │                 ━━━━━━━━━━━━━━━
       │
       ╰ note: type `json` has no equality operator
    error: cannot partition by type `json`
       ╭▸ 
    22 │ select count(*) over (partition by a) from t;
       │                                    ━
       │
       ╰ note: type `json` has no ordering operator
    error: cannot order by type `json`
       ╭▸ 
    23 │ select count(*) over (order by a) from t;
       │                                ━
       │
       ╰ note: type `json` has no ordering operator
    error: cannot order by type `json`
       ╭▸ 
    24 │ select a from t order by a;
       │                          ━
       │
       ╰ note: type `json` has no ordering operator
    error: cannot order by type `json`
       ╭▸ 
    25 │ select b from t order by a desc;
       │                          ━
       │
       ╰ note: type `json` has no ordering operator
    error: cannot order by type `json`
       ╭▸ 
    26 │ select a from t order by 1;
       │                          ━
       │
       ╰ note: type `json` has no ordering operator
    error: cannot order by type `pr`
       ╭▸ 
    27 │ select v from r order by v;
       │                          ━
       │
       ╰ note: field `j` of type `pr` has type `json`, which has no ordering operator
    error: cannot order by type `point`
       ╭▸ 
    28 │ select p from t order by p nulls first;
       │                          ━
       │
       ╰ note: type `point` has no ordering operator
    error: cannot order by type `json`
       ╭▸ 
    29 │ select array_agg(a order by a) from t;
       │                             ━
       │
       ╰ note: type `json` has no ordering operator
    error: cannot find operator `json < json`
       ╭▸ 
    33 │ select a from t order by a using <;
       │                                  ━
       │
       ╰ help: consider adding explicit type casts
    ");
}

#[test]
fn group_by_mixed_sort_and_hash_types() {
    assert_snapshot!(check("
create table t (
  a money,
  b xid,
  c int
);

select count(*) from t group by a, b;

select count(*) from t group by a, c;

select count(*) from t group by b, c;
"), @"
    error: `group by` cannot be implemented for these types
      ╭▸ 
    8 │ select count(*) from t group by a, b;
      │                                 ━━━━
      │
      ├ note: grouping needs every key to be sortable or every key to be hashable
      ╰ note: `xid` cannot be sorted and `money` cannot be hashed
    ");
}

#[test]
fn grouping_placement() {
    assert_snapshot!(check("
create table t (a int);
select a from t where grouping(a) = 0;
select grouping(a) from t group by a having grouping(a) = 0;
"), @"
    error: `grouping` is not allowed in `where`
      ╭▸ 
    3 │ select a from t where grouping(a) = 0;
      ╰╴                      ━━━━━━━━━━━
    ");
}

#[test]
fn grouping_size_limits() {
    assert_snapshot!(check("
create table t (a int, b int, c int);

select grouping(a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a) from t group by a;
select 1 from t group by cube (a, b, c, a, b, c, a, b, c, a, b, c, a);
select 1 from t group by cube (a, b, c, a, b, c, a, b, c, a, b, c), rollup (a, b);

select 1 from t group by cube (a, b, c), rollup (a, b), grouping sets ((a), (b));
"), @"
    error: `grouping` must have fewer than 32 arguments
      ╭▸ 
    4 │ select grouping(a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a) from t group by a;
      ╰╴               ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: `cube` can have at most 12 elements, found 13
      ╭▸ 
    5 │ select 1 from t group by cube (a, b, c, a, b, c, a, b, c, a, b, c, a);
      ╰╴                               ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: too many grouping sets
      ╭▸ 
    6 │ select 1 from t group by cube (a, b, c, a, b, c, a, b, c, a, b, c), rollup (a, b);
      │                          ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ note: at most 4096 grouping sets are allowed
    ");
}
