use insta::assert_snapshot;
use squawk_syntax::SourceFile;

use super::check;

#[test]
fn recursive_query_clauses() {
    assert_snapshot!(check("
with recursive r(n) as (
  select 1
  union all
  select n + 1 from r where n < 3
  order by 1
)
select * from r;
with recursive r(n) as (
  select 1 union all select max(n) from r
)
select * from r;
with recursive r(n) as (
  select 1 union all select (select max(n)) from r
)
select * from r;
with recursive r(n) as (
  select 1
  union all
  select n + 1 from r where n < 3
  offset 1
)
select * from r;
with recursive w(n) as (
  select 1
  union all
  select n + 1 from w
  limit 3
)
select * from w;
with recursive r(n) as (
  select 1 union all select n + 1 from r where n < 3
)
cycle n set c to 1 default 'x' using p
select * from r;
"), @"
    error: recursive query `r` must not use `order by`
      ╭▸ 
    6 │   order by 1
      ╰╴  ━━━━━━━━━━
    error: recursive query `r` must not use aggregate functions in its recursive term
       ╭▸ 
    10 │   select 1 union all select max(n) from r
       ╰╴                            ━━━━━━
    error: recursive query `r` must not use aggregate functions in its recursive term
       ╭▸ 
    14 │   select 1 union all select (select max(n)) from r
       ╰╴                                    ━━━━━━
    error: recursive query `r` must not use `offset`
       ╭▸ 
    21 │   offset 1
       ╰╴  ━━━━━━━━
    error: recursive query `w` must not use `limit`
       ╭▸ 
    28 │   limit 3
       ╰╴  ━━━━━━━
    error: invalid input value `x` for type `int4`
       ╭▸ 
    34 │ cycle n set c to 1 default 'x' using p
       ╰╴                           ━━━
    ");
}
use crate::file::{FileId, FileIndex, InFile};
use crate::semantic_index_builder::SemanticIndexBuilder;

#[test]
fn cte_unknown_column() {
    assert_snapshot!(check("
with t as (select 1 a)
select a, b from t;
"), @"
    error: cannot find column `b`
      ╭▸ 
    3 │ select a, b from t;
      │           ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    3 - select a, b from t;
    3 + select a, a from t;
      ╰╴
    ");
}

#[test]
fn cte_all_columns_found() {
    assert_snapshot!(check("
with t as (select 1 a, 2 as b)
select a, b, t.a from t;
"), @"no diagnostics");
}

#[test]
fn cte_column_list_renames() {
    assert_snapshot!(check("
with t(x, y) as (select 1 a, 2 b)
select x, y, a from t;
"), @"
    error: cannot find column `a`
      ╭▸ 
    3 │ select x, y, a from t;
      │              ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    3 - select x, y, a from t;
    3 + select x, y, x from t;
      ╰╴
    ");
}

#[test]
fn recursive_cte() {
    assert_snapshot!(check("
with recursive t(n) as (select 1 union all select n + 1 from t where n < 10)
select n, m from t;
"), @"
    error: cannot find column `m`
      ╭▸ 
    3 │ select n, m from t;
      │           ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    3 - select n, m from t;
    3 + select n, n from t;
      ╰╴
    ");
}

#[test]
fn recursive_cte_columns_from_non_recursive_term() {
    assert_snapshot!(check("
with recursive t as (select 1 as n union all select n + 1 from t where nope < 10)
select n, m from t;
"), @"
    error: cannot find column `nope`
      ╭▸ 
    2 │ with recursive t as (select 1 as n union all select n + 1 from t where nope < 10)
      ╰╴                                                                       ━━━━
    error: cannot find column `m`
      ╭▸ 
    3 │ select n, m from t;
      │           ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    3 - select n, m from t;
    3 + select n, n from t;
      ╰╴
    ");
}

#[test]
fn recursive_cte_columns_in_nested_subquery() {
    assert_snapshot!(check("
with recursive t as (
  select x as n from (select 1 x union select 2) s
  union all
  select n + 1 from t where n < 10
)
select n, x from t;
"), @"
    error: cannot find column `x`
      ╭▸ 
    7 │ select n, x from t;
      │           ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    7 - select n, x from t;
    7 + select n, n from t;
      ╰╴
    ");
}

#[test]
fn recursive_cte_parenthesized_body() {
    assert_snapshot!(check("
with recursive t as ((select 1 as n union all select n + 1 from t where nope < 10))
select n from t;
"), @"
    error: cannot find column `nope`
      ╭▸ 
    2 │ with recursive t as ((select 1 as n union all select n + 1 from t where nope < 10))
      ╰╴                                                                        ━━━━
    ");
}

#[test]
fn cte_parenthesized_body() {
    assert_snapshot!(check("
with t as (((select 1 a)))
select a, b from t;
"), @"
    error: cannot find column `b`
      ╭▸ 
    3 │ select a, b from t;
      │           ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    3 - select a, b from t;
    3 + select a, a from t;
      ╰╴
    ");
}

#[test]
fn cte_search_cycle_columns() {
    assert_snapshot!(check("
with recursive t(n) as (select 1 union all select n + 1 from t)
search depth first by n, m set ord
cycle n, x set is_cycle using path
select n, ord, is_cycle, path, z from t;
"), @"
    error: cannot find column `m`
      ╭▸ 
    3 │ search depth first by n, m set ord
      ╰╴                         ━
    error: cannot find column `x`
      ╭▸ 
    4 │ cycle n, x set is_cycle using path
      ╰╴         ━
    error: cannot find column `z`
      ╭▸ 
    5 │ select n, ord, is_cycle, path, z from t;
      │                                ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    5 - select n, ord, is_cycle, path, z from t;
    5 + select n, ord, is_cycle, path, n from t;
      ╰╴
    ");
}

#[test]
fn cycle_mark_type_mismatch() {
    assert_snapshot!(check("
with recursive c as (
  select 1 as x union all select x + 1 from c where x < 3
)
cycle x set y to true default 0 using p
select y from c;

with recursive c as (
  select 1 as x union all select x + 1 from c where x < 3
)
cycle x set y to 1 default bigint '0' using p
select y + 1 from c;
"), @"
    error: mismatched types in `cycle`
      ╭▸ 
    5 │ cycle x set y to true default 0 using p
      │                               ━
      │
      ╰ note: expected `bool`, found `int4`
    ");
}

#[test]
fn duplicate_column_names_are_ambiguous() {
    assert_snapshot!(check("
with t as (select 1 a, 2 a)
select a from t;
with t as (select 1 a, 2 a)
select t.a from t;
with t as (select 1 a, 2 a)
select * from t;
with a as (select 1 id), b as (select 2 id)
select id from (select * from a join b using (id)) s;
"), @"
    error: column `a` is ambiguous
      ╭▸ 
    3 │ select a from t;
      ╰╴       ━
    error: column `a` is ambiguous
      ╭▸ 
    5 │ select t.a from t;
      ╰╴         ━
    ");
}

#[test]
fn duplicate_cte_name() {
    assert_snapshot!(check("
with x as (select 1), x as (select 2) select 1;
with recursive x as (select 1), x as (select 2) select 1;
with x as (select 1) select 1 from (with x as (select 2) select 1) s;
"), @"
    error: `with` query `x` specified more than once
      ╭▸ 
    2 │ with x as (select 1), x as (select 2) select 1;
      ╰╴                      ━
    error: `with` query `x` specified more than once
      ╭▸ 
    3 │ with recursive x as (select 1), x as (select 2) select 1;
      ╰╴                                ━
    ");
}

#[test]
fn cte_column_count_mismatch() {
    assert_snapshot!(check("
with x (a, b) as (select 1) select * from x;
with recursive r (n, m) as (select 1 union all select n + 1 from r) select * from r;
with x (a) as (select 1, 2) select * from x;
with x (a, b) as (select * from missing) select * from x;
"), @"
    error: `with` query `x` has 1 column but 2 column names were specified
      ╭▸ 
    2 │ with x (a, b) as (select 1) select * from x;
      ╰╴           ━
    error: `with` query `r` has 1 column but 2 column names were specified
      ╭▸ 
    3 │ with recursive r (n, m) as (select 1 union all select n + 1 from r) select * from r;
      ╰╴                     ━
    error: cannot find relation `missing`
      ╭▸ 
    5 │ with x (a, b) as (select * from missing) select * from x;
      ╰╴                                ━━━━━━━
    ");
}

#[test]
fn similar_cte_qualifier() {
    assert_snapshot!(check("
with orders as (select 1 id)
select ordrs.id from orders;
with orders as (select 1 id)
select (select ordrs.id) from orders;
"), @"
    error: table `ordrs` is not in the `from` clause
      ╭▸ 
    3 │ select ordrs.id from orders;
      │        ━━━━━
      ╰╴
    help: a relation with a similar name exists
      ╭╴
    3 │ select orders.id from orders;
      ╰╴          +
    error: table `ordrs` is not in the `from` clause
      ╭▸ 
    5 │ select (select ordrs.id) from orders;
      │                ━━━━━
      ╰╴
    help: a relation with a similar name exists
      ╭╴
    5 │ select (select orders.id) from orders;
      ╰╴                  +
    ");
}

#[test]
fn similar_cte_qualifier_skips_entries_in_from() {
    assert_snapshot!(check("
with orders as (select 1 id), items as (select 1 id)
select orders.id from (orders join items using (id)) as orders_items;
with orders as (select 1 id)
select orders.id from orders as orders2;
"), @"
    error: table `orders` is not in the `from` clause
      ╭▸ 
    3 │ select orders.id from (orders join items using (id)) as orders_items;
      ╰╴       ━━━━━━
    error: table `orders` is not in the `from` clause
      ╭▸ 
    5 │ select orders.id from orders as orders2;
      ╰╴       ━━━━━━
    ");
}

#[test]
fn cte_forward_reference() {
    assert_snapshot!(check("
with a as (
  select * from b
),
b as (
  select 1 x
)
select * from a;
"), @"
    error: cannot find relation `b`
      ╭▸ 
    3 │   select * from b
      │                 ━
      ╰╴
    help: to reference `b`, mark the `with` clause as `recursive`
      ╭╴
    2 │ with recursive a as (
      ╰╴     +++++++++
    ");
}

#[test]
fn cte_self_reference_without_recursive() {
    assert_snapshot!(check("
with t as (
  select 1 x union all select x + 1 from t where x < 3
)
select * from t;
"), @"
    error: cannot find relation `t`
      ╭▸ 
    3 │   select 1 x union all select x + 1 from t where x < 3
      │                                          ━
      ╰╴
    help: to reference `t`, mark the `with` clause as `recursive`
      ╭╴
    2 │ with recursive t as (
      ╰╴     +++++++++
    ");
}

#[test]
fn cte_forward_reference_in_nested_with() {
    assert_snapshot!(check("
with a as (
  with c as (
    select * from b
  )
  select * from c
),
b as (
  select 1 x
)
select * from a;
"), @"
    error: cannot find relation `b`
      ╭▸ 
    4 │     select * from b
      │                   ━
      ╰╴
    help: to reference `b`, mark the `with` clause as `recursive`
      ╭╴
    2 │ with recursive a as (
      ╰╴     +++++++++
    ");
}

#[test]
fn cte_forward_reference_schema_qualified() {
    assert_snapshot!(check("
with a as (
  select * from public.b
),
b as (
  select 1 x
)
select * from a;
"), @"
    error: cannot find relation `b`
      ╭▸ 
    3 │   select * from public.b
      ╰╴                       ━
    ");
}

#[test]
fn cte_forward_reference_long_name_truncated() {
    assert_snapshot!(check("
with a as (
  select * from bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb_one
),
bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb_two as (
  select 1 x
)
select * from a;
"), @"
    error: cannot find relation `bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb`
      ╭▸ 
    3 │   select * from bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb_one
      │                 ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
      ╰╴
    help: to reference `bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb`, mark the `with` clause as `recursive`
      ╭╴
    2 │ with recursive a as (
      ╰╴     +++++++++
    ");
}

#[test]
fn cte_mutual_recursion() {
    assert_snapshot!(check("
with recursive a as (
  select 1 as x union all select x from b
),
b as (
  select x from a
)
select x from a;
with recursive a as (
  select x from a
)
select x from a;"), @"
    error: mutual recursion between `with` queries is not supported
      ╭▸ 
    2 │   with recursive a as (
      │ ┏━━━━━━━━━━━━━━━━┛
    3 │ ┃   select 1 as x union all select x from b
    4 │ ┃ ),
      ╰╴┗━┛
    error: recursive query `a` must be a `union` of a non-recursive term and a recursive term
       ╭▸ 
    10 │   select x from a
       ╰╴  ━━━━━━━━━━━━━━━
    ");
}

#[test]
fn recursive_cte_type_mismatch() {
    assert_snapshot!(check("
with recursive r (n) as (
  select 1::int
  union all
  select n + 1::bigint from r
)
select * from r;
with recursive r (n, m) as (
  select 1, 'a'::text
  union all
  select n + 1, m || 'x' from r where n < 3
)
select * from r;
with recursive r (n) as (
  select 1
  union all
  select n + 1.5 from r where n < 3
)
select * from r;
with recursive r (n) as (
  select 'a'
  union all
  select n || 'b' from r where length(n) < 3
)
select * from r;
"), @"
    error: mismatched types for column 1 of recursive query `r`
      ╭▸ 
    3 │   select 1::int
      │          ━━━━━━
      │
      ├ note: expected `int8`, found `int4` in the non-recursive term
      ╰ help: cast the output of the non-recursive term to the overall type
    error: mismatched types for column 1 of recursive query `r`
       ╭▸ 
    15 │   select 1
       │          ━
       │
       ├ note: expected `numeric`, found `int4` in the non-recursive term
       ╰ help: cast the output of the non-recursive term to the overall type
    ");
}

#[test]
fn nested_recursive_cte_recovery_doesnt_panic() {
    let sql = r#"(with RECURSIVE n with recursive"d"from ONLY("")e""""""n select,:"#;
    let parse = SourceFile::parse(sql);
    let mut builder = SemanticIndexBuilder::new();
    builder.add_file(InFile::new(
        FileId::File(FileIndex::from_raw(0)),
        &parse.tree(),
    ));
    builder.build();
}

#[test]
fn cycle_column_in_recursive_term() {
    assert_snapshot!(check("
with recursive r as (
  select 0 as x
  union all
  select (x + 1) % 10 from r where not is_cycle
) cycle x set is_cycle using path
select * from r;
"), @"no diagnostics");
}

#[test]
fn search_cycle_star_in_recursive_term() {
    assert_snapshot!(check("
with recursive a as (
  select 1 as b union all select * from a where b < 2
)
cycle b set c using p
select * from a;

with recursive a as (
  select 1 as b union all select a.* from a
)
cycle b set c using p
select b, c, p from a;

with recursive a as (
  select 1 as b union all select * from a where b < 0
)
search depth first by b set ord
select * from a;
"), @"no diagnostics");
}

#[test]
fn search_cycle_star_in_nested_query() {
    assert_snapshot!(check("
with recursive a as (
  select 1 as b union all select * from a where b < 2
)
cycle b set c using p
select x from (select * from a) s (x);

with recursive a as (
  select 1 as b union all select * from a where b < 2
)
cycle b set c using p,
d as (
  select * from a
)
select x from d as d (x);

with recursive a as (
  select 1 as b union all select * from a where b < 2
)
cycle b set c using p
select x from (select * from a union all select * from a) s (x);

with recursive a as (
  select 1 as b union all select * from a where b < 2
)
cycle b set c using p
select x from (select * from a) s (x, y);
"), @"
    error: table `s` has 1 column but 2 column names were specified
       ╭▸ 
    27 │ select x from (select * from a) s (x, y);
       ╰╴                                      ━
    ");
}

#[test]
fn recursive_union_requires_hashable_equality() {
    assert_snapshot!(check("
create table j (
  a json,
  i int
);
create type moneyrange as range (subtype = money);

with recursive r(a) as (
  select '{}'::json union select a from r where false
)
select * from r;
with recursive r(i, a) as (
  select 1, '{}'::json union select i, a from r where false
)
select * from r;
with recursive r(v) as (
  select b'1'::varbit union select v from r where false
)
select * from r;
with recursive r(x) as (
  select 1::money union select x from r where false
)
select * from r;
with recursive r(x) as (
  select moneyrange(1::money, 2::money) union select x from r where false
)
select * from r;
with recursive r(x) as (
  select moneymultirange(moneyrange(1::money, 2::money))
  union
  select x from r where false
)
select * from r;

with recursive r(a) as (
  select '{}'::json union all select a from r where false
)
select * from r;
with recursive r(v) as (
  select b'1'::varbit union all select v from r where false
)
select * from r;
with recursive r(m) as (
  select '01:02:03:04:05:06'::macaddr8 union select m from r where false
)
select * from r;
with recursive r(x) as (
  select '(1,2)'::tid union select x from r where false
)
select * from r;
with recursive r(x) as (
  select '[1,2)'::int4range union select x from r where false
)
select * from r;

with recursive r(x) as (
  select 1::money union select 2::money
)
select * from r;
with recursive s(y) as (
  select 1 union select y + 1 from s where y < 2
),
r(x) as (
  select 1::money union select 2::money from s
)
select * from r;

with recursive r(x) as (
  select 1::money union select x from r where false
)
select 1;
with recursive r(x) as (
  select 1::money union select x from r where false
),
s as (
  select * from r
)
select 1;
"), @"
    error: cannot use `union` with type `json`
      ╭▸ 
    9 │   select '{}'::json union select a from r where false
      │                     ━━━━━
      │
      ╰ note: type `json` has no equality operator
    error: cannot use `union` with type `json`
       ╭▸ 
    13 │   select 1, '{}'::json union select i, a from r where false
       │                        ━━━━━
       │
       ╰ note: type `json` has no equality operator
    error: cannot use type `varbit` in a recursive `union`
       ╭▸ 
    17 │   select b'1'::varbit union select v from r where false
       │                       ━━━━━
       │
       ╰ note: type `varbit` has no hashable equality operator
    error: cannot use type `money` in a recursive `union`
       ╭▸ 
    21 │   select 1::money union select x from r where false
       │                   ━━━━━
       │
       ╰ note: type `money` has no hashable equality operator
    error: cannot use type `moneyrange` in a recursive `union`
       ╭▸ 
    25 │   select moneyrange(1::money, 2::money) union select x from r where false
       │                                         ━━━━━
       │
       ╰ note: type `money` has no hashable equality operator
    error: cannot use type `moneymultirange` in a recursive `union`
       ╭▸ 
    30 │   union
       │   ━━━━━
       │
       ╰ note: type `money` has no hashable equality operator
    error: cannot use type `money` in a recursive `union`
       ╭▸ 
    73 │   select 1::money union select x from r where false
       │                   ━━━━━
       │
       ╰ note: type `money` has no hashable equality operator
    ");
}

#[test]
fn recursive_cte_typmod_mismatch() {
    assert_snapshot!(check("
create table t (
  v varchar(5),
  s text
);

with recursive r(x) as (
  select 'a'::varchar(1) union all select x || 'b' from r where false
)
select * from r;
with recursive r(x) as (
  select 1::numeric(5, 2) union all select x + 1 from r where false
)
select * from r;

with recursive r(x) as (
  select 'a'::varchar(1) union all select x from r where false
)
select * from r;
with recursive r(x) as (
  select v from t union all select x from r where false
)
select * from r;
with recursive r(x) as (
  select v from t union all select (x || 'b')::varchar(5) from r where false
)
select * from r;
with recursive r(x) as (
  select s from t union all select x || 'b' from r where false
)
select * from r;
with recursive r(x) as (
  select 'a'::varchar(1) union all select 'bb'::varchar(1) from r where false
)
select * from r;
with recursive r(x) as (
  select v from t union all select v from t, r where false
)
select * from r;
"), @"
    error: mismatched types for column 1 of recursive query `r`
      ╭▸ 
    8 │   select 'a'::varchar(1) union all select x || 'b' from r where false
      │          ━━━━━━━━━━━━━━━
      │
      ├ note: expected `varchar`, found `varchar(1)` in the non-recursive term
      ╰ help: cast the output of the non-recursive term to the overall type
    error: mismatched types for column 1 of recursive query `r`
       ╭▸ 
    12 │   select 1::numeric(5, 2) union all select x + 1 from r where false
       │          ━━━━━━━━━━━━━━━━
       │
       ├ note: expected `numeric`, found `numeric(5, 2)` in the non-recursive term
       ╰ help: cast the output of the non-recursive term to the overall type
    ");
}

#[test]
fn recursive_cte_untyped_non_recursive_term() {
    assert_snapshot!(check("
with recursive c(id, n) as (
  select 1, null union all select id + 1, id from c where id < 3
)
select * from c;

with recursive c(id, n) as (
  select 1, 'a' union all select id + 1, n from c where id < 3
)
select * from c;

with recursive c(id, n) as (
  select 1, 'a' union all select id + 1, 'b' from c where id < 3
)
select * from c;

with recursive c(id, n) as (
  select 1, null union all select id + 1, null from c where id < 3
)
select * from c;
"), @"
    error: mismatched types for column 2 of recursive query `c`
      ╭▸ 
    3 │   select 1, null union all select id + 1, id from c where id < 3
      │             ━━━━
      │
      ├ note: expected `int4`, found `text` in the non-recursive term
      ╰ help: cast the output of the non-recursive term to the overall type
    ");
}

#[test]
fn recursive_union_range_domain() {
    assert_snapshot!(check("
create domain d as int4range;
create table t (a d);
with recursive r as (
  select a from t union select a from r
)
select * from r;

select a from t group by a;
"), @"
    error: cannot use type `d` in a recursive `union`
      ╭▸ 
    5 │   select a from t union select a from r
      │                   ━━━━━
      │
      ╰ note: type `d` has no hashable equality operator
    ");
}

#[test]
fn nested_data_modifying_cte() {
    assert_snapshot!(check("
create table t (a int);

select * from (with d as (delete from t returning a) select * from d) s;
select (with d as (delete from t returning a) select a from d);
insert into t with d as (delete from t returning a) select * from d;

with d as (delete from t returning a) select * from d;
with d as (delete from t returning a) insert into t select * from d;
explain with d as (delete from t returning a) select * from d;
"), @"
    error: `with` queries that modify data must be at the top level
      ╭▸ 
    4 │ select * from (with d as (delete from t returning a) select * from d) s;
      │                     ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: move this `with` query to the outermost statement
    error: `with` queries that modify data must be at the top level
      ╭▸ 
    5 │ select (with d as (delete from t returning a) select a from d);
      │              ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: move this `with` query to the outermost statement
    error: `with` queries that modify data must be at the top level
      ╭▸ 
    6 │ insert into t with d as (delete from t returning a) select * from d;
      │                    ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ help: move this `with` query to the outermost statement
    ");
}

#[test]
fn cte_without_returning() {
    assert_snapshot!(check("
create table t (a int, b text);

with w as (insert into t values (1)) select * from w;
with w as (delete from t) select count(*) from w;
with w as (insert into t values (1)) select * from t where a in (select a from w);

with w as (insert into t values (1) returning a) select * from w;
with w as (insert into t values (1)) select 1;
"), @"
    error: `with` query `w` does not have a `returning` clause
      ╭▸ 
    4 │ with w as (insert into t values (1)) select * from w;
      │                                                    ━
      │
      ╰ help: add a `returning` clause to the `with` query
    error: `with` query `w` does not have a `returning` clause
      ╭▸ 
    5 │ with w as (delete from t) select count(*) from w;
      │                                                ━
      │
      ╰ help: add a `returning` clause to the `with` query
    error: `with` query `w` does not have a `returning` clause
      ╭▸ 
    6 │ with w as (insert into t values (1)) select * from t where a in (select a from w);
      │                                                                                ━
      │
      ╰ help: add a `returning` clause to the `with` query
    ");
}

#[test]
fn recursive_cte_form() {
    assert_snapshot!(check("
with recursive r(n) as (select 1 union all select n from r except select 1) select * from r;
with recursive r(n) as (select n + 1 from r) select * from r;

with recursive r(n) as (select 1 union all select n + 1 from r where n < 3) select * from r;
with recursive r(n) as (select 1) select * from r;
"), @"
    error: recursive query `r` must be a `union` of a non-recursive term and a recursive term
      ╭▸ 
    2 │ with recursive r(n) as (select 1 union all select n from r except select 1) select * from r;
      ╰╴                        ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: recursive query `r` must be a `union` of a non-recursive term and a recursive term
      ╭▸ 
    3 │ with recursive r(n) as (select n + 1 from r) select * from r;
      ╰╴                        ━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn recursive_reference_position() {
    assert_snapshot!(check("
with recursive r(n) as (select 1 union all select (select n from r)) select * from r;
with recursive r(n) as (select 1 union all select r.n from r, r r2) select * from r;
with recursive r(n) as (select 1 union all select r.n from generate_series(1, 2) g left join r on true) select * from r;
with recursive r(n) as (select n from r union all select 1) select * from r;

with recursive r(n) as (select 1 union all select r.n from r left join generate_series(1, 2) g on true where r.n < 3) select * from r;
"), @"
    error: recursive query `r` must not be referenced within a subquery
      ╭▸ 
    2 │ with recursive r(n) as (select 1 union all select (select n from r)) select * from r;
      ╰╴                                                                 ━
    error: recursive query `r` must not be referenced more than once
      ╭▸ 
    3 │ with recursive r(n) as (select 1 union all select r.n from r, r r2) select * from r;
      ╰╴                                                              ━━━━
    error: recursive query `r` must not be referenced within an outer join
      ╭▸ 
    4 │ with recursive r(n) as (select 1 union all select r.n from generate_series(1, 2) g left join r on true) select * from r;
      ╰╴                                                                                             ━
    error: recursive query `r` must not be referenced within its non-recursive term
      ╭▸ 
    5 │ with recursive r(n) as (select n from r union all select 1) select * from r;
      ╰╴                                      ━
    ");
}

#[test]
fn mutual_recursion() {
    assert_snapshot!(check("
with recursive a(x) as (select 1 union all select x from b),
               b(x) as (select 1 union all select x from a)
select * from a;

with recursive a(x) as (select 1 union all select x from a where x < 3),
               b(x) as (select x from a)
select * from b;
"), @"
    error: mutual recursion between `with` queries is not supported
      ╭▸ 
    2 │ with recursive a(x) as (select 1 union all select x from b),
      ╰╴               ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn search_cycle_column_conflicts() {
    assert_snapshot!(check("
with recursive w(n) as (select 1 union all select n + 1 from w where n < 3) cycle n set m using m select * from w;
with recursive r(n) as (select 1 union all select n + 1 from r where n < 3)
  search depth first by n set x
  cycle n set x using p
select * from r;

with recursive w(n) as (select 1 union all select n + 1 from w where n < 3) cycle n set m using p select * from w;
"), @"
    error: cycle mark column and cycle path column have the same name
      ╭▸ 
    2 │ with recursive w(n) as (select 1 union all select n + 1 from w where n < 3) cycle n set m using m select * from w;
      ╰╴                                                                                                ━
    error: search sequence column and cycle mark column have the same name
      ╭▸ 
    5 │   cycle n set x using p
      ╰╴              ━
    ");
}
