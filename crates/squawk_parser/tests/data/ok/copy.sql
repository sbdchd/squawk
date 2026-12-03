-- simple_copy_from
copy copytest from '/tmp/copy.data';

-- copy_from_stdin
COPY country FROM STDIN;

-- copy_from_stdin_with_options
COPY country (id, name) FROM STDIN (FORMAT csv, HEADER true);

-- copy_to
COPY country TO STDOUT (DELIMITER '|');

-- copy_from
COPY country FROM '/usr1/proj/bray/sql/country_data';

-- copy_to_file
COPY (SELECT * FROM country WHERE country_name LIKE 'A%') TO '/usr1/proj/bray/sql/a_list_countries.copy';

-- copy_to_compress_filed
COPY country TO PROGRAM 'gzip > /usr1/proj/bray/sql/country_data.gz';

-- log_setting
copy x (i, y) from '/tmp/input.file' ( on_error ignore, log_verbosity verbose );

-- on_error
copy copytest from '/tmp/copy.data' ( on_error ignore );

-- all_the_options
copy t from 'foo' (
  format csv,
  freeze,
  freeze true,
  freeze false,
  delimiter ',',
  null '\n',
  default 'foo',
  header,
  header true,
  header false,
  header match,
  quote 'foo',
  escape 'bar',
  force_quote *,
  force_quote (a, b, c, d),
  force_not_null *,
  force_not_null (a),
  force_null *,
  force_null (a, b),
  on_error stop,
  on_error ignore,
  encoding 'utf8',
  log_verbosity verbose
);

-- legacy_force_quote
copy country to stdout with csv force quote a, b;

-- legacy_force_quote_star
copy country to stdout with csv force quote *;

-- legacy_force_not_null
copy country from stdin with csv force not null a, b;

-- legacy_force_not_null_star
copy country from stdin with csv force not null *;

-- legacy_options
copy country from stdin with binary delimiter as '|' null as '\n' quote '"' escape '\' encoding 'utf8';

-- parenthesized option arguments
copy t from stdin with (default ('x'));
copy t from stdin with (format ('csv', off, on, true, false));

copy x to stdin;

copy t to '/dev/null' delimiters '|';

copy t from stdin using delimiters '|' with null as 'x';
