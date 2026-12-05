create aggregate a (variadic int[] order by int) (sfunc = sf, stype = int);

create aggregate a (variadic int[] order by int, int) (sfunc = sf, stype = int);

drop aggregate if exists a (variadic int[] order by int);
