select 1 limit 1 offset 2;

select 1 offset 2 limit 1;

select 1 offset 1 fetch first 1 row only;

select 1 fetch first 1 row only offset 1;

(select 1 limit 1) offset 1;

(select 1 order by 1) limit 1;

(select 1 for update) for share;
