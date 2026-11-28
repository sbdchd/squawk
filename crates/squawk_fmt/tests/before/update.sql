update foo set a = 1;

UPDATE ONLY (foo) AS f SET a = 1, b = DEFAULT FROM bar WHERE f.id = bar.id RETURNING f.*;

UPDATE foo SET (a, b) = ROW (1, DEFAULT), (c, d) = (SELECT x, y FROM bar), payload."select"[1][2:3] = 4;

UPDATE a_very_long_schema_name.a_very_long_table_name SET a_very_long_first_column_name = 'a very long replacement value', a_very_long_second_column_name = 'another very long replacement value' WHERE organization_id = 12345 AND status = 'active' RETURNING id, a_very_long_first_column_name;

WITH changed AS (UPDATE foo SET a = 1 WHERE id = 2 RETURNING id) SELECT * FROM changed;

WITH source AS (SELECT id, value FROM incoming) UPDATE foo SET value = source.value FROM source WHERE foo.id = source.id RETURNING foo.id;

/*before*/ UPDATE /*a*/ ONLY /*b*/ (/*c*/ public /*d*/ . /*e*/ foo /*f*/) /*g*/ FOR /*h*/ PORTION /*i*/ OF /*j*/ valid_at /*k*/ FROM /*l*/ 1 /*m*/ TO /*n*/ 2 /*o*/ AS /*p*/ f /*q*/ SET /*r*/ payload /*s*/ . /*t*/ field /*u*/ [/*v*/ 1 /*w*/ : /*x*/ 2 /*y*/] /*z*/ = /*aa*/ 'new' /*ab*/, /*ac*/ (/*ad*/ a /*ae*/, /*af*/ b /*ag*/) /*ah*/ = /*ai*/ ROW /*aj*/ (/*ak*/ 1 /*al*/, /*am*/ DEFAULT /*an*/) /*ao*/ FROM /*ap*/ bar /*aq*/ WHERE /*ar*/ f.id = bar.id /*as*/ RETURNING /*at*/ f.id /*au*/, /*av*/ f.payload /*aw*/;

-- top
with source as ( -- trailing with
  select id, value from incoming -- trailing select
) -- trailing paren
update foo -- trailing update
set value = source.value -- trailing set
from source -- trailing from
where foo.id = source.id -- trailing where
returning foo.id; -- trailing returning
-- bottom

update foo set a = (select count(*) from a_very_long_relation_name_that_forces_the_subquery_to_wrap_ab);

update foo set a = array[a_very_long_first_array_expression, a_very_long_second_array_expression, a_very_long_third_array_expression];

update foo set a = coalesce(a_very_long_first_expression, a_very_long_second_expression, a_very_long_third_expression);

UPDATE foo SET a = 1 RETURNING (aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbbbbbbbbbbbbbbbbbbbbb);

UPDATE foo SET a = 1 RETURNING aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbbbbbbbbbbbbbbbbbbbbb;

update foo set -- before column
a = f(1);

update foo set -- before column
a = 1, b = 2;

update foo set a = 1 returning -- before target
f(a);

update foo set a = 1 returning -- before target
a, b;

update foo set a = 1 returning a_very_long_returning_target_name_that_definitely_does_not_fit_here_okay;

update /* TEMPLATE: schema */ river_job set
  -- If the job is actively running, we want to let its current client and
  -- producer handle the cancellation. Otherwise, immediately cancel it.
  state = case when state = 'running' then state else 'cancelled' end,
  finalized_at = case
    when state = 'running' then finalized_at
    else coalesce(sqlc.narg('now')::timestamptz, now())
  end,
  -- Mark the job as cancelled by query so that the rescuer knows not to
  -- rescue it, even if it gets stuck in the running state:
  metadata = jsonb_set(
    metadata,
    '{cancel_attempted_at}'::text[],
    @cancel_attempted_at::jsonb,
    true
  );

update x for portion of x from 1 to 2 in set x = 1;
