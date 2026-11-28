-- simple
set work_mem = '1MB';
set work_mem to '1MB';
set work_mem to default;
set work_mem from current;
set search_path = a, b;

-- scopes
set local work_mem = '1MB';
set session work_mem = '1MB';

-- session and local are the configuration parameter
set local = 1;
set local to 1;
set local.x = 1;
set local from current;
set session = 1;
set session.x = 1;
set role = 'x';
set local role = 'x';
set session role = x;

set role from current;
set names.x = 1;

-- keyword named settings
set session session.x = 1;
set transaction = 1;
set session characteristics.x = 1;
set local transaction.x = 1;
set local role.x = 1;
set constraints = 1;
