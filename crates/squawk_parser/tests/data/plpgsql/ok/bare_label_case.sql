do $$
declare
  v int;
  arr int[];
  r record;
begin
  while (select false case) loop
  end loop;

  for v in 1 case .. 2 loop
  end loop;

  for v in 1 .. 2 by (select 1 case) loop
  end loop;

  foreach v in array arr case loop
  end loop;

  for r in select 1 case loop
  end loop;

  for r in execute 'select 1' using (select 1 case) loop
  end loop;

  if (select true case) then
    null;
  elsif (select true case) then
    null;
  end if;

  case (select 1 case)
    when 1 then
      null;
  end case;

  case
    when (select true case) then
      null;
  end case;
end
$$;
