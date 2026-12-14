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
