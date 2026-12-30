select :x;
select :"foo", :Foo;
select   :foo,  :bar  from t where a =:foo and b in (:x, :y);
select (:x), f(:x, :y), array[:x], :x::int, 1 + :x, (:x)[1];
select * from t limit :n;
insert into t values (:a, :b);
