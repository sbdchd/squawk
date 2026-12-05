create constraint trigger tr after insert on t not valid for each row execute function f();

create trigger tr after delete on t deferrable initially deferred for each row execute function f();

-- constraint triggers
create constraint trigger tr after insert on t deferrable initially deferred for each statement execute function f();
create constraint trigger tr before insert on t for each row execute function f();
create constraint trigger tr instead of insert on t for each row execute function f();
create or replace constraint trigger tr after insert on t for each row execute function f();
create constraint trigger tr after insert on t referencing new table as n for each row execute function f();
create constraint trigger tr after insert on t execute function f();
create constraint trigger tr after insert on t when (true) execute function f();

-- from requires a constraint trigger
create trigger tr after insert on t from t for each row execute function f();
create trigger tr after insert on t from t for each statement execute function f();
