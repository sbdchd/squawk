use insta::assert_snapshot;

use super::check;

#[test]
fn valid_array_values() {
    assert_snapshot!(check(r#"
select
  '{}'::int[],
  '{1,2,3}'::int[],
  '{{1,2},{3,4}}'::int[],
  '[0:1]={1,2}'::int[];

select '{NULL,"NULL","a,b","c\"d",e f}'::text[], '{[1:2],x=y,empty}'::text[];

select '{(1,1),(0,0);(2,2),(1,1)}'::box[];

select
  '{1.234}'::numeric(3, 2)[],
  '{t,f,null}'::bool[],
  '{"[1,2)",empty}'::int4range[];

select '{"{\"a\":1}",null}'::jsonb[];
"#), @"no diagnostics");
}

#[test]
fn invalid_array_syntax() {
    assert_snapshot!(check(r#"
select '1,2'::int[], '[1:3]'::int[], '[1:2]=1'::int[];

select '[ 1]={1}'::int[], '[1:]={1}'::int[], '[1 ]={1}'::int[];

select '{1,}'::int[], '{,1}'::int[], '{1{2}}'::int[], '{{1} {2}}'::int[];

select '{"a"b}'::text[], '{1} x'::int[], '{1,2'::int[];
"#), @r#"
    error: expected `{` or dimensions at start of array value
      ╭▸ 
    2 │ select '1,2'::int[], '[1:3]'::int[], '[1:2]=1'::int[];
      ╰╴        ━
    error: expected `=` after array dimensions
      ╭▸ 
    2 │ select '1,2'::int[], '[1:3]'::int[], '[1:2]=1'::int[];
      ╰╴                     ━━━━━━━
    error: expected `{` after `=` in array value
      ╭▸ 
    2 │ select '1,2'::int[], '[1:3]'::int[], '[1:2]=1'::int[];
      ╰╴                                            ━
    error: expected an integer after `[` in array dimensions
      ╭▸ 
    4 │ select '[ 1]={1}'::int[], '[1:]={1}'::int[], '[1 ]={1}'::int[];
      │           ━
      │
      ╰ help: write array dimensions like `[1:3]`, without spaces
    error: expected an integer after `:` in array dimensions
      ╭▸ 
    4 │ select '[ 1]={1}'::int[], '[1:]={1}'::int[], '[1 ]={1}'::int[];
      │                               ━
      │
      ╰ help: write array dimensions like `[1:3]`, without spaces
    error: expected `]` after array dimension
      ╭▸ 
    4 │ select '[ 1]={1}'::int[], '[1:]={1}'::int[], '[1 ]={1}'::int[];
      │                                                  ━
      │
      ╰ help: write array dimensions like `[1:3]`, without spaces
    error: expected an element after the delimiter in array value
      ╭▸ 
    6 │ select '{1,}'::int[], '{,1}'::int[], '{1{2}}'::int[], '{{1} {2}}'::int[];
      ╰╴           ━
    error: empty element in array value
      ╭▸ 
    6 │ select '{1,}'::int[], '{,1}'::int[], '{1{2}}'::int[], '{{1} {2}}'::int[];
      │                         ━
      │
      ╰ help: write `NULL` for a null element, or `""` for an empty string
    error: unexpected `{` in array value
      ╭▸ 
    6 │ select '{1,}'::int[], '{,1}'::int[], '{1{2}}'::int[], '{{1} {2}}'::int[];
      ╰╴                                        ━
    error: unexpected `{` in array value
      ╭▸ 
    6 │ select '{1,}'::int[], '{,1}'::int[], '{1{2}}'::int[], '{{1} {2}}'::int[];
      ╰╴                                                            ━
    error: incorrectly quoted array element
      ╭▸ 
    8 │ select '{"a"b}'::text[], '{1} x'::int[], '{1,2'::int[];
      │             ━
      │
      ╰ help: quote the whole element, or none of it
    error: unexpected text after end of array value
      ╭▸ 
    8 │ select '{"a"b}'::text[], '{1} x'::int[], '{1,2'::int[];
      ╰╴                              ━
    error: unexpected end of array value
      ╭▸ 
    8 │ select '{"a"b}'::text[], '{1} x'::int[], '{1,2'::int[];
      ╰╴                                         ━━━━━━
    "#);
}

#[test]
fn invalid_array_dimensions() {
    assert_snapshot!(check(r#"
select
  '[99999999999]={1}'::int[],
  '[3:1]={1}'::int[],
  '[2147483647]={1}'::int[];

select '[-2147483648:2147483646]={1}'::int[];

select '[1][1][1][1][1][1][1]={1}'::int[], '{{{{{{{1}}}}}}}'::int[];
"#), @"
    error: array bound is out of integer range
      ╭▸ 
    3 │   '[99999999999]={1}'::int[],
      ╰╴    ━━━━━━━━━━━
    error: array upper bound is less than its lower bound
      ╭▸ 
    4 │   '[3:1]={1}'::int[],
      ╰╴   ━━━━━
    error: array upper bound is too large
      ╭▸ 
    5 │   '[2147483647]={1}'::int[];
      ╰╴   ━━━━━━━━━━━━
    error: array size exceeds the maximum allowed
      ╭▸ 
    7 │ select '[-2147483648:2147483646]={1}'::int[];
      ╰╴        ━━━━━━━━━━━━━━━━━━━━━━━━
    error: array has more than 6 dimensions
      ╭▸ 
    9 │ select '[1][1][1][1][1][1][1]={1}'::int[], '{{{{{{{1}}}}}}}'::int[];
      ╰╴                          ━━━
    error: array has more than 6 dimensions
      ╭▸ 
    9 │ select '[1][1][1][1][1][1][1]={1}'::int[], '{{{{{{{1}}}}}}}'::int[];
      ╰╴                                                  ━
    ");
}

#[test]
fn mismatched_array_dimensions() {
    assert_snapshot!(check(r#"
select
  '{{1,2},{3}}'::int[],
  '{{1},2}'::int[],
  '[1:2]={1,2,3}'::int[],
  '[1:3]={}'::int[];
"#), @"
    error: sub-arrays of a multidimensional array have mismatched lengths
      ╭▸ 
    3 │   '{{1,2},{3}}'::int[],
      │           ━━━
      │
      ╰ note: every sub-array at the same depth must have the same number of elements
    error: sub-arrays of a multidimensional array have mismatched lengths
      ╭▸ 
    4 │   '{{1},2}'::int[],
      │         ━
      │
      ╰ note: every sub-array at the same depth must have the same number of elements
    error: array dimensions do not match the contents
      ╭▸ 
    5 │   '[1:2]={1,2,3}'::int[],
      ╰╴         ━━━━━━━
    error: array dimensions do not match the contents
      ╭▸ 
    6 │   '[1:3]={}'::int[];
      ╰╴         ━━
    ");
}

#[test]
fn invalid_array_elements() {
    assert_snapshot!(check(r#"
select '{x,2}'::int[], '{1,"abc"}'::int[], '{NULL,x}'::int[], '{"NULL"}'::int[];

select '{t,maybe}'::bool[], '{"{bad"}'::json[], '{123.4}'::numeric(3, 1)[];

select '{"[5,1)"}'::int4range[], '{[1,2),[3,4)}'::int4range[];

select '{"a\"b", 1x}'::int[], '{99999999999}'::int[];
"#), @r#"
    error: invalid input value `x` for type `int4`
      ╭▸ 
    2 │ select '{x,2}'::int[], '{1,"abc"}'::int[], '{NULL,x}'::int[], '{"NULL"}'::int[];
      ╰╴         ━
    error: invalid input value `abc` for type `int4`
      ╭▸ 
    2 │ select '{x,2}'::int[], '{1,"abc"}'::int[], '{NULL,x}'::int[], '{"NULL"}'::int[];
      ╰╴                           ━━━━━
    error: invalid input value `x` for type `int4`
      ╭▸ 
    2 │ select '{x,2}'::int[], '{1,"abc"}'::int[], '{NULL,x}'::int[], '{"NULL"}'::int[];
      ╰╴                                                  ━
    error: invalid input value `NULL` for type `int4`
      ╭▸ 
    2 │ select '{x,2}'::int[], '{1,"abc"}'::int[], '{NULL,x}'::int[], '{"NULL"}'::int[];
      ╰╴                                                                ━━━━━━
    error: invalid input value `maybe` for type `bool`
      ╭▸ 
    4 │ select '{t,maybe}'::bool[], '{"{bad"}'::json[], '{123.4}'::numeric(3, 1)[];
      │            ━━━━━
      │
      ╰ note: expected one of `true`, `false`, `yes`, `no`, `on`, `off`, `1`, or `0`
    error: invalid JSON syntax for type `json`
      ╭▸ 
    4 │ select '{t,maybe}'::bool[], '{"{bad"}'::json[], '{123.4}'::numeric(3, 1)[];
      ╰╴                              ━━━━━━
    error: value `123.4` is out of range for type `numeric(3, 1)`
      ╭▸ 
    4 │ select '{t,maybe}'::bool[], '{"{bad"}'::json[], '{123.4}'::numeric(3, 1)[];
      │                                                   ━━━━━
      │
      ╰ note: a field with precision 3 and scale 1 must round to an absolute value less than `10^2`
    error: range lower bound is greater than its upper bound
      ╭▸ 
    6 │ select '{"[5,1)"}'::int4range[], '{[1,2),[3,4)}'::int4range[];
      ╰╴         ━━━━━━━
    error: unexpected end of range value
      ╭▸ 
    6 │ select '{"[5,1)"}'::int4range[], '{[1,2),[3,4)}'::int4range[];
      ╰╴                                   ━━
    error: expected `[` or `(` at start of range value
      ╭▸ 
    6 │ select '{"[5,1)"}'::int4range[], '{[1,2),[3,4)}'::int4range[];
      ╰╴                                      ━
    error: unexpected end of range value
      ╭▸ 
    6 │ select '{"[5,1)"}'::int4range[], '{[1,2),[3,4)}'::int4range[];
      ╰╴                                         ━━
    error: expected `[` or `(` at start of range value
      ╭▸ 
    6 │ select '{"[5,1)"}'::int4range[], '{[1,2),[3,4)}'::int4range[];
      ╰╴                                            ━
    error: invalid input value `a"b` for type `int4`
      ╭▸ 
    8 │ select '{"a\"b", 1x}'::int[], '{99999999999}'::int[];
      ╰╴         ━━━━━━
    error: invalid input value `1x` for type `int4`
      ╭▸ 
    8 │ select '{"a\"b", 1x}'::int[], '{99999999999}'::int[];
      ╰╴                 ━━
    error: value `99999999999` is out of range for type `int4`
      ╭▸ 
    8 │ select '{"a\"b", 1x}'::int[], '{99999999999}'::int[];
      │                                 ━━━━━━━━━━━
      │
      ╰ note: `int4` values range from -2147483648 to 2147483647
    "#);
}

#[test]
fn array_literal_contexts() {
    assert_snapshot!(check(r#"
create type mood as enum (
  'happy',
  'sad'
);
select '{happy,sda}'::mood[];

create domain posint as int;
select '{x}'::posint[];

create domain ints as int[];
select '{1,x}'::ints;

create table t (
  a int[],
  b text[]
);
insert into t values ('{1,x}', '{a,b');
select * from t where a = '{1,,2}';
"#), @r#"
    error: invalid input value `sda` for enum `mood`
      ╭▸ 
    6 │ select '{happy,sda}'::mood[];
      ╰╴               ━━━
    error: invalid input value `x` for type `int4`
      ╭▸ 
    9 │ select '{x}'::posint[];
      ╰╴         ━
    error: invalid input value `x` for type `int4`
       ╭▸ 
    12 │ select '{1,x}'::ints;
       ╰╴           ━
    error: invalid input value `x` for type `int4`
       ╭▸ 
    18 │ insert into t values ('{1,x}', '{a,b');
       ╰╴                          ━
    error: unexpected end of array value
       ╭▸ 
    18 │ insert into t values ('{1,x}', '{a,b');
       ╰╴                               ━━━━━━
    error: empty element in array value
       ╭▸ 
    19 │ select * from t where a = '{1,,2}';
       │                               ━
       │
       ╰ help: write `NULL` for a null element, or `""` for an empty string
    "#);
}

#[test]
fn multiple_errors_in_one_array() {
    assert_snapshot!(check(r#"
select '[1:]={1,x,,"a"b,{2} 3,99999999999} junk'::int[];
"#), @r#"
    error: expected an integer after `:` in array dimensions
      ╭▸ 
    2 │ select '[1:]={1,x,,"a"b,{2} 3,99999999999} junk'::int[];
      │            ━
      │
      ╰ help: write array dimensions like `[1:3]`, without spaces
    error: invalid input value `x` for type `int4`
      ╭▸ 
    2 │ select '[1:]={1,x,,"a"b,{2} 3,99999999999} junk'::int[];
      ╰╴                ━
    error: empty element in array value
      ╭▸ 
    2 │ select '[1:]={1,x,,"a"b,{2} 3,99999999999} junk'::int[];
      │                   ━
      │
      ╰ help: write `NULL` for a null element, or `""` for an empty string
    error: incorrectly quoted array element
      ╭▸ 
    2 │ select '[1:]={1,x,,"a"b,{2} 3,99999999999} junk'::int[];
      │                       ━
      │
      ╰ help: quote the whole element, or none of it
    error: expected a delimiter or `}` after sub-array in array value
      ╭▸ 
    2 │ select '[1:]={1,x,,"a"b,{2} 3,99999999999} junk'::int[];
      ╰╴                            ━
    error: value `99999999999` is out of range for type `int4`
      ╭▸ 
    2 │ select '[1:]={1,x,,"a"b,{2} 3,99999999999} junk'::int[];
      │                               ━━━━━━━━━━━
      │
      ╰ note: `int4` values range from -2147483648 to 2147483647
    error: unexpected text after end of array value
      ╭▸ 
    2 │ select '[1:]={1,x,,"a"b,{2} 3,99999999999} junk'::int[];
      ╰╴                                           ━━━━
    "#);
}

#[test]
fn array_delimiters() {
    assert_snapshot!(check(r#"
create type mytype;
create function mytype_in(cstring) returns mytype
  language c
  as 'mytype', 'mytype_in';
create function mytype_out(mytype) returns cstring
  language c
  as 'mytype', 'mytype_out';
create type mytype (
  input = mytype_in,
  output = mytype_out,
  delimiter = ';'
);
select '{a,b;c}'::mytype[], '{a,b;c'::mytype[], '{a;;b}'::mytype[];

create extension postgis;
select '[1:2]={POINT(1 2):POINT(3 4)}'::geometry[], '{a,b:}'::geometry[];
"#), @r#"
    error: unexpected end of array value
       ╭▸ 
    14 │ select '{a,b;c}'::mytype[], '{a,b;c'::mytype[], '{a;;b}'::mytype[];
       ╰╴                            ━━━━━━━━
    error: empty element in array value
       ╭▸ 
    14 │ select '{a,b;c}'::mytype[], '{a,b;c'::mytype[], '{a;;b}'::mytype[];
       │                                                     ━
       │
       ╰ help: write `NULL` for a null element, or `""` for an empty string
    error: expected an element after the delimiter in array value
       ╭▸ 
    17 │ select '[1:2]={POINT(1 2):POINT(3 4)}'::geometry[], '{a,b:}'::geometry[];
       ╰╴                                                          ━
    "#);
}

#[test]
fn sub_array_length_mismatch() {
    assert_snapshot!(check("
select array[[1, 2], [3]];
select array[[[1], [2]], [[3]]];
select array[array[1, 2], array[3, 4]];
select array[[1, 2], [3, 4]];
"), @"
    error: sub-arrays of a multidimensional array must have matching dimensions
      ╭▸ 
    2 │ select array[[1, 2], [3]];
      │                      ━━━
      │
      ╰ note: expected 2 elements, found 1
    error: sub-arrays of a multidimensional array must have matching dimensions
      ╭▸ 
    3 │ select array[[[1], [2]], [[3]]];
      │                          ━━━━━
      │
      ╰ note: expected 2 elements, found 1
    ");
}

#[test]
fn quantified_untyped_literal_against_array() {
    assert_snapshot!(check("
create table t (a int[]);
select a = any('{1}') from t;
"), @"
    error: type `int4[]` has no array type
      ╭▸ 
    3 │ select a = any('{1}') from t;
      ╰╴               ━━━━━
    ");
}

#[test]
fn array_search_element_equality() {
    assert_snapshot!(check("
select array_position(array['{}'::json], '{}'::json);
select array_positions(array[1], 1);
"), @"
    error: `array_position` cannot compare values of type `json[]`
      ╭▸ 
    2 │ select array_position(array['{}'::json], '{}'::json);
      │        ━━━━━━━━━━━━━━
      │
      ╰ note: type `json` has no equality operator
    ");
}

#[test]
fn width_bucket_threshold_comparison() {
    assert_snapshot!(check("
select width_bucket('1'::xid, array['1'::xid]);
select width_bucket(1, array[1, 2]);
"), @"
    error: `width_bucket` cannot compare values of type `xid`
      ╭▸ 
    2 │ select width_bucket('1'::xid, array['1'::xid]);
      │        ━━━━━━━━━━━━
      │
      ╰ note: type `xid` has no ordering operator
    ");
}

#[test]
fn array_remove_element_equality() {
    assert_snapshot!(check("
select array_remove(array['1'::json], '1');
select array_replace(array['1'::json], '1', '2');
"), @"
    error: `array_remove` cannot compare values of type `json[]`
      ╭▸ 
    2 │ select array_remove(array['1'::json], '1');
      │        ━━━━━━━━━━━━
      │
      ╰ note: type `json` has no equality operator
    error: `array_replace` cannot compare values of type `json[]`
      ╭▸ 
    3 │ select array_replace(array['1'::json], '1', '2');
      │        ━━━━━━━━━━━━━
      │
      ╰ note: type `json` has no equality operator
    ");
}

#[test]
fn array_sort_element_type() {
    assert_snapshot!(check("
select array_sort(array['1'::json, '2']);
select array_sort(array[2, 1], true);
"), @"
    error: `array_sort` cannot compare values of type `json[]`
      ╭▸ 
    2 │ select array_sort(array['1'::json, '2']);
      │        ━━━━━━━━━━
      │
      ╰ note: type `json` has no ordering operator
    ");
}

#[test]
fn array_equality_element_type() {
    assert_snapshot!(check("
select array['1'::json] = array['1'::json];
select array[1] <> array[2];
"), @"
    error: operator `=` cannot compare values of type `json[]`
      ╭▸ 
    2 │ select array['1'::json] = array['1'::json];
      │        ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ note: type `json` has no equality operator
    ");
}

#[test]
fn array_ordering_element_type() {
    assert_snapshot!(check("
select array['1'::json] < array['2'::json];
select array[1] >= array[2];
"), @"
    error: operator `<` cannot compare values of type `json[]`
      ╭▸ 
    2 │ select array['1'::json] < array['2'::json];
      │        ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ note: type `json` has no ordering operator
    ");
}

#[test]
fn array_containment_element_equality() {
    assert_snapshot!(check("
select array['1'::json] @> array['1'::json];
select array['1'::json] <@ array['1'::json];
select array['1'::json] && array['1'::json];
select array[1] @> array[1], array[1] && array[2];
"), @"
    error: operator `@>` cannot compare values of type `json[]`
      ╭▸ 
    2 │ select array['1'::json] @> array['1'::json];
      │        ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ note: type `json` has no equality operator
    error: operator `<@` cannot compare values of type `json[]`
      ╭▸ 
    3 │ select array['1'::json] <@ array['1'::json];
      │        ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ note: type `json` has no equality operator
    error: operator `&&` cannot compare values of type `json[]`
      ╭▸ 
    4 │ select array['1'::json] && array['1'::json];
      │        ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
      │
      ╰ note: type `json` has no equality operator
    ");
}

#[test]
fn array_support_functions_element_type() {
    assert_snapshot!(check("
select arraycontains(array['1'::json], array['1'::json]);
select array_eq(array['1'::json], array['1'::json]);
select array_lt(array['1'::json], array['1'::json]);
select btarraycmp(array['1'::json], array['1'::json]);
select array_larger(array['1'::json], array['1'::json]);
select hash_array(array['1'::json]);
select hash_array_extended(array['1'::json], 0);
select
  array_eq(array[1], array[1]),
  hash_array(array[1]),
  array_larger(array[1], array[2]);
"), @"
    error: `arraycontains` cannot compare values of type `json[]`
      ╭▸ 
    2 │ select arraycontains(array['1'::json], array['1'::json]);
      │        ━━━━━━━━━━━━━
      │
      ╰ note: type `json` has no equality operator
    error: `array_eq` cannot compare values of type `json[]`
      ╭▸ 
    3 │ select array_eq(array['1'::json], array['1'::json]);
      │        ━━━━━━━━
      │
      ╰ note: type `json` has no equality operator
    error: `array_lt` cannot compare values of type `json[]`
      ╭▸ 
    4 │ select array_lt(array['1'::json], array['1'::json]);
      │        ━━━━━━━━
      │
      ╰ note: type `json` has no ordering operator
    error: `btarraycmp` cannot compare values of type `json[]`
      ╭▸ 
    5 │ select btarraycmp(array['1'::json], array['1'::json]);
      │        ━━━━━━━━━━
      │
      ╰ note: type `json` has no ordering operator
    error: `array_larger` cannot compare values of type `json[]`
      ╭▸ 
    6 │ select array_larger(array['1'::json], array['1'::json]);
      │        ━━━━━━━━━━━━
      │
      ╰ note: type `json` has no ordering operator
    error: `hash_array` cannot hash values of type `json[]`
      ╭▸ 
    7 │ select hash_array(array['1'::json]);
      │        ━━━━━━━━━━
      │
      ╰ note: type `json` has no hashable equality operator
    error: `hash_array_extended` cannot hash values of type `json[]`
      ╭▸ 
    8 │ select hash_array_extended(array['1'::json], 0);
      │        ━━━━━━━━━━━━━━━━━━━
      │
      ╰ note: type `json` has no hashable equality operator
    ");
}

#[test]
fn trim_array_count_out_of_range() {
    assert_snapshot!(check("
select trim_array(array[1], 2);
select trim_array(array[[1, 2], [3, 4]], -1);

select trim_array(array[1], 1);
select trim_array(array[1], 0);
select trim_array(array[1], null);
create table t (a int[]);
select trim_array(array[a], 2) from t;
"), @"
    error: number of elements to trim must be between 0 and 1
      ╭▸ 
    2 │ select trim_array(array[1], 2);
      ╰╴                            ━
    error: number of elements to trim must be between 0 and 2
      ╭▸ 
    3 │ select trim_array(array[[1, 2], [3, 4]], -1);
      ╰╴                                         ━━
    ");
}

#[test]
fn incompatible_array_concat() {
    assert_snapshot!(check("
select array_cat(array[[1]], array[1, 2]);
select array_cat(array[1, 2], array[[1]]);
select array_cat(array[[1, 2]], array[[1]]);
select array_cat(array[[[1]]], array[1]);
select array[[1]] || array[1, 2];

select array_cat(array[[1]], array[1]);
select array_cat(array[1], array[[1], [2]]);
select array_cat(array[[1, 2]], array[[3, 4]]);
select array_cat(array[1], array[2, 3]);
select array[[1]] || array[2];
"), @"
    error: cannot concatenate arrays with incompatible dimensions
      ╭▸ 
    2 │ select array_cat(array[[1]], array[1, 2]);
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cannot concatenate arrays with incompatible dimensions
      ╭▸ 
    3 │ select array_cat(array[1, 2], array[[1]]);
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cannot concatenate arrays with incompatible dimensions
      ╭▸ 
    4 │ select array_cat(array[[1, 2]], array[[1]]);
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cannot concatenate arrays with incompatible dimensions
      ╭▸ 
    5 │ select array_cat(array[[[1]]], array[1]);
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: cannot concatenate arrays with incompatible dimensions
      ╭▸ 
    6 │ select array[[1]] || array[1, 2];
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn append_to_multidimensional_array() {
    assert_snapshot!(check("
select array_append(array[[1]], 1);
select array_append(array[[1]], null);
select array_prepend(1, array[[1]]);
select array[[1]] || 1;
select 1 || array[[1]];

select array_append(array[1], 1);
select array_prepend(1, array[1]);
select array[1] || 1;
"), @"
    error: invalid arguments to `array_append`: array must be empty or one-dimensional
      ╭▸ 
    2 │ select array_append(array[[1]], 1);
      ╰╴                    ━━━━━━━━━━
    error: invalid arguments to `array_append`: array must be empty or one-dimensional
      ╭▸ 
    3 │ select array_append(array[[1]], null);
      ╰╴                    ━━━━━━━━━━
    error: invalid arguments to `array_prepend`: array must be empty or one-dimensional
      ╭▸ 
    4 │ select array_prepend(1, array[[1]]);
      ╰╴                        ━━━━━━━━━━
    error: invalid arguments to `array_append`: array must be empty or one-dimensional
      ╭▸ 
    5 │ select array[[1]] || 1;
      ╰╴       ━━━━━━━━━━
    error: invalid arguments to `array_prepend`: array must be empty or one-dimensional
      ╭▸ 
    6 │ select 1 || array[[1]];
      ╰╴            ━━━━━━━━━━
    ");
}

#[test]
fn array_fill_invalid_size() {
    assert_snapshot!(check("
select array_fill(1, array[-1]);
select array_fill(1, array[2, -1], array[1, 1]);
select array_fill(null::int, array[100000, 100000]);

select array_fill(1, array[0]);
select array_fill(1, array[2, 3]);
select array_fill(1, array[null::int]);
"), @"
    error: invalid arguments to `array_fill`: array dimensions must not be negative
      ╭▸ 
    2 │ select array_fill(1, array[-1]);
      ╰╴                     ━━━━━━━━━
    error: invalid arguments to `array_fill`: array dimensions must not be negative
      ╭▸ 
    3 │ select array_fill(1, array[2, -1], array[1, 1]);
      ╰╴                     ━━━━━━━━━━━━
    error: invalid arguments to `array_fill`: array size exceeds the maximum allowed
      ╭▸ 
    4 │ select array_fill(null::int, array[100000, 100000]);
      ╰╴                             ━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn array_fill_lower_bounds_length_mismatch() {
    assert_snapshot!(check("
select array_fill(1, array[1], array[1, 2]);
select array_fill(1, array[1, 2], array[1]);

select array_fill(1, array[1, 2], array[0, 0]);
select array_fill(1, array[1], null);
"), @"
    error: invalid arguments to `array_fill`: dimension and lower bound arrays have different lengths
      ╭▸ 
    2 │ select array_fill(1, array[1], array[1, 2]);
      ╰╴                               ━━━━━━━━━━━
    error: invalid arguments to `array_fill`: dimension and lower bound arrays have different lengths
      ╭▸ 
    3 │ select array_fill(1, array[1, 2], array[1]);
      ╰╴                                  ━━━━━━━━
    ");
}

#[test]
fn search_multidimensional_array() {
    assert_snapshot!(check("
select array_position(array[[1]], 1);
select array_position(array[[1]], 1, 1);
select array_positions(array[[1]], null::int);

select array_position(array[1], 1);
select array_positions(array[1, 2], 1);
"), @"
    error: invalid arguments to `array_position`: cannot search multidimensional arrays
      ╭▸ 
    2 │ select array_position(array[[1]], 1);
      ╰╴                      ━━━━━━━━━━
    error: invalid arguments to `array_position`: cannot search multidimensional arrays
      ╭▸ 
    3 │ select array_position(array[[1]], 1, 1);
      ╰╴                      ━━━━━━━━━━
    error: invalid arguments to `array_positions`: cannot search multidimensional arrays
      ╭▸ 
    4 │ select array_positions(array[[1]], null::int);
      ╰╴                       ━━━━━━━━━━
    ");
}

#[test]
fn remove_from_multidimensional_array() {
    assert_snapshot!(check("
select array_remove(array[[1]], 1);
select array_remove(array[[1, 2], [3, 4]], null::int);

select array_remove(array[1], 1);
select array_replace(array[[1]], 1, 2);
"), @"
    error: invalid arguments to `array_remove`: cannot remove elements from multidimensional arrays
      ╭▸ 
    2 │ select array_remove(array[[1]], 1);
      ╰╴                    ━━━━━━━━━━
    error: invalid arguments to `array_remove`: cannot remove elements from multidimensional arrays
      ╭▸ 
    3 │ select array_remove(array[[1, 2], [3, 4]], null::int);
      ╰╴                    ━━━━━━━━━━━━━━━━━━━━━
    ");
}
