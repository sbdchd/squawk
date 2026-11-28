-- pg_docs
reset some_config_param;
reset all;

reset foo.bar.buzz;
reset time zone;
reset transaction isolation level;
reset session authorization;

-- keyword named settings
reset session;
reset session.x;
reset role.x;
reset role.x.x;
