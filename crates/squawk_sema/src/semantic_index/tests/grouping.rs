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
    error: type `box` does not support equality for grouping
      ╭▸ 
    2 │ select '(0,0),(2,1)'::box group by 1;
      ╰╴                                   ━
    error: type `box` does not support equality for grouping
      ╭▸ 
    9 │ select b as shape from shapes group by shape;
      ╰╴                                       ━━━━━
    error: type `box` does not support equality for grouping
       ╭▸ 
    11 │ select b from shapes group by b;
       ╰╴                              ━
    error: type `box` does not support equality for grouping
       ╭▸ 
    13 │ select 1 from shapes group by b::box;
       ╰╴                              ━━━━━━
    error: type `box` does not support equality for grouping
       ╭▸ 
    15 │ select 1 from shapes group by rollup (b);
       ╰╴                                      ━
    error: type `box` does not support equality for grouping
       ╭▸ 
    17 │ select 1 from shapes group by cube (b);
       ╰╴                                    ━
    error: type `box` does not support equality for grouping
       ╭▸ 
    19 │ select 1 from shapes group by grouping sets ((b), ());
       ╰╴                                             ━━━
    error: type `box` does not support equality for grouping
       ╭▸ 
    21 │ select 1 from shapes group by (b, j);
       ╰╴                               ━
    error: type `json` does not support equality for grouping
       ╭▸ 
    21 │ select 1 from shapes group by (b, j);
       ╰╴                                  ━
    error: type `box[]` does not support equality for grouping
       ╭▸ 
    23 │ select array[b] from shapes group by 1;
       ╰╴                                     ━
    error: type `shape` does not support equality for grouping
       ╭▸ 
    27 │ select null::shape group by 1;
       ╰╴                            ━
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
    error: type `payload` does not support equality for grouping
       ╭▸ 
    14 │ select null::payload group by 1;
       ╰╴                              ━
    error: type `nested_payload` does not support equality for grouping
       ╭▸ 
    16 │ select null::nested_payload group by 1;
       ╰╴                                     ━
    error: type `wrapped_payload` does not support equality for grouping
       ╭▸ 
    18 │ select null::wrapped_payload group by 1;
       ╰╴                                      ━
    error: type `payload[]` does not support equality for grouping
       ╭▸ 
    20 │ select array[null::payload] group by 1;
       ╰╴                                     ━
    error: type `documents` does not support equality for grouping
       ╭▸ 
    22 │ select documents from documents group by 1;
       ╰╴                                         ━
    error: type `wrapped_payload` does not support equality for grouping
       ╭▸ 
    24 │ select payload as p from documents group by p;
       ╰╴                                            ━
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
