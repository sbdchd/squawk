-- ok
select e'a\U00000062';
select e'\\u00';
select e'no escapes here';

-- errors
select E'\u00';
select E'\UFFFF';
select E'hello \UFGFF world';

-- null characters
select e'\0';
select e'\x00';
select e'a\400';
select e'\u0000';

-- invalid UTF-8
select e'\377';
select e'\x80';
select e'\xc3';
select e'é\xa9';

-- surrogates and range
select e'\uD800';
select e'\uDE00';
select e'\uD83D x';
select e'\uD83D';
select e'\U00110000';
