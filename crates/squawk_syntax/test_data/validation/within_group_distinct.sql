select array_agg(distinct a) within group (order by a) from t;
select count(distinct a, b) within group (order by a) from t;
select percentile_disc(all 0.5) within group (order by a) from t;
select array_agg(distinct a) from t;
