do $$
declare
  a int;
  b constant text := 'x';
  c numeric(10, 2) default 0;
  d text collate "C" not null = 'y';
  e some_table.some_col%type;
begin
  null;
end
$$;

-- `default` isn't reserved in PL/pgSQL, so it can name a collation
do $$
declare
  a varchar collate default := 'a';
  b text collate pg_catalog."C";
begin
  null;
end
$$;
