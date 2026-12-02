create function f() returns int
  language plpgsql
  as $$
declare
  and constant int := 1;
  authorization constant int := 2;
  where constant int := 3;
  exception int;
begin
  exception := 4;
  if exception = 4 then
    return and;
  elsif exception = 5 then
    return authorization;
  end if;
  return where;
end
$$;
