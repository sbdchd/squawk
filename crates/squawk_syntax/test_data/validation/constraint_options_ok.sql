create table t3 (a int not null no inherit);

create domain d as int check (value > 0) not null;
