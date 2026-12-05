create publication p for tables in schema s, t;

create publication p for tables in schema s, table a.b where (x > 1), c;

create publication p for table a, b (x), c.d where (x > 1);
