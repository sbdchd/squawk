-- squawk-ignore-file
-- pg version: 19.0
-- update via:
--   cargo xtask sync-builtins

-- half-precision vector
-- size: -1, align: 4
create type halfvec;

-- single-precision sparse vector
-- size: -1, align: 4
create type sparsevec;

-- single-precision vector
-- size: -1, align: 4
create type vector;

-- convert float8 array to halfvec
create function array_to_halfvec(
  double precision[],
  integer,
  boolean
) returns halfvec
  language c
  immutable
  strict
  parallel safe;

-- convert int4 array to halfvec
create function array_to_halfvec(integer[], integer, boolean) returns halfvec
  language c
  immutable
  strict
  parallel safe;

-- convert numeric array to halfvec
create function array_to_halfvec(numeric[], integer, boolean) returns halfvec
  language c
  immutable
  strict
  parallel safe;

-- convert float4 array to halfvec
create function array_to_halfvec(real[], integer, boolean) returns halfvec
  language c
  immutable
  strict
  parallel safe;

-- convert float8 array to sparsevec
create function array_to_sparsevec(
  double precision[],
  integer,
  boolean
) returns sparsevec
  language c
  immutable
  strict
  parallel safe;

-- convert int4 array to sparsevec
create function array_to_sparsevec(
  integer[],
  integer,
  boolean
) returns sparsevec
  language c
  immutable
  strict
  parallel safe;

-- convert numeric array to sparsevec
create function array_to_sparsevec(
  numeric[],
  integer,
  boolean
) returns sparsevec
  language c
  immutable
  strict
  parallel safe;

-- convert float4 array to sparsevec
create function array_to_sparsevec(real[], integer, boolean) returns sparsevec
  language c
  immutable
  strict
  parallel safe;

-- convert float8 array to vector
create function array_to_vector(
  double precision[],
  integer,
  boolean
) returns vector
  language c
  immutable
  strict
  parallel safe;

-- convert int4 array to vector
create function array_to_vector(integer[], integer, boolean) returns vector
  language c
  immutable
  strict
  parallel safe;

-- convert numeric array to vector
create function array_to_vector(numeric[], integer, boolean) returns vector
  language c
  immutable
  strict
  parallel safe;

-- convert float4 array to vector
create function array_to_vector(real[], integer, boolean) returns vector
  language c
  immutable
  strict
  parallel safe;

-- binary quantize
create function binary_quantize(halfvec) returns bit
  language c
  immutable
  strict
  parallel safe;

-- binary quantize
create function binary_quantize(vector) returns bit
  language c
  immutable
  strict
  parallel safe;

-- cosine distance
create function cosine_distance(halfvec, halfvec) returns double precision
  language c
  immutable
  strict
  parallel safe;

-- cosine distance
create function cosine_distance(sparsevec, sparsevec) returns double precision
  language c
  immutable
  strict
  parallel safe;

-- cosine distance
create function cosine_distance(vector, vector) returns double precision
  language c
  immutable
  strict
  parallel safe;

-- adjust halfvec to typmod
create function halfvec(halfvec, integer, boolean) returns halfvec
  language c
  immutable
  strict
  parallel safe;

-- aggregate transition function
create function halfvec_accum(
  double precision[],
  halfvec
) returns double precision[]
  language c
  immutable
  strict
  parallel safe;

-- implementation of + operator
create function halfvec_add(halfvec, halfvec) returns halfvec
  language c
  immutable
  strict
  parallel safe;

-- aggregate final function
create function halfvec_avg(double precision[]) returns halfvec
  language c
  immutable
  strict
  parallel safe;

-- less-equal-greater
create function halfvec_cmp(halfvec, halfvec) returns integer
  language c
  immutable
  strict
  parallel safe;

-- aggregate combine function
create function halfvec_combine(
  double precision[],
  double precision[]
) returns double precision[]
  language c
  immutable
  strict
  parallel safe;

-- implementation of || operator
create function halfvec_concat(halfvec, halfvec) returns halfvec
  language c
  immutable
  strict
  parallel safe;

-- implementation of = operator
create function halfvec_eq(halfvec, halfvec) returns boolean
  language c
  immutable
  strict
  parallel safe;

-- implementation of >= operator
create function halfvec_ge(halfvec, halfvec) returns boolean
  language c
  immutable
  strict
  parallel safe;

-- implementation of > operator
create function halfvec_gt(halfvec, halfvec) returns boolean
  language c
  immutable
  strict
  parallel safe;

-- I/O
create function halfvec_in(cstring, oid, integer) returns halfvec
  language c
  immutable
  strict
  parallel safe;

-- squared Euclidean distance
create function halfvec_l2_squared_distance(
  halfvec,
  halfvec
) returns double precision
  language c
  immutable
  strict
  parallel safe;

-- implementation of <= operator
create function halfvec_le(halfvec, halfvec) returns boolean
  language c
  immutable
  strict
  parallel safe;

-- implementation of < operator
create function halfvec_lt(halfvec, halfvec) returns boolean
  language c
  immutable
  strict
  parallel safe;

-- implementation of * operator
create function halfvec_mul(halfvec, halfvec) returns halfvec
  language c
  immutable
  strict
  parallel safe;

-- implementation of <> operator
create function halfvec_ne(halfvec, halfvec) returns boolean
  language c
  immutable
  strict
  parallel safe;

-- negative inner product
create function halfvec_negative_inner_product(
  halfvec,
  halfvec
) returns double precision
  language c
  immutable
  strict
  parallel safe;

-- I/O
create function halfvec_out(halfvec) returns cstring
  language c
  immutable
  strict
  parallel safe;

-- I/O
create function halfvec_recv(internal, oid, integer) returns halfvec
  language c
  immutable
  strict
  parallel safe;

-- I/O
create function halfvec_send(halfvec) returns bytea
  language c
  immutable
  strict
  parallel safe;

-- spherical distance
create function halfvec_spherical_distance(
  halfvec,
  halfvec
) returns double precision
  language c
  immutable
  strict
  parallel safe;

-- implementation of - operator
create function halfvec_sub(halfvec, halfvec) returns halfvec
  language c
  immutable
  strict
  parallel safe;

-- convert halfvec to float4 array
create function halfvec_to_float4(halfvec, integer, boolean) returns real[]
  language c
  immutable
  strict
  parallel safe;

-- convert halfvec to sparsevec
create function halfvec_to_sparsevec(
  halfvec,
  integer,
  boolean
) returns sparsevec
  language c
  immutable
  strict
  parallel safe;

-- convert halfvec to vector
create function halfvec_to_vector(halfvec, integer, boolean) returns vector
  language c
  immutable
  strict
  parallel safe;

-- I/O typmod
create function halfvec_typmod_in(cstring[]) returns integer
  language c
  immutable
  strict
  parallel safe;

-- Hamming distance
create function hamming_distance(bit, bit) returns double precision
  language c
  immutable
  strict
  parallel safe;

-- hnsw bit support
create function hnsw_bit_support(internal) returns internal
  language c;

-- hnsw halfvec support
create function hnsw_halfvec_support(internal) returns internal
  language c;

-- hnsw sparsevec support
create function hnsw_sparsevec_support(internal) returns internal
  language c;

-- hnsw index access method handler
create function hnswhandler(internal) returns index_am_handler
  language c;

-- inner product
create function inner_product(halfvec, halfvec) returns double precision
  language c
  immutable
  strict
  parallel safe;

-- inner product
create function inner_product(sparsevec, sparsevec) returns double precision
  language c
  immutable
  strict
  parallel safe;

-- inner product
create function inner_product(vector, vector) returns double precision
  language c
  immutable
  strict
  parallel safe;

-- ivfflat bit support
create function ivfflat_bit_support(internal) returns internal
  language c;

-- ivfflat halfvec support
create function ivfflat_halfvec_support(internal) returns internal
  language c;

-- ivfflat index access method handler
create function ivfflathandler(internal) returns index_am_handler
  language c;

-- Jaccard distance
create function jaccard_distance(bit, bit) returns double precision
  language c
  immutable
  strict
  parallel safe;

-- taxicab distance
create function l1_distance(halfvec, halfvec) returns double precision
  language c
  immutable
  strict
  parallel safe;

-- taxicab distance
create function l1_distance(sparsevec, sparsevec) returns double precision
  language c
  immutable
  strict
  parallel safe;

-- taxicab distance
create function l1_distance(vector, vector) returns double precision
  language c
  immutable
  strict
  parallel safe;

-- Euclidean distance
create function l2_distance(halfvec, halfvec) returns double precision
  language c
  immutable
  strict
  parallel safe;

-- Euclidean distance
create function l2_distance(sparsevec, sparsevec) returns double precision
  language c
  immutable
  strict
  parallel safe;

-- Euclidean distance
create function l2_distance(vector, vector) returns double precision
  language c
  immutable
  strict
  parallel safe;

-- Euclidean norm
create function l2_norm(halfvec) returns double precision
  language c
  immutable
  strict
  parallel safe;

-- Euclidean norm
create function l2_norm(sparsevec) returns double precision
  language c
  immutable
  strict
  parallel safe;

-- normalize with Euclidean norm
create function l2_normalize(halfvec) returns halfvec
  language c
  immutable
  strict
  parallel safe;

-- normalize with Euclidean norm
create function l2_normalize(sparsevec) returns sparsevec
  language c
  immutable
  strict
  parallel safe;

-- normalize with Euclidean norm
create function l2_normalize(vector) returns vector
  language c
  immutable
  strict
  parallel safe;

-- adjust sparsevec to typmod
create function sparsevec(sparsevec, integer, boolean) returns sparsevec
  language c
  immutable
  strict
  parallel safe;

-- less-equal-greater
create function sparsevec_cmp(sparsevec, sparsevec) returns integer
  language c
  immutable
  strict
  parallel safe;

-- implementation of = operator
create function sparsevec_eq(sparsevec, sparsevec) returns boolean
  language c
  immutable
  strict
  parallel safe;

-- implementation of >= operator
create function sparsevec_ge(sparsevec, sparsevec) returns boolean
  language c
  immutable
  strict
  parallel safe;

-- implementation of > operator
create function sparsevec_gt(sparsevec, sparsevec) returns boolean
  language c
  immutable
  strict
  parallel safe;

-- I/O
create function sparsevec_in(cstring, oid, integer) returns sparsevec
  language c
  immutable
  strict
  parallel safe;

-- squared Euclidean distance
create function sparsevec_l2_squared_distance(
  sparsevec,
  sparsevec
) returns double precision
  language c
  immutable
  strict
  parallel safe;

-- implementation of <= operator
create function sparsevec_le(sparsevec, sparsevec) returns boolean
  language c
  immutable
  strict
  parallel safe;

-- implementation of < operator
create function sparsevec_lt(sparsevec, sparsevec) returns boolean
  language c
  immutable
  strict
  parallel safe;

-- implementation of <> operator
create function sparsevec_ne(sparsevec, sparsevec) returns boolean
  language c
  immutable
  strict
  parallel safe;

-- negative inner product
create function sparsevec_negative_inner_product(
  sparsevec,
  sparsevec
) returns double precision
  language c
  immutable
  strict
  parallel safe;

-- I/O
create function sparsevec_out(sparsevec) returns cstring
  language c
  immutable
  strict
  parallel safe;

-- I/O
create function sparsevec_recv(internal, oid, integer) returns sparsevec
  language c
  immutable
  strict
  parallel safe;

-- I/O
create function sparsevec_send(sparsevec) returns bytea
  language c
  immutable
  strict
  parallel safe;

-- convert sparsevec to halfvec
create function sparsevec_to_halfvec(
  sparsevec,
  integer,
  boolean
) returns halfvec
  language c
  immutable
  strict
  parallel safe;

-- convert sparsevec to vector
create function sparsevec_to_vector(sparsevec, integer, boolean) returns vector
  language c
  immutable
  strict
  parallel safe;

-- I/O typmod
create function sparsevec_typmod_in(cstring[]) returns integer
  language c
  immutable
  strict
  parallel safe;

-- subvector
create function subvector(halfvec, integer, integer) returns halfvec
  language c
  immutable
  strict
  parallel safe;

-- subvector
create function subvector(vector, integer, integer) returns vector
  language c
  immutable
  strict
  parallel safe;

-- adjust vector to typmod
create function vector(vector, integer, boolean) returns vector
  language c
  immutable
  strict
  parallel safe;

-- aggregate transition function
create function vector_accum(
  double precision[],
  vector
) returns double precision[]
  language c
  immutable
  strict
  parallel safe;

-- implementation of + operator
create function vector_add(vector, vector) returns vector
  language c
  immutable
  strict
  parallel safe;

-- aggregate final function
create function vector_avg(double precision[]) returns vector
  language c
  immutable
  strict
  parallel safe;

-- less-equal-greater
create function vector_cmp(vector, vector) returns integer
  language c
  immutable
  strict
  parallel safe;

-- aggregate combine function
create function vector_combine(
  double precision[],
  double precision[]
) returns double precision[]
  language c
  immutable
  strict
  parallel safe;

-- implementation of || operator
create function vector_concat(vector, vector) returns vector
  language c
  immutable
  strict
  parallel safe;

-- number of dimensions
create function vector_dims(halfvec) returns integer
  language c
  immutable
  strict
  parallel safe;

-- number of dimensions
create function vector_dims(vector) returns integer
  language c
  immutable
  strict
  parallel safe;

-- implementation of = operator
create function vector_eq(vector, vector) returns boolean
  language c
  immutable
  strict
  parallel safe;

-- implementation of >= operator
create function vector_ge(vector, vector) returns boolean
  language c
  immutable
  strict
  parallel safe;

-- implementation of > operator
create function vector_gt(vector, vector) returns boolean
  language c
  immutable
  strict
  parallel safe;

-- I/O
create function vector_in(cstring, oid, integer) returns vector
  language c
  immutable
  strict
  parallel safe;

-- squared Euclidean distance
create function vector_l2_squared_distance(
  vector,
  vector
) returns double precision
  language c
  immutable
  strict
  parallel safe;

-- implementation of <= operator
create function vector_le(vector, vector) returns boolean
  language c
  immutable
  strict
  parallel safe;

-- implementation of < operator
create function vector_lt(vector, vector) returns boolean
  language c
  immutable
  strict
  parallel safe;

-- implementation of * operator
create function vector_mul(vector, vector) returns vector
  language c
  immutable
  strict
  parallel safe;

-- implementation of <> operator
create function vector_ne(vector, vector) returns boolean
  language c
  immutable
  strict
  parallel safe;

-- negative inner product
create function vector_negative_inner_product(
  vector,
  vector
) returns double precision
  language c
  immutable
  strict
  parallel safe;

-- Euclidean norm
create function vector_norm(vector) returns double precision
  language c
  immutable
  strict
  parallel safe;

-- I/O
create function vector_out(vector) returns cstring
  language c
  immutable
  strict
  parallel safe;

-- I/O
create function vector_recv(internal, oid, integer) returns vector
  language c
  immutable
  strict
  parallel safe;

-- I/O
create function vector_send(vector) returns bytea
  language c
  immutable
  strict
  parallel safe;

-- spherical distance
create function vector_spherical_distance(
  vector,
  vector
) returns double precision
  language c
  immutable
  strict
  parallel safe;

-- implementation of - operator
create function vector_sub(vector, vector) returns vector
  language c
  immutable
  strict
  parallel safe;

-- convert vector to float4 array
create function vector_to_float4(vector, integer, boolean) returns real[]
  language c
  immutable
  strict
  parallel safe;

-- convert vector to halfvec
create function vector_to_halfvec(vector, integer, boolean) returns halfvec
  language c
  immutable
  strict
  parallel safe;

-- convert vector to sparsevec
create function vector_to_sparsevec(vector, integer, boolean) returns sparsevec
  language c
  immutable
  strict
  parallel safe;

-- I/O typmod
create function vector_typmod_in(cstring[]) returns integer
  language c
  immutable
  strict
  parallel safe;

create type halfvec (
  input = halfvec_in,
  output = halfvec_out,
  typmod_in = halfvec_typmod_in,
  storage = external
);

create type sparsevec (
  input = sparsevec_in,
  output = sparsevec_out,
  typmod_in = sparsevec_typmod_in,
  storage = external
);

create type vector (
  input = vector_in,
  output = vector_out,
  typmod_in = vector_typmod_in,
  storage = external
);

-- multiply
create operator * (
  leftarg = halfvec,
  rightarg = halfvec,
  function = halfvec_mul,
  commutator = *
);

-- multiply
create operator * (
  leftarg = vector,
  rightarg = vector,
  function = vector_mul,
  commutator = *
);

-- add
create operator + (
  leftarg = halfvec,
  rightarg = halfvec,
  function = halfvec_add,
  commutator = +
);

-- add
create operator + (
  leftarg = vector,
  rightarg = vector,
  function = vector_add,
  commutator = +
);

-- subtract
create operator - (
  leftarg = halfvec,
  rightarg = halfvec,
  function = halfvec_sub
);

-- subtract
create operator - (
  leftarg = vector,
  rightarg = vector,
  function = vector_sub
);

-- less than
create operator < (
  leftarg = halfvec,
  rightarg = halfvec,
  function = halfvec_lt,
  commutator = >,
  negator = >=
);

-- less than
create operator < (
  leftarg = sparsevec,
  rightarg = sparsevec,
  function = sparsevec_lt,
  commutator = >,
  negator = >=
);

-- less than
create operator < (
  leftarg = vector,
  rightarg = vector,
  function = vector_lt,
  commutator = >,
  negator = >=
);

create operator <#> (
  leftarg = halfvec,
  rightarg = halfvec,
  function = halfvec_negative_inner_product,
  commutator = <#>
);

create operator <#> (
  leftarg = sparsevec,
  rightarg = sparsevec,
  function = sparsevec_negative_inner_product,
  commutator = <#>
);

create operator <#> (
  leftarg = vector,
  rightarg = vector,
  function = vector_negative_inner_product,
  commutator = <#>
);

create operator <%> (
  leftarg = bit,
  rightarg = bit,
  function = jaccard_distance,
  commutator = <%>
);

create operator <+> (
  leftarg = halfvec,
  rightarg = halfvec,
  function = l1_distance,
  commutator = <+>
);

create operator <+> (
  leftarg = sparsevec,
  rightarg = sparsevec,
  function = l1_distance,
  commutator = <+>
);

create operator <+> (
  leftarg = vector,
  rightarg = vector,
  function = l1_distance,
  commutator = <+>
);

create operator <-> (
  leftarg = halfvec,
  rightarg = halfvec,
  function = l2_distance,
  commutator = <->
);

create operator <-> (
  leftarg = sparsevec,
  rightarg = sparsevec,
  function = l2_distance,
  commutator = <->
);

create operator <-> (
  leftarg = vector,
  rightarg = vector,
  function = l2_distance,
  commutator = <->
);

-- less than or equal
create operator <= (
  leftarg = halfvec,
  rightarg = halfvec,
  function = halfvec_le,
  commutator = >=,
  negator = >
);

-- less than or equal
create operator <= (
  leftarg = sparsevec,
  rightarg = sparsevec,
  function = sparsevec_le,
  commutator = >=,
  negator = >
);

-- less than or equal
create operator <= (
  leftarg = vector,
  rightarg = vector,
  function = vector_le,
  commutator = >=,
  negator = >
);

create operator <=> (
  leftarg = halfvec,
  rightarg = halfvec,
  function = cosine_distance,
  commutator = <=>
);

create operator <=> (
  leftarg = sparsevec,
  rightarg = sparsevec,
  function = cosine_distance,
  commutator = <=>
);

create operator <=> (
  leftarg = vector,
  rightarg = vector,
  function = cosine_distance,
  commutator = <=>
);

-- not equal
create operator <> (
  leftarg = halfvec,
  rightarg = halfvec,
  function = halfvec_ne,
  commutator = <>,
  negator = =
);

-- not equal
create operator <> (
  leftarg = sparsevec,
  rightarg = sparsevec,
  function = sparsevec_ne,
  commutator = <>,
  negator = =
);

-- not equal
create operator <> (
  leftarg = vector,
  rightarg = vector,
  function = vector_ne,
  commutator = <>,
  negator = =
);

create operator <~> (
  leftarg = bit,
  rightarg = bit,
  function = hamming_distance,
  commutator = <~>
);

-- equal
create operator = (
  leftarg = halfvec,
  rightarg = halfvec,
  function = halfvec_eq,
  commutator = =,
  negator = <>
);

-- equal
create operator = (
  leftarg = sparsevec,
  rightarg = sparsevec,
  function = sparsevec_eq,
  commutator = =,
  negator = <>
);

-- equal
create operator = (
  leftarg = vector,
  rightarg = vector,
  function = vector_eq,
  commutator = =,
  negator = <>
);

-- greater than
create operator > (
  leftarg = halfvec,
  rightarg = halfvec,
  function = halfvec_gt,
  commutator = <,
  negator = <=
);

-- greater than
create operator > (
  leftarg = sparsevec,
  rightarg = sparsevec,
  function = sparsevec_gt,
  commutator = <,
  negator = <=
);

-- greater than
create operator > (
  leftarg = vector,
  rightarg = vector,
  function = vector_gt,
  commutator = <,
  negator = <=
);

-- greater than or equal
create operator >= (
  leftarg = halfvec,
  rightarg = halfvec,
  function = halfvec_ge,
  commutator = <=,
  negator = <
);

-- greater than or equal
create operator >= (
  leftarg = sparsevec,
  rightarg = sparsevec,
  function = sparsevec_ge,
  commutator = <=,
  negator = <
);

-- greater than or equal
create operator >= (
  leftarg = vector,
  rightarg = vector,
  function = vector_ge,
  commutator = <=,
  negator = <
);

-- concatenate
create operator || (
  leftarg = halfvec,
  rightarg = halfvec,
  function = halfvec_concat
);

-- concatenate
create operator || (
  leftarg = vector,
  rightarg = vector,
  function = vector_concat
);

-- hnsw index access method
create access method hnsw
  type index
  handler hnswhandler;

-- ivfflat index access method
create access method ivfflat
  type index
  handler ivfflathandler;

create operator family bit_hamming_ops
  using hnsw;

create operator family bit_hamming_ops
  using ivfflat;

create operator family bit_jaccard_ops
  using hnsw;

create operator family halfvec_cosine_ops
  using hnsw;

create operator family halfvec_cosine_ops
  using ivfflat;

create operator family halfvec_ip_ops
  using hnsw;

create operator family halfvec_ip_ops
  using ivfflat;

create operator family halfvec_l1_ops
  using hnsw;

create operator family halfvec_l2_ops
  using hnsw;

create operator family halfvec_l2_ops
  using ivfflat;

create operator family halfvec_ops
  using btree;

create operator family sparsevec_cosine_ops
  using hnsw;

create operator family sparsevec_ip_ops
  using hnsw;

create operator family sparsevec_l1_ops
  using hnsw;

create operator family sparsevec_l2_ops
  using hnsw;

create operator family sparsevec_ops
  using btree;

create operator family vector_cosine_ops
  using hnsw;

create operator family vector_cosine_ops
  using ivfflat;

create operator family vector_ip_ops
  using hnsw;

create operator family vector_ip_ops
  using ivfflat;

create operator family vector_l1_ops
  using hnsw;

create operator family vector_l2_ops
  using hnsw;

create operator family vector_l2_ops
  using ivfflat;

create operator family vector_ops
  using btree;

create operator class bit_hamming_ops
  for type bit
  using hnsw
  family bit_hamming_ops as
    operator 1 <~> (bit, bit) for order by pg_catalog.float_ops,
    function 1 (bit, bit) hamming_distance(bit, bit),
    function 3 (bit, bit) hnsw_bit_support(internal),
    storage bit;

create operator class bit_hamming_ops
  for type bit
  using ivfflat
  family bit_hamming_ops as
    operator 1 <~> (bit, bit) for order by pg_catalog.float_ops,
    function 1 (bit, bit) hamming_distance(bit, bit),
    function 3 (bit, bit) hamming_distance(bit, bit),
    function 5 (bit, bit) ivfflat_bit_support(internal),
    storage bit;

create operator class bit_jaccard_ops
  for type bit
  using hnsw
  family bit_jaccard_ops as
    operator 1 <%> (bit, bit) for order by pg_catalog.float_ops,
    function 1 (bit, bit) jaccard_distance(bit, bit),
    function 3 (bit, bit) hnsw_bit_support(internal),
    storage bit;

create operator class halfvec_cosine_ops
  for type halfvec
  using hnsw
  family halfvec_cosine_ops as
    operator 1 <=> (halfvec, halfvec) for order by pg_catalog.float_ops,
    function 1 (halfvec, halfvec) halfvec_negative_inner_product(
      halfvec,
      halfvec
    ),
    function 2 (halfvec, halfvec) l2_norm(halfvec),
    function 3 (halfvec, halfvec) hnsw_halfvec_support(internal),
    storage halfvec;

create operator class halfvec_cosine_ops
  for type halfvec
  using ivfflat
  family halfvec_cosine_ops as
    operator 1 <=> (halfvec, halfvec) for order by pg_catalog.float_ops,
    function 1 (halfvec, halfvec) halfvec_negative_inner_product(
      halfvec,
      halfvec
    ),
    function 2 (halfvec, halfvec) l2_norm(halfvec),
    function 3 (halfvec, halfvec) halfvec_spherical_distance(halfvec, halfvec),
    function 4 (halfvec, halfvec) l2_norm(halfvec),
    function 5 (halfvec, halfvec) ivfflat_halfvec_support(internal),
    storage halfvec;

create operator class halfvec_ip_ops
  for type halfvec
  using hnsw
  family halfvec_ip_ops as
    operator 1 <#> (halfvec, halfvec) for order by pg_catalog.float_ops,
    function 1 (halfvec, halfvec) halfvec_negative_inner_product(
      halfvec,
      halfvec
    ),
    function 3 (halfvec, halfvec) hnsw_halfvec_support(internal),
    storage halfvec;

create operator class halfvec_ip_ops
  for type halfvec
  using ivfflat
  family halfvec_ip_ops as
    operator 1 <#> (halfvec, halfvec) for order by pg_catalog.float_ops,
    function 1 (halfvec, halfvec) halfvec_negative_inner_product(
      halfvec,
      halfvec
    ),
    function 3 (halfvec, halfvec) halfvec_spherical_distance(halfvec, halfvec),
    function 4 (halfvec, halfvec) l2_norm(halfvec),
    function 5 (halfvec, halfvec) ivfflat_halfvec_support(internal),
    storage halfvec;

create operator class halfvec_l1_ops
  for type halfvec
  using hnsw
  family halfvec_l1_ops as
    operator 1 <+> (halfvec, halfvec) for order by pg_catalog.float_ops,
    function 1 (halfvec, halfvec) l1_distance(halfvec, halfvec),
    function 3 (halfvec, halfvec) hnsw_halfvec_support(internal),
    storage halfvec;

create operator class halfvec_l2_ops
  for type halfvec
  using hnsw
  family halfvec_l2_ops as
    operator 1 <-> (halfvec, halfvec) for order by pg_catalog.float_ops,
    function 1 (halfvec, halfvec) halfvec_l2_squared_distance(halfvec, halfvec),
    function 3 (halfvec, halfvec) hnsw_halfvec_support(internal),
    storage halfvec;

create operator class halfvec_l2_ops
  for type halfvec
  using ivfflat
  family halfvec_l2_ops as
    operator 1 <-> (halfvec, halfvec) for order by pg_catalog.float_ops,
    function 1 (halfvec, halfvec) halfvec_l2_squared_distance(halfvec, halfvec),
    function 3 (halfvec, halfvec) l2_distance(halfvec, halfvec),
    function 5 (halfvec, halfvec) ivfflat_halfvec_support(internal),
    storage halfvec;

create operator class halfvec_ops
  default for type halfvec
  using btree
  family halfvec_ops as
    operator 1 < (halfvec, halfvec),
    operator 2 <= (halfvec, halfvec),
    operator 3 = (halfvec, halfvec),
    operator 4 >= (halfvec, halfvec),
    operator 5 > (halfvec, halfvec),
    function 1 (halfvec, halfvec) halfvec_cmp(halfvec, halfvec),
    storage halfvec;

create operator class sparsevec_cosine_ops
  for type sparsevec
  using hnsw
  family sparsevec_cosine_ops as
    operator 1 <=> (sparsevec, sparsevec) for order by pg_catalog.float_ops,
    function 1 (sparsevec, sparsevec) sparsevec_negative_inner_product(
      sparsevec,
      sparsevec
    ),
    function 2 (sparsevec, sparsevec) l2_norm(sparsevec),
    function 3 (sparsevec, sparsevec) hnsw_sparsevec_support(internal),
    storage sparsevec;

create operator class sparsevec_ip_ops
  for type sparsevec
  using hnsw
  family sparsevec_ip_ops as
    operator 1 <#> (sparsevec, sparsevec) for order by pg_catalog.float_ops,
    function 1 (sparsevec, sparsevec) sparsevec_negative_inner_product(
      sparsevec,
      sparsevec
    ),
    function 3 (sparsevec, sparsevec) hnsw_sparsevec_support(internal),
    storage sparsevec;

create operator class sparsevec_l1_ops
  for type sparsevec
  using hnsw
  family sparsevec_l1_ops as
    operator 1 <+> (sparsevec, sparsevec) for order by pg_catalog.float_ops,
    function 1 (sparsevec, sparsevec) l1_distance(sparsevec, sparsevec),
    function 3 (sparsevec, sparsevec) hnsw_sparsevec_support(internal),
    storage sparsevec;

create operator class sparsevec_l2_ops
  for type sparsevec
  using hnsw
  family sparsevec_l2_ops as
    operator 1 <-> (sparsevec, sparsevec) for order by pg_catalog.float_ops,
    function 1 (sparsevec, sparsevec) sparsevec_l2_squared_distance(
      sparsevec,
      sparsevec
    ),
    function 3 (sparsevec, sparsevec) hnsw_sparsevec_support(internal),
    storage sparsevec;

create operator class sparsevec_ops
  default for type sparsevec
  using btree
  family sparsevec_ops as
    operator 1 < (sparsevec, sparsevec),
    operator 2 <= (sparsevec, sparsevec),
    operator 3 = (sparsevec, sparsevec),
    operator 4 >= (sparsevec, sparsevec),
    operator 5 > (sparsevec, sparsevec),
    function 1 (sparsevec, sparsevec) sparsevec_cmp(sparsevec, sparsevec),
    storage sparsevec;

create operator class vector_cosine_ops
  for type vector
  using hnsw
  family vector_cosine_ops as
    operator 1 <=> (vector, vector) for order by pg_catalog.float_ops,
    function 1 (vector, vector) vector_negative_inner_product(vector, vector),
    function 2 (vector, vector) vector_norm(vector),
    storage vector;

create operator class vector_cosine_ops
  for type vector
  using ivfflat
  family vector_cosine_ops as
    operator 1 <=> (vector, vector) for order by pg_catalog.float_ops,
    function 1 (vector, vector) vector_negative_inner_product(vector, vector),
    function 2 (vector, vector) vector_norm(vector),
    function 3 (vector, vector) vector_spherical_distance(vector, vector),
    function 4 (vector, vector) vector_norm(vector),
    storage vector;

create operator class vector_ip_ops
  for type vector
  using hnsw
  family vector_ip_ops as
    operator 1 <#> (vector, vector) for order by pg_catalog.float_ops,
    function 1 (vector, vector) vector_negative_inner_product(vector, vector),
    storage vector;

create operator class vector_ip_ops
  for type vector
  using ivfflat
  family vector_ip_ops as
    operator 1 <#> (vector, vector) for order by pg_catalog.float_ops,
    function 1 (vector, vector) vector_negative_inner_product(vector, vector),
    function 3 (vector, vector) vector_spherical_distance(vector, vector),
    function 4 (vector, vector) vector_norm(vector),
    storage vector;

create operator class vector_l1_ops
  for type vector
  using hnsw
  family vector_l1_ops as
    operator 1 <+> (vector, vector) for order by pg_catalog.float_ops,
    function 1 (vector, vector) l1_distance(vector, vector),
    storage vector;

create operator class vector_l2_ops
  for type vector
  using hnsw
  family vector_l2_ops as
    operator 1 <-> (vector, vector) for order by pg_catalog.float_ops,
    function 1 (vector, vector) vector_l2_squared_distance(vector, vector),
    storage vector;

create operator class vector_l2_ops
  default for type vector
  using ivfflat
  family vector_l2_ops as
    operator 1 <-> (vector, vector) for order by pg_catalog.float_ops,
    function 1 (vector, vector) vector_l2_squared_distance(vector, vector),
    function 3 (vector, vector) l2_distance(vector, vector),
    storage vector;

create operator class vector_ops
  default for type vector
  using btree
  family vector_ops as
    operator 1 < (vector, vector),
    operator 2 <= (vector, vector),
    operator 3 = (vector, vector),
    operator 4 >= (vector, vector),
    operator 5 > (vector, vector),
    function 1 (vector, vector) vector_cmp(vector, vector),
    storage vector;

-- the average (arithmetic mean) as halfvec of all halfvec values
create aggregate avg(halfvec) (
  sfunc = halfvec_accum,
  stype = double precision[],
  finalfunc = halfvec_avg,
  combinefunc = halfvec_combine,
  initcond = '{0}',
  parallel = safe
);

-- the average (arithmetic mean) as vector of all vector values
create aggregate avg(vector) (
  sfunc = vector_accum,
  stype = double precision[],
  finalfunc = vector_avg,
  combinefunc = vector_combine,
  initcond = '{0}',
  parallel = safe
);

-- sum as halfvec across all halfvec input values
create aggregate sum(halfvec) (
  sfunc = halfvec_add,
  stype = halfvec,
  combinefunc = halfvec_add,
  parallel = safe
);

-- sum as vector across all vector input values
create aggregate sum(vector) (
  sfunc = vector_add,
  stype = vector,
  combinefunc = vector_add,
  parallel = safe
);

create cast (double precision[] as halfvec)
  with function array_to_halfvec(double precision[], integer, boolean)
  as assignment;

create cast (double precision[] as sparsevec)
  with function array_to_sparsevec(double precision[], integer, boolean)
  as assignment;

create cast (double precision[] as vector)
  with function array_to_vector(double precision[], integer, boolean)
  as assignment;

create cast (halfvec as halfvec)
  with function halfvec(halfvec, integer, boolean)
  as implicit;

create cast (halfvec as real[])
  with function halfvec_to_float4(halfvec, integer, boolean)
  as assignment;

create cast (halfvec as sparsevec)
  with function halfvec_to_sparsevec(halfvec, integer, boolean)
  as implicit;

create cast (halfvec as vector)
  with function halfvec_to_vector(halfvec, integer, boolean)
  as assignment;

create cast (integer[] as halfvec)
  with function array_to_halfvec(integer[], integer, boolean)
  as assignment;

create cast (integer[] as sparsevec)
  with function array_to_sparsevec(integer[], integer, boolean)
  as assignment;

create cast (integer[] as vector)
  with function array_to_vector(integer[], integer, boolean)
  as assignment;

create cast (numeric[] as halfvec)
  with function array_to_halfvec(numeric[], integer, boolean)
  as assignment;

create cast (numeric[] as sparsevec)
  with function array_to_sparsevec(numeric[], integer, boolean)
  as assignment;

create cast (numeric[] as vector)
  with function array_to_vector(numeric[], integer, boolean)
  as assignment;

create cast (real[] as halfvec)
  with function array_to_halfvec(real[], integer, boolean)
  as assignment;

create cast (real[] as sparsevec)
  with function array_to_sparsevec(real[], integer, boolean)
  as assignment;

create cast (real[] as vector)
  with function array_to_vector(real[], integer, boolean)
  as assignment;

create cast (sparsevec as halfvec)
  with function sparsevec_to_halfvec(sparsevec, integer, boolean)
  as assignment;

create cast (sparsevec as sparsevec)
  with function sparsevec(sparsevec, integer, boolean)
  as implicit;

create cast (sparsevec as vector)
  with function sparsevec_to_vector(sparsevec, integer, boolean)
  as assignment;

create cast (vector as halfvec)
  with function vector_to_halfvec(vector, integer, boolean)
  as implicit;

create cast (vector as real[])
  with function vector_to_float4(vector, integer, boolean)
  as implicit;

create cast (vector as sparsevec)
  with function vector_to_sparsevec(vector, integer, boolean)
  as implicit;

create cast (vector as vector)
  with function vector(vector, integer, boolean)
  as implicit;
