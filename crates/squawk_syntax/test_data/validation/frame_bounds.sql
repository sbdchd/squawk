select sum(g) over (order by g rows between unbounded following and current row) from t;

select sum(g) over (order by g rows between current row and unbounded preceding) from t;

select sum(g) over (order by g rows between current row and 1 preceding) from t;

select sum(g) over (order by g rows 1 following) from t;

select sum(g) over (order by g rows unbounded following) from t;

select sum(g) over (order by g rows between 1 following and current row) from t;
