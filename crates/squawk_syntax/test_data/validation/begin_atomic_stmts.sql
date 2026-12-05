create function f()
returns void
language sql
begin atomic
  insert into t values (1);
  insert into t values (2)
end;

create function g()
returns void
language sql
begin atomic
  insert into t values (1)
  insert into t values (2);
end;

create function f() returns int begin atomic alter user x; end;
create function f() returns int begin atomic alter user x with login; end;

-- utility statements
create function f() returns int language sql begin atomic create table u (a int); select 1; end;
create function f() returns int language sql begin atomic vacuum; select 1; end;
create function f() returns int language sql begin atomic set work_mem = '1MB'; select 1; end;
create function f() returns int language sql begin atomic explain select 1; select 1; end;
create function f() returns int language sql begin atomic truncate t; select 1; end;
create procedure p() language sql begin atomic commit; end;
create procedure p() language sql begin atomic call q(); end;
