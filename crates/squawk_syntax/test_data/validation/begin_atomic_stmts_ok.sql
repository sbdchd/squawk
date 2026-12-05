create function f() returns int language sql begin atomic insert into t values (1); merge into t using t s on true when matched then do nothing; with x as (select 1) select 1; (select 1); values (1); table t; update t set a = 1; delete from t; select 1 union select 2; end;

create function f() returns int language sql begin atomic return 1; end;
