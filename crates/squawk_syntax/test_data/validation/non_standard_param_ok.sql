-- psql variables
select :x;
select :"foo";
select * from t where a = :foo;
