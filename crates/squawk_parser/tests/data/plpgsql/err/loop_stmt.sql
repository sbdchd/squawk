do $$
begin
  loop
    null;
  end;

  while 1 = 1
    null;
  end loop;

  loop
    null;
  end loop

  exit when
end
$$;

do $$
begin
  loop
    exit;
  end loop nope;
end
$$;

do $$
begin
  exit;
  continue;
end
$$;

do $$
<<b>>
begin
  loop
    continue b;
  end loop;
end b
$$;
