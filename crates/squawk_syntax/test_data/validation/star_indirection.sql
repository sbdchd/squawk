select t.*.a from t;

select t.*[1] from t;

select t.*[1:2] from t;

update t set a = t.*.a;
