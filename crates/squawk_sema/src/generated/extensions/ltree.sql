-- squawk-ignore-file
-- pg version: 19.0
-- update via:
--   cargo xtask sync-builtins

-- size: -1, align: 4
create type lquery;

-- size: -1, align: 4
create type ltree;

-- size: -1, align: 4
create type ltree_gist;

-- size: -1, align: 4
create type ltxtquery;

create function _lt_q_regex(ltree[], lquery[]) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function _lt_q_rregex(lquery[], ltree[]) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function _ltq_extract_regex(ltree[], lquery) returns ltree
  language c
  immutable
  strict
  parallel safe;

create function _ltq_regex(ltree[], lquery) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function _ltq_rregex(lquery, ltree[]) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function _ltree_compress(internal) returns internal
  language c
  immutable
  strict
  parallel safe;

create function _ltree_consistent(
  internal,
  ltree[],
  smallint,
  oid,
  internal
) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function _ltree_extract_isparent(ltree[], ltree) returns ltree
  language c
  immutable
  strict
  parallel safe;

create function _ltree_extract_risparent(ltree[], ltree) returns ltree
  language c
  immutable
  strict
  parallel safe;

create function _ltree_gist_options(internal) returns void
  language c
  immutable
  parallel safe;

create function _ltree_isparent(ltree[], ltree) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function _ltree_penalty(internal, internal, internal) returns internal
  language c
  immutable
  strict
  parallel safe;

create function _ltree_picksplit(internal, internal) returns internal
  language c
  immutable
  strict
  parallel safe;

create function _ltree_r_isparent(ltree, ltree[]) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function _ltree_r_risparent(ltree, ltree[]) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function _ltree_risparent(ltree[], ltree) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function _ltree_same(ltree_gist, ltree_gist, internal) returns internal
  language c
  immutable
  strict
  parallel safe;

create function _ltree_union(internal, internal) returns ltree_gist
  language c
  immutable
  strict
  parallel safe;

create function _ltxtq_exec(ltree[], ltxtquery) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function _ltxtq_extract_exec(ltree[], ltxtquery) returns ltree
  language c
  immutable
  strict
  parallel safe;

create function _ltxtq_rexec(ltxtquery, ltree[]) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function hash_ltree(ltree) returns integer
  language c
  immutable
  strict
  parallel safe;

create function hash_ltree_extended(ltree, bigint) returns bigint
  language c
  immutable
  strict
  parallel safe;

create function index(ltree, ltree) returns integer
  language c
  immutable
  strict
  parallel safe;

create function index(ltree, ltree, integer) returns integer
  language c
  immutable
  strict
  parallel safe;

create function lca(ltree, ltree) returns ltree
  language c
  immutable
  strict
  parallel safe;

create function lca(ltree, ltree, ltree) returns ltree
  language c
  immutable
  strict
  parallel safe;

create function lca(ltree, ltree, ltree, ltree) returns ltree
  language c
  immutable
  strict
  parallel safe;

create function lca(ltree, ltree, ltree, ltree, ltree) returns ltree
  language c
  immutable
  strict
  parallel safe;

create function lca(ltree, ltree, ltree, ltree, ltree, ltree) returns ltree
  language c
  immutable
  strict
  parallel safe;

create function lca(
  ltree,
  ltree,
  ltree,
  ltree,
  ltree,
  ltree,
  ltree
) returns ltree
  language c
  immutable
  strict
  parallel safe;

create function lca(
  ltree,
  ltree,
  ltree,
  ltree,
  ltree,
  ltree,
  ltree,
  ltree
) returns ltree
  language c
  immutable
  strict
  parallel safe;

create function lca(ltree[]) returns ltree
  language c
  immutable
  strict
  parallel safe;

create function lquery_in(cstring) returns lquery
  language c
  immutable
  strict
  parallel safe;

create function lquery_out(lquery) returns cstring
  language c
  immutable
  strict
  parallel safe;

create function lquery_recv(internal) returns lquery
  language c
  immutable
  strict
  parallel safe;

create function lquery_send(lquery) returns bytea
  language c
  immutable
  strict
  parallel safe;

create function lt_q_regex(ltree, lquery[]) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function lt_q_rregex(lquery[], ltree) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function ltq_regex(ltree, lquery) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function ltq_rregex(lquery, ltree) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function ltree2text(ltree) returns text
  language c
  immutable
  strict
  parallel safe;

create function ltree_addltree(ltree, ltree) returns ltree
  language c
  immutable
  strict
  parallel safe;

create function ltree_addtext(ltree, text) returns ltree
  language c
  immutable
  strict
  parallel safe;

create function ltree_cmp(ltree, ltree) returns integer
  language c
  immutable
  strict
  parallel safe;

create function ltree_compress(internal) returns internal
  language c
  immutable
  strict
  parallel safe;

create function ltree_consistent(
  internal,
  ltree,
  smallint,
  oid,
  internal
) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function ltree_decompress(internal) returns internal
  language c
  immutable
  strict
  parallel safe;

create function ltree_eq(ltree, ltree) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function ltree_ge(ltree, ltree) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function ltree_gist_in(cstring) returns ltree_gist
  language c
  immutable
  strict
  parallel safe;

create function ltree_gist_options(internal) returns void
  language c
  immutable
  parallel safe;

create function ltree_gist_out(ltree_gist) returns cstring
  language c
  immutable
  strict
  parallel safe;

create function ltree_gt(ltree, ltree) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function ltree_in(cstring) returns ltree
  language c
  immutable
  strict
  parallel safe;

create function ltree_isparent(ltree, ltree) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function ltree_le(ltree, ltree) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function ltree_lt(ltree, ltree) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function ltree_ne(ltree, ltree) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function ltree_out(ltree) returns cstring
  language c
  immutable
  strict
  parallel safe;

create function ltree_penalty(internal, internal, internal) returns internal
  language c
  immutable
  strict
  parallel safe;

create function ltree_picksplit(internal, internal) returns internal
  language c
  immutable
  strict
  parallel safe;

create function ltree_recv(internal) returns ltree
  language c
  immutable
  strict
  parallel safe;

create function ltree_risparent(ltree, ltree) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function ltree_same(ltree_gist, ltree_gist, internal) returns internal
  language c
  immutable
  strict
  parallel safe;

create function ltree_send(ltree) returns bytea
  language c
  immutable
  strict
  parallel safe;

create function ltree_textadd(text, ltree) returns ltree
  language c
  immutable
  strict
  parallel safe;

create function ltree_union(internal, internal) returns ltree_gist
  language c
  immutable
  strict
  parallel safe;

create function ltreeparentsel(
  internal,
  oid,
  internal,
  integer
) returns double precision
  language c
  immutable
  strict
  parallel safe;

create function ltxtq_exec(ltree, ltxtquery) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function ltxtq_in(cstring) returns ltxtquery
  language c
  immutable
  strict
  parallel safe;

create function ltxtq_out(ltxtquery) returns cstring
  language c
  immutable
  strict
  parallel safe;

create function ltxtq_recv(internal) returns ltxtquery
  language c
  immutable
  strict
  parallel safe;

create function ltxtq_rexec(ltxtquery, ltree) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function ltxtq_send(ltxtquery) returns bytea
  language c
  immutable
  strict
  parallel safe;

create function nlevel(ltree) returns integer
  language c
  immutable
  strict
  parallel safe;

create function subltree(ltree, integer, integer) returns ltree
  language c
  immutable
  strict
  parallel safe;

create function subpath(ltree, integer) returns ltree
  language c
  immutable
  strict
  parallel safe;

create function subpath(ltree, integer, integer) returns ltree
  language c
  immutable
  strict
  parallel safe;

create function text2ltree(text) returns ltree
  language c
  immutable
  strict
  parallel safe;

create type lquery (
  input = lquery_in,
  output = lquery_out,
  storage = extended
);

create type ltree (
  input = ltree_in,
  output = ltree_out,
  storage = extended
);

create type ltree_gist (
  input = ltree_gist_in,
  output = ltree_gist_out
);

create type ltxtquery (
  input = ltxtq_in,
  output = ltxtq_out,
  storage = extended
);

create operator < (
  leftarg = ltree,
  rightarg = ltree,
  function = ltree_lt,
  commutator = >,
  negator = >=
);

create operator <= (
  leftarg = ltree,
  rightarg = ltree,
  function = ltree_le,
  commutator = >=,
  negator = >
);

create operator <> (
  leftarg = ltree,
  rightarg = ltree,
  function = ltree_ne,
  commutator = <>,
  negator = =
);

create operator <@ (
  leftarg = ltree,
  rightarg = ltree,
  function = ltree_risparent,
  commutator = @>
);

create operator <@ (
  leftarg = ltree,
  rightarg = ltree[],
  function = _ltree_r_isparent,
  commutator = @>
);

create operator <@ (
  leftarg = ltree[],
  rightarg = ltree,
  function = _ltree_risparent,
  commutator = @>
);

create operator = (
  leftarg = ltree,
  rightarg = ltree,
  function = ltree_eq,
  commutator = =,
  negator = <>,
  hashes,
  merges
);

create operator > (
  leftarg = ltree,
  rightarg = ltree,
  function = ltree_gt,
  commutator = <,
  negator = <=
);

create operator >= (
  leftarg = ltree,
  rightarg = ltree,
  function = ltree_ge,
  commutator = <=,
  negator = <
);

create operator ? (
  leftarg = lquery[],
  rightarg = ltree,
  function = lt_q_rregex,
  commutator = ?
);

create operator ? (
  leftarg = lquery[],
  rightarg = ltree[],
  function = _lt_q_rregex,
  commutator = ?
);

create operator ? (
  leftarg = ltree,
  rightarg = lquery[],
  function = lt_q_regex,
  commutator = ?
);

create operator ? (
  leftarg = ltree[],
  rightarg = lquery[],
  function = _lt_q_regex,
  commutator = ?
);

create operator ?<@ (
  leftarg = ltree[],
  rightarg = ltree,
  function = _ltree_extract_risparent
);

create operator ?@ (
  leftarg = ltree[],
  rightarg = ltxtquery,
  function = _ltxtq_extract_exec
);

create operator ?@> (
  leftarg = ltree[],
  rightarg = ltree,
  function = _ltree_extract_isparent
);

create operator ?~ (
  leftarg = ltree[],
  rightarg = lquery,
  function = _ltq_extract_regex
);

create operator @ (
  leftarg = ltree,
  rightarg = ltxtquery,
  function = ltxtq_exec,
  commutator = @
);

create operator @ (
  leftarg = ltree[],
  rightarg = ltxtquery,
  function = _ltxtq_exec,
  commutator = @
);

create operator @ (
  leftarg = ltxtquery,
  rightarg = ltree,
  function = ltxtq_rexec,
  commutator = @
);

create operator @ (
  leftarg = ltxtquery,
  rightarg = ltree[],
  function = _ltxtq_rexec,
  commutator = @
);

create operator @> (
  leftarg = ltree,
  rightarg = ltree,
  function = ltree_isparent,
  commutator = <@
);

create operator @> (
  leftarg = ltree,
  rightarg = ltree[],
  function = _ltree_r_risparent,
  commutator = <@
);

create operator @> (
  leftarg = ltree[],
  rightarg = ltree,
  function = _ltree_isparent,
  commutator = <@
);

create operator ^<@ (
  leftarg = ltree,
  rightarg = ltree,
  function = ltree_risparent,
  commutator = ^@>
);

create operator ^<@ (
  leftarg = ltree,
  rightarg = ltree[],
  function = _ltree_r_isparent,
  commutator = ^@>
);

create operator ^<@ (
  leftarg = ltree[],
  rightarg = ltree,
  function = _ltree_risparent,
  commutator = ^@>
);

create operator ^? (
  leftarg = lquery[],
  rightarg = ltree,
  function = lt_q_rregex,
  commutator = ^?
);

create operator ^? (
  leftarg = lquery[],
  rightarg = ltree[],
  function = _lt_q_rregex,
  commutator = ^?
);

create operator ^? (
  leftarg = ltree,
  rightarg = lquery[],
  function = lt_q_regex,
  commutator = ^?
);

create operator ^? (
  leftarg = ltree[],
  rightarg = lquery[],
  function = _lt_q_regex,
  commutator = ^?
);

create operator ^@ (
  leftarg = ltree,
  rightarg = ltxtquery,
  function = ltxtq_exec,
  commutator = ^@
);

create operator ^@ (
  leftarg = ltree[],
  rightarg = ltxtquery,
  function = _ltxtq_exec,
  commutator = ^@
);

create operator ^@ (
  leftarg = ltxtquery,
  rightarg = ltree,
  function = ltxtq_rexec,
  commutator = ^@
);

create operator ^@ (
  leftarg = ltxtquery,
  rightarg = ltree[],
  function = _ltxtq_rexec,
  commutator = ^@
);

create operator ^@> (
  leftarg = ltree,
  rightarg = ltree,
  function = ltree_isparent,
  commutator = ^<@
);

create operator ^@> (
  leftarg = ltree,
  rightarg = ltree[],
  function = _ltree_r_risparent,
  commutator = ^<@
);

create operator ^@> (
  leftarg = ltree[],
  rightarg = ltree,
  function = _ltree_isparent,
  commutator = ^<@
);

create operator ^~ (
  leftarg = lquery,
  rightarg = ltree,
  function = ltq_rregex,
  commutator = ^~
);

create operator ^~ (
  leftarg = lquery,
  rightarg = ltree[],
  function = _ltq_rregex,
  commutator = ^~
);

create operator ^~ (
  leftarg = ltree,
  rightarg = lquery,
  function = ltq_regex,
  commutator = ^~
);

create operator ^~ (
  leftarg = ltree[],
  rightarg = lquery,
  function = _ltq_regex,
  commutator = ^~
);

create operator || (
  leftarg = ltree,
  rightarg = ltree,
  function = ltree_addltree
);

create operator || (
  leftarg = ltree,
  rightarg = text,
  function = ltree_addtext
);

create operator || (
  leftarg = text,
  rightarg = ltree,
  function = ltree_textadd
);

create operator ~ (
  leftarg = lquery,
  rightarg = ltree,
  function = ltq_rregex,
  commutator = ~
);

create operator ~ (
  leftarg = lquery,
  rightarg = ltree[],
  function = _ltq_rregex,
  commutator = ~
);

create operator ~ (
  leftarg = ltree,
  rightarg = lquery,
  function = ltq_regex,
  commutator = ~
);

create operator ~ (
  leftarg = ltree[],
  rightarg = lquery,
  function = _ltq_regex,
  commutator = ~
);

create operator family gist__ltree_ops
  using gist;

create operator family gist_ltree_ops
  using gist;

create operator family hash_ltree_ops
  using hash;

create operator family ltree_ops
  using btree;

create operator class gist__ltree_ops
  default for type ltree[]
  using gist
  family gist__ltree_ops as
    function 1 (ltree[], ltree[]) _ltree_consistent(
      internal,
      ltree[],
      smallint,
      oid,
      internal
    ),
    function 2 (ltree[], ltree[]) _ltree_union(internal, internal),
    function 5 (ltree[], ltree[]) _ltree_penalty(internal, internal, internal),
    function 6 (ltree[], ltree[]) _ltree_picksplit(internal, internal),
    function 7 (ltree[], ltree[]) _ltree_same(ltree_gist, ltree_gist, internal),
    storage ltree_gist;

create operator class gist_ltree_ops
  default for type ltree
  using gist
  family gist_ltree_ops as
    function 1 (ltree, ltree) ltree_consistent(
      internal,
      ltree,
      smallint,
      oid,
      internal
    ),
    function 2 (ltree, ltree) ltree_union(internal, internal),
    function 5 (ltree, ltree) ltree_penalty(internal, internal, internal),
    function 6 (ltree, ltree) ltree_picksplit(internal, internal),
    function 7 (ltree, ltree) ltree_same(ltree_gist, ltree_gist, internal),
    storage ltree_gist;

create operator class hash_ltree_ops
  default for type ltree
  using hash
  family hash_ltree_ops as
    operator 1 = (ltree, ltree),
    function 1 (ltree, ltree) hash_ltree(ltree),
    storage ltree;

create operator class ltree_ops
  default for type ltree
  using btree
  family ltree_ops as
    operator 1 < (ltree, ltree),
    operator 2 <= (ltree, ltree),
    operator 3 = (ltree, ltree),
    operator 4 >= (ltree, ltree),
    operator 5 > (ltree, ltree),
    function 1 (ltree, ltree) ltree_cmp(ltree, ltree),
    storage ltree;

alter operator family gist__ltree_ops
  using gist
  add
    operator 10 <@ (ltree[], ltree),
    operator 11 @> (ltree, ltree[]),
    operator 12 ~ (ltree[], lquery),
    operator 13 ~ (lquery, ltree[]),
    operator 14 @ (ltree[], ltxtquery),
    operator 15 @ (ltxtquery, ltree[]),
    operator 16 ? (ltree[], lquery[]),
    operator 17 ? (lquery[], ltree[]),
    function 3 (ltree[], ltree[]) _ltree_compress(internal),
    function 4 (ltree[], ltree[]) ltree_decompress(internal),
    function 10 (ltree[], ltree[]) _ltree_gist_options(internal);

alter operator family gist_ltree_ops
  using gist
  add
    operator 1 < (ltree, ltree),
    operator 2 <= (ltree, ltree),
    operator 3 = (ltree, ltree),
    operator 4 >= (ltree, ltree),
    operator 5 > (ltree, ltree),
    operator 10 @> (ltree, ltree),
    operator 11 <@ (ltree, ltree),
    operator 12 ~ (ltree, lquery),
    operator 13 ~ (lquery, ltree),
    operator 14 @ (ltree, ltxtquery),
    operator 15 @ (ltxtquery, ltree),
    operator 16 ? (ltree, lquery[]),
    operator 17 ? (lquery[], ltree),
    function 3 (ltree, ltree) ltree_compress(internal),
    function 4 (ltree, ltree) ltree_decompress(internal),
    function 10 (ltree, ltree) ltree_gist_options(internal);

alter operator family hash_ltree_ops
  using hash
  add function 2 (ltree, ltree) hash_ltree_extended(ltree, bigint);
