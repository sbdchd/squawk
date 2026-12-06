-- ok
alter index i alter column 1 set statistics 1000;
alter index i alter column 32767 set statistics 1000;

-- err
alter index i alter column 0 set statistics 1000;
alter index i alter column 32768 set statistics 1000;
