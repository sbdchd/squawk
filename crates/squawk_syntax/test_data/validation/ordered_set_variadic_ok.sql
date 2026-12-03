drop aggregate if exists a (variadic "any" order by variadic "any");

create aggregate a (int order by int) (sfunc = sf, stype = int);

create aggregate a (variadic int[] order by variadic int []) (sfunc = sf, stype = int);
