create index on t (a desc nulls last);

select 1 from t order by a using <;
