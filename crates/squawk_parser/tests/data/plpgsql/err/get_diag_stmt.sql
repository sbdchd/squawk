do $$
declare
  x int;
begin
  get diagnostics x = bogus;
  get diagnostics x = "row_count";
  get diagnostics x row_count;
  get diagnostics x[1] = row_count;
  get diagnostics;
end
$$;

do $$
declare
  t text;
  n bigint;
begin
  get current diagnostics t = message_text;
  get diagnostics t = pg_exception_detail;
  get stacked diagnostics n = row_count;
  get stacked diagnostics t = pg_context;
  get diagnostics t = pg_context;
end
$$;
