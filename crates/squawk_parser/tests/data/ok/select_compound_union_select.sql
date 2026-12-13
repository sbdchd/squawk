SELECT (
    (SELECT id FROM code_categories WHERE "language" = @language::char(4) ORDER BY "id" ASC LIMIT 1)
    UNION
    (SELECT id FROM code_categories WHERE "language" = 'nl-NL' ORDER BY "id" ASC LIMIT 1)
) LIMIT 1;

-- version without parentheses.
SELECT (
    (SELECT id FROM code_categories WHERE "language" = @language::char(4) ORDER BY "id" ASC LIMIT 1)
    UNION
    SELECT id FROM code_categories WHERE "language" = 'nl-NL' ORDER BY "id" ASC LIMIT 1
) LIMIT 1;

select * from t union table t;
select (1) union select 2;
table t union table t;
(select 1) union (table t);

select a, b, c into t from t2 union (select 2);

values (1), (2) union values (3), (4);

(((((select 1))) union select 1));

select * from (((((select 1))) union select 1));

select * from (((select 1) union select 2) limit 1) as t;

(select 1 a into t union select 1 b);

with x as (select 1) select * from x union select * from x;

with x as (select 1) select * from x union select * from x intersect select * from x;

with x as (select 1) (select * from x) union select * from x;

with x as (select 1) values (1) union select * from x;
