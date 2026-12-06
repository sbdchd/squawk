do $$
begin
  begin
    null;
  end;
end
$$;

create function f() returns int language plpgsql as $$
begin
  null;
end
$$;

do $$
declare
begin
  null;
end
$$;

-- extra `declare` are ignored
do $$
declare
  declare
  a int;
  declare
  b int;
begin
  null;
end
$$;
