select * from t as t2(x int);

select * from (select 1) s(x int);

select * from only (t) as t2(x int);

select * from xmltable('/a' passing '<a/>' columns x int) as x(a int);
