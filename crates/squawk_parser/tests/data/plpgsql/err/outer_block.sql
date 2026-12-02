create function f() returns int
  language plpgsql
  as $$$$;

create function f() returns int
  language plpgsql
  as $$
-- nothing
$$;

create function f() returns int
  language plpgsql
  as $$
begin
  return 1;
end;
begin
  return 2;
end;
$$;
