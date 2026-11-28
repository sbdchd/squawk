alter publication selected_tables add table public.new_accounts, tables in schema archive;

alter publication selected_tables drop table public.old_accounts;

alter publication selected_tables add table public.first_table, /* before omitted table */ public.second_table;

alter publication selected_tables set tables in schema first_schema, /* before omitted schema */ second_schema;

alter publication selected_tables set table public.accounts (id) where (id > 200);

alter publication everything set all tables except (table private.tokens, audit.logs), all sequences;

alter publication everything set (publish = 'insert, update');

alter publication everything owner to replication_admin;

alter publication everything rename to all_changes;

alter /* after alter */ publication /* before name */ commented_pub set /* before object */ table /* before table name */ public.commented, /* after comma */ current_schema /* before semicolon */;

alter publication p set (publish = off.x);
