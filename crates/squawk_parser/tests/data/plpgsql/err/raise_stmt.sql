do $$
begin
  raise notice 'x' using bogus = 1;
  raise notice 'x' using errcode;
  raise notice 'x' using errcode = ;
  raise sqlstate;
  raise exception;
end
$$;

do $$
begin
  raise notice '%';
  raise notice 'no placeholders', 1;
  raise notice '%%', 1;
  raise notice '% and %', 1, 2;
  raise sqlstate '1234';
  raise sqlstate 'abcde';
  raise sqlstate '22012';
exception
  when sqlstate 'P000' then
    null;
end
$$;
