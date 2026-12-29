-- squawk-ignore-file
-- pg version: 19.0
-- update via:
--   cargo xtask sync-builtins

-- size: 65, align: 4
create type box2d;

-- size: 16, align: 8
create type box2df;

-- size: 52, align: 8
create type box3d;

-- size: -1, align: 8
create type geography;

-- size: -1, align: 8
create type geometry;

-- size: -1, align: 8
create type gidx;

-- size: 65, align: 8
create type spheroid;

create type geometry_dump as (
  path integer[],
  geom geometry
);

create type simple_detail as (
  simple boolean,
  location geometry
);

create type valid_detail as (
  valid boolean,
  reason character varying,
  location geometry
);

create table spatial_ref_sys (
  srid integer not null,
  auth_name character varying(256),
  auth_srid integer,
  srtext character varying(2048),
  proj4text character varying(2048),
  constraint spatial_ref_sys_pkey primary key (srid),
  constraint spatial_ref_sys_srid_check check (
    ((srid > 0) and (srid <= 998999))
  )
);

create view geography_columns (
  f_table_catalog,
  f_table_schema,
  f_table_name,
  f_geography_column,
  coord_dimension,
  srid,
  type
) as
  select
    null::name,
    null::name,
    null::name,
    null::name,
    null::integer,
    null::integer,
    null::text;

create view geometry_columns (
  f_table_catalog,
  f_table_schema,
  f_table_name,
  f_geometry_column,
  coord_dimension,
  srid,
  type
) as
  select
    null::character varying(256),
    null::name,
    null::name,
    null::name,
    null::integer,
    null::integer,
    null::character varying(30);

create function _postgis_check_library_version(
  scripts_version text,
  library_version text
) returns boolean
  language plpgsql
  immutable
  strict;

create function _postgis_deprecate(
  oldname text,
  newname text,
  version text
) returns void
  language plpgsql
  immutable
  strict
  cost 250;

create function _postgis_index_extent(tbl regclass, col text) returns box2d
  language c
  stable
  strict;

create function _postgis_join_selectivity(
  regclass,
  text,
  regclass,
  text,
  text default '2'::text
) returns double precision
  language c
  strict
  parallel safe;

create function _postgis_pgsql_version() returns text
  language sql
  stable;

create function _postgis_scripts_pgsql_version() returns text
  language sql
  immutable;

create function _postgis_scripts_version_cmp_key(ver text) returns integer[]
  language plpgsql
  immutable
  strict;

create function _postgis_selectivity(
  tbl regclass,
  att_name text,
  geom geometry,
  mode text default '2'::text
) returns double precision
  language c
  strict
  parallel safe;

create function _postgis_stats(
  tbl regclass,
  att_name text,
  text default '2'::text
) returns text
  language c
  strict
  parallel safe;

create function _st_3ddfullywithin(
  geom1 geometry,
  geom2 geometry,
  double precision
) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function _st_3ddwithin(
  geom1 geometry,
  geom2 geometry,
  double precision
) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function _st_3dintersects(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function _st_asgml(
  integer,
  geometry,
  integer,
  integer,
  text,
  text
) returns text
  language c
  immutable
  parallel safe
  cost 250;

create function _st_asx3d(
  integer,
  geometry,
  integer,
  integer,
  text
) returns text
  language c
  immutable
  parallel safe
  cost 250;

create function _st_bestsrid(geography) returns integer
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function _st_bestsrid(geography, geography) returns integer
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function _st_contains(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function _st_containsproperly(
  geom1 geometry,
  geom2 geometry
) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function _st_coveredby(geog1 geography, geog2 geography) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function _st_coveredby(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function _st_covers(geog1 geography, geog2 geography) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function _st_covers(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function _st_crosses(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function _st_dfullywithin(
  geom1 geometry,
  geom2 geometry,
  double precision
) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function _st_distancetree(geography, geography) returns double precision
  language sql
  immutable
  strict;

create function _st_distancetree(
  geography,
  geography,
  double precision,
  boolean
) returns double precision
  language c
  immutable
  strict
  cost 5000;

create function _st_distanceuncached(
  geography,
  geography
) returns double precision
  language sql
  immutable
  strict;

create function _st_distanceuncached(
  geography,
  geography,
  boolean
) returns double precision
  language sql
  immutable
  strict;

create function _st_distanceuncached(
  geography,
  geography,
  double precision,
  boolean
) returns double precision
  language c
  immutable
  strict
  cost 5000;

create function _st_dwithin(
  geog1 geography,
  geog2 geography,
  tolerance double precision,
  use_spheroid boolean default true
) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function _st_dwithin(
  geom1 geometry,
  geom2 geometry,
  double precision
) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function _st_dwithinuncached(
  geography,
  geography,
  double precision
) returns boolean
  language sql
  immutable;

create function _st_dwithinuncached(
  geography,
  geography,
  double precision,
  boolean
) returns boolean
  language c
  immutable
  strict
  cost 5000;

create function _st_equals(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function _st_expand(geography, double precision) returns geography
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function _st_geomfromgml(text, integer) returns geometry
  language c
  immutable
  parallel safe
  cost 250;

create function _st_intersects(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function _st_linecrossingdirection(
  line1 geometry,
  line2 geometry
) returns integer
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function _st_longestline(geom1 geometry, geom2 geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function _st_maxdistance(
  geom1 geometry,
  geom2 geometry
) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function _st_orderingequals(
  geom1 geometry,
  geom2 geometry
) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function _st_overlaps(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function _st_pointoutside(geography) returns geography
  language c
  immutable
  strict;

create function _st_sortablehash(geom geometry) returns bigint
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function _st_touches(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function _st_voronoi(
  g1 geometry,
  clip geometry default null::geometry,
  tolerance double precision default 0.0,
  return_polygons boolean default true
) returns geometry
  language c
  immutable
  parallel safe
  cost 5000;

create function _st_within(geom1 geometry, geom2 geometry) returns boolean
  language sql
  immutable
  parallel safe;

create function addgeometrycolumn(
  catalog_name character varying,
  schema_name character varying,
  table_name character varying,
  column_name character varying,
  new_srid_in integer,
  new_type character varying,
  new_dim integer,
  use_typmod boolean default true
) returns text
  language plpgsql
  strict;

create function addgeometrycolumn(
  schema_name character varying,
  table_name character varying,
  column_name character varying,
  new_srid integer,
  new_type character varying,
  new_dim integer,
  use_typmod boolean default true
) returns text
  language plpgsql
  stable
  strict;

create function addgeometrycolumn(
  table_name character varying,
  column_name character varying,
  new_srid integer,
  new_type character varying,
  new_dim integer,
  use_typmod boolean default true
) returns text
  language plpgsql
  strict;

create function box(box3d) returns box
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function box(geometry) returns box
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function box2d(box3d) returns box2d
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function box2d(geometry) returns box2d
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function box2d_in(cstring) returns box2d
  language c
  immutable
  strict
  parallel safe;

create function box2d_out(box2d) returns cstring
  language c
  immutable
  strict
  parallel safe;

create function box2df_in(cstring) returns box2df
  language c
  immutable
  strict
  parallel safe;

create function box2df_out(box2df) returns cstring
  language c
  immutable
  strict
  parallel safe;

create function box3d(box2d) returns box3d
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function box3d(geometry) returns box3d
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function box3d_in(cstring) returns box3d
  language c
  immutable
  strict
  parallel safe;

create function box3d_out(box3d) returns cstring
  language c
  immutable
  strict
  parallel safe;

create function box3dtobox(box3d) returns box
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function bytea(geography) returns bytea
  language c
  immutable
  strict
  parallel safe;

create function bytea(geometry) returns bytea
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function contains_2d(box2df, box2df) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function contains_2d(box2df, geometry) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function contains_2d(geometry, box2df) returns boolean
  language sql
  immutable
  strict
  parallel safe
  cost 1;

create function dropgeometrycolumn(
  catalog_name character varying,
  schema_name character varying,
  table_name character varying,
  column_name character varying
) returns text
  language plpgsql
  strict;

create function dropgeometrycolumn(
  schema_name character varying,
  table_name character varying,
  column_name character varying
) returns text
  language plpgsql
  strict;

create function dropgeometrycolumn(
  table_name character varying,
  column_name character varying
) returns text
  language plpgsql
  strict;

create function dropgeometrytable(
  catalog_name character varying,
  schema_name character varying,
  table_name character varying
) returns text
  language plpgsql
  strict;

create function dropgeometrytable(
  schema_name character varying,
  table_name character varying
) returns text
  language sql
  strict;

create function dropgeometrytable(table_name character varying) returns text
  language sql
  strict;

create function equals(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function find_srid(
  character varying,
  character varying,
  character varying
) returns integer
  language plpgsql
  stable
  strict
  parallel safe;

create function geog_brin_inclusion_add_value(
  internal,
  internal,
  internal,
  internal
) returns boolean
  language c
  parallel safe;

create function geog_brin_inclusion_merge(internal, internal) returns internal
  language c
  parallel safe;

create function geog_brin_inclusion_mergeable(
  internal,
  internal
) returns boolean
  language c
  parallel safe;

create function geography(bytea) returns geography
  language c
  immutable
  strict
  parallel safe;

create function geography(geography, integer, boolean) returns geography
  language c
  immutable
  strict
  parallel safe;

create function geography(geometry) returns geography
  language c
  immutable
  strict
  parallel safe;

create function geography_analyze(internal) returns boolean
  language c
  strict;

create function geography_cmp(geography, geography) returns integer
  language c
  immutable
  strict
  leakproof
  parallel safe;

create function geography_distance_knn(
  geography,
  geography
) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 100;

create function geography_eq(geography, geography) returns boolean
  language c
  immutable
  strict
  leakproof
  parallel safe;

create function geography_ge(geography, geography) returns boolean
  language c
  immutable
  strict
  leakproof
  parallel safe;

create function geography_gist_compress(internal) returns internal
  language c;

create function geography_gist_consistent(
  internal,
  geography,
  integer
) returns boolean
  language c;

create function geography_gist_decompress(internal) returns internal
  language c;

create function geography_gist_distance(
  internal,
  geography,
  integer
) returns double precision
  language c;

create function geography_gist_penalty(
  internal,
  internal,
  internal
) returns internal
  language c;

create function geography_gist_picksplit(internal, internal) returns internal
  language c;

create function geography_gist_same(box2d, box2d, internal) returns internal
  language c;

create function geography_gist_union(bytea, internal) returns internal
  language c;

create function geography_gt(geography, geography) returns boolean
  language c
  immutable
  strict
  leakproof
  parallel safe;

create function geography_in(cstring, oid, integer) returns geography
  language c
  immutable
  strict
  parallel safe;

create function geography_le(geography, geography) returns boolean
  language c
  immutable
  strict
  leakproof
  parallel safe;

create function geography_lt(geography, geography) returns boolean
  language c
  immutable
  strict
  leakproof
  parallel safe;

create function geography_out(geography) returns cstring
  language c
  immutable
  strict
  parallel safe;

create function geography_overlaps(geography, geography) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function geography_recv(internal, oid, integer) returns geography
  language c
  immutable
  strict
  parallel safe;

create function geography_send(geography) returns bytea
  language c
  immutable
  strict
  parallel safe;

create function geography_spgist_choose_nd(internal, internal) returns void
  language c
  immutable
  strict
  parallel safe;

create function geography_spgist_compress_nd(internal) returns internal
  language c
  immutable
  strict
  parallel safe;

create function geography_spgist_config_nd(internal, internal) returns void
  language c
  immutable
  strict
  parallel safe;

create function geography_spgist_inner_consistent_nd(
  internal,
  internal
) returns void
  language c
  immutable
  strict
  parallel safe;

create function geography_spgist_leaf_consistent_nd(
  internal,
  internal
) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function geography_spgist_picksplit_nd(internal, internal) returns void
  language c
  immutable
  strict
  parallel safe;

create function geography_typmod_in(cstring[]) returns integer
  language c
  immutable
  strict
  parallel safe;

create function geography_typmod_out(integer) returns cstring
  language c
  immutable
  strict
  parallel safe;

create function geom2d_brin_inclusion_add_value(
  internal,
  internal,
  internal,
  internal
) returns boolean
  language c
  parallel safe;

create function geom2d_brin_inclusion_merge(internal, internal) returns internal
  language c
  parallel safe;

create function geom3d_brin_inclusion_add_value(
  internal,
  internal,
  internal,
  internal
) returns boolean
  language c
  parallel safe;

create function geom3d_brin_inclusion_merge(internal, internal) returns internal
  language c
  parallel safe;

create function geom3d_brin_inclusion_mergeable(
  internal,
  internal
) returns boolean
  language c
  parallel safe;

create function geom4d_brin_inclusion_add_value(
  internal,
  internal,
  internal,
  internal
) returns boolean
  language c
  parallel safe;

create function geom4d_brin_inclusion_merge(internal, internal) returns internal
  language c
  parallel safe;

create function geom4d_brin_inclusion_mergeable(
  internal,
  internal
) returns boolean
  language c
  parallel safe;

create function geometry(box2d) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function geometry(box3d) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function geometry(bytea) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function geometry(geography) returns geometry
  language c
  immutable
  strict
  parallel safe;

create function geometry(geometry, integer, boolean) returns geometry
  language c
  immutable
  strict
  parallel safe;

create function geometry(path) returns geometry
  language c
  immutable
  strict
  parallel safe;

create function geometry(point) returns geometry
  language c
  immutable
  strict
  parallel safe;

create function geometry(polygon) returns geometry
  language c
  immutable
  strict
  parallel safe;

create function geometry(text) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function geometry_above(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function geometry_analyze(internal) returns boolean
  language c
  strict;

create function geometry_below(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function geometry_cmp(geom1 geometry, geom2 geometry) returns integer
  language c
  immutable
  strict
  leakproof
  parallel safe;

create function geometry_contained_3d(
  geom1 geometry,
  geom2 geometry
) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function geometry_contains(
  geom1 geometry,
  geom2 geometry
) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function geometry_contains_3d(
  geom1 geometry,
  geom2 geometry
) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function geometry_contains_nd(geometry, geometry) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function geometry_distance_box(
  geom1 geometry,
  geom2 geometry
) returns double precision
  language c
  immutable
  strict
  parallel safe;

create function geometry_distance_centroid(
  geom1 geometry,
  geom2 geometry
) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function geometry_distance_centroid_nd(
  geometry,
  geometry
) returns double precision
  language c
  immutable
  strict
  parallel safe;

create function geometry_distance_cpa(
  geometry,
  geometry
) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function geometry_eq(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  leakproof
  parallel safe;

create function geometry_ge(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  leakproof
  parallel safe;

create function geometry_gist_compress_2d(internal) returns internal
  language c
  parallel safe;

create function geometry_gist_compress_nd(internal) returns internal
  language c
  parallel safe;

create function geometry_gist_consistent_2d(
  internal,
  geometry,
  integer
) returns boolean
  language c
  parallel safe;

create function geometry_gist_consistent_nd(
  internal,
  geometry,
  integer
) returns boolean
  language c
  parallel safe;

create function geometry_gist_decompress_2d(internal) returns internal
  language c
  parallel safe;

create function geometry_gist_decompress_nd(internal) returns internal
  language c
  parallel safe;

create function geometry_gist_distance_2d(
  internal,
  geometry,
  integer
) returns double precision
  language c
  parallel safe;

create function geometry_gist_distance_nd(
  internal,
  geometry,
  integer
) returns double precision
  language c
  parallel safe;

create function geometry_gist_penalty_2d(
  internal,
  internal,
  internal
) returns internal
  language c
  parallel safe;

create function geometry_gist_penalty_nd(
  internal,
  internal,
  internal
) returns internal
  language c
  parallel safe;

create function geometry_gist_picksplit_2d(internal, internal) returns internal
  language c
  parallel safe;

create function geometry_gist_picksplit_nd(internal, internal) returns internal
  language c
  parallel safe;

create function geometry_gist_same_2d(
  geom1 geometry,
  geom2 geometry,
  internal
) returns internal
  language c
  parallel safe;

create function geometry_gist_same_nd(
  geometry,
  geometry,
  internal
) returns internal
  language c
  parallel safe;

create function geometry_gist_sortsupport_2d(internal) returns void
  language c
  strict;

create function geometry_gist_union_2d(bytea, internal) returns internal
  language c
  parallel safe;

create function geometry_gist_union_nd(bytea, internal) returns internal
  language c
  parallel safe;

create function geometry_gt(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  leakproof
  parallel safe;

create function geometry_hash(geometry) returns integer
  language c
  immutable
  strict
  leakproof
  parallel safe;

create function geometry_in(cstring) returns geometry
  language c
  immutable
  strict
  parallel safe;

create function geometry_le(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  leakproof
  parallel safe;

create function geometry_left(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function geometry_lt(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  leakproof
  parallel safe;

create function geometry_neq(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  leakproof
  parallel safe;

create function geometry_out(geometry) returns cstring
  language c
  immutable
  strict
  parallel safe;

create function geometry_overabove(
  geom1 geometry,
  geom2 geometry
) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function geometry_overbelow(
  geom1 geometry,
  geom2 geometry
) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function geometry_overlaps(
  geom1 geometry,
  geom2 geometry
) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function geometry_overlaps_3d(
  geom1 geometry,
  geom2 geometry
) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function geometry_overlaps_nd(geometry, geometry) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function geometry_overleft(
  geom1 geometry,
  geom2 geometry
) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function geometry_overright(
  geom1 geometry,
  geom2 geometry
) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function geometry_recv(internal) returns geometry
  language c
  immutable
  strict
  parallel safe;

create function geometry_right(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function geometry_same(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function geometry_same_3d(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function geometry_same_nd(geometry, geometry) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function geometry_send(geometry) returns bytea
  language c
  immutable
  strict
  parallel safe;

create function geometry_sortsupport(internal) returns void
  language c
  immutable
  strict
  parallel safe;

create function geometry_spgist_choose_2d(internal, internal) returns void
  language c
  immutable
  strict
  parallel safe;

create function geometry_spgist_choose_3d(internal, internal) returns void
  language c
  immutable
  strict
  parallel safe;

create function geometry_spgist_choose_nd(internal, internal) returns void
  language c
  immutable
  strict
  parallel safe;

create function geometry_spgist_compress_2d(internal) returns internal
  language c
  immutable
  strict
  parallel safe;

create function geometry_spgist_compress_3d(internal) returns internal
  language c
  immutable
  strict
  parallel safe;

create function geometry_spgist_compress_nd(internal) returns internal
  language c
  immutable
  strict
  parallel safe;

create function geometry_spgist_config_2d(internal, internal) returns void
  language c
  immutable
  strict
  parallel safe;

create function geometry_spgist_config_3d(internal, internal) returns void
  language c
  immutable
  strict
  parallel safe;

create function geometry_spgist_config_nd(internal, internal) returns void
  language c
  immutable
  strict
  parallel safe;

create function geometry_spgist_inner_consistent_2d(
  internal,
  internal
) returns void
  language c
  immutable
  strict
  parallel safe;

create function geometry_spgist_inner_consistent_3d(
  internal,
  internal
) returns void
  language c
  immutable
  strict
  parallel safe;

create function geometry_spgist_inner_consistent_nd(
  internal,
  internal
) returns void
  language c
  immutable
  strict
  parallel safe;

create function geometry_spgist_leaf_consistent_2d(
  internal,
  internal
) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function geometry_spgist_leaf_consistent_3d(
  internal,
  internal
) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function geometry_spgist_leaf_consistent_nd(
  internal,
  internal
) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function geometry_spgist_picksplit_2d(internal, internal) returns void
  language c
  immutable
  strict
  parallel safe;

create function geometry_spgist_picksplit_3d(internal, internal) returns void
  language c
  immutable
  strict
  parallel safe;

create function geometry_spgist_picksplit_nd(internal, internal) returns void
  language c
  immutable
  strict
  parallel safe;

create function geometry_typmod_in(cstring[]) returns integer
  language c
  immutable
  strict
  parallel safe;

create function geometry_typmod_out(integer) returns cstring
  language c
  immutable
  strict
  parallel safe;

create function geometry_within(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function geometry_within_nd(geometry, geometry) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function geometrytype(geography) returns text
  language c
  immutable
  strict
  parallel safe;

create function geometrytype(geometry) returns text
  language c
  immutable
  strict
  parallel safe;

create function geomfromewkb(bytea) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function geomfromewkt(text) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function get_proj4_from_srid(integer) returns text
  language plpgsql
  immutable
  strict
  parallel safe;

create function gidx_in(cstring) returns gidx
  language c
  immutable
  strict
  parallel safe;

create function gidx_out(gidx) returns cstring
  language c
  immutable
  strict
  parallel safe;

create function gserialized_gist_joinsel_2d(
  internal,
  oid,
  internal,
  smallint
) returns double precision
  language c
  parallel safe;

create function gserialized_gist_joinsel_nd(
  internal,
  oid,
  internal,
  smallint
) returns double precision
  language c
  parallel safe;

create function gserialized_gist_sel_2d(
  internal,
  oid,
  internal,
  integer
) returns double precision
  language c
  parallel safe;

create function gserialized_gist_sel_nd(
  internal,
  oid,
  internal,
  integer
) returns double precision
  language c
  parallel safe;

create function is_contained_2d(box2df, box2df) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function is_contained_2d(box2df, geometry) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function is_contained_2d(geometry, box2df) returns boolean
  language sql
  immutable
  strict
  parallel safe
  cost 1;

create function "json"(geometry) returns json
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function jsonb(geometry) returns jsonb
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function overlaps_2d(box2df, box2df) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function overlaps_2d(box2df, geometry) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function overlaps_2d(geometry, box2df) returns boolean
  language sql
  immutable
  strict
  parallel safe
  cost 1;

create function overlaps_geog(geography, gidx) returns boolean
  language sql
  immutable
  strict;

create function overlaps_geog(gidx, geography) returns boolean
  language c
  immutable
  strict;

create function overlaps_geog(gidx, gidx) returns boolean
  language c
  immutable
  strict;

create function overlaps_nd(geometry, gidx) returns boolean
  language sql
  immutable
  strict
  parallel safe
  cost 1;

create function overlaps_nd(gidx, geometry) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function overlaps_nd(gidx, gidx) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function path(geometry) returns path
  language c
  immutable
  strict
  parallel safe;

create function pgis_asflatgeobuf_finalfn(internal) returns bytea
  language c
  immutable
  parallel safe
  cost 250;

create function pgis_asflatgeobuf_transfn(internal, anyelement) returns internal
  language c
  immutable
  parallel safe
  cost 50;

create function pgis_asflatgeobuf_transfn(
  internal,
  anyelement,
  boolean
) returns internal
  language c
  immutable
  parallel safe
  cost 50;

create function pgis_asflatgeobuf_transfn(
  internal,
  anyelement,
  boolean,
  text
) returns internal
  language c
  immutable
  parallel safe
  cost 50;

create function pgis_asgeobuf_finalfn(internal) returns bytea
  language c
  immutable
  parallel safe
  cost 250;

create function pgis_asgeobuf_transfn(internal, anyelement) returns internal
  language c
  immutable
  parallel safe
  cost 50;

create function pgis_asgeobuf_transfn(
  internal,
  anyelement,
  text
) returns internal
  language c
  immutable
  parallel safe
  cost 50;

create function pgis_asmvt_combinefn(internal, internal) returns internal
  language c
  immutable
  parallel safe
  cost 250;

create function pgis_asmvt_deserialfn(bytea, internal) returns internal
  language c
  immutable
  parallel safe
  cost 250;

create function pgis_asmvt_finalfn(internal) returns bytea
  language c
  immutable
  parallel safe
  cost 250;

create function pgis_asmvt_serialfn(internal) returns bytea
  language c
  immutable
  parallel safe
  cost 250;

create function pgis_asmvt_transfn(internal, anyelement) returns internal
  language c
  immutable
  parallel safe
  cost 250;

create function pgis_asmvt_transfn(internal, anyelement, text) returns internal
  language c
  immutable
  parallel safe
  cost 250;

create function pgis_asmvt_transfn(
  internal,
  anyelement,
  text,
  integer
) returns internal
  language c
  immutable
  parallel safe
  cost 250;

create function pgis_asmvt_transfn(
  internal,
  anyelement,
  text,
  integer,
  text
) returns internal
  language c
  immutable
  parallel safe
  cost 250;

create function pgis_asmvt_transfn(
  internal,
  anyelement,
  text,
  integer,
  text,
  text
) returns internal
  language c
  immutable
  parallel safe
  cost 250;

create function pgis_geometry_accum_transfn(internal, geometry) returns internal
  language c
  parallel safe
  cost 50;

create function pgis_geometry_accum_transfn(
  internal,
  geometry,
  double precision
) returns internal
  language c
  parallel safe
  cost 50;

create function pgis_geometry_accum_transfn(
  internal,
  geometry,
  double precision,
  integer
) returns internal
  language c
  parallel safe
  cost 50;

create function pgis_geometry_clusterintersecting_finalfn(
  internal
) returns geometry[]
  language c
  parallel safe
  cost 250;

create function pgis_geometry_clusterwithin_finalfn(internal) returns geometry[]
  language c
  parallel safe
  cost 250;

create function pgis_geometry_collect_finalfn(internal) returns geometry
  language c
  parallel safe
  cost 250;

create function pgis_geometry_coverageunion_finalfn(internal) returns geometry
  language c
  parallel safe
  cost 250;

create function pgis_geometry_makeline_finalfn(internal) returns geometry
  language c
  parallel safe
  cost 250;

create function pgis_geometry_polygonize_finalfn(internal) returns geometry
  language c
  parallel safe
  cost 250;

create function pgis_geometry_union_parallel_combinefn(
  internal,
  internal
) returns internal
  language c
  immutable
  parallel safe;

create function pgis_geometry_union_parallel_deserialfn(
  bytea,
  internal
) returns internal
  language c
  immutable
  strict
  parallel safe;

create function pgis_geometry_union_parallel_finalfn(internal) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function pgis_geometry_union_parallel_serialfn(internal) returns bytea
  language c
  immutable
  strict
  parallel safe;

create function pgis_geometry_union_parallel_transfn(
  internal,
  geometry
) returns internal
  language c
  immutable
  parallel safe;

create function pgis_geometry_union_parallel_transfn(
  internal,
  geometry,
  double precision
) returns internal
  language c
  immutable
  parallel safe
  cost 50;

create function point(geometry) returns point
  language c
  immutable
  strict
  parallel safe;

create function polygon(geometry) returns polygon
  language c
  immutable
  strict
  parallel safe;

create function populate_geometry_columns(
  tbl_oid oid,
  use_typmod boolean default true
) returns integer
  language plpgsql;

create function populate_geometry_columns(
  use_typmod boolean default true
) returns text
  language plpgsql;

create function postgis_addbbox(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function postgis_cache_bbox() returns trigger
  language c;

create function postgis_constraint_dims(
  geomschema text,
  geomtable text,
  geomcolumn text
) returns integer
  language sql
  stable
  strict
  parallel safe
  cost 250;

create function postgis_constraint_srid(
  geomschema text,
  geomtable text,
  geomcolumn text
) returns integer
  language sql
  stable
  strict
  parallel safe
  cost 250;

create function postgis_constraint_type(
  geomschema text,
  geomtable text,
  geomcolumn text
) returns character varying
  language sql
  stable
  strict
  parallel safe
  cost 250;

create function postgis_dropbbox(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function postgis_extensions_upgrade(
  target_version text default null::text
) returns text
  language plpgsql;

create function postgis_full_version() returns text
  language plpgsql
  immutable;

create function postgis_geos_compiled_version() returns text
  language c
  immutable;

create function postgis_geos_noop(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe;

create function postgis_geos_version() returns text
  language c
  immutable;

create function postgis_getbbox(geometry) returns box2d
  language c
  immutable
  strict
  parallel safe;

create function postgis_hasbbox(geometry) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function postgis_index_supportfn(internal) returns internal
  language c;

create function postgis_lib_build_date() returns text
  language c
  immutable;

create function postgis_lib_revision() returns text
  language c
  immutable;

create function postgis_lib_version() returns text
  language c
  immutable;

create function postgis_libjson_version() returns text
  language c
  immutable
  strict
  parallel safe;

create function postgis_liblwgeom_version() returns text
  language c
  immutable;

create function postgis_libprotobuf_version() returns text
  language c
  immutable
  strict;

create function postgis_libxml_version() returns text
  language c
  immutable;

create function postgis_noop(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe;

create function postgis_proj_compiled_version() returns text
  language c
  immutable;

create function postgis_proj_version() returns text
  language c
  immutable;

create function postgis_scripts_build_date() returns text
  language sql
  immutable;

create function postgis_scripts_installed() returns text
  language sql
  immutable;

create function postgis_scripts_released() returns text
  language c
  immutable;

create function postgis_srs(
  auth_name text,
  auth_srid text
) returns table (
  auth_name text,
  auth_srid text,
  srname text,
  srtext text,
  proj4text text,
  point_sw geometry,
  point_ne geometry
)
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function postgis_srs_all() returns table (
  auth_name text,
  auth_srid text,
  srname text,
  srtext text,
  proj4text text,
  point_sw geometry,
  point_ne geometry
)
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function postgis_srs_codes(auth_name text) returns setof text
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function postgis_srs_search(
  bounds geometry,
  authname text default 'EPSG'::text
) returns table (
  auth_name text,
  auth_srid text,
  srname text,
  srtext text,
  proj4text text,
  point_sw geometry,
  point_ne geometry
)
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function postgis_svn_version() returns text
  language sql
  immutable;

create function postgis_transform_geometry(
  geom geometry,
  text,
  text,
  integer
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function postgis_transform_pipeline_geometry(
  geom geometry,
  pipeline text,
  forward boolean,
  to_srid integer
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function postgis_type_name(
  geomname character varying,
  coord_dimension integer,
  use_new_name boolean default true
) returns character varying
  language sql
  immutable
  strict
  parallel safe
  cost 5000;

create function postgis_typmod_dims(integer) returns integer
  language c
  immutable
  strict
  parallel safe;

create function postgis_typmod_srid(integer) returns integer
  language c
  immutable
  strict
  parallel safe;

create function postgis_typmod_type(integer) returns text
  language c
  immutable
  strict
  parallel safe;

create function postgis_version() returns text
  language c
  immutable;

create function postgis_wagyu_version() returns text
  language c
  immutable;

create function spheroid_in(cstring) returns spheroid
  language c
  immutable
  strict
  parallel safe;

create function spheroid_out(spheroid) returns cstring
  language c
  immutable
  strict
  parallel safe;

create function st_3dclosestpoint(
  geom1 geometry,
  geom2 geometry
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_3ddistance(
  geom1 geometry,
  geom2 geometry
) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_3dinterpolatepoint(
  line geometry,
  point geometry
) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_3dlength(geometry) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_3dlineinterpolatepoint(
  geometry,
  double precision
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_3dlongestline(
  geom1 geometry,
  geom2 geometry
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_3dmakebox(geom1 geometry, geom2 geometry) returns box3d
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_3dmaxdistance(
  geom1 geometry,
  geom2 geometry
) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_3dperimeter(geometry) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_3dshortestline(
  geom1 geometry,
  geom2 geometry
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_addmeasure(
  geometry,
  double precision,
  double precision
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_addpoint(geom1 geometry, geom2 geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_addpoint(
  geom1 geometry,
  geom2 geometry,
  integer
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_affine(
  geometry,
  double precision,
  double precision,
  double precision,
  double precision,
  double precision,
  double precision
) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_affine(
  geometry,
  double precision,
  double precision,
  double precision,
  double precision,
  double precision,
  double precision,
  double precision,
  double precision,
  double precision,
  double precision,
  double precision,
  double precision
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_angle(
  line1 geometry,
  line2 geometry
) returns double precision
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_angle(
  pt1 geometry,
  pt2 geometry,
  pt3 geometry,
  pt4 geometry default '0101000000000000000000F87F000000000000F87F'::geometry
) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_area(
  geog geography,
  use_spheroid boolean default true
) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_area(geometry) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_area(text) returns double precision
  language sql
  immutable
  strict
  parallel safe;

create function st_area2d(geometry) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_asbinary(geography) returns bytea
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_asbinary(geography, text) returns bytea
  language c
  immutable
  parallel safe
  cost 50;

create function st_asbinary(geometry) returns bytea
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_asbinary(geometry, text) returns bytea
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_asencodedpolyline(
  geom geometry,
  nprecision integer default 5
) returns text
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_asewkb(geometry) returns bytea
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_asewkb(geometry, text) returns bytea
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_asewkt(geography) returns text
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_asewkt(geography, integer) returns text
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_asewkt(geometry) returns text
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_asewkt(geometry, integer) returns text
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_asewkt(text) returns text
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_asgeojson(
  geog geography,
  maxdecimaldigits integer default 9,
  options integer default 0
) returns text
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_asgeojson(
  geom geometry,
  maxdecimaldigits integer default 9,
  options integer default 8
) returns text
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_asgeojson(
  r record,
  geom_column text default ''::text,
  maxdecimaldigits integer default 9,
  pretty_bool boolean default false,
  id_column text default ''::text
) returns text
  language c
  stable
  strict
  parallel safe
  cost 250;

create function st_asgeojson(text) returns text
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_asgml(
  geog geography,
  maxdecimaldigits integer default 15,
  options integer default 0,
  nprefix text default 'gml'::text,
  id text default ''::text
) returns text
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_asgml(
  geom geometry,
  maxdecimaldigits integer default 15,
  options integer default 0
) returns text
  language c
  immutable
  parallel safe
  cost 250;

create function st_asgml(text) returns text
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_asgml(
  version integer,
  geog geography,
  maxdecimaldigits integer default 15,
  options integer default 0,
  nprefix text default 'gml'::text,
  id text default ''::text
) returns text
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_asgml(
  version integer,
  geom geometry,
  maxdecimaldigits integer default 15,
  options integer default 0,
  nprefix text default null::text,
  id text default null::text
) returns text
  language c
  immutable
  parallel safe
  cost 250;

create function st_ashexewkb(geometry) returns text
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_ashexewkb(geometry, text) returns text
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_askml(
  geog geography,
  maxdecimaldigits integer default 15,
  nprefix text default ''::text
) returns text
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_askml(
  geom geometry,
  maxdecimaldigits integer default 15,
  nprefix text default ''::text
) returns text
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_askml(text) returns text
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_aslatlontext(
  geom geometry,
  tmpl text default ''::text
) returns text
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_asmarc21(
  geom geometry,
  format text default 'hdddmmss'::text
) returns text
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_asmvtgeom(
  geom geometry,
  bounds box2d,
  extent integer default 4096,
  buffer integer default 256,
  clip_geom boolean default true
) returns geometry
  language c
  immutable
  parallel safe
  cost 250;

create function st_assvg(
  geog geography,
  rel integer default 0,
  maxdecimaldigits integer default 15
) returns text
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_assvg(
  geom geometry,
  rel integer default 0,
  maxdecimaldigits integer default 15
) returns text
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_assvg(text) returns text
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_astext(geography) returns text
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_astext(geography, integer) returns text
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_astext(geometry) returns text
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_astext(geometry, integer) returns text
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_astext(text) returns text
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_astwkb(
  geom geometry,
  prec integer default null::integer,
  prec_z integer default null::integer,
  prec_m integer default null::integer,
  with_sizes boolean default null::boolean,
  with_boxes boolean default null::boolean
) returns bytea
  language c
  immutable
  parallel safe
  cost 50;

create function st_astwkb(
  geom geometry[],
  ids bigint[],
  prec integer default null::integer,
  prec_z integer default null::integer,
  prec_m integer default null::integer,
  with_sizes boolean default null::boolean,
  with_boxes boolean default null::boolean
) returns bytea
  language c
  immutable
  parallel safe
  cost 50;

create function st_asx3d(
  geom geometry,
  maxdecimaldigits integer default 15,
  options integer default 0
) returns text
  language sql
  immutable
  parallel safe
  cost 250;

create function st_azimuth(
  geog1 geography,
  geog2 geography
) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_azimuth(
  geom1 geometry,
  geom2 geometry
) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_bdmpolyfromtext(text, integer) returns geometry
  language plpgsql
  immutable
  strict
  parallel safe;

create function st_bdpolyfromtext(text, integer) returns geometry
  language plpgsql
  immutable
  strict
  parallel safe;

create function st_boundary(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_boundingdiagonal(
  geom geometry,
  fits boolean default false
) returns geometry
  language c
  immutable
  strict
  parallel safe;

create function st_box2dfromgeohash(
  text,
  integer default null::integer
) returns box2d
  language c
  immutable
  parallel safe
  cost 50;

create function st_buffer(geography, double precision) returns geography
  language sql
  immutable
  strict
  parallel safe;

create function st_buffer(
  geography,
  double precision,
  integer
) returns geography
  language sql
  immutable
  strict
  parallel safe;

create function st_buffer(geography, double precision, text) returns geography
  language sql
  immutable
  strict
  parallel safe;

create function st_buffer(
  geom geometry,
  radius double precision,
  options text default ''::text
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_buffer(
  geom geometry,
  radius double precision,
  quadsegs integer
) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 5000;

create function st_buffer(text, double precision) returns geometry
  language sql
  immutable
  strict
  parallel safe;

create function st_buffer(text, double precision, integer) returns geometry
  language sql
  immutable
  strict
  parallel safe;

create function st_buffer(text, double precision, text) returns geometry
  language sql
  immutable
  strict
  parallel safe;

create function st_buildarea(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_catmullromsmoothing(
  geometry,
  integer default 5
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_centroid(
  geography,
  use_spheroid boolean default true
) returns geography
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_centroid(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_centroid(text) returns geometry
  language sql
  immutable
  strict
  parallel safe;

create function st_chaikinsmoothing(
  geometry,
  integer default 1,
  boolean default false
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_cleangeometry(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_clipbybox2d(geom geometry, box box2d) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_closestpoint(
  geography,
  geography,
  use_spheroid boolean default true
) returns geography
  language c
  immutable
  strict
  parallel safe;

create function st_closestpoint(geom1 geometry, geom2 geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_closestpoint(text, text) returns geometry
  language sql
  immutable
  parallel safe;

create function st_closestpointofapproach(
  geometry,
  geometry
) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_clusterdbscan(
  geometry,
  eps double precision,
  minpoints integer
) returns integer
  language c
  window
  immutable
  strict
  parallel safe
  cost 5000;

create function st_clusterintersecting(geometry[]) returns geometry[]
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_clusterintersectingwin(geometry) returns integer
  language c
  window
  immutable
  strict
  parallel safe
  cost 5000;

create function st_clusterkmeans(
  geom geometry,
  k integer,
  max_radius double precision default null::double precision
) returns integer
  language c
  window
  strict
  cost 5000;

create function st_clusterrelatewin(
  geom geometry,
  relate_matrix text
) returns integer
  language c
  window
  immutable
  strict
  parallel safe
  cost 5000;

create function st_clusterwithin(
  geometry[],
  double precision
) returns geometry[]
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_clusterwithinwin(
  geometry,
  distance double precision
) returns integer
  language c
  window
  immutable
  strict
  parallel safe
  cost 5000;

create function st_collect(geom1 geometry, geom2 geometry) returns geometry
  language c
  immutable
  parallel safe
  cost 50;

create function st_collect(geometry[]) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_collectionextract(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_collectionextract(geometry, integer) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_collectionhomogenize(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_combinebbox(box2d, geometry) returns box2d
  language c
  immutable
  parallel safe;

create function st_combinebbox(box3d, box3d) returns box3d
  language c
  immutable
  parallel safe
  cost 50;

create function st_combinebbox(box3d, geometry) returns box3d
  language c
  immutable
  parallel safe
  cost 50;

create function st_concavehull(
  param_geom geometry,
  param_pctconvex double precision,
  param_allow_holes boolean default false
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_controlpoints(nurbscurve geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_convexhull(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_coorddim(geometry geometry) returns smallint
  language c
  immutable
  strict
  parallel safe;

create function st_coverageclean(
  geom geometry,
  gapmaximumwidth double precision default 0.0,
  snappingdistance double precision default '-1.0'::numeric,
  overlapmergestrategy text default 'MERGE_LONGEST_BORDER'::text
) returns geometry
  language c
  window
  immutable
  strict
  parallel safe
  cost 5000;

create function st_coverageedges(
  geom geometry,
  edgetype integer default 0
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_coverageedges(
  geoms geometry[],
  edgetype integer default 0
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_coverageinvalidedges(
  geom geometry,
  tolerance double precision default 0.0
) returns geometry
  language c
  window
  immutable
  strict
  parallel safe
  cost 5000;

create function st_coveragesimplify(
  geom geometry,
  tolerance double precision,
  simplifyboundary boolean default true
) returns geometry
  language c
  window
  immutable
  strict
  parallel safe
  cost 5000;

create function st_coverageunion(geometry[]) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_coveredby(text, text) returns boolean
  language sql
  immutable
  parallel safe;

create function st_covers(text, text) returns boolean
  language sql
  immutable
  parallel safe;

create function st_cpawithin(
  geometry,
  geometry,
  double precision
) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_curven(geometry geometry, i integer) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_curvetoline(
  geom geometry,
  tol double precision default 32,
  toltype integer default 0,
  flags integer default 0
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_degree(nurbscurve geometry) returns integer
  language c
  immutable
  strict
  parallel safe
  cost 10;

create function st_delaunaytriangles(
  g1 geometry,
  tolerance double precision default 0.0,
  flags integer default 0
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_difference(
  geom1 geometry,
  geom2 geometry,
  gridsize double precision default '-1.0'::numeric
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_dimension(geometry) returns integer
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_disjoint(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_distance(
  geog1 geography,
  geog2 geography,
  use_spheroid boolean default true
) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_distance(
  geom1 geometry,
  geom2 geometry
) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_distance(text, text) returns double precision
  language sql
  immutable
  strict
  parallel safe;

create function st_distancecpa(geometry, geometry) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_distancesphere(
  geom1 geometry,
  geom2 geometry
) returns double precision
  language sql
  immutable
  strict
  parallel safe;

create function st_distancesphere(
  geom1 geometry,
  geom2 geometry,
  radius double precision
) returns double precision
  language c
  immutable
  strict
  cost 5000;

create function st_distancespheroid(
  geom1 geometry,
  geom2 geometry
) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_distancespheroid(
  geom1 geometry,
  geom2 geometry,
  spheroid
) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_dump(geometry) returns setof geometry_dump
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_dumppoints(geometry) returns setof geometry_dump
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_dumprings(geometry) returns setof geometry_dump
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_dumpsegments(geometry) returns setof geometry_dump
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_dwithin(text, text, double precision) returns boolean
  language sql
  immutable
  parallel safe;

create function st_endm(geometry) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 10;

create function st_endpoint(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_envelope(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_estimatedextent(text, text) returns box2d
  language c
  stable
  strict;

create function st_estimatedextent(text, text, text) returns box2d
  language c
  stable
  strict;

create function st_estimatedextent(text, text, text, boolean) returns box2d
  language c
  stable
  strict;

create function st_evaluate(
  nurbscurve geometry,
  parameter double precision
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 100;

create function st_expand(
  box box2d,
  dx double precision,
  dy double precision
) returns box2d
  language c
  immutable
  strict
  parallel safe;

create function st_expand(
  box box3d,
  dx double precision,
  dy double precision,
  dz double precision default 0
) returns box3d
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_expand(box2d, double precision) returns box2d
  language c
  immutable
  strict
  parallel safe;

create function st_expand(box3d, double precision) returns box3d
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_expand(
  geom geometry,
  dx double precision,
  dy double precision,
  dz double precision default 0,
  dm double precision default 0
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_expand(geometry, double precision) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_exteriorring(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_filterbym(
  geometry,
  double precision,
  double precision default null::double precision,
  boolean default false
) returns geometry
  language c
  immutable
  parallel safe
  cost 50;

create function st_findextent(text, text) returns box2d
  language plpgsql
  stable
  strict
  parallel safe;

create function st_findextent(text, text, text) returns box2d
  language plpgsql
  stable
  strict
  parallel safe;

create function st_flipcoordinates(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_force2d(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_force3d(
  geom geometry,
  zvalue double precision default 0.0
) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_force3dm(
  geom geometry,
  mvalue double precision default 0.0
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_force3dz(
  geom geometry,
  zvalue double precision default 0.0
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_force4d(
  geom geometry,
  zvalue double precision default 0.0,
  mvalue double precision default 0.0
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_forcecollection(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_forcecurve(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_forcepolygonccw(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_forcepolygoncw(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_forcerhr(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_forcesfs(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_forcesfs(geometry, version text) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_frechetdistance(
  geom1 geometry,
  geom2 geometry,
  double precision default '-1'::integer
) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_fromflatgeobuf(anyelement, bytea) returns setof anyelement
  language c
  immutable
  parallel safe
  cost 250;

create function st_fromflatgeobuftotable(text, text, bytea) returns void
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_generatepoints(
  area geometry,
  npoints integer
) returns geometry
  language c
  strict
  parallel safe
  cost 250;

create function st_generatepoints(
  area geometry,
  npoints integer,
  seed integer
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_geogfromtext(text) returns geography
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_geogfromwkb(bytea) returns geography
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_geographyfromtext(text) returns geography
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_geohash(
  geog geography,
  maxchars integer default 0
) returns text
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_geohash(
  geom geometry,
  maxchars integer default 0
) returns text
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_geomcollfromtext(text) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_geomcollfromtext(text, integer) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_geomcollfromwkb(bytea) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_geomcollfromwkb(bytea, integer) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_geometricmedian(
  g geometry,
  tolerance double precision default null::double precision,
  max_iter integer default 10000,
  fail_if_not_converged boolean default false
) returns geometry
  language c
  immutable
  parallel safe
  cost 5000;

create function st_geometryfromtext(text) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_geometryfromtext(text, integer) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_geometryn(geometry, integer) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_geometrytype(geometry) returns text
  language c
  immutable
  strict
  parallel safe;

create function st_geomfromewkb(bytea) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_geomfromewkt(text) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_geomfromgeohash(
  text,
  integer default null::integer
) returns geometry
  language sql
  immutable
  parallel safe
  cost 50;

create function st_geomfromgeojson(json) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_geomfromgeojson(jsonb) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_geomfromgeojson(text) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_geomfromgml(text) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_geomfromgml(text, integer) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_geomfromkml(text) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_geomfrommarc21(marc21xml text) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 500;

create function st_geomfromtext(text) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_geomfromtext(text, integer) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_geomfromtwkb(bytea) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_geomfromwkb(bytea) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_geomfromwkb(bytea, integer) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_gmltosql(text) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_gmltosql(text, integer) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_hasarc(geometry geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_hasm(geometry) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function st_hasz(geometry) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function st_hausdorffdistance(
  geom1 geometry,
  geom2 geometry
) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_hausdorffdistance(
  geom1 geometry,
  geom2 geometry,
  double precision
) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_hexagon(
  size double precision,
  cell_i integer,
  cell_j integer,
  origin geometry default '010100000000000000000000000000000000000000'::geometry
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_hexagongrid(
  size double precision,
  bounds geometry,
  out geom geometry,
  out i integer,
  out j integer
) returns setof record
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_interiorringn(geometry, integer) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_interpolatepoint(
  line geometry,
  point geometry
) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_intersection(geography, geography) returns geography
  language sql
  immutable
  strict
  parallel safe;

create function st_intersection(
  geom1 geometry,
  geom2 geometry,
  gridsize double precision default '-1'::integer
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_intersection(text, text) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 5000;

create function st_intersects(text, text) returns boolean
  language sql
  immutable
  parallel safe;

create function st_inversetransformpipeline(
  geom geometry,
  pipeline text,
  to_srid integer default 0
) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 5000;

create function st_isclosed(geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_iscollection(geometry) returns boolean
  language c
  immutable
  strict
  parallel safe;

create function st_isempty(geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_isnurbscurve(geometry) returns boolean
  language sql
  immutable
  strict
  parallel safe
  cost 5;

create function st_ispolygonccw(geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_ispolygoncw(geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_isring(geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_issimple(geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_issimpledetail(
  geom geometry,
  findalllocations integer default 0,
  boundarynoderule integer default 1,
  out simple boolean,
  out location geometry
) returns record
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_isvalid(geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_isvalid(geometry, integer) returns boolean
  language sql
  immutable
  strict
  parallel safe
  cost 5000;

create function st_isvaliddetail(
  geom geometry,
  flags integer default 0
) returns valid_detail
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_isvalidreason(geometry) returns text
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_isvalidreason(geometry, integer) returns text
  language sql
  immutable
  strict
  parallel safe
  cost 5000;

create function st_isvalidtrajectory(geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_knots(nurbscurve geometry) returns double precision[]
  language c
  immutable
  strict
  parallel safe
  cost 25;

create function st_largestemptycircle(
  geom geometry,
  tolerance double precision default 0.0,
  boundary geometry default '0101000000000000000000F87F000000000000F87F'::geometry,
  out center geometry,
  out nearest geometry,
  out radius double precision
) returns record
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_length(
  geog geography,
  use_spheroid boolean default true
) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_length(geometry) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_length(text) returns double precision
  language sql
  immutable
  strict
  parallel safe;

create function st_length2d(geometry) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_length2dspheroid(geometry, spheroid) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_lengthspheroid(geometry, spheroid) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_letters(
  letters text,
  font json default null::json
) returns geometry
  language plpgsql
  immutable
  parallel safe
  cost 250
  set standard_conforming_strings to 'on';

create function st_lineextend(
  geom geometry,
  distance_forward double precision,
  distance_backward double precision default 0.0
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_linefromencodedpolyline(
  txtin text,
  nprecision integer default 5
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_linefrommultipoint(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_linefromtext(text) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_linefromtext(text, integer) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_linefromwkb(bytea) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_linefromwkb(bytea, integer) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_lineinterpolatepoint(
  geography,
  double precision,
  use_spheroid boolean default true
) returns geography
  language c
  immutable
  strict
  parallel safe;

create function st_lineinterpolatepoint(
  geometry,
  double precision
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_lineinterpolatepoint(text, double precision) returns geometry
  language sql
  immutable
  parallel safe;

create function st_lineinterpolatepoints(
  geography,
  double precision,
  use_spheroid boolean default true,
  repeat boolean default true
) returns geography
  language c
  immutable
  strict
  parallel safe;

create function st_lineinterpolatepoints(
  geometry,
  double precision,
  repeat boolean default true
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_lineinterpolatepoints(
  text,
  double precision
) returns geometry
  language sql
  immutable
  parallel safe;

create function st_linelocatepoint(
  geography,
  geography,
  use_spheroid boolean default true
) returns double precision
  language c
  immutable
  strict
  parallel safe;

create function st_linelocatepoint(
  geom1 geometry,
  geom2 geometry
) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_linelocatepoint(text, text) returns double precision
  language sql
  immutable
  parallel safe;

create function st_linemerge(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_linemerge(geometry, boolean) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_linestringfromwkb(bytea) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_linestringfromwkb(bytea, integer) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_linesubstring(
  geography,
  double precision,
  double precision
) returns geography
  language c
  immutable
  strict
  parallel safe;

create function st_linesubstring(
  geometry,
  double precision,
  double precision
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_linesubstring(
  text,
  double precision,
  double precision
) returns geometry
  language sql
  immutable
  parallel safe;

create function st_linetocurve(geometry geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_locatealong(
  geometry geometry,
  measure double precision,
  leftrightoffset double precision default 0.0
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_locatebetween(
  geometry geometry,
  frommeasure double precision,
  tomeasure double precision,
  leftrightoffset double precision default 0.0
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_locatebetweenelevations(
  geometry geometry,
  fromelevation double precision,
  toelevation double precision
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_longestline(geom geometry) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 5000;

create function st_longestline(geom1 geometry, geom2 geometry) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 5000;

create function st_m(geometry) returns double precision
  language c
  immutable
  strict
  parallel safe;

create function st_makebox2d(geom1 geometry, geom2 geometry) returns box2d
  language c
  immutable
  strict
  parallel safe;

create function st_makeenvelope(
  double precision,
  double precision,
  double precision,
  double precision,
  integer default 0
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_makeline(geom1 geometry, geom2 geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_makeline(geometry[]) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_makenurbscurve(
  degree integer,
  control_points geometry,
  weights double precision[] default null::double precision[],
  knots double precision[] default null::double precision[]
) returns geometry
  language c
  immutable
  parallel safe
  cost 150;

create function st_makepoint(
  double precision,
  double precision
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_makepoint(
  double precision,
  double precision,
  double precision
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_makepoint(
  double precision,
  double precision,
  double precision,
  double precision
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_makepointm(
  double precision,
  double precision,
  double precision
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_makepolygon(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_makepolygon(geometry, geometry[]) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_makevalid(geom geometry, params text) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_makevalid(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_maxdistance(geom geometry) returns double precision
  language sql
  immutable
  strict
  parallel safe
  cost 5000;

create function st_maxdistance(
  geom1 geometry,
  geom2 geometry
) returns double precision
  language sql
  immutable
  strict
  parallel safe
  cost 5000;

create function st_maximuminscribedcircle(
  geometry,
  out center geometry,
  out nearest geometry,
  out radius double precision
) returns record
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_memsize(geometry) returns integer
  language c
  immutable
  strict
  parallel safe;

create function st_minimumboundingcircle(
  inputgeom geometry,
  segs_per_quarter integer default 48
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_minimumboundingradius(
  geometry,
  out center geometry,
  out radius double precision
) returns record
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_minimumclearance(geometry) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_minimumclearanceline(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_minimumspanningtree(geometry) returns integer
  language c
  window
  immutable
  strict
  parallel safe
  cost 5000;

create function st_mlinefromtext(text) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_mlinefromtext(text, integer) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_mlinefromwkb(bytea) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_mlinefromwkb(bytea, integer) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_mmax(geometry) returns double precision
  language c
  immutable
  strict
  parallel safe;

create function st_mmin(geometry) returns double precision
  language c
  immutable
  strict
  parallel safe;

create function st_mpointfromtext(text) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_mpointfromtext(text, integer) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_mpointfromwkb(bytea) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_mpointfromwkb(bytea, integer) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_mpolyfromtext(text) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_mpolyfromtext(text, integer) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_mpolyfromwkb(bytea) returns geometry
  language sql
  immutable
  strict
  parallel safe;

create function st_mpolyfromwkb(bytea, integer) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_msize(geometry) returns double precision
  language sql
  immutable
  strict
  parallel safe
  cost 1;

create function st_multi(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_multilinefromwkb(bytea) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_multilinestringfromtext(text) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_multilinestringfromtext(text, integer) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_multipointfromtext(text) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_multipointfromwkb(bytea) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_multipointfromwkb(bytea, integer) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_multipolyfromwkb(bytea) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_multipolyfromwkb(bytea, integer) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_multipolygonfromtext(text) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_multipolygonfromtext(text, integer) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_ndims(geometry) returns smallint
  language c
  immutable
  strict
  parallel safe;

create function st_node(g geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_normalize(geom geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_npoints(geometry) returns integer
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_nrings(geometry) returns integer
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_numcontrolpoints(nurbscurve geometry) returns integer
  language c
  immutable
  strict
  parallel safe
  cost 10;

create function st_numcurves(geometry geometry) returns integer
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_numgeometries(geometry) returns integer
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_numinteriorring(geometry) returns integer
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_numinteriorrings(geometry) returns integer
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_numpatches(geometry) returns integer
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_numpoints(geometry) returns integer
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_nurbscurveisrational(nurbscurve geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 10;

create function st_nurbstolinestring(
  nurbscurve geometry,
  num_segments integer default 32
) returns geometry
  language c
  immutable
  parallel safe
  cost 200;

create function st_offsetcurve(
  line geometry,
  distance double precision,
  params text default ''::text
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_orientedenvelope(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_patchn(geometry, integer) returns geometry
  language c
  immutable
  strict
  parallel safe;

create function st_perimeter(
  geog geography,
  use_spheroid boolean default true
) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_perimeter(geometry) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_perimeter2d(geometry) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_point(double precision, double precision) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_point(
  double precision,
  double precision,
  srid integer
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_pointfromgeohash(
  text,
  integer default null::integer
) returns geometry
  language c
  immutable
  parallel safe
  cost 50;

create function st_pointfromtext(text) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_pointfromtext(text, integer) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_pointfromwkb(bytea) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_pointfromwkb(bytea, integer) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_pointinsidecircle(
  geometry,
  double precision,
  double precision,
  double precision
) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_pointm(
  xcoordinate double precision,
  ycoordinate double precision,
  mcoordinate double precision,
  srid integer default 0
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_pointn(geometry, integer) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_pointonsurface(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_points(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_pointz(
  xcoordinate double precision,
  ycoordinate double precision,
  zcoordinate double precision,
  srid integer default 0
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_pointzm(
  xcoordinate double precision,
  ycoordinate double precision,
  zcoordinate double precision,
  mcoordinate double precision,
  srid integer default 0
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_polyfromtext(text) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_polyfromtext(text, integer) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_polyfromwkb(bytea) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_polyfromwkb(bytea, integer) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_polygon(geometry, integer) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_polygonfromtext(text) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_polygonfromtext(text, integer) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 250;

create function st_polygonfromwkb(bytea) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_polygonfromwkb(bytea, integer) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_polygonize(geometry[]) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_project(
  geog geography,
  distance double precision,
  azimuth double precision
) returns geography
  language c
  immutable
  parallel safe
  cost 250;

create function st_project(
  geog_from geography,
  geog_to geography,
  distance double precision
) returns geography
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_project(
  geom1 geometry,
  distance double precision,
  azimuth double precision
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_project(
  geom1 geometry,
  geom2 geometry,
  distance double precision
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_quantizecoordinates(
  g geometry,
  prec_x integer,
  prec_y integer default null::integer,
  prec_z integer default null::integer,
  prec_m integer default null::integer
) returns geometry
  language c
  immutable
  parallel safe
  cost 250;

create function st_reduceprecision(
  geom geometry,
  gridsize double precision
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_relate(geom1 geometry, geom2 geometry) returns text
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_relate(geom1 geometry, geom2 geometry, integer) returns text
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_relate(geom1 geometry, geom2 geometry, text) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_relatematch(text, text) returns boolean
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_removeirrelevantpointsforview(
  geometry,
  box2d,
  boolean default false
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_removepoint(geometry, integer) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_removerepeatedpoints(
  geom geometry,
  tolerance double precision default 0.0
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_removesmallparts(
  geometry,
  double precision,
  double precision
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_reverse(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_rotate(geometry, double precision) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_rotate(
  geometry,
  double precision,
  double precision,
  double precision
) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_rotate(geometry, double precision, geometry) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_rotatex(geometry, double precision) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_rotatey(geometry, double precision) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_rotatez(geometry, double precision) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_scale(
  geometry,
  double precision,
  double precision
) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_scale(
  geometry,
  double precision,
  double precision,
  double precision
) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_scale(geometry, geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_scale(geometry, geometry, origin geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_scroll(geometry, geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_segmentize(
  geog geography,
  max_segment_length double precision
) returns geography
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_segmentize(geometry, double precision) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_seteffectivearea(
  geometry,
  double precision default '-1'::integer,
  integer default 1
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_setendm(geometry, double precision) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_setpoint(geometry, integer, geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_setsrid(geog geography, srid integer) returns geography
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_setsrid(geom geometry, srid integer) returns geometry
  language c
  immutable
  strict
  parallel safe;

create function st_setstartm(geometry, double precision) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_sharedpaths(geom1 geometry, geom2 geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_shiftlongitude(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_shortestline(
  geography,
  geography,
  use_spheroid boolean default true
) returns geography
  language c
  immutable
  strict
  parallel safe;

create function st_shortestline(geom1 geometry, geom2 geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_shortestline(text, text) returns geometry
  language sql
  immutable
  parallel safe;

create function st_simplify(geometry, double precision) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_simplify(
  geometry,
  double precision,
  boolean
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_simplifypolygonhull(
  geom geometry,
  vertex_fraction double precision,
  is_outer boolean default true
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_simplifypreservetopology(
  geometry,
  double precision
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_simplifyvw(geometry, double precision) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_snap(
  geom1 geometry,
  geom2 geometry,
  double precision
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_snaptogrid(
  geom1 geometry,
  geom2 geometry,
  double precision,
  double precision,
  double precision,
  double precision
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_snaptogrid(geometry, double precision) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_snaptogrid(
  geometry,
  double precision,
  double precision
) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_snaptogrid(
  geometry,
  double precision,
  double precision,
  double precision,
  double precision
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_split(geom1 geometry, geom2 geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_square(
  size double precision,
  cell_i integer,
  cell_j integer,
  origin geometry default '010100000000000000000000000000000000000000'::geometry
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_squaregrid(
  size double precision,
  bounds geometry,
  out geom geometry,
  out i integer,
  out j integer
) returns setof record
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_srid(geog geography) returns integer
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_srid(geom geometry) returns integer
  language c
  immutable
  strict
  parallel safe;

create function st_startm(geometry) returns double precision
  language c
  immutable
  strict
  parallel safe
  cost 10;

create function st_startpoint(geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_subdivide(
  geom geometry,
  maxvertices integer default 256,
  gridsize double precision default '-1.0'::numeric
) returns setof geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_summary(geography) returns text
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_summary(geometry) returns text
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_swapordinates(geom geometry, ords cstring) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_symdifference(
  geom1 geometry,
  geom2 geometry,
  gridsize double precision default '-1.0'::numeric
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_symmetricdifference(
  geom1 geometry,
  geom2 geometry
) returns geometry
  language sql;

create function st_tileenvelope(
  zoom integer,
  x integer,
  y integer,
  bounds geometry default '0102000020110F00000200000093107C45F81B73C193107C45F81B73C193107C45F81B734193107C45F81B7341'::geometry,
  margin double precision default 0.0
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_transform(
  geom geometry,
  from_proj text,
  to_proj text
) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 5000;

create function st_transform(
  geom geometry,
  from_proj text,
  to_srid integer
) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 5000;

create function st_transform(geom geometry, to_proj text) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 5000;

create function st_transform(geometry, integer) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_transformpipeline(
  geom geometry,
  pipeline text,
  to_srid integer default 0
) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 5000;

create function st_translate(
  geometry,
  double precision,
  double precision
) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_translate(
  geometry,
  double precision,
  double precision,
  double precision
) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_transscale(
  geometry,
  double precision,
  double precision,
  double precision,
  double precision
) returns geometry
  language sql
  immutable
  strict
  parallel safe
  cost 50;

create function st_triangulatepolygon(g1 geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_unaryunion(
  geometry,
  gridsize double precision default '-1.0'::numeric
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_union(geom1 geometry, geom2 geometry) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_union(
  geom1 geometry,
  geom2 geometry,
  gridsize double precision
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_union(geometry[]) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 5000;

create function st_voronoilines(
  g1 geometry,
  tolerance double precision default 0.0,
  extend_to geometry default null::geometry
) returns geometry
  language sql
  immutable
  parallel safe;

create function st_voronoipolygons(
  g1 geometry,
  tolerance double precision default 0.0,
  extend_to geometry default null::geometry
) returns geometry
  language sql
  immutable
  parallel safe;

create function st_weights(nurbscurve geometry) returns double precision[]
  language c
  immutable
  strict
  parallel safe
  cost 25;

create function st_wkbtosql(wkb bytea) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_wkttosql(text) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 250;

create function st_wrapx(
  geom geometry,
  wrap double precision,
  move double precision
) returns geometry
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function st_x(geometry) returns double precision
  language c
  immutable
  strict
  parallel safe;

create function st_xmax(box3d) returns double precision
  language c
  immutable
  strict
  parallel safe;

create function st_xmin(box3d) returns double precision
  language c
  immutable
  strict
  parallel safe;

create function st_xsize(box3d) returns double precision
  language sql
  immutable
  strict
  parallel safe
  cost 1;

create function st_y(geometry) returns double precision
  language c
  immutable
  strict
  parallel safe;

create function st_ymax(box3d) returns double precision
  language c
  immutable
  strict
  parallel safe;

create function st_ymin(box3d) returns double precision
  language c
  immutable
  strict
  parallel safe;

create function st_ysize(box3d) returns double precision
  language sql
  immutable
  strict
  parallel safe
  cost 1;

create function st_z(geometry) returns double precision
  language c
  immutable
  strict
  parallel safe;

create function st_zmax(box3d) returns double precision
  language c
  immutable
  strict
  parallel safe;

create function st_zmflag(geometry) returns smallint
  language c
  immutable
  strict
  parallel safe;

create function st_zmin(box3d) returns double precision
  language c
  immutable
  strict
  parallel safe;

create function st_zsize(box3d) returns double precision
  language sql
  immutable
  strict
  parallel safe
  cost 1;

create function text(geometry) returns text
  language c
  immutable
  strict
  parallel safe
  cost 50;

create function updategeometrysrid(
  catalogn_name character varying,
  schema_name character varying,
  table_name character varying,
  column_name character varying,
  new_srid_in integer
) returns text
  language plpgsql
  strict;

create function updategeometrysrid(
  character varying,
  character varying,
  character varying,
  integer
) returns text
  language plpgsql
  strict;

create function updategeometrysrid(
  character varying,
  character varying,
  integer
) returns text
  language plpgsql
  strict;

create function st_3ddfullywithin(
  geom1 geometry,
  geom2 geometry,
  double precision
) returns boolean
  language c
  immutable
  strict
  parallel safe
  support postgis_index_supportfn
  cost 5000;

create function st_3ddwithin(
  geom1 geometry,
  geom2 geometry,
  double precision
) returns boolean
  language c
  immutable
  strict
  parallel safe
  support postgis_index_supportfn
  cost 5000;

create function st_3dintersects(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  support postgis_index_supportfn
  cost 5000;

create function st_contains(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  support postgis_index_supportfn
  cost 5000;

create function st_containsproperly(
  geom1 geometry,
  geom2 geometry
) returns boolean
  language c
  immutable
  strict
  parallel safe
  support postgis_index_supportfn
  cost 5000;

create function st_coveredby(geog1 geography, geog2 geography) returns boolean
  language c
  immutable
  strict
  parallel safe
  support postgis_index_supportfn
  cost 5000;

create function st_coveredby(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  support postgis_index_supportfn
  cost 5000;

create function st_covers(geog1 geography, geog2 geography) returns boolean
  language c
  immutable
  strict
  parallel safe
  support postgis_index_supportfn
  cost 5000;

create function st_covers(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  support postgis_index_supportfn
  cost 5000;

create function st_crosses(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  support postgis_index_supportfn
  cost 5000;

create function st_dfullywithin(
  geom1 geometry,
  geom2 geometry,
  double precision
) returns boolean
  language c
  immutable
  strict
  parallel safe
  support postgis_index_supportfn
  cost 5000;

create function st_dwithin(
  geog1 geography,
  geog2 geography,
  tolerance double precision,
  use_spheroid boolean default true
) returns boolean
  language c
  immutable
  strict
  parallel safe
  support postgis_index_supportfn
  cost 5000;

create function st_dwithin(
  geom1 geometry,
  geom2 geometry,
  double precision
) returns boolean
  language c
  immutable
  strict
  parallel safe
  support postgis_index_supportfn
  cost 5000;

create function st_equals(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  support postgis_index_supportfn
  cost 5000;

create function st_intersects(geog1 geography, geog2 geography) returns boolean
  language c
  immutable
  strict
  parallel safe
  support postgis_index_supportfn
  cost 5000;

create function st_intersects(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  support postgis_index_supportfn
  cost 5000;

create function st_linecrossingdirection(
  line1 geometry,
  line2 geometry
) returns integer
  language c
  immutable
  strict
  parallel safe
  support postgis_index_supportfn
  cost 5000;

create function st_orderingequals(
  geom1 geometry,
  geom2 geometry
) returns boolean
  language c
  immutable
  strict
  parallel safe
  support postgis_index_supportfn
  cost 5000;

create function st_overlaps(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  support postgis_index_supportfn
  cost 5000;

create function st_touches(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  support postgis_index_supportfn
  cost 5000;

create function st_within(geom1 geometry, geom2 geometry) returns boolean
  language c
  immutable
  strict
  parallel safe
  support postgis_index_supportfn
  cost 5000;

create type box2d (
  input = box2d_in,
  output = box2d_out
);

create type box2df (
  input = box2df_in,
  output = box2df_out
);

create type box3d (
  input = box3d_in,
  output = box3d_out
);

create type geography (
  input = geography_in,
  output = geography_out,
  typmod_in = geography_typmod_in,
  typmod_out = geography_typmod_out,
  delimiter = ':',
  storage = main
);

create type geometry (
  input = geometry_in,
  output = geometry_out,
  typmod_in = geometry_typmod_in,
  typmod_out = geometry_typmod_out,
  delimiter = ':',
  storage = main
);

create type gidx (
  input = gidx_in,
  output = gidx_out
);

create type spheroid (
  input = spheroid_in,
  output = spheroid_out
);

create operator && (
  leftarg = box2df,
  rightarg = box2df,
  function = overlaps_2d,
  commutator = &&
);

create operator && (
  leftarg = box2df,
  rightarg = geometry,
  function = overlaps_2d,
  commutator = &&
);

create operator && (
  leftarg = geography,
  rightarg = geography,
  function = geography_overlaps,
  commutator = &&
);

create operator && (
  leftarg = geography,
  rightarg = gidx,
  function = overlaps_geog,
  commutator = &&
);

create operator && (
  leftarg = geometry,
  rightarg = box2df,
  function = overlaps_2d,
  commutator = &&
);

create operator && (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_overlaps,
  commutator = &&
);

create operator && (
  leftarg = gidx,
  rightarg = geography,
  function = overlaps_geog,
  commutator = &&
);

create operator && (
  leftarg = gidx,
  rightarg = gidx,
  function = overlaps_geog,
  commutator = &&
);

create operator &&& (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_overlaps_nd,
  commutator = &&&
);

create operator &&& (
  leftarg = geometry,
  rightarg = gidx,
  function = overlaps_nd,
  commutator = &&&
);

create operator &&& (
  leftarg = gidx,
  rightarg = geometry,
  function = overlaps_nd,
  commutator = &&&
);

create operator &&& (
  leftarg = gidx,
  rightarg = gidx,
  function = overlaps_nd,
  commutator = &&&
);

create operator &/& (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_overlaps_3d,
  commutator = &/&
);

create operator &< (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_overleft
);

create operator &<| (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_overbelow
);

create operator &> (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_overright
);

create operator < (
  leftarg = geography,
  rightarg = geography,
  function = geography_lt,
  commutator = >,
  negator = >=
);

create operator < (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_lt,
  commutator = >,
  negator = >=
);

create operator <#> (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_distance_box,
  commutator = <#>
);

create operator <-> (
  leftarg = geography,
  rightarg = geography,
  function = geography_distance_knn,
  commutator = <->
);

create operator <-> (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_distance_centroid,
  commutator = <->
);

create operator << (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_left,
  commutator = >>
);

create operator <<->> (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_distance_centroid_nd,
  commutator = <<->>
);

create operator <<@ (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_contained_3d,
  commutator = @>>
);

create operator <<| (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_below,
  commutator = |>>
);

create operator <= (
  leftarg = geography,
  rightarg = geography,
  function = geography_le,
  commutator = >=,
  negator = >
);

create operator <= (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_le,
  commutator = >=,
  negator = >
);

create operator <> (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_neq,
  commutator = <>,
  negator = =
);

create operator = (
  leftarg = geography,
  rightarg = geography,
  function = geography_eq,
  commutator = =
);

create operator = (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_eq,
  commutator = =,
  negator = <>,
  hashes,
  merges
);

create operator > (
  leftarg = geography,
  rightarg = geography,
  function = geography_gt,
  commutator = <,
  negator = <=
);

create operator > (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_gt,
  commutator = <,
  negator = <=
);

create operator >= (
  leftarg = geography,
  rightarg = geography,
  function = geography_ge,
  commutator = <=,
  negator = <
);

create operator >= (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_ge,
  commutator = <=,
  negator = <
);

create operator >> (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_right,
  commutator = <<
);

create operator @ (
  leftarg = box2df,
  rightarg = box2df,
  function = is_contained_2d,
  commutator = ~
);

create operator @ (
  leftarg = box2df,
  rightarg = geometry,
  function = is_contained_2d,
  commutator = ~
);

create operator @ (
  leftarg = geometry,
  rightarg = box2df,
  function = is_contained_2d,
  commutator = ~
);

create operator @ (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_within,
  commutator = ~
);

create operator @>> (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_contains_3d,
  commutator = <<@
);

create operator @@ (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_within_nd,
  commutator = ~~
);

create operator |&> (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_overabove
);

create operator |=| (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_distance_cpa,
  commutator = |=|
);

create operator |>> (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_above,
  commutator = <<|
);

create operator ~ (
  leftarg = box2df,
  rightarg = box2df,
  function = contains_2d,
  commutator = @
);

create operator ~ (
  leftarg = box2df,
  rightarg = geometry,
  function = contains_2d,
  commutator = @
);

create operator ~ (
  leftarg = geometry,
  rightarg = box2df,
  function = contains_2d,
  commutator = @
);

create operator ~ (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_contains,
  commutator = @
);

create operator ~= (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_same
);

create operator ~== (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_same_3d,
  commutator = ~==
);

create operator ~~ (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_contains_nd,
  commutator = @@
);

create operator ~~= (
  leftarg = geometry,
  rightarg = geometry,
  function = geometry_same_nd,
  commutator = ~~=
);

create operator family brin_geography_inclusion_ops
  using brin;

create operator family brin_geometry_inclusion_ops_2d
  using brin;

create operator family brin_geometry_inclusion_ops_3d
  using brin;

create operator family brin_geometry_inclusion_ops_4d
  using brin;

create operator family btree_geography_ops
  using btree;

create operator family btree_geometry_ops
  using btree;

create operator family gist_geography_ops
  using gist;

create operator family gist_geometry_ops_2d
  using gist;

create operator family gist_geometry_ops_nd
  using gist;

create operator family hash_geometry_ops
  using hash;

create operator family spgist_geography_ops_nd
  using spgist;

create operator family spgist_geometry_ops_2d
  using spgist;

create operator family spgist_geometry_ops_3d
  using spgist;

create operator family spgist_geometry_ops_nd
  using spgist;

create operator class brin_geography_inclusion_ops
  default for type geography
  using brin
  family brin_geography_inclusion_ops as
    operator 3 && (geography, geography),
    operator 3 && (geography, gidx),
    operator 3 && (gidx, geography),
    operator 3 && (gidx, gidx),
    function 1 (geography, geography) pg_catalog.brin_inclusion_opcinfo(
      internal
    ),
    function 2 (geography, geography) geog_brin_inclusion_add_value(
      internal,
      internal,
      internal,
      internal
    ),
    function 3 (geography, geography) pg_catalog.brin_inclusion_consistent(
      internal,
      internal,
      internal
    ),
    function 4 (geography, geography) pg_catalog.brin_inclusion_union(
      internal,
      internal,
      internal
    ),
    function 11 (geography, geography) geog_brin_inclusion_merge(
      internal,
      internal
    ),
    function 12 (geography, geography) geog_brin_inclusion_mergeable(
      internal,
      internal
    ),
    storage gidx;

create operator class brin_geometry_inclusion_ops_2d
  default for type geometry
  using brin
  family brin_geometry_inclusion_ops_2d as
    operator 3 && (box2df, box2df),
    operator 3 && (box2df, geometry),
    operator 3 && (geometry, box2df),
    operator 3 && (geometry, geometry),
    operator 7 ~ (box2df, box2df),
    operator 7 ~ (box2df, geometry),
    operator 7 ~ (geometry, box2df),
    operator 7 ~ (geometry, geometry),
    operator 8 @ (box2df, box2df),
    operator 8 @ (box2df, geometry),
    operator 8 @ (geometry, box2df),
    operator 8 @ (geometry, geometry),
    function 1 (geometry, geometry) pg_catalog.brin_inclusion_opcinfo(internal),
    function 2 (geometry, geometry) geom2d_brin_inclusion_add_value(
      internal,
      internal,
      internal,
      internal
    ),
    function 3 (geometry, geometry) pg_catalog.brin_inclusion_consistent(
      internal,
      internal,
      internal
    ),
    function 4 (geometry, geometry) pg_catalog.brin_inclusion_union(
      internal,
      internal,
      internal
    ),
    function 11 (geometry, geometry) geom2d_brin_inclusion_merge(
      internal,
      internal
    ),
    storage box2df;

create operator class brin_geometry_inclusion_ops_3d
  for type geometry
  using brin
  family brin_geometry_inclusion_ops_3d as
    operator 3 &&& (geometry, geometry),
    operator 3 &&& (geometry, gidx),
    operator 3 &&& (gidx, geometry),
    operator 3 &&& (gidx, gidx),
    function 1 (geometry, geometry) pg_catalog.brin_inclusion_opcinfo(internal),
    function 2 (geometry, geometry) geom3d_brin_inclusion_add_value(
      internal,
      internal,
      internal,
      internal
    ),
    function 3 (geometry, geometry) pg_catalog.brin_inclusion_consistent(
      internal,
      internal,
      internal
    ),
    function 4 (geometry, geometry) pg_catalog.brin_inclusion_union(
      internal,
      internal,
      internal
    ),
    function 11 (geometry, geometry) geom3d_brin_inclusion_merge(
      internal,
      internal
    ),
    function 12 (geometry, geometry) geom3d_brin_inclusion_mergeable(
      internal,
      internal
    ),
    storage gidx;

create operator class brin_geometry_inclusion_ops_4d
  for type geometry
  using brin
  family brin_geometry_inclusion_ops_4d as
    operator 3 &&& (geometry, geometry),
    operator 3 &&& (geometry, gidx),
    operator 3 &&& (gidx, geometry),
    operator 3 &&& (gidx, gidx),
    function 1 (geometry, geometry) pg_catalog.brin_inclusion_opcinfo(internal),
    function 2 (geometry, geometry) geom4d_brin_inclusion_add_value(
      internal,
      internal,
      internal,
      internal
    ),
    function 3 (geometry, geometry) pg_catalog.brin_inclusion_consistent(
      internal,
      internal,
      internal
    ),
    function 4 (geometry, geometry) pg_catalog.brin_inclusion_union(
      internal,
      internal,
      internal
    ),
    function 11 (geometry, geometry) geom4d_brin_inclusion_merge(
      internal,
      internal
    ),
    function 12 (geometry, geometry) geom4d_brin_inclusion_mergeable(
      internal,
      internal
    ),
    storage gidx;

create operator class btree_geography_ops
  default for type geography
  using btree
  family btree_geography_ops as
    operator 1 < (geography, geography),
    operator 2 <= (geography, geography),
    operator 3 = (geography, geography),
    operator 4 >= (geography, geography),
    operator 5 > (geography, geography),
    function 1 (geography, geography) geography_cmp(geography, geography),
    storage geography;

create operator class btree_geometry_ops
  default for type geometry
  using btree
  family btree_geometry_ops as
    operator 1 < (geometry, geometry),
    operator 2 <= (geometry, geometry),
    operator 3 = (geometry, geometry),
    operator 4 >= (geometry, geometry),
    operator 5 > (geometry, geometry),
    function 1 (geometry, geometry) geometry_cmp(geometry, geometry),
    storage geometry;

create operator class gist_geography_ops
  default for type geography
  using gist
  family gist_geography_ops as
    function 1 (geography, geography) geography_gist_consistent(
      internal,
      geography,
      integer
    ),
    function 2 (geography, geography) geography_gist_union(bytea, internal),
    function 5 (geography, geography) geography_gist_penalty(
      internal,
      internal,
      internal
    ),
    function 6 (geography, geography) geography_gist_picksplit(
      internal,
      internal
    ),
    function 7 (geography, geography) geography_gist_same(
      box2d,
      box2d,
      internal
    ),
    storage gidx;

create operator class gist_geometry_ops_2d
  default for type geometry
  using gist
  family gist_geometry_ops_2d as
    function 1 (geometry, geometry) geometry_gist_consistent_2d(
      internal,
      geometry,
      integer
    ),
    function 2 (geometry, geometry) geometry_gist_union_2d(bytea, internal),
    function 5 (geometry, geometry) geometry_gist_penalty_2d(
      internal,
      internal,
      internal
    ),
    function 6 (geometry, geometry) geometry_gist_picksplit_2d(
      internal,
      internal
    ),
    function 7 (geometry, geometry) geometry_gist_same_2d(
      geometry,
      geometry,
      internal
    ),
    storage box2df;

create operator class gist_geometry_ops_nd
  for type geometry
  using gist
  family gist_geometry_ops_nd as
    function 1 (geometry, geometry) geometry_gist_consistent_nd(
      internal,
      geometry,
      integer
    ),
    function 2 (geometry, geometry) geometry_gist_union_nd(bytea, internal),
    function 5 (geometry, geometry) geometry_gist_penalty_nd(
      internal,
      internal,
      internal
    ),
    function 6 (geometry, geometry) geometry_gist_picksplit_nd(
      internal,
      internal
    ),
    function 7 (geometry, geometry) geometry_gist_same_nd(
      geometry,
      geometry,
      internal
    ),
    storage gidx;

create operator class hash_geometry_ops
  default for type geometry
  using hash
  family hash_geometry_ops as
    operator 1 = (geometry, geometry),
    function 1 (geometry, geometry) geometry_hash(geometry),
    storage geometry;

create operator class spgist_geography_ops_nd
  default for type geography
  using spgist
  family spgist_geography_ops_nd as
    function 1 (geography, geography) geography_spgist_config_nd(
      internal,
      internal
    ),
    function 2 (geography, geography) geography_spgist_choose_nd(
      internal,
      internal
    ),
    function 3 (geography, geography) geography_spgist_picksplit_nd(
      internal,
      internal
    ),
    function 4 (geography, geography) geography_spgist_inner_consistent_nd(
      internal,
      internal
    ),
    function 5 (geography, geography) geography_spgist_leaf_consistent_nd(
      internal,
      internal
    ),
    storage geography;

create operator class spgist_geometry_ops_2d
  default for type geometry
  using spgist
  family spgist_geometry_ops_2d as
    function 1 (geometry, geometry) geometry_spgist_config_2d(
      internal,
      internal
    ),
    function 2 (geometry, geometry) geometry_spgist_choose_2d(
      internal,
      internal
    ),
    function 3 (geometry, geometry) geometry_spgist_picksplit_2d(
      internal,
      internal
    ),
    function 4 (geometry, geometry) geometry_spgist_inner_consistent_2d(
      internal,
      internal
    ),
    function 5 (geometry, geometry) geometry_spgist_leaf_consistent_2d(
      internal,
      internal
    ),
    storage geometry;

create operator class spgist_geometry_ops_3d
  for type geometry
  using spgist
  family spgist_geometry_ops_3d as
    function 1 (geometry, geometry) geometry_spgist_config_3d(
      internal,
      internal
    ),
    function 2 (geometry, geometry) geometry_spgist_choose_3d(
      internal,
      internal
    ),
    function 3 (geometry, geometry) geometry_spgist_picksplit_3d(
      internal,
      internal
    ),
    function 4 (geometry, geometry) geometry_spgist_inner_consistent_3d(
      internal,
      internal
    ),
    function 5 (geometry, geometry) geometry_spgist_leaf_consistent_3d(
      internal,
      internal
    ),
    storage geometry;

create operator class spgist_geometry_ops_nd
  for type geometry
  using spgist
  family spgist_geometry_ops_nd as
    function 1 (geometry, geometry) geometry_spgist_config_nd(
      internal,
      internal
    ),
    function 2 (geometry, geometry) geometry_spgist_choose_nd(
      internal,
      internal
    ),
    function 3 (geometry, geometry) geometry_spgist_picksplit_nd(
      internal,
      internal
    ),
    function 4 (geometry, geometry) geometry_spgist_inner_consistent_nd(
      internal,
      internal
    ),
    function 5 (geometry, geometry) geometry_spgist_leaf_consistent_nd(
      internal,
      internal
    ),
    storage geometry;

create aggregate st_3dextent(geometry) (
  sfunc = st_combinebbox,
  stype = box3d,
  combinefunc = st_combinebbox,
  parallel = safe
);

create aggregate st_asflatgeobuf(anyelement) (
  sfunc = pgis_asflatgeobuf_transfn,
  stype = internal,
  finalfunc = pgis_asflatgeobuf_finalfn,
  finalfunc_modify = read_write,
  parallel = safe
);

create aggregate st_asflatgeobuf(anyelement, boolean) (
  sfunc = pgis_asflatgeobuf_transfn,
  stype = internal,
  finalfunc = pgis_asflatgeobuf_finalfn,
  finalfunc_modify = read_write,
  parallel = safe
);

create aggregate st_asflatgeobuf(anyelement, boolean, text) (
  sfunc = pgis_asflatgeobuf_transfn,
  stype = internal,
  finalfunc = pgis_asflatgeobuf_finalfn,
  parallel = safe
);

create aggregate st_asgeobuf(anyelement) (
  sfunc = pgis_asgeobuf_transfn,
  stype = internal,
  finalfunc = pgis_asgeobuf_finalfn,
  parallel = safe
);

create aggregate st_asgeobuf(anyelement, text) (
  sfunc = pgis_asgeobuf_transfn,
  stype = internal,
  finalfunc = pgis_asgeobuf_finalfn,
  parallel = safe
);

create aggregate st_asmvt(anyelement) (
  sfunc = pgis_asmvt_transfn,
  stype = internal,
  finalfunc = pgis_asmvt_finalfn,
  combinefunc = pgis_asmvt_combinefn,
  serialfunc = pgis_asmvt_serialfn,
  deserialfunc = pgis_asmvt_deserialfn,
  finalfunc_modify = read_write,
  parallel = safe
);

create aggregate st_asmvt(anyelement, text) (
  sfunc = pgis_asmvt_transfn,
  stype = internal,
  finalfunc = pgis_asmvt_finalfn,
  combinefunc = pgis_asmvt_combinefn,
  serialfunc = pgis_asmvt_serialfn,
  deserialfunc = pgis_asmvt_deserialfn,
  finalfunc_modify = read_write,
  parallel = safe
);

create aggregate st_asmvt(anyelement, text, integer) (
  sfunc = pgis_asmvt_transfn,
  stype = internal,
  finalfunc = pgis_asmvt_finalfn,
  combinefunc = pgis_asmvt_combinefn,
  serialfunc = pgis_asmvt_serialfn,
  deserialfunc = pgis_asmvt_deserialfn,
  finalfunc_modify = read_write,
  parallel = safe
);

create aggregate st_asmvt(anyelement, text, integer, text) (
  sfunc = pgis_asmvt_transfn,
  stype = internal,
  finalfunc = pgis_asmvt_finalfn,
  combinefunc = pgis_asmvt_combinefn,
  serialfunc = pgis_asmvt_serialfn,
  deserialfunc = pgis_asmvt_deserialfn,
  finalfunc_modify = read_write,
  parallel = safe
);

create aggregate st_asmvt(anyelement, text, integer, text, text) (
  sfunc = pgis_asmvt_transfn,
  stype = internal,
  finalfunc = pgis_asmvt_finalfn,
  combinefunc = pgis_asmvt_combinefn,
  serialfunc = pgis_asmvt_serialfn,
  deserialfunc = pgis_asmvt_deserialfn,
  finalfunc_modify = read_write,
  parallel = safe
);

create aggregate st_clusterintersecting(geometry) (
  sfunc = pgis_geometry_accum_transfn,
  stype = internal,
  finalfunc = pgis_geometry_clusterintersecting_finalfn,
  parallel = safe
);

create aggregate st_clusterwithin(geometry, double precision) (
  sfunc = pgis_geometry_accum_transfn,
  stype = internal,
  finalfunc = pgis_geometry_clusterwithin_finalfn,
  parallel = safe
);

create aggregate st_collect(geometry) (
  sfunc = pgis_geometry_accum_transfn,
  stype = internal,
  finalfunc = pgis_geometry_collect_finalfn,
  parallel = safe
);

create aggregate st_coverageunion(geometry) (
  sfunc = pgis_geometry_accum_transfn,
  stype = internal,
  finalfunc = pgis_geometry_coverageunion_finalfn,
  parallel = safe
);

create aggregate st_extent(geometry) (
  sfunc = st_combinebbox,
  stype = box3d,
  finalfunc = box2d,
  combinefunc = st_combinebbox,
  parallel = safe
);

create aggregate st_makeline(geometry) (
  sfunc = pgis_geometry_accum_transfn,
  stype = internal,
  finalfunc = pgis_geometry_makeline_finalfn,
  parallel = safe
);

create aggregate st_memunion(geometry) (
  sfunc = st_union,
  stype = geometry,
  combinefunc = st_union,
  parallel = safe
);

create aggregate st_polygonize(geometry) (
  sfunc = pgis_geometry_accum_transfn,
  stype = internal,
  finalfunc = pgis_geometry_polygonize_finalfn,
  parallel = safe
);

create aggregate st_union(geometry) (
  sfunc = pgis_geometry_union_parallel_transfn,
  stype = internal,
  finalfunc = pgis_geometry_union_parallel_finalfn,
  combinefunc = pgis_geometry_union_parallel_combinefn,
  serialfunc = pgis_geometry_union_parallel_serialfn,
  deserialfunc = pgis_geometry_union_parallel_deserialfn,
  parallel = safe
);

create aggregate st_union(geometry, gridsize double precision) (
  sfunc = pgis_geometry_union_parallel_transfn,
  stype = internal,
  finalfunc = pgis_geometry_union_parallel_finalfn,
  combinefunc = pgis_geometry_union_parallel_combinefn,
  serialfunc = pgis_geometry_union_parallel_serialfn,
  deserialfunc = pgis_geometry_union_parallel_deserialfn,
  parallel = safe
);

alter operator family btree_geometry_ops
  using btree
  add function 2 (geometry, geometry) geometry_sortsupport(internal);

alter operator family gist_geography_ops
  using gist
  add
    operator 3 && (geography, geography),
    operator 13 <-> (geography, geography) for order by pg_catalog.float_ops,
    function 3 (geography, geography) geography_gist_compress(internal),
    function 4 (geography, geography) geography_gist_decompress(internal),
    function 8 (geography, geography) geography_gist_distance(
      internal,
      geography,
      integer
    );

alter operator family gist_geometry_ops_2d
  using gist
  add
    operator 1 << (geometry, geometry),
    operator 2 &< (geometry, geometry),
    operator 3 && (geometry, geometry),
    operator 4 &> (geometry, geometry),
    operator 5 >> (geometry, geometry),
    operator 6 ~= (geometry, geometry),
    operator 7 ~ (geometry, geometry),
    operator 8 @ (geometry, geometry),
    operator 9 &<| (geometry, geometry),
    operator 10 <<| (geometry, geometry),
    operator 11 |>> (geometry, geometry),
    operator 12 |&> (geometry, geometry),
    operator 13 <-> (geometry, geometry) for order by pg_catalog.float_ops,
    operator 14 <#> (geometry, geometry) for order by pg_catalog.float_ops,
    function 3 (geometry, geometry) geometry_gist_compress_2d(internal),
    function 4 (geometry, geometry) geometry_gist_decompress_2d(internal),
    function 8 (geometry, geometry) geometry_gist_distance_2d(
      internal,
      geometry,
      integer
    ),
    function 11 (geometry, geometry) geometry_gist_sortsupport_2d(internal);

alter operator family gist_geometry_ops_nd
  using gist
  add
    operator 3 &&& (geometry, geometry),
    operator 6 ~~= (geometry, geometry),
    operator 7 ~~ (geometry, geometry),
    operator 8 @@ (geometry, geometry),
    operator 13 <<->> (geometry, geometry) for order by pg_catalog.float_ops,
    operator 20 |=| (geometry, geometry) for order by pg_catalog.float_ops,
    function 3 (geometry, geometry) geometry_gist_compress_nd(internal),
    function 4 (geometry, geometry) geometry_gist_decompress_nd(internal),
    function 8 (geometry, geometry) geometry_gist_distance_nd(
      internal,
      geometry,
      integer
    );

alter operator family spgist_geography_ops_nd
  using spgist
  add
    operator 3 && (geography, geography),
    function 6 (geography, geography) geography_spgist_compress_nd(internal);

alter operator family spgist_geometry_ops_2d
  using spgist
  add
    operator 1 << (geometry, geometry),
    operator 2 &< (geometry, geometry),
    operator 3 && (geometry, geometry),
    operator 4 &> (geometry, geometry),
    operator 5 >> (geometry, geometry),
    operator 6 ~= (geometry, geometry),
    operator 7 ~ (geometry, geometry),
    operator 8 @ (geometry, geometry),
    operator 9 &<| (geometry, geometry),
    operator 10 <<| (geometry, geometry),
    operator 11 |>> (geometry, geometry),
    operator 12 |&> (geometry, geometry),
    function 6 (geometry, geometry) geometry_spgist_compress_2d(internal);

alter operator family spgist_geometry_ops_3d
  using spgist
  add
    operator 3 &/& (geometry, geometry),
    operator 6 ~== (geometry, geometry),
    operator 7 @>> (geometry, geometry),
    operator 8 <<@ (geometry, geometry),
    function 6 (geometry, geometry) geometry_spgist_compress_3d(internal);

alter operator family spgist_geometry_ops_nd
  using spgist
  add
    operator 3 &&& (geometry, geometry),
    operator 6 ~~= (geometry, geometry),
    operator 7 ~~ (geometry, geometry),
    operator 8 @@ (geometry, geometry),
    function 6 (geometry, geometry) geometry_spgist_compress_nd(internal);

create cast (box2d as box3d) with function box3d(box2d) as implicit;

create cast (box2d as geometry) with function geometry(box2d) as implicit;

create cast (box3d as box) with function box(box3d) as implicit;

create cast (box3d as box2d) with function box2d(box3d) as implicit;

create cast (box3d as geometry) with function geometry(box3d) as implicit;

create cast (bytea as geography) with function geography(bytea) as implicit;

create cast (bytea as geometry) with function geometry(bytea) as implicit;

create cast (geography as bytea) with function bytea(geography) as implicit;

create cast (geography as geography)
  with function geography(geography, integer, boolean)
  as implicit;

create cast (geography as geometry) with function geometry(geography);

create cast (geometry as box) with function box(geometry) as assignment;

create cast (geometry as box2d) with function box2d(geometry) as implicit;

create cast (geometry as box3d) with function box3d(geometry) as implicit;

create cast (geometry as bytea) with function bytea(geometry) as implicit;

create cast (geometry as geography)
  with function geography(geometry)
  as implicit;

create cast (geometry as geometry)
  with function geometry(geometry, integer, boolean)
  as implicit;

create cast (geometry as json) with function "json"(geometry);

create cast (geometry as jsonb) with function jsonb(geometry);

create cast (geometry as path) with function path(geometry);

create cast (geometry as point) with function point(geometry);

create cast (geometry as polygon) with function polygon(geometry);

create cast (geometry as text) with function text(geometry) as implicit;

create cast (path as geometry) with function geometry(path);

create cast (point as geometry) with function geometry(point);

create cast (polygon as geometry) with function geometry(polygon);

create cast (text as geometry) with function geometry(text) as implicit;
