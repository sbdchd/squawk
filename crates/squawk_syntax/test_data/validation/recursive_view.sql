create recursive view v as select 1;

create or replace recursive view v as select 1 as n;

create recursive view v (n) as select 1 with check option;

create recursive view v (n) as select 1 with local check option;
