
from t select c;

from f()select;

from t;

SELECT(o,select)WHERE''::r;

SELECT().n()FROM ONLY p();

with t as (from k)
select * from t;

SELECT(o,select f);

select (select);

create view f as select from((select)a);

select () d;

-- this is okay
select row() d;

-- COLLATE can be a bare alias, but cannot be followed by another alias
SELECT '' COLLATE;
SELECT '' COLLATE AS t;

-- GROUP BY and ORDER BY list cardinality and recovery
select group by;
select 1 group by a, having true;
with q as (select 1 group by a,) select * from q;
create materialized view v as select 1 group by a, with data;
select 1 group by a,;
select 1 order by a,;
select group by a, order by;

-- trailing ORDER BY comma at EOF
select 1 order by a,

select json_serialize();

select xmlserialize(document 'x' as text), convert_from('x', 'x'), json_serialize('{}' returning bytea format json encoding utf99);

select json_object('a': 1 returning text format json encoding utf99);

select percentile_cont(0.5 order by x) within group (order by x) from t;

select * from t as;

select current_date.f(1);

select * from f() with ordinality as where (a, b);

select null[1] from t;

select * from cast;

select ''[];

select * from generate_series(1, 2) as (a);

select * from (values (1)) (x);

select a[] from t;

select f().x;

select 1::coalesce;

select * from t tablesample coalesce (1);

select between '';

select localtime();

select localtimestamp();

select current_time();

select current_timestamp();

select * from t tablesample system ();

select 1::precision;

select * from json_table('{}', '$' columns (a exists path '$'));

select json_object '{}';

select <= n;

select f(=> 1);

select a similar to any (array['x']) from t;

select a operator(pg_catalog.~~) 'x' escape '\' from t;
