select a from t fetch first 2 rows with ties;

select 1 fetch first 1 row with ties;

select a from t order by a fetch first 1 row with ties for update skip locked;

(select a from t order by a) fetch first 1 row with ties;

select a from t order by a fetch first 1 row with ties for update nowait;
