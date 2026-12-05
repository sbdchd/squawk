create publication p for tables in schema s where (a > 1);

create publication p for table current_schema;

create publication p for all sequences, all tables, all tables;

create publication p for testpub_view;

create publication p for table (public.orders);

create publication p for table (public.orders)*;

create publication p for table only public.orders*;

create publication p for table only (public.orders)*;

-- tables in schema continuations
create publication p for tables in schema s, t where (a > 1);
create publication p for tables in schema s, a.b;
create publication p for tables in schema s, t (a);
