create unique index on t (null);

create index on t ((x, y));

-- using is only for order by
create index on t (a using <);
create index on t (a using >);
