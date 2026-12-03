create table a.b.c.d (x int);

create publication p for table t, a.b.c.d;

select * from a.b.c.d;

insert into a.b.c.d values (1);

create function a.b.c.d() returns int language sql as 'select 1';
