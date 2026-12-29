-- squawk-ignore-file
-- pg version: 19.0
-- update via:
--   cargo xtask sync-builtins

-- size: -1, align: 4
create type hll;

-- size: 8, align: 8
create type hll_hashval;

create function hll(hll, integer, boolean) returns hll
  language c
  immutable
  strict
  parallel safe;

create function hll_add(hll, hll_hashval) returns hll
  language c
  immutable
  strict
  parallel safe;

create function hll_add_rev(hll_hashval, hll) returns hll
  language c
  immutable
  strict
  parallel safe;

create function hll_add_trans0(internal, hll_hashval) returns internal
  language c
  parallel safe;

create function hll_add_trans1(internal, hll_hashval, integer) returns internal
  language c
  parallel safe;

create function hll_add_trans2(
  internal,
  hll_hashval,
  integer,
  integer
) returns internal
  language c
  parallel safe;

create function hll_add_trans3(
  internal,
  hll_hashval,
  integer,
  integer,
  bigint
) returns internal
  language c
  parallel safe;

create function hll_add_trans4(
  internal,
  hll_hashval,
  integer,
  integer,
  bigint,
  integer
) returns internal
  language c
  parallel safe;

create function hll_card_unpacked(internal) returns double precision
  language c
  parallel safe;

create function hll_cardinality(hll) returns double precision
  language c
  immutable
  strict
  parallel safe;

create function hll_ceil_card_unpacked(internal) returns bigint
  language c
  parallel safe;

create function hll_deserialize(bytea, internal) returns internal
  language c
  immutable
  strict
  parallel safe;

create function hll_empty() returns hll
  language c
  immutable
  strict
  parallel safe;

create function hll_empty(integer) returns hll
  language c
  immutable
  strict
  parallel safe;

create function hll_empty(integer, integer) returns hll
  language c
  immutable
  strict
  parallel safe;

create function hll_empty(integer, integer, bigint) returns hll
  language c
  immutable
  strict
  parallel safe;

create function hll_empty(integer, integer, bigint, integer) returns hll
  language c
  immutable
  strict
  parallel safe;

create function hll_eq(hll, hll) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function hll_expthresh(
  hll,
  out specified bigint,
  out effective bigint
) returns record
  language c
  immutable
  strict
  parallel safe;

create function hll_floor_card_unpacked(internal) returns bigint
  language c
  parallel safe;

create function hll_hash_any(anyelement, integer default 0) returns hll_hashval
  language c
  immutable
  strict
  parallel safe;

create function hll_hash_bigint(bigint, integer default 0) returns hll_hashval
  language c
  immutable
  strict
  parallel safe;

create function hll_hash_boolean(boolean, integer default 0) returns hll_hashval
  language c
  immutable
  strict
  parallel safe;

create function hll_hash_bytea(bytea, integer default 0) returns hll_hashval
  language c
  immutable
  strict
  parallel safe;

create function hll_hash_integer(integer, integer default 0) returns hll_hashval
  language c
  immutable
  strict
  parallel safe;

create function hll_hash_smallint(
  smallint,
  integer default 0
) returns hll_hashval
  language c
  immutable
  strict
  parallel safe;

create function hll_hash_text(text, integer default 0) returns hll_hashval
  language c
  immutable
  strict
  parallel safe;

create function hll_hashval(bigint) returns hll_hashval
  language c
  immutable
  strict
  parallel safe;

create function hll_hashval_eq(hll_hashval, hll_hashval) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function hll_hashval_in(cstring, oid, integer) returns hll_hashval
  language c
  immutable
  strict
  parallel safe;

create function hll_hashval_int4(integer) returns hll_hashval
  language c
  immutable
  strict
  parallel safe;

create function hll_hashval_ne(hll_hashval, hll_hashval) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function hll_hashval_out(hll_hashval) returns cstring
  language c
  immutable
  strict
  parallel safe;

create function hll_in(cstring, oid, integer) returns hll
  language c
  immutable
  strict
  parallel safe;

create function hll_log2m(hll) returns integer
  language c
  immutable
  strict
  parallel safe;

create function hll_ne(hll, hll) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function hll_out(hll) returns cstring
  language c
  immutable
  strict
  parallel safe;

create function hll_pack(internal) returns hll
  language c
  parallel safe;

create function hll_print(hll) returns cstring
  language c
  immutable
  strict
  parallel safe;

create function hll_recv(internal) returns hll
  language c
  immutable
  strict
  parallel safe;

create function hll_regwidth(hll) returns integer
  language c
  immutable
  strict
  parallel safe;

create function hll_schema_version(hll) returns integer
  language c
  immutable
  strict
  parallel safe;

create function hll_send(hll) returns bytea
  language c
  immutable
  strict
  parallel safe;

create function hll_serialize(internal) returns bytea
  language c
  immutable
  strict
  parallel safe;

create function hll_set_defaults(
  i_log2m integer,
  i_regwidth integer,
  i_expthresh bigint,
  i_sparseon integer,
  out o_log2m integer,
  out o_regwidth integer,
  out o_expthresh bigint,
  out o_sparseon integer
) returns record
  language c
  immutable
  strict;

create function hll_set_max_sparse(integer) returns integer
  language c
  immutable
  strict;

create function hll_set_output_version(integer) returns integer
  language c
  immutable
  strict;

create function hll_sparseon(hll) returns integer
  language c
  immutable
  strict
  parallel safe;

create function hll_type(hll) returns integer
  language c
  immutable
  strict
  parallel safe;

create function hll_typmod_in(cstring[]) returns integer
  language c
  immutable
  strict
  parallel safe;

create function hll_typmod_out(integer) returns cstring
  language c
  immutable
  strict
  parallel safe;

create function hll_union(hll, hll) returns hll
  language c
  immutable
  strict
  parallel safe;

create function hll_union_internal(internal, internal) returns internal
  language c
  parallel safe;

create function hll_union_trans(internal, hll) returns internal
  language c
  parallel safe;

create type hll (
  input = hll_in,
  output = hll_out,
  typmod_in = hll_typmod_in,
  typmod_out = hll_typmod_out,
  storage = external
);

create type hll_hashval (
  input = hll_hashval_in,
  output = hll_hashval_out
);

create operator # (
  rightarg = hll,
  function = hll_cardinality
);

create operator <> (
  leftarg = hll,
  rightarg = hll,
  function = hll_ne,
  commutator = <>,
  negator = =
);

create operator <> (
  leftarg = hll_hashval,
  rightarg = hll_hashval,
  function = hll_hashval_ne,
  commutator = <>,
  negator = =
);

create operator = (
  leftarg = hll,
  rightarg = hll,
  function = hll_eq,
  commutator = =,
  negator = <>,
  merges
);

create operator = (
  leftarg = hll_hashval,
  rightarg = hll_hashval,
  function = hll_hashval_eq,
  commutator = =,
  negator = <>,
  merges
);

create operator || (
  leftarg = hll,
  rightarg = hll,
  function = hll_union
);

create operator || (
  leftarg = hll,
  rightarg = hll_hashval,
  function = hll_add
);

create operator || (
  leftarg = hll_hashval,
  rightarg = hll,
  function = hll_add_rev
);

create aggregate hll_add_agg(hll_hashval) (
  sfunc = hll_add_trans0,
  stype = internal,
  finalfunc = hll_pack,
  combinefunc = hll_union_internal,
  serialfunc = hll_serialize,
  deserialfunc = hll_deserialize,
  parallel = safe,
  sspace = 131120
);

create aggregate hll_add_agg(hll_hashval, integer) (
  sfunc = hll_add_trans1,
  stype = internal,
  finalfunc = hll_pack,
  combinefunc = hll_union_internal,
  serialfunc = hll_serialize,
  deserialfunc = hll_deserialize,
  parallel = safe,
  sspace = 131120
);

create aggregate hll_add_agg(hll_hashval, integer, integer) (
  sfunc = hll_add_trans2,
  stype = internal,
  finalfunc = hll_pack,
  combinefunc = hll_union_internal,
  serialfunc = hll_serialize,
  deserialfunc = hll_deserialize,
  parallel = safe,
  sspace = 131120
);

create aggregate hll_add_agg(hll_hashval, integer, integer, bigint) (
  sfunc = hll_add_trans3,
  stype = internal,
  finalfunc = hll_pack,
  combinefunc = hll_union_internal,
  serialfunc = hll_serialize,
  deserialfunc = hll_deserialize,
  parallel = safe,
  sspace = 131120
);

create aggregate hll_add_agg(hll_hashval, integer, integer, bigint, integer) (
  sfunc = hll_add_trans4,
  stype = internal,
  finalfunc = hll_pack,
  combinefunc = hll_union_internal,
  serialfunc = hll_serialize,
  deserialfunc = hll_deserialize,
  parallel = safe,
  sspace = 131120
);

create aggregate hll_union_agg(hll) (
  sfunc = hll_union_trans,
  stype = internal,
  finalfunc = hll_pack,
  combinefunc = hll_union_internal,
  serialfunc = hll_serialize,
  deserialfunc = hll_deserialize,
  parallel = safe
);

create cast (bigint as hll_hashval) without function;

create cast (bytea as hll) without function;

create cast (hll as hll) with function hll(hll, integer, boolean) as implicit;

create cast (integer as hll_hashval) with function hll_hashval_int4(integer);
