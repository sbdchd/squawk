-- normalize
select normalize('a' + 'b');
select normalize('a' || 'b', nfc);
select normalize('c', nfd);
select normalize('d', nfkc);
select normalize('e', nfkd);

-- nullif
select nullif(a, b);

-- coalesce
select coalesce(a, 1);
select coalesce(a, b, c, d, 'foo');

-- greater
select greater(a, 1);
select greater(a, b, c, d, 0);

-- least
select least(a, 1);
select least(a, b, c, d, 0);

-- merge_action
select merge_action();



-- overlay
select overlay(a placing b from c for d);
select overlay(a placing b from c);
select overlay();
select overlay(1, 2, 3, a => 4);

-- position
select position('foo' in 'bar');
select position('f' || 'b' in 'fb' || ' ');
select position('c' in a);

-- trim
select trim(both a from a);
select trim(both from a);
select trim(both a);
select trim(leading a);
select trim(trailing a);
select trim(a);

-- substring_fn
select substring(a from b for c);
select substring(a for b from c);
select substring(a from b);
select substring(a for b);
select substring(a similar b escape c);

select substring(a || '', b * 2, c - 1);
select substring('hello world', 1, 5);
select substring(a => 'hello world', b := 1);

-- xmlconcat
select xmlconcat(a, b);

-- xmlelement
select xmlelement(name b);
select xmlelement(name c, xmlattributes(foo, bar as b));
select xmlelement(name d, e, f, g);
select xmlelement(name d, xmlattributes(buzz, foo as c), f, g);

-- xmlexists
select xmlexists('foo' passing 'bar');
select xmlexists('foo' passing bar by ref);
select xmlexists('foo' passing by ref bar);
select xmlexists('foo' passing by ref foo by value);

-- xmlforest
select xmlforest(foo, bar, buzz);
select xmlforest(foo as bar);

-- xmlparse
select xmlparse(document x preserve whitespace);
select xmlparse(content x strip whitespace);

-- xmlpi
select xmlpi(name foo);
select xmlpi(name foo, bar);

-- xml_root
select xmlroot(a, version foo);
select xmlroot(a, version no value);
select xmlroot(a, version foo, standalone yes);
select xmlroot(a, version foo, standalone no);
select xmlroot(a, version foo, standalone no value);

-- xml_serialize
select xmlserialize(document x as foo indent);
select xmlserialize(document x as foo no indent);

-- json_object
select json_object();
select json_object('{a, 1, b, "def", c, 3.5}');
select json_object('{foo}', '{bar}');
select json_object(array['a', 'b'], array['foo', 'bar']);
select json_object('foo' value 'bar', 'a' value 'b');
select json_object('foo': 'bar', 'a': 'b');

select json_object('foo': 'bar' format json encoding utf8);
-- invalid encoding, but accepted by postgres
select json_object('foo': 'bar' format json encoding before);
select json_object('foo': 'bar' format json encoding json);
select json_object('foo': 'bar' format json);

select json_object('foo': 'bar' null on null);
select json_object('foo': 'bar' absent on null);
select json_object('a': 1, 'b': '1' format json, 'c' value 'c');

select json_object('foo': 'bar' null on null with unique keys);
select json_object('foo': 'bar' null on null with unique);
select json_object('foo': 'bar' null on null without unique keys);
select json_object('foo': 'bar' null on null without unique);

select json_object('foo': 'bar' returning foo);
select json_object('foo': 'bar' returning foo format json);
select json_object(a => 'foo', b := 'bar');

-- json_array
-- value_expression
select json_array(a);
select json_array(1, 2, 3, 4);
select json_array(((1)));
select json_array(a format json encoding utf8);
select json_array(a format json);
select json_array(a format json null on null);
select json_array(1 returning text format json);
select json_array(a absent on null);
select json_array(a absent on null returning foo format json);
select json_array(1, true, json '{"a":null}');
select json_array(1, b, '3' format json, 4);
-- regression test
select json_array(select from t);

-- query_expression
select json_array(select 1);
select json_array(select 1 format json);
select json_array(select 'true' format json returning text format json);
select json_array(select 'true' returning text format json);
select json_array(((select 1)));
select json_array(returning text);
select json_array(returning text format json);

-- json_scalar
select json_scalar(1);

-- exists
select exists(select 1 from t where a = b);
select exists((select 1));
select exists(((select 1)));
select exists((select 1) union (select 2));
select exists((table t));

select exists(with t as (select 1) select * from t);

-- exists_values
select exists(values (1));

-- exists_where
select * from t where exists(select null);

-- not_exists
select not exists(select 1);

-- function_call
-- position notation
select buzz('x', 'y');

-- named notation
select f(a => 'foo', b => 'bar');

-- mixed notation
select foo('bar', 'buzz', boo => true);

-- colon equals
select f('b', a := true);

-- we shouldn't join these into custom ops, it should be `=> -` and `=> + `
select f(a =>-1);
select f(a =>+1);
select f(a :=-1);
select f(a :=+1);

-- unicode escape param name
select f(U&"0064" uescape '!' := 1);
select f(U&"0064" uescape '!' => 1);

-- extract
select extract(foo from bar || 'buzz');
select extract(year from a);
select extract(month from a);
select extract(day from a);
select extract(hour from a);
select extract(minute from a);
select extract(second from a);
select extract('century' from a);
select extract('day' from a);
select extract('decade' from a);
select extract('dow' from a);
select extract('doy' from a);
select extract('epoch' from a);
select extract('hour' from a);
select extract('isodow' from a);
select extract('isoyear' from a);
select extract('julian' from a);
select extract('microseconds' from a);
select extract('millennium' from a);
select extract('milliseconds' from a);
select extract('minute' from a);
select extract('month' from a);
select extract('quarter' from a);
select extract('second' from a);
select extract('timezone' from a);
select extract('timezone_hour' from a);
select extract('timezone_minute' from a);
select extract('week' from a);
select extract('year' from a);
select extract(epoch from timestamptz '2013-07-01 12:00:00');
select extract(century from timestamp '2000-12-16 12:21:13');
select extract(isodow from timestamp '2001-02-18 20:38:40');
select extract(isoyear from date '2006-01-01');
select extract(julian from date '2006-01-01');
select extract(microseconds from time '17:12:28.5');
select extract(millennium from timestamp '2001-02-16 20:38:40');
select extract(quarter from timestamp '2001-02-16 20:38:40');

select transaction_timestamp();
select statement_timestamp();
select clock_timestamp();
select timeofday();
select now();

select pg_sleep(1.5);
select pg_sleep_for('5 minutes');
select pg_sleep_until('tomorrow 03:00');

-- aggs
-- order by one param
select array_agg(v order by v desc) from vals;

-- order by named param
select foo(a => x order by y);

-- order by param 2
select jsonb_object_agg(k, v order by v) from vals;

-- order by param 2 const
select string_agg(a, ',' order by a) from t;

-- order by param 1
select string_agg(a order by a, ',') from "table";

-- distinct with multiple args
select count(distinct a, b) from t;

-- distinct with order by
select array_agg(distinct v order by v) from vals;

-- within group
select foo(0.5) within group (order by c) from t;

-- filter expr simple
select count(*) filter (where i < 5) from t;

-- filter expr
select
  count(*) as unfiltered,
  count(*) filter (where i < 5) as filtered
from generate_series(1, 10) as s(i);

select f(all c);

select f(distinct b);

-- variadic_func_calls
-- simple
select f(variadic foo);

select f(variadic array[1, 2, 3]);

-- array
select b(variadic array[]::numeric[]);

-- named
select c(variadic arr => array[1, 2, 3]);

-- last param
select f(a, b, c, variadic array[1, 2, 3]);


-- window_func_calls
-- over partition
select max(a) over (partition by b) as c from t;

-- window name
select max(a) over w_name from t;

-- window clause
select * from t window owner as (order by a), w2 as (order by b);
--                     ^^^^^ make sure we allow using keywords


-- json_table
SELECT jt.* FROM
 my_films,
 JSON_TABLE (js, '$.favorites[*]' COLUMNS (
   id FOR ORDINALITY,
   kind text PATH '$.kind',
   title text PATH '$.films[*].title' WITH WRAPPER,
   director text PATH '$.films[*].director' WITH WRAPPER)) AS jt;

-- json_table_nested_path
SELECT jt.* FROM
 my_films,
 JSON_TABLE ( js, '$.favorites[*] ? (@.films[*].director == $filter)'
   PASSING 'Alfred Hitchcock' AS filter
   COLUMNS (
    id FOR ORDINALITY,
    kind text PATH '$.kind',
    NESTED PATH '$.films[*]' COLUMNS (
      title text FORMAT JSON PATH '$.title' OMIT QUOTES,
      director text PATH '$.director' KEEP QUOTES))) AS jt;

-- json_table_without_filter
SELECT jt.* FROM
 my_films,
 JSON_TABLE ( js, '$.favorites[*]'
   COLUMNS (
    id FOR ORDINALITY,
    kind text PATH '$.kind',
    NESTED PATH '$.films[*]' COLUMNS (
      title text FORMAT JSON PATH '$.title' OMIT QUOTES,
      director text PATH '$.director' KEEP QUOTES))) AS jt;

-- json_table_union
SELECT * FROM JSON_TABLE (
'{"favorites":
    {"movies":
      [{"name": "One", "director": "John Doe"},
       {"name": "Two", "director": "Don Joe"}],
     "books":
      [{"name": "Mystery", "authors": [{"name": "Brown Dan"}]},
       {"name": "Wonder", "authors": [{"name": "Jun Murakami"}, {"name":"Craig Doe"}]}]
}}'::json, '$.favorites[*]'
COLUMNS (
  user_id FOR ORDINALITY,
  NESTED '$.movies[*]'
    COLUMNS (
    movie_id FOR ORDINALITY,
    mname text PATH '$.name',
    director text),
  NESTED '$.books[*]'
    COLUMNS (
      book_id FOR ORDINALITY,
      bname text PATH '$.name',
      NESTED '$.authors[*]'
        COLUMNS (
          author_id FOR ORDINALITY,
          author_name text PATH '$.name'))));

-- json_table_plan
select * from json_table(
 js, '$.favorites[*]' as p0
 columns (
  id for ordinality,
  nested path '$.movies[*]' as p1 columns (
   mname text path '$.name'),
  nested path '$.books[*]' as "p2 x" columns (
   bname text path '$.name'))
 plan (p0)) as jt;

select * from json_table(
 js, '$.favorites[*]' as p0
 columns (
  nested path '$.movies[*]' as p1 columns (
   mname text path '$.name'))
 plan (p0 outer p1)) as jt;

select * from json_table(
 js, '$.favorites[*]' as p0
 columns (
  nested path '$.movies[*]' as p1 columns (
   mname text path '$.name'),
  nested path '$.books[*]' as "p2 x" columns (
   bname text path '$.name'))
 plan (p0 inner (p1 union "p2 x"))) as jt;

select * from json_table(
 js, '$.favorites[*]' as p0
 columns (
  nested path '$.movies[*]' as p1 columns (
   nested path '$.actors[*]' as p11 columns (
    aname text path '$.name'),
   nested path '$.directors[*]' as p12 columns (
    dname text path '$.name')),
  nested path '$.books[*]' as p2 columns (
   bname text path '$.name'))
 plan (p0 outer ((p1 inner (p11 cross p12)) union p2))) as jt;

-- json_table_plan_default
select * from json_table(
 js, '$.favorites[*]'
 columns (
  nested path '$.movies[*]' columns (
   mname text path '$.name'))
 plan default (union)) as jt;

select * from json_table(
 js, '$.favorites[*]'
 columns (
  nested path '$.movies[*]' columns (
   mname text path '$.name'))
 plan default (inner)) as jt;

select * from json_table(
 js, '$.favorites[*]'
 columns (
  nested path '$.movies[*]' columns (
   mname text path '$.name'))
 plan default (outer, cross)) as jt;

select * from json_table(
 js, '$.favorites[*]'
 columns (
  nested path '$.movies[*]' columns (
   mname text path '$.name'))
 plan default (union, inner)) as jt;

-- json
select json(a format json);
select json(a format json with unique keys);
select json(a format json with unique);
select json(a format json without unique keys);
select json(a format json without unique);

-- json_serialize
select json_serialize(a);
select json_serialize(a format json);
select json_serialize(a returning foo);
select json_serialize(a format json returning foo format json);

-- json_query
select json_query(a, b with wrapper);
select json_query(a, b with array wrapper);
select json_query(a, b with unconditional wrapper);
select json_query(a, b with conditional wrapper);
select json_query(a, b with conditional array wrapper);
select json_query(a, b without wrapper);
select json_query(a, b without array wrapper);
select json_query(
  a format json, 
  b passing c as foo, 
  d as bar 
  returning text 
  format json 
  with unconditional array wrapper
  keep quotes on scalar string
  unknown on empty
  empty array on error
);


-- json_exists
select json_exists(a, b);
select json_exists(
  a format json,
  b passing c as d
  default z on error
);

-- doc examples
select JSON_EXISTS(jsonb '{"key1": [1,2,3]}', 'strict $.key1[*] ? (@ > $x)' PASSING 2 AS x);
select JSON_EXISTS(jsonb '{"a": [1,2,3]}', 'lax $.a[5]' ERROR ON ERROR);
select JSON_EXISTS(jsonb '{"a": [1,2,3]}', 'strict $.a[5]' ERROR ON ERROR);

-- json_value
select json_value(a, b);
select json_value(
  a format json,
  b passing c as d
  returning foo format json
  unknown on empty
  default z on error
);


-- special syntax funcs in from
select * from json_object('a': 1);
select * from json_array(1, 2);
select * from json_scalar(1);
select * from xmlelement(name a);
select * from position('a' in 'b') with ordinality as p;
select * from trim(both 'a' from 'b');

select substring();

-- time with/without followed by something other than time zone
select json_objectagg('a' value '01:00'::time without unique keys);
select json_object('a' value '01:00'::time with unique keys);
select json_query('{}', '$' returning timestamp without wrapper);
select json_query('{}', '$' returning time with wrapper);

-- columns named values and nested
select json_array(values) from (select 1 as values) t;
select * from json_table('[]', '$' columns (nested int path '$'));
