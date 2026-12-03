select percentile_cont(variadic array[0.5]) within group (order by a) from t;
