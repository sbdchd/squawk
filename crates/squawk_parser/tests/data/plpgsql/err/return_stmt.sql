create function f() returns int
  language plpgsql
  as $$
begin
  return next[1];
  return query;
  return query execute;
  return query execute 'select 1' using;
  return 1
end
$$;

create function f() returns void
  language plpgsql
  as $$
begin
  return 5;
end
$$;

create procedure p()
  language plpgsql
  as $$
begin
  return 5;
end
$$;

create function f() returns setof int
  language plpgsql
  as $$
begin
  return 5;
end
$$;

create function f(out a int)
  language plpgsql
  as $$
begin
  return 5;
end
$$;

do $$
begin
  return 5;
end
$$;

create function f() returns event_trigger
  language plpgsql
  as $$
begin
  return 5;
end
$$;

create function f() returns int
  language plpgsql
  as $$
begin
  return;
end
$$;

create function f() returns trigger
  language plpgsql
  as $$
begin
  return;
end
$$;
