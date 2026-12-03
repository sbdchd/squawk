select 1 limit 1 limit 2;

select 1 offset 1 offset 2;

select 1 limit 1 offset 1 fetch first 1 row only;

select 1 fetch first 1 row only limit 1;

(select 1) limit 1 limit 2;

select 1 union select 2 offset 1 offset 2;
