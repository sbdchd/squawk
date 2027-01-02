-- ok
select concat(variadic array['a']);
select concat('a', variadic array['b']);
select f(a => 1, variadic b => array[2]);
select string_agg(variadic array['a'] order by 1);

-- err
select f(variadic x, b);
select concat(variadic array['a'], 'b');
select f(variadic a => array[1], b => 2);
select f(variadic x, variadic y, z);
select coalesce(variadic array[1]);
select greatest(variadic array[1]);
select least(variadic array[1]);
select xmlconcat(variadic array['<a/>'::xml]);
select nullif(1, variadic array[1]);
select "coalesce"(variadic array[1]);
