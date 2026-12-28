-- ok
with recursive r(n) as (select 1 union all select n + 1 from r where n < 3)
  cycle n set m to 1 default 0 using p select * from r;
with recursive r(n) as (select 1 union all select n + 1 from r where n < 3)
  cycle n set m to int '1' default interval '1' day using p select * from r;
with recursive r(n) as (select 1 union all select n + 1 from r where n < 3)
  cycle n set m to true default null using p select * from r;

-- err
with recursive r(n) as (select 1 union all select n + 1 from r where n < 3)
  cycle n set m to 1 default count(*) using p select * from r;
with recursive r(n) as (select 1 union all select n + 1 from r where n < 3)
  cycle n set m to (select 1) default generate_series(1, 2) using p select * from r;
with recursive r(n) as (select 1 union all select n + 1 from r where n < 3)
  cycle n set m to row_number() over () default -1 using p select * from r;
with recursive r(n) as (select 1 union all select n + 1 from r where n < 3)
  cycle n set m to 'x'::text default cast(1 as int) using p select * from r;
