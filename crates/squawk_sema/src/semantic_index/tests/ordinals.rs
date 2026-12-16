use insta::assert_snapshot;

use super::check;

#[test]
fn ordinal_out_of_range() {
    assert_snapshot!(check("
create table t(a int, b int);
select distinct on (3) a from t group by 0, cube (1, 4) order by 2, 5;
"), @"
    error: `distinct on` position 3 is out of range
      ╭▸ 
    3 │ select distinct on (3) a from t group by 0, cube (1, 4) order by 2, 5;
      │                     ━
      │
      ╰ note: the select list has 1 column
    error: `group by` position 0 is out of range
      ╭▸ 
    3 │ select distinct on (3) a from t group by 0, cube (1, 4) order by 2, 5;
      │                                          ━
      │
      ╰ note: the select list has 1 column
    error: `group by` position 4 is out of range
      ╭▸ 
    3 │ select distinct on (3) a from t group by 0, cube (1, 4) order by 2, 5;
      │                                                      ━
      │
      ╰ note: the select list has 1 column
    error: `order by` position 2 is out of range
      ╭▸ 
    3 │ select distinct on (3) a from t group by 0, cube (1, 4) order by 2, 5;
      │                                                                  ━
      │
      ╰ note: the select list has 1 column
    error: `order by` position 5 is out of range
      ╭▸ 
    3 │ select distinct on (3) a from t group by 0, cube (1, 4) order by 2, 5;
      │                                                                     ━
      │
      ╰ note: the select list has 1 column
    ");
}

#[test]
fn ordinal_after_unknown_star_is_not_reported() {
    assert_snapshot!(check("
select * from foo order by 5;
"), @"
    error: cannot find relation `foo`
      ╭▸ 
    2 │ select * from foo order by 5;
      ╰╴              ━━━
    ");
}

#[test]
fn non_integer_constant() {
    assert_snapshot!(check("
create table t (
  a int,
  b int
);

select a from t group by 1.0;

select a from t group by 'x', a;

select a from t group by null;

select a from t order by true;

select distinct on (b'1') a from t;

select a from t group by n'x', a;
"), @"
    error: expected a column position in `group by`, found a constant
      ╭▸ 
    7 │ select a from t group by 1.0;
      │                          ━━━
      │
      ╰ help: refer to an output column by its name or integer position
    error: expected a column position in `group by`, found a constant
      ╭▸ 
    9 │ select a from t group by 'x', a;
      │                          ━━━
      │
      ╰ help: refer to an output column by its name or integer position
    error: expected a column position in `group by`, found a constant
       ╭▸ 
    11 │ select a from t group by null;
       │                          ━━━━
       │
       ╰ help: refer to an output column by its name or integer position
    error: expected a column position in `order by`, found a constant
       ╭▸ 
    13 │ select a from t order by true;
       │                          ━━━━
       │
       ╰ help: refer to an output column by its name or integer position
    error: expected a column position in `distinct on`, found a constant
       ╭▸ 
    15 │ select distinct on (b'1') a from t;
       │                     ━━━━
       │
       ╰ help: refer to an output column by its name or integer position
    ");
}
