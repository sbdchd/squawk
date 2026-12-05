create domain d text not null collate "C";

create domain d text collate "C" check (value <> '') not null;
