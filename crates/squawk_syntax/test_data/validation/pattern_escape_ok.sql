select 'a' like 'a' escape '' || '';
select 'a' not ilike 'a' escape '' operator(pg_catalog.||) '';
select 'a' similar to 'a' escape '' || '' and true;
select 'a' like 'b' || 'c' escape 'd';
