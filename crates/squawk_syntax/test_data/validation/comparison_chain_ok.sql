select (1 = 1) = true;

select null is null is true;

select 1 = 2 is null;

select 1 is null = true;

select 1 in (1) in (true);

select 1 not in (2) not in (true);

select 1 between 0 and 2 = true;

select 1 = 2 is distinct from true;

select 'a' like 'b' = true;

select 1 = any(array[1]) = true;
