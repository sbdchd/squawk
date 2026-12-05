create domain d as int check (value > 0) not enforced;

-- multiple collate clauses
create domain d text collate "C" collate "POSIX";
