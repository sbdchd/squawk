-- missing alter_table
add column foo boolean;

-- mismatch options
alter table t alter constraint c not deferrable initially deferred;

alter table t 
validate constraint foo validate constraint b ;
--                     ^ missing comma

-- pg 18 only, via: https://www.depesz.com/2025/05/01/waiting-for-postgresql-18-allow-not-null-constraints-to-be-added-as-not-valid/
alter table public.copy_2 add constraint id_not_null not null id not valid;

-- missing comma
alter foreign table t
  alter c set (a b = 1);

-- extra comma
alter foreign table t
  alter c set (a, , b = 1);

-- keyword in merge partitions list
ALTER TABLE t MERGE PARTITIONS (USER);
ALTER TABLE t MERGE PARTITIONS (a, CURRENT_USER) INTO b;

-- trailing comma in action list
ALTER TABLE t
  ADD c t[] DEFAULT (())::t[],
  ALTER c SET DEFAULT ''::d + (()),

alter table rename;

alter table t enable trigger select;

alter table t add column select int;
