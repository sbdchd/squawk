---
id: dropping-foreign-key-constraint
title: dropping-foreign-key-constraint
---

## problem

Dropping a foreign key constraint requires an `ACCESS EXCLUSIVE` lock on the referenced table as well as the table being altered.

```sql
-- locks both "email" and "user", but only "email" is named
alter table email
  drop constraint email_user_id_fkey;
```

The referenced table doesn't appear in the statement, so it's easy to miss. The drop only changes the catalog and is fast, but the lock request has to wait for every transaction that is using either table. While it waits, new queries on that table queue up behind it, so a single slow query on the referenced table can stall both tables.

Squawk doesn't know the schema, so it can't tell if a constraint is a foreign key. It reports constraints with the name Postgres gives a foreign key by default: `<table>_<column>_fkey`, with a number added when that name is taken, like `<table>_<column>_fkey1`. Foreign keys with a custom name aren't reported.

A foreign key that references its own table only locks that table, which this rule can't tell apart.

This rule is enabled by default.

## solution

Running the migration with a short `lock_timeout` keeps a lock request that has to wait from stalling both tables for long, and you can retry if it's hit, see ["Safety requirements"](./safe_migrations.md#safety-requirements). This doesn't stop the rule from reporting the statement.

Exclude this rule with `--exclude dropping-foreign-key-constraint` if the table is not busy or the foreign key is not one that Postgres named.

This rule is separate from [`ban-drop-constraint`](ban-drop-constraint.md), which is about clients that rely on the guarantee the constraint provides.

## links

- [ALTER TABLE](https://www.postgresql.org/docs/current/sql-altertable.html)
- [Explicit Locking](https://www.postgresql.org/docs/current/explicit-locking.html#LOCKING-TABLES)
