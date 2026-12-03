-- pg_docs
DO $$DECLARE r record;
BEGIN
    FOR r IN SELECT table_schema, table_name FROM information_schema.tables
             WHERE table_type = 'VIEW' AND table_schema = 'public'
    LOOP
        EXECUTE 'GRANT ALL ON ' || quote_ident(r.table_schema) || '.' || quote_ident(r.table_name) || ' TO webuser';
    END LOOP;
END$$;

-- do_with_language
do language plpgsql 'select 1';


do language 'plpgsql' 'begin end';

do language U&'plpgsql' 'begin end';

do language e'plpgsql' 'begin end';
