create constraint trigger tr after insert on t from t deferrable initially deferred for each row execute function f();

create constraint trigger tr after insert on t deferrable initially deferred enforced for each row execute function f();

create or replace trigger tr before insert on t for each row execute function f();

create trigger tr after insert on t referencing new table as n for each statement execute function f();

create trigger tr before insert on t for each row execute function f(, 'a');
