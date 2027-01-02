-- squawk-ignore-file
-- pg version: 19.0
-- update via:
--   cargo xtask sync-builtins

-- size: -1, align: 4
create type citext;

create function citext(boolean) returns citext
  language internal
  immutable
  strict
  parallel safe;

create function citext(character) returns citext
  language internal
  immutable
  strict
  parallel safe;

create function citext(inet) returns citext
  language internal
  immutable
  strict
  parallel safe;

create function citext_cmp(citext, citext) returns integer
  language c
  immutable
  strict
  parallel safe;

create function citext_eq(citext, citext) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function citext_ge(citext, citext) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function citext_gt(citext, citext) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function citext_hash(citext) returns integer
  language c
  immutable
  strict
  parallel safe;

create function citext_hash_extended(citext, bigint) returns bigint
  language c
  immutable
  strict
  parallel safe;

create function citext_larger(citext, citext) returns citext
  language c
  immutable
  strict
  parallel safe;

create function citext_le(citext, citext) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function citext_lt(citext, citext) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function citext_ne(citext, citext) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function citext_pattern_cmp(citext, citext) returns integer
  language c
  immutable
  strict
  parallel safe;

create function citext_pattern_ge(citext, citext) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function citext_pattern_gt(citext, citext) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function citext_pattern_le(citext, citext) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function citext_pattern_lt(citext, citext) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function citext_smaller(citext, citext) returns citext
  language c
  immutable
  strict
  parallel safe;

create function citextin(cstring) returns citext
  language internal
  immutable
  strict
  parallel safe;

create function citextout(citext) returns cstring
  language internal
  immutable
  strict
  parallel safe;

create function citextrecv(internal) returns citext
  language internal
  stable
  strict
  parallel safe;

create function citextsend(citext) returns bytea
  language internal
  stable
  strict
  parallel safe;

create function regexp_match(string citext, pattern citext) returns text[]
  language sql
  immutable
  strict
  parallel safe;

create function regexp_match(
  string citext,
  pattern citext,
  flags text
) returns text[]
  language sql
  immutable
  strict
  parallel safe;

create function regexp_matches(
  string citext,
  pattern citext
) returns setof text[]
  language sql
  immutable
  strict
  parallel safe
  rows 1;

create function regexp_matches(
  string citext,
  pattern citext,
  flags text
) returns setof text[]
  language sql
  immutable
  strict
  parallel safe
  rows 10;

create function regexp_replace(
  string citext,
  pattern citext,
  replacement text
) returns text
  language sql
  immutable
  strict
  parallel safe;

create function regexp_replace(
  string citext,
  pattern citext,
  replacement text,
  flags text
) returns text
  language sql
  immutable
  strict
  parallel safe;

create function regexp_split_to_array(
  string citext,
  pattern citext
) returns text[]
  language sql
  immutable
  strict
  parallel safe;

create function regexp_split_to_array(
  string citext,
  pattern citext,
  flags text
) returns text[]
  language sql
  immutable
  strict
  parallel safe;

create function regexp_split_to_table(
  string citext,
  pattern citext
) returns setof text
  language sql
  immutable
  strict
  parallel safe;

create function regexp_split_to_table(
  string citext,
  pattern citext,
  flags text
) returns setof text
  language sql
  immutable
  strict
  parallel safe;

create function replace(citext, citext, citext) returns text
  language sql
  immutable
  strict
  parallel safe;

create function split_part(citext, citext, integer) returns text
  language sql
  immutable
  strict
  parallel safe;

create function strpos(citext, citext) returns integer
  language sql
  immutable
  strict
  parallel safe;

create function texticlike(citext, citext) returns boolean
  language internal
  immutable
  strict
  parallel safe;

create function texticlike(citext, text) returns boolean
  language internal
  immutable
  strict
  parallel safe;

create function texticnlike(citext, citext) returns boolean
  language internal
  immutable
  strict
  parallel safe;

create function texticnlike(citext, text) returns boolean
  language internal
  immutable
  strict
  parallel safe;

create function texticregexeq(citext, citext) returns boolean
  language internal
  immutable
  strict
  parallel safe;

create function texticregexeq(citext, text) returns boolean
  language internal
  immutable
  strict
  parallel safe;

create function texticregexne(citext, citext) returns boolean
  language internal
  immutable
  strict
  parallel safe;

create function texticregexne(citext, text) returns boolean
  language internal
  immutable
  strict
  parallel safe;

create function translate(citext, citext, text) returns text
  language sql
  immutable
  strict
  parallel safe;

create type citext (
  input = citextin,
  output = citextout,
  category = 'S',
  collatable = true,
  storage = extended
);

create operator !~ (
  leftarg = citext,
  rightarg = citext,
  function = texticregexne,
  negator = ~
);

create operator !~ (
  leftarg = citext,
  rightarg = text,
  function = texticregexne,
  negator = ~
);

create operator !~* (
  leftarg = citext,
  rightarg = citext,
  function = texticregexne,
  negator = ~*
);

create operator !~* (
  leftarg = citext,
  rightarg = text,
  function = texticregexne,
  negator = ~*
);

create operator !~~ (
  leftarg = citext,
  rightarg = citext,
  function = texticnlike,
  negator = ~~
);

create operator !~~ (
  leftarg = citext,
  rightarg = text,
  function = texticnlike,
  negator = ~~
);

create operator !~~* (
  leftarg = citext,
  rightarg = citext,
  function = texticnlike,
  negator = ~~*
);

create operator !~~* (
  leftarg = citext,
  rightarg = text,
  function = texticnlike,
  negator = ~~*
);

create operator < (
  leftarg = citext,
  rightarg = citext,
  function = citext_lt,
  commutator = >,
  negator = >=
);

create operator <= (
  leftarg = citext,
  rightarg = citext,
  function = citext_le,
  commutator = >=,
  negator = >
);

create operator <> (
  leftarg = citext,
  rightarg = citext,
  function = citext_ne,
  commutator = <>,
  negator = =
);

create operator = (
  leftarg = citext,
  rightarg = citext,
  function = citext_eq,
  commutator = =,
  negator = <>,
  hashes,
  merges
);

create operator > (
  leftarg = citext,
  rightarg = citext,
  function = citext_gt,
  commutator = <,
  negator = <=
);

create operator >= (
  leftarg = citext,
  rightarg = citext,
  function = citext_ge,
  commutator = <=,
  negator = <
);

create operator ~ (
  leftarg = citext,
  rightarg = citext,
  function = texticregexeq,
  negator = !~
);

create operator ~ (
  leftarg = citext,
  rightarg = text,
  function = texticregexeq,
  negator = !~
);

create operator ~* (
  leftarg = citext,
  rightarg = citext,
  function = texticregexeq,
  negator = !~*
);

create operator ~* (
  leftarg = citext,
  rightarg = text,
  function = texticregexeq,
  negator = !~*
);

create operator ~<=~ (
  leftarg = citext,
  rightarg = citext,
  function = citext_pattern_le,
  commutator = ~>=~,
  negator = ~>~
);

create operator ~<~ (
  leftarg = citext,
  rightarg = citext,
  function = citext_pattern_lt,
  commutator = ~>~,
  negator = ~>=~
);

create operator ~>=~ (
  leftarg = citext,
  rightarg = citext,
  function = citext_pattern_ge,
  commutator = ~<=~,
  negator = ~<~
);

create operator ~>~ (
  leftarg = citext,
  rightarg = citext,
  function = citext_pattern_gt,
  commutator = ~<~,
  negator = ~<=~
);

create operator ~~ (
  leftarg = citext,
  rightarg = citext,
  function = texticlike,
  negator = !~~
);

create operator ~~ (
  leftarg = citext,
  rightarg = text,
  function = texticlike,
  negator = !~~
);

create operator ~~* (
  leftarg = citext,
  rightarg = citext,
  function = texticlike,
  negator = !~~*
);

create operator ~~* (
  leftarg = citext,
  rightarg = text,
  function = texticlike,
  negator = !~~*
);

create operator family citext_ops
  using btree;

create operator family citext_ops
  using hash;

create operator family citext_pattern_ops
  using btree;

create operator class citext_ops
  default for type citext
  using btree
  family citext_ops as
    operator 1 < (citext, citext),
    operator 2 <= (citext, citext),
    operator 3 = (citext, citext),
    operator 4 >= (citext, citext),
    operator 5 > (citext, citext),
    function 1 (citext, citext) citext_cmp(citext, citext),
    storage citext;

create operator class citext_ops
  default for type citext
  using hash
  family citext_ops as
    operator 1 = (citext, citext),
    function 1 (citext, citext) citext_hash(citext),
    storage citext;

create operator class citext_pattern_ops
  for type citext
  using btree
  family citext_pattern_ops as
    operator 1 ~<~ (citext, citext),
    operator 2 ~<=~ (citext, citext),
    operator 3 = (citext, citext),
    operator 4 ~>=~ (citext, citext),
    operator 5 ~>~ (citext, citext),
    function 1 (citext, citext) citext_pattern_cmp(citext, citext),
    storage citext;

create aggregate max(citext) (
  sfunc = citext_larger,
  stype = citext,
  combinefunc = citext_larger,
  sortop = operator(>),
  parallel = safe
);

create aggregate min(citext) (
  sfunc = citext_smaller,
  stype = citext,
  combinefunc = citext_smaller,
  sortop = operator(<),
  parallel = safe
);

alter operator family citext_ops
  using hash
  add function 2 (citext, citext) citext_hash_extended(citext, bigint);

create cast (boolean as citext) with function citext(boolean) as assignment;

create cast (character as citext) with function citext(character) as assignment;

create cast (character varying as citext) without function as assignment;

create cast (citext as character) without function as assignment;

create cast (citext as character varying) without function as implicit;

create cast (citext as text) without function as implicit;

create cast (inet as citext) with function citext(inet) as assignment;

create cast (text as citext) without function as assignment;
