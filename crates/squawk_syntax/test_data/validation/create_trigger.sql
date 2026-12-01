create constraint trigger tr after insert on t not valid for each row execute function f();

create trigger tr after delete on t deferrable initially deferred for each row execute function f();
