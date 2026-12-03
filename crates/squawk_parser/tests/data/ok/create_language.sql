-- simple
create language l;

-- full
create or replace trusted procedural language l
  handler foo.bar
  inline f.b
  validator x.y;


create trusted language l;
create trusted procedural language l;
create procedural language l;

create language l handler plpgsql_call_handler no validator;
