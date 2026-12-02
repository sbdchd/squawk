do $$
begin
  begin
    null;
  end
end
$$;

do $$
begin
  <<inner>>
  begin
    null;
  end inner
end
$$;

do $$
begin
  null;
exception
  when division_by_zero or then
    null;
end
$$;

do $$
declare
  a int;
  a text;
  b int not null;
begin
  null;
end
$$;

do $$
<<a>>
begin
  null;
end b
$$;

do $$
begin
  begin
    null;
  end nope;
end
$$;

do $$
begin
  null;
exception
end
$$;
