# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## v2.77.0 - 2026-12-24

### Changed

- github: shorten the PR comment (#1558)

## v2.76.0 - 2026-12-21

### Added

- linter: add dropping-foreign-key-constraint rule (#1543)

- sema: validate range, multirange, and array literals (#1555)
- sema: more literal, collate, length checks (#1552)
- sema: validate group by items (#1547)
- sema: checks for set, json, out types, aggs + fixes (#1550)
- sema: collate errors and ordinal errors (#1545)
- sema: typed scopes, positions, and checkpoints (#1546)

### Changed

- parser/syntax/sema: adjust some error messages (#1549)

### Fixed

- sema: fix many misc bugs + goto def in playground for ext (#1556)
- sema: fix some panics + some gaps in checks (#1554)
- sema: fix type mismatches, recursive union hashing, and anonymous record literals (#1553)
- sema: fix column naming edge cases (#1544)

### Internal

- workflows: make target matrix more explicit, add riscv64 support (#1548)

## v2.75.0 - 2026-12-06

### Added

- sema: check aggregate placement and column definitions (#1512)
- sema: track collation (#1514)

### Changed

- syntax: model add column clauses like create table columns (#1526)
- parser: plpgsql validation (#1537)
- parser/syntax: reject invalid SQL (#1536, #1539)

### Fixed

- ide: fix type inference, false positives, and ide bugs (#1540)
- ide: fix code actions bugs (#1513)
- parser: fixes for alter index, seq, view, copy, & more (#1538)
- parser: plpgsql fixes for declare, collate, and move/fetch (#1541)
- parser: fix another round of bugs (#1520, #1519, #1518, #1517, #1525)
- parser: support value functions and casts in more from items (#1511)
- parser: fix joins, rules, and grammar bugs (#1505)
- parser: fix column naming edge cases & grammar bugs (#1504)
- parser: fix func names, string continuations, ops (#1503)
- sema: more polymorphic, json, and composite type fixes (#1527)
- sema: fix record fields and column definitions in from items (#1510)
- sema: fix record fields, show suggestions in editors (#1509)
- sema: fix array casts, routine lookup, and overload bugs (#1508)
- sema: fix partition, constraint, and drop cascade bugs (#1507)
- sema: fix field selection, views, and if not exists bugs (#1506)
- sema: polymorphic default conflicts + hover as of the reference (#1528)
- sema: resolve system columns + more fixes (#1521, #1522)
- sema: track column dependencies for drop column (#1529)
- sema: search_path, using index lookup, cascade drops (#1530)
- sema: transaction rollback fixes, set_config, and state refactors (#1535)
- sema: schema element order, domain overloads, explain options, matview alters (#1534)
- sema: publication schemas, system column grants, drop owned, partition drops (#1533)
- sema: on commit drop, discard, set role, recursive views (#1532)
- sema: seq ownership changes, identity not null, index expr names, like including (#1531)

### Internal

- fmt: avoid Arc::clone (#1516)
- internal: dedupe various modules & simplify things (#1515)
- sema: use more enums + rename byte string to hex string (#1523)

## v2.74.0 - 2026-11-22

### Added

- parser: support pg19's wait for lsn (#1496)
- ide: goto type def for literals (#1494)
- ide: show the substituted value with generics on hover (#1493)
- ide: add qualify column code action (#1491)
- sema: check aggregates for missing args (#1487)
- sema: check string literal type constructors (#1484)
- docs: add squawk format info (#1486)

### Changed

- parser: improve perf (#1500, #1499)
- fmt: avoid indent w/ logical exprs + slice changes + consistent conds (#1495)
- docs: update --help docs in readme and site (#1490)

### Fixed

- parser: fix panics found via hegel (#1498)
- ide: fix hover for type of string literals (#1492)
- ide: fix add schema for builtins + fix parser edge cases for %type (#1489)
- ide: fix goto def on ops & implicit shell types + syntax highlighting (#1488)

### Internal

- parser: add tests to ensure we have fixtures for all statements (#1497)
- internal: cleanup typos (#1483)

## v2.73.0 - 2026-11-15

### Added

- fmt: add format command to squawk cli (#1480)
- linter: add check subcommand (#1476)
- ide: validate float, uuid & json string literals (#1481)

### Changed

- linter: update file finding to allow passing directories (#1477)
- linter: error when passing invalid top level flags with subcommand (#1479)

### Fixed

- linter: fix BOM handling for offsets + writing builtins.sql to cache (#1470)
- playground: fix semantic syntax highlighting initial load (#1475)

### Internal

- internal: upgrade to rust 1.100 (#1478)
- syntax: refactor move of sema & linter into syntax (#1474, #1473, #1471)

## v2.72.0 - 2026-11-07

### Added

- sema: checks for truncate (#1459)
- sema: validate string literals (#1467, #1466)
- sema: check for partitions, cast suggestion (#1465)
- sema: casts check, insert/update check, in checks (#1464)
- sema: fk check, alter type cast check, fix lowering treat (#1463)
- sema: improve view checks, on conflict rules, and overload error messages (#1462)
- sema: check generated columns, union & co, recursive cte types (#1461)
- sema: misc checks continue + fix empty column constraint parsing (#1460)
- sema: bool condition & constraint validation (#1453)
- sema: col & return type validation (#1452)
- sema: add more checks around `on conflict` (#1451)
- sema: improve function error messages (#1450)
- sema: operator error message improvements (#1448)
- sema: improve errors for DDL (#1447)
- sema: improve errors around functions/procedures/aggregates + fix array names (#1446)

### Changed

- fmt: improve perf + sema perf improvements (#1458)
- parser/syntax/fmt: improve perf (27.6% for fmt) (#1455)

### Fixed

- parser: prevent empty nodes from showing up (#1468)
- playground: surface sema errors & quick fixes (#1441)
- linter: fix various bugs and gaps (#1457, #1456)
- ide: fix highlighting bug (#1465)
- sema: fix lowering for builtin functions (#1449)

### Internal

- syntax: vendor rowan from rust-glancer + perf improvements (#1454)
- internal: refactor code actions into own crate (#1445)
- internal: refactor sema into own crate (#1444)
- internal: refactor diagnostics into own crate (#1442)

## v2.71.0 - 2026-10-29

### Added

- ide: goto type def (#1426)
- ide: many new semantic errors & suggestions (#1439, #1438, #1436, #1435, #1434, #1433, #1429, #1431)

### Changed

- fmt: adjust cast & json_build_object special casing (#1411)
- fmt: indent ops & funcs in create op class (#1421)

- linter: update error messages to follow rustc style guide (#1437)

### Fixed

- cli: report invalid include glob patterns (#1415). Thanks @shoaibulhaque!

### Internal

- parser: improve perf by 22.9% (#1414)
- lexer: improve throughput by 23% (#1430)
- fmt: improve perf by 78.8% (#1416)

- syntax: upgrade rowan to latest, improve fmt perf by 4.4% (#1419)
- fmt: upgrade tiny_pretty to 0.4.5, improve fmt perf by 9.8% (#1418)

- ide: new semantic index (#1423, #1425)

  | op                                     | before   | after  |
  | -------------------------------------- | -------- | ------ |
  | find refs (pg_catalog in builtins.sql) | 27,000ms | 40ms   |
  | semantic highlight (builtins.sql)      | 36,200ms | 57ms   |
  | goto def on `now()`                    | 23ms     | 0.02ms |
  | goto def on `int`                      | 23ms     | 0.02ms |

## v2.70.0 - 2026-10-15

### Changed

- fmt: group joins, fix long expressions, json_build_object special case (#1405)

### Fixed

- linter: fix table transaction tracking post-commit (#1409)
- linter: fix adding-pk-constraint and constraint-missing-not-valid (#1408)
- fmt: fix unnecessary quoting (#1404)
- ide: update sync builtins to not include schema (#1406)

## v2.69.0 - 2026-10-14

### Added

- parser: psql command parsing (#1389)

### Changed

- fmt: overlay on one line (#1397)
- fmt: adjust formatting of unnamed create index (#1401)
- syntax: perf improvements for syntax validation (#1399)

### Fixed

- parser: fix partition item collate bug (#1398)
- parser: fix custom ops to be left associative (#1400)

### Internal

- syntax: upstream some helpers from new sema (#1402)
- ide: sync pg_toast in builtins.sql (#1397)
- ide: sync op family/class & access method to builtins.sql (#1396)
- ide: sync create type fields to builtins.sql (#1395)
- ide: sync casts to builtins.sql (#1394)
- ide: sync tablespaces to builtins.sql (#1392)
- ide: sync collations to builtins.sql (#1391)
- internal: upgrade to rust 1.99 (#1393)
- clippy: enable more lints (#1390)

## v2.68.0 - 2026-10-07

### Added

- linter: add default rollback compatibility rules (#1383). Thanks @t-monaghan!
  - ban-drop-schema, ban-drop-sequence, ban-drop-domain, ban-drop-constraint, ban-drop-generated-expression, ban-drop-extension, ban-alter-identity, renaming-object, ban-set-schema.

- linter: add opt-in rollback compatibility rules (#1384). Thanks @t-monaghan!
  - ban-alter-generated-expression, ban-drop-index, ban-set-default, ban-disable-trigger, ban-replica-identity, ban-drop-policy, ban-revoke, ban-replace-view-function, ban-create-policy, ban-alter-policy-condition, ban-alter-policy-roles, ban-alter-row-level-security, ban-alter-function-options, ban-alter-view-options, ban-alter-role-options, ban-alter-database-options, ban-alter-system-options, ban-alter-extension, ban-new-write-restriction, ban-add-column, ban-add-enum-value, ban-add-composite-attribute, ban-detach-inheritance, ban-alter-sequence-values

### Fixed

- nix: fix flake (#1386). Thanks @t-monaghan!

### Internal

- linter: cleanup some allocations (#1385)

## v2.67.0 - 2026-10-04

### Added

- linter: adds linting for migration operations that break backwards compatibility (#1375). Thanks @t-monaghan!
  - ban-drop-view, ban-drop-function, ban-drop-type, ban-drop-default rules
  - opt-in ban-drop-trigger rule

- ide: goto def for embedded sql strings (#1358)
- ide: goto def for begin atomic function defs (#1356)
- ide: semantic syntax highlighting for embedded strings (#1359)
- ide: goto def & hover for ordinals (#1372)

- fmt: format comments block & line comments (#1374)
- fmt: add validation for comments + whitespace (#1377)
- fmt: add validation for dupe spaces (#1376)

### Changed

- fmt: adjust insert, alter/drop operator, cte queries, values (#1368, #1364, #1363)

### Fixed

- parser: fix set role (#1365)
- parser: fix non-unicode ident parsing + cte error recovery (#1366)
- parser: improve plpgsql error recovery (#1361)

- npm: publish musl packages and fix exit code on spawn failure (#1371). Thanks @TiagoGranelli!
- github: fix escape codes in github comments (#1367). Thanks @chdsbd!

- ide: fix goto def visibility issues (#1357)
- ide: fix goto def bug with `*` expansion (#1373)

## v2.66.0 - 2026-09-23

### Added

- parser: validation for sql embedded in strings (#1350)
- parser: validation for uescape (#1349)
- parser: plpgsql support (#1348, #1347, #1346, #1345)

- playground: semantic syntax highlighting for formatted output (#1344)

### Changed

- fmt: improve alter table, fk, do, case when else, @ op (#1354)
- fmt: support nicer single expression clauses (#1343)

## v2.65.0 - 2026-09-09

### Added

- parser: validation for builtin keyword usages & more (#1338)
- parser: validation for json_array/json_object, fmt quoting fixes (#1337)
- parser: validation for empty lists & related (#1336)
- parser: validation for extra commas/func args/only/graph table (#1335)

### Changed

- parser: refactor named arg to not be a general expr (#1332)

### Fixed

- fmt: fix identing for select clauses (#1339)
- fmt: fix quoted func names (#1334)
- fmt: fix more cases where we drop comments (#1333)
- fmt: adjust values rows & fix keyword quoting (#1330)

## v2.64.0 - 2026-08-31

### Added

- linter: prefer-robust-stmts aware of alembic version update transactions (#1311). Thanks @DylanGriffith!

- fmt: support for all statements (#1321, #1319, #1317, #1312, #1310, #1309, #1307, #1306, #1305, #1303, #1302, #1300, #1299)

- ide: add formatting support (#1315)
- ide: code action isnull -> is null, notnull -> is not null (#1296)
- ide: code actions for func params (#1322)
- ide: code action to convert `default` to `=` in function syntax (#1316)
- ide: code actions for :=/=> & value/: rewrites (#1313)

- parser: validation for variadic, function defaults, params (#1325, #1324, #1323)
- parser: validate string literal type cast (#1320)

- playground: add code formatting output (#1326)

### Changed

- parser: split bit & time type ast nodes (#1297)
- parser: add nodes for interval & array bounds (#1301)
- parser: improve parsing of operators in using and exclude (#1304)
- parser: refactor percent type out of ast::Type (#1318)
- parser: refactor char type into character and varchar nodes (#1295)

### Fixed

- syntax: fix unquoting & add more funcs (#1298)

## v2.63.0 - 2026-08-19

### Added

- syntax: add validation for empty tuple & overlaps (#1292)
- syntax: add validation for in/not in (#1287)

- ide: goto def for prepared transactions (#1291)
- ide: goto def for savepoints (#1290)
- ide: goto def for builtins like extract/substring/position (#1289)

- ide: code actions for builtins -> pg functions (#1288)
- ide: code actions unnest <-> rows from (#1284)

- parser: split AliasColumnList into ColumnList & ColumnDefList (#1282)
- parser: add more enums to ast (#1281, #1280, #1277, #1276)

### Changed

- linter: update ban-duplicate-column-assignment to check more queries (#1274)

### Fixed

- playground: fix code actions (#1286)
- parser: fix select parsing & add more node detail (#1279)

## v2.62.0 - 2026-08-06

### Added

- linter: add ban-duplicate-column-assignments rule (#1263, #1262)
- ide: add code action to switch between comment types (#1271)
- ide: add code action `Rewrite integer as` (#1266)
- ide: fold where clauses (#1265)

### Changed

- parser: refactor names/name refs into specific nodes (#1272, #1260, #1259, #1258, #1257, #1256, #1254, #1253)

### Fixed

- linter: support all line endings (#1270, #1269, #1268, #1267)
- ide: fix goto def for composite type subfield (#1255)

## v2.61.0 - 2026-07-24

### Changed

- ide: refactor to use AnyName node (#1250)
- parser: refactor ast::RelationFromItem to use ast::RelationNameRef (#1251)
- parser: add more nodes for ast on top of cst -> more enums (#1248)
- parser: refactor Name/NameRef to more specific nodes (#1246, #1247)

  This also fixes schema qualified sequence names:

  ```sql
  CREATE TABLE foo (
      id int GENERATED ALWAYS AS IDENTITY (SEQUENCE NAME public.myseq START 1)
  );
  ```

## v2.60.0 - 2026-07-18

### Added

- linter: split require-timeout-settings rule (#1233, #1217). Thanks @zvdy!

  Now there's `require-lock-timeout` and `require-statement-timeout`

- linter: require-timeout-settings explain lock impact in the warning (#1216, #1219). Thanks @edeetee!

  Now instead of saying:

  ```
  Missing `set lock_timeout` before potentially slow operations
  ```

  We say:

  ```
  Missing `set lock_timeout` before potentially slow ACCESS EXCLUSIVE lock operations
  ```

- parser: add pg19 support for json_table plan & index include columns (#1243)

### Changed

- parser: add type specific rename nodes for alter statements (#1244)
- parser: add more specific name nodes (#1242)
- parser: split Path into Path & PathRef (#1241)
- parser: ast nodes for ColumnRef, FromItem union & more (#1232)

### Fixed

- server: goto def for text search, op class (#1239)
- server: goto def on collate, type attrs, search path, fn column name (#1238)
- server: fix goto def with select into, savepoints, paren join exprs (#1237)
- server: fix goto def with paren join expr (#1236)
- server: goto def for fn params, fn defaults, pub/sub, & more (#1234)
- server: add goto def support for constraints + parser improvements (#1229)
- server: fix various goto def gaps (#1227)
- server: add goto def support for operators & more (#1240)
- parser: fix explain/create rule/exists with extra parens (#1225)
- parser: fix parsing insert/create view/declare with parens (#1224)
- server: fix more goto def edge cases (#1223)
- parser: error for invalid legacy copy stmts (#1221)
- parser: fix option parsing edge cases (#1218)

## v2.59.0 - 2026-06-27

### Added

- parser: support pg19 null treatment in aggregates (#1210)

### Fixed

- parser: codegen `COL_NAME_KEYWORD_FIRST` and `TYPE_FUNC_NAME_KEYWORDS` (#1209)
- parser: fix `graph_table` not parsing as a column name (#1208)
- parser: remove dead code & fix panics (#1207, #1206, #1204)
- parser: fix invalid field accesses causing panics (#1205)
- parser/lexer: give national strings own type, support `$$` quoted string err recovery (#1213, #1211, #1212)
- lexer: fix lexing `123$abc` & string continuation validation (#1214)

## v2.58.0 - 2026-06-13

### Added

- parser: surface `variadic` token in `Arg` AST node (#1201)

### Fixed

- parser: fix gaps with cte search/cycle, grant, vacuum, at local, & more (#1198, #1199, #1200)
- parser: fix collate parsing in create table + more (#1197)

## v2.57.0 - 2026-06-06

### Added

- fmt: support comments in group by (#1194)

### Fixed

- linter: fix github actions output clobbering json/gcc (#1192)
- linter: fix require table schema false positive on temp tables (#1191)

  Previously this would error:

  ```sql
  create temp table t (id bigint);
  ```

- parser: fix various ast gaps (#1190)
- parser: fix index option parsing (#1188)

  Previously this wouldn't parse:

  ```sql
  create index index_name on public.table_name using gin (column_name public.gin__int_ops);
  ```

- parser: add ast nodes & fix alter restart (#1193)

## v2.56.0 - 2026-06-02

### Fixed

- ci: fix precommit install by declaring optional dependencies (#1180)

- ide: fix `select *` w/ `create view` & more (#1184)

  The following now works correctly:

  ```sql
  create table t(a int);
  --             ^ dest
  create view v as table t;
  select a$0 from v;
  --     ^ src
  ```

- ide: treat `select into` like `create table as` (#1183)

  ```sql
  create table t(a bigint);
  --             ^ dest
  select * into u from t;
  select a from u;
  --     ^ src
  ```

- ide: fix column resolution with cte & shadowing (#1182)

  ```sql
  with outer_cte as (select 1 c)
  --                          ^ dest
  select * from (
    with inner_cte as (select 2 d)
    select c from outer_cte
  --       ^ src
  ) s;
  ```

- ide: fix aliases not hiding original name (#1181)

  ```sql
  create table t(a int);
  update t as u set a = t.a;
  --                    ^ error
  ```

- ide: fix cte & alias resolution (#1179)

  ```sql
    with
      a as (select * from b),
  --                      ^ src doesn't resolve
      b as (select 1 x)
    select * from a;
  ```

- ide: don't resolve trailing FromItems in a lateral subquery (#1177)

  ```sql
  with
    d as (select 1 id, 2 amount),
    c as (select 2 id)
  select r.amount
  from
    d,
    lateral (
      select d.amount
      from d
      where d.id = c.id
      --           ^ src doesn't resolve
      limit 1
    ) r,
    c;
  ```

## v2.55.0 - 2026-05-27

### Added

- parser: validation for `default` usages (#1175)

  ```sql
  -- ok
  insert into t values (default);
  ```

  ```sql
  -- err
  select default;
  ```

- linter: setup hyperlinks for rule names in terminal (#1174)

  If your terminal supports it, then clicking on the rule name will navigate
  you to the docs.

### Fixed

- fmt: upgrade tiny_pretty to latest (#1173)

  We no longer wrap statements unless necessary.

- parser: fix parsing period column (#1172)

  previously we'd error on:

  ```sql
  create table t (
    symbol text,
    period text,
    year int,
    quarter int,
    primary key (symbol, period, year, quarter)
  );
  ```

## v2.54.0 - 2026-05-24

### Added

- lexer: add parsing and erroring for num trailing suffix (#1159)

  ```
  error[syntax-error]: trailing junk after numeric literal
    ╭▸ stdin:1:11
    │
  1 │ SELECT 0x0y;
    ╰╴          ━
  ```

- parser: warn about empty / invalid params & empty quoted idents (#1164)

  ```
  error[syntax-error]: empty delimited identifier
    ╭▸ stdin:1:8
    │
  1 │ select "", $, $2147483648
    ╰╴       ━━
  error[syntax-error]: missing parameter number
    ╭▸ stdin:1:12
    │
  1 │ select "", $, $2147483648
    ╰╴           ━
  error[syntax-error]: parameter number too large
    ╭▸ stdin:1:15
    │
  1 │ select "", $, $2147483648
    ╰╴              ━━━━━━━━━━━
  ```

- parser: warn about invalid octal/hex/binary digits (#1163)

  ```
  error[syntax-error]: invalid digit for a base 2 literal
    ╭▸ stdin:1:12
    │
  1 │ select 0b104, 0o7719, 0xg
    ╰╴           ━
  error[syntax-error]: invalid digit for a base 8 literal
    ╭▸ stdin:1:20
    │
  1 │ select 0b104, 0o7719, 0xg
    ╰╴                   ━
  error[syntax-error]: trailing junk after numeric literal
    ╭▸ stdin:1:25
    │
  1 │ select 0b104, 0o7719, 0xg
    ╰╴                        ━
  ```

- parser: improve error reporting for malformed literals (#1162)

  ```
  error[syntax-error]: trailing junk after positional parameter
    ╭▸ stdin:1:10
    │
  1 │ SELECT $1a;
    ╰╴         ━
  ```

  instead of

  ```
  error[syntax-error]: trailing junk after positional parameter
    ╭▸ stdin:1:10
    │
  1 │ SELECT $1a;
    ╰╴       ━━━
  ```

- parser: improve lexing numbers (#1161)

  ```sql
  select .4;
  ```

  now produces:

  ```
  NUMERIC_NUMBER@7..9 ".4"
  ```

  instead of:

  ```
  INT_NUMBER@7..9 ".4"
  ```

- ide: goto def for `t.c%type` (#1161)

  ```sql
  create table t(a int, b text);
  --           ^ dest
  create function f(x t.a%type) returns s.t.b%type
  --                  ^ source
    as $$ select 'hello'::text $$ language sql;
  ```

- ide: find refs for types like `bit` (#1153)

  ```sql
  create type pg_catalog.bit;
  --                     ^^^ source

  create function pg_catalog.bit(bigint, integer) returns bit
  --                                                      ^^^ ref
    language internal;
  ```

- ide: add hover for string literals (#1155)

  Now we decode the escape sequences for string literals on hover and show the
  value up to the first new line.

- ide: improve numeric literal type inference (#1156)

  ```sql
  select 2147483647; -- type: integer
  select 2147483648; -- type: bigint
  select 100000000000000000000000; -- type: numeric
  ```

- fmt: literals & binary operators (#1169)

  Format binary operators and literals.

  ```sql
  -- before
  select TRUE  and  FALSE;
  select X'AF';

  -- after
  select true and false;
  select
    x'AF';
  ```

- fmt: unquote column aliases when possible (#1168)

  ```sql
  -- before
  select 1 as "foo";

  -- after
  select 1 as foo;
  ```

### Changed

- harden github action workflows (#1165). Thanks @chdsbd!

### Fixed

- lexer: fix unicode escape string issue (#1158)
- vscode: update TextMate grammar to support other numeric literal kinds (#1157)

## v2.53.0 - 2026-05-17

### Added

- parser: validate string continuations (#1137)
- parser: improve create rule ast (#1147)

### Changed

- parser: update ast nodes to include their trailing semicolons (#1145, #1148)

### Fixed

- install: fix windows npx install bug (#1140)

## v2.52.1 - 2026-05-12

### Changed

Attempt to fix npm install method

## v2.52.0 - 2026-05-12

### Added

- parser: validation for bit, byte, and escape string types (#1132)

  ```sql
  select b'01' '10';
  select x'0F' '10';
  select e'foo' 'bar';
  ```

  now gives:

  ```sql
  error[syntax-error]: Expected new line or comma between string literals
    ╭▸ stdin:1:13
    │
  1 │ select b'01' '10';
    ╰╴            ━
  error[syntax-error]: Expected new line or comma between string literals
    ╭▸ stdin:2:13
    │
  2 │ select x'0F' '10';
    ╰╴            ━
  error[syntax-error]: Expected new line or comma between string literals
    ╭▸ stdin:3:14
    │
  3 │ select e'foo' 'bar';
    ╰╴             ━
  ```

- parser: validation for escape sequences (#1125, #1123, #1122, #1128, #1129)

  ```sql
  select U&'wrong: !061' UESCAPE '!';
  select U&"wrong: \06" UESCAPE '\';
  ```

  now gives:

  ```sql
  error[syntax-error]: Unicode escape requires 4 hex digits: !XXXX
    ╭▸ stdin:1:20
    │
  1 │   select U&'wrong: !061' UESCAPE '!';
    ╰╴                   ━━━━
  error[syntax-error]: Unicode escape requires 4 hex digits: \XXXX
    ╭▸ stdin:2:20
    │
  2 │   select U&"wrong: \06" UESCAPE '\';
    ╰╴                   ━━━
  ```

### Changed

- ci: update npm based install method (#1133)

  Instead of fetching the binary via an install script we use an optional
  peer dependency, mirroring ESBuild and Sentry.

### Fixed

- cli: fix missing binary exit code (#1130)

  Before if the install script didn't run the NPM JS shim would exit without
  erroring. Thanks @nwalters512!

- parser: parsing unicode escape idents in cast position (#1127)

  ```sql
  select 2::U&"!0069!006E!0074!0038" UESCAPE '!' from t;
  ```

  now parses without error

## v2.51.0 - 2026-05-06

### Added

- linter: add file-level override to disable `assume_in_transaction` (#996). Thanks @reteps!

  When using `assume-in-transaction`, you can disable it on a per file basis using a comment:

  ```sql
  -- squawk-disable-assume-in-transaction
  ```

- syntax: add validation for `select into` (#1116)

  Warn about invalid usages, such as:
  - `select 4 a union select 5 a into t;`
  - `with t as (select 1 a into t) select * from t;`
  - `select * from t where a in (select 1 a into t);`

  and more!

- parser: add empty statement to ast (#1111)

  ```sql
  ;
  ;
  ;
  ```

  now gives:

  ```
  SOURCE_FILE@0..5
    EMPTY_STMT@0..1
      SEMICOLON@0..1 ";"
    WHITESPACE@1..2 "\n"
    EMPTY_STMT@2..3
      SEMICOLON@2..3 ";"
    WHITESPACE@3..4 "\n"
    EMPTY_STMT@4..5
      SEMICOLON@4..5 ";"
  ```

- ide: code actions create table as <-> select into + parser fix (#1113)

  Create table and select into are roughly interchangeable, so this code action
  supports switching between.

- ide: show comments for types and columns (#1110)
- ide: hover infer more types for columns (#1109, #1108)

### Changed

- parser: cleanup insert & create rule ast grammar to be more strict (#1112)

### Fixed

- vscode: fix text mate grammar for multiple stmts on a line (#1115)
- ide: fix infer column name w/ column aliases and goto def (#1118)
- ide: fix output column alias resolution in group by / order by (#1117)
- ide: fix inherit/like resolution + cte fixes (#1107)

## v2.50.0 - 2026-05-01

### Added

- linter: new rule: prefer-repack (#1105)

  `repack` isn't out yet, coming in PG19, but when it's out:

  ```sql
  -- instead of
  cluster foo;
  -- or
  vacuum full foo;
  -- use
  repack (concurrently) foo;
  ```

- linter: new rule: require-concurrent-reindex (#1104)

  ```sql
  -- instead of
  reindex table foo;
  -- use
  reindex table concurrently foo;
  ```

- linter: new rule: require-concurrent-partition-detach (#1103)

  ```sql
  -- instead of
  alter table t detach partition p;
  -- use
  alter table t detach partition p concurrently;
  ```

- linter: new rule: identifier-too-long (#1102)

  Postgres truncates identifiers that are too long, we now warn about this.

  ```sql
  create table table_very_long_very_long_very_long_very_long_very_long_very_long (c bigint);
  ```

  ```
  warning[identifier-too-long]: `table_very_long_very_long_very_long_very_long_very_long_very_long` is too long and will be truncated to 63 bytes.
    ╭▸ stdin:1:14
    │
  1 │ create table table_very_long_very_long_very_long_very_long_very_long_very_long (c bigint);
    │              ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ╭╴
  1 - create table table_very_long_very_long_very_long_very_long_very_long_very_long (c bigint);
  1 + create table table_very_long_very_long_very_long_very_long_very_long_very_lo (c bigint);
    ╰╴
  ```

  Thanks @subnix for coming up with this idea!

- linter: parallel file checking (#1099)

  We now check files in parallel using rayon, which gives a nice speed up of
  22-55%.

## Fixed

- lexer/ide: fix lexing of non-ascii + fix case folding in goto def (#1101)

  Previously we case folded all of the characters in our unquoted identifiers
  including unicode. This differed from Postgres behavior which only folded ascii.

  Now we correctly error instead of resolving in the following:

  ```sql
  with t as (select 1 Äpfel)
  select äpfel from t;
  --     ^ goto def no longer resolves
  ```

  Additionally fixed a bug in the lexer where we weren't lexing unicode identifiers.

  For example, the following now lexes:

  ```sql
  with t as (select 1 🦀)
  select 🦀 from t;
  ```

## v2.49.0 - 2026-04-27

### Added

- ide: goto def for select into (#1086)

  ```sql
  select 1 a into t;
  --       ^ 2. dest
  select a from t;
  --     ^ 1. goto def src
  ```

  and

  ```sql
  select 1 a into t;
  --              ^ 2. dest
  select a from t;
  --            ^ 1. goto def src
  ```

- ide: goto def with view & qualified column (#1081)

  ```sql
  create view v as select 1 id, 2 b;
  --          ^ 2. dest
  select v.id from v;
  --     ^ 1. goto def src
  ```

- ide: goto def from graph_table to create property graph (#1077)

  ```sql
  create property graph myshop vertex tables (t key (a) no properties);
  --                    ^ 2. dest
  select 1 from graph_table (myshop
  --                         ^ 1. goto def src
    match (n is t)
    columns (1 as x));
  ```

- fmt: more work towards full select and create table support (#1079)

  ```sql
  -- before
  create table t(a int,b text);

  -- after
  create table t(
    a int,
    b text
  );
  ```

  ```sql
  -- before
  select array[[1,2],[3,4]];

  -- after
  select array[[1, 2], [3, 4]];
  ```

### Fixed

- ide: fix shadowing cte column w/ `*` hover + func call syntax for cte & views (#1094)

  ```sql
  -- shadowing
  create table t(a int, b int);
  with
    t as (
      select 1
    ),
    -- yy overrides y since there's only 1 column in the *
    u(x, yy) as (
      select *, 2 y, 3 z from t
    )
  select y from u;
  --     ^ 1. goto def src - doesn't resolve because of override above
  ```

  ```sql
  -- function call syntax for cte column
  with cte as (select 1 as a)
  --                       ^ 2. dest
  select a(cte) from cte;
  --     ^ 1. goto def src
  ```

  ```sql
  -- function call syntax for view column
  create view v as select 1 as a;
  --                           ^ 2. dest
  select a(v) from v;
  --     ^ 1. goto def src
  ```

### Internal

- ide/server/wasm: use salsa for binder caching (#1078)
- ide: cleanup goto def & find ref tests to prep for extension support (#1080)
- ide: split resolve into resolve/collect/ast_nav & dedupe code (#1085)
- ide: consolidate name helpers (#1090)
- ide: update return types in resolve_name_ref to use Location (#1089)
- ide: simplify hovering for names (#1088)
- ide: refactor hover & find refs to use goto_def (#1087)
- ide: refactor resolve and fix a couple edge cases (#1094)
- ide: refactor resolve to use name related functions (#1092)
- ide: refactor code actions into their own modules (#1091)

## v2.48.0 - 2026-04-18

### Added

- linter: add require-table-schema rule (#1046, #1064, #1073). Thanks @Flaiers!

  Note: this rule is disabled by default and must be enabled via the new
  `--include` flag.

  ```sql
  -- error
  create table posts(id bigint);

  -- okay
  create table public.posts(id bigint);
  ```

- parser: improve error recovery for misplaced join clauses (#1065)

  The following now gives a concise error message:

  ```sql
  -- join after the where
  select * from t
  where x > 1
  join k on true;
  ```

- parser: support more statement kinds in create schema parsing (#1061)

- ide: semantic syntax highlighting improvements (#1059, #1060, #1068)

  We now highlight all the tokens in types. We were missing some like `setof`.

  Additionally, we highlight names by their underlying kind i.e., table, function, column.
  This is powered by goto def.

  You can't tell from GitHub's highlighting, but if you use the language
  server, we now highlight the `b` in `t.b` as a function:

  ```sql
  create table t(a int);
  create function b(t) returns int as 'select 1' language sql;
  select b(t), t.b from t;
  ```

- ide: show function comment on hover (#1070)
- ide: code action to rewrite between != and <> (#1066)
- ide: goto def for create property graph (#1074)

### Fixed

- parser: fix param parsing (#1068)

  Before, `double precision` was parsed as a param named `double` with type `precision`.
  Now it's parsed correctly as an unnamed param of type `double precision`.

  ```sql
  create function f(double precision) returns int8
    as 'select $1'
    language sql;
  ```

## v2.47.0 - 2026-04-13

### Added

- ide: semantic syntax highlighting (#1057, #1058, #1052)
- ide: semantic syntax highlighting (#1048)
- playground: update syntax highlighting language with codegen'd keywords (#1055, #1054)
- vscode: update syntax highlighting to support more operators (#1047)

- ide: goto def for user, current_user, session_user, & current_schema (#1056)

## v2.46.0 - 2026-04-05

### Added

- ide: goto def support for dec & float(n) types (#1042)
- vscode: vendor and improve postgres syntax highlighting grammar (#1043, #1041, #1039)
- parser: sync pg regressions suite & support the new ForPortionOf clause (#1038)

### Fixed

- ide: fix column naming for dec & float(n) (#1040)

## v2.45.0 - 2026-04-01

### Added

- server: add multi threading (#1032, #1031, #1030, #1029, #1028, #1026, #1024, #1018)
- parser: improve error recovery for expr_as_name_list (#1017)
- parser: sql/pgq cleanup & more sql/pgq test cases (#1016)
- parser: improve persistence parsing (#1013)

### Internal

- internal: bump rust to 1.94 (#1015)

## v2.44.0 - 2026-03-19

### Added

- linter: add require-enum-value-ordering rule (#992). Thanks @cabello!
- linter: add cross-file validation for `NOT NULL` constraint pattern (#957). Thanks @reteps!
- parser: support postgres 18 graph language (#1010)
- parser: support new except table clause (#986)
- parser: alter type ast improvements (#993)
- playground: add code folding support (#1000)
- ide: folding range support (#999)
- ide: goto def window defs & over clauses (#994)
- ide: goto def subquery compound selects (#988)

### Changed

- server: pull based diagnostics (#1006)

### Fixed

- server: handle errors from handlers by converting to a lsp err response (#1005)
- parser: we weren't handling compound selects with extra parens (#989)

### Internal

- internal: replace lazy_static with std::sync::OnceLock (#1009)
- internal: HashMap -> FxHashMap, FxHashSet (#1007)
- server: refactor notification handling to embrace types (#1004)
- server: refactor request handling to embrace types (#1003)
- server: refactor lib.rs into separate files (#1002)
- ide: add thread module from rust-analyzer (#1001)
- parser: sync plpgsql test suite from postgres (#991)
- ide/playground: salsa most of the server functions (#981)
- ide: update sql stub codegen to include some extensions (#984)

## v2.43.0 - 2026-02-28

### Added

- ide: quick action for `timestamp with out timezone` to `timestamptz` (#976)
- ide: goto def for create aggregate params (#972)
- ide: hover/goto def for subquery w/ alias (#970)
- ide: lateral joins, subqueries with table, hover aliases (#969)
- ide: support table alias with column list (#968)

### Fixed

- linter: fix ignore comment not working with trailing content (#975)
- ide: fix column name infer & related goto def (#977)
- syntax: update ast with missing `detach partition` fields (#978)
- ide: fix builtin aggregates being defined as functions (#971)
- ci: fix arm musl build (#966)

### Internal

- ide: refactor hover to use goto def (#967)

## v2.42.0 - 2026-02-25

### Added

- ci: build for alpine arm (#960)
- ide: code action - rewrite between as binary expression (#953)
- ide: goto def & hover for now() + current_timestamp (#950)
- ide: goto def for column names in table function returns (#949)
- ide: goto def with function in from item & cross join (#961)

### Changed

- linter: undo foreign key constraint check in create table (#962)

  This was an incorrect change to add and isn't necessary since the new table
  doesn't have any rows.

### Fixed

- ide: fix col names for collation for, at time zone, overlaps (#951)

## v2.41.0 - 2026-02-20

### Added

- linter: warn about foreign key constraints in create table defs (#945)
- parser: support on conflict do select & sync regression suite (#935)
- parser: improve create function table return type parsing (#944)
- ide: find ref support for builtins (#942)
- ide: support inherits/like tables in inlay hints (#936)
- ide: add quick fixes for leading `from` (#933)
- ide: goto def for builtins (#932)

### Changed

- linter: don't report lint errors when syntax error found (#943)

### Fixed

- linter: fix adding-not-nullable-field for pg >= 12 with validated CHECK (#910). Thanks @reteps!

## v2.40.1 - 2026-02-12

### Added

- parser: parse leading from clauses but warn they're not supported (#927)

  ```sql
  from t select c;
  ```

  now gives:

  ```
     error[syntax-error]: Leading from clauses are not supported in Postgres
    ╭▸ stdin:1:1
    │
  1 │ from t select c;
    ╰╴━━━━━━
  ```

  We also check for solo from clauses:

  ```sql
  from t;
  ```

  gives:

  ```
    error[syntax-error]: Missing select clause
    ╭▸ stdin:1:1
    │
  1 │ from t
    ╰╴━
  ```

- parser: fix parsing any/all/some in exprs (#926)

  ```sql
  select * from t order by all
  ```

  now properly errors:

  ```sql
     error[syntax-error]: expected expression in atom_expr
    ╭▸ stdin:1:26
    │
  1 │ select * from t order by all
    ╰╴                         ━
  ```

  Before it parsed `all` as a name reference.

- ide: goto def func call in on conflict (#925)

### Fixed

- github: fix commenting via rust_crypto features in jsonwebtoken (#929). Thanks @lokiwins!

## v2.40.0 - 2026-02-06

### Added

- parser: improve error recovery in `where`, `having`, & `join` `on` (#911, #912)
- ide: goto def on conflict clause (#907)
- ide: goto def func calls inside constraints/columns/indexes/partitions (#906)

### Fixed

- ide: goto def with recursive CTEs (#909)

## v2.39.0 - 2026-01-31

### Added

- vscode: add report issue command using the builtin issue reporter (#897)
- ide: goto def on `comment on` stmts (#894)
- ide: goto def with create table as (#893)
- ide: document symbols for create policy (#892)
- ide: goto def with policy stmts (#886, #887, #888)

### Changed

- linter: undo ignoring single stmts in prefer-robust-stmts (#902)

### Fixed

- ide: fix goto def for func call inside func (#901)
- docs(readme): bump version of squawk in pre-commit demo v0.10.0 to v2.38.0 (#889). Thanks @dzhalaevd!

## v2.38.0 - 2026-01-24

### Added

- parser: add more nodes for create policy/alter policy ast (#884)
- parser: cte error handling improvements (#881)
- ide: completions for more clauses in select (#883)
- ide: complete \* in select clauses (#880)
- ide: improve select completions with completion marker (#879)
- ide: hover support for subquery columns (#878)
- ide: include types in completions (#877)
- ide: goto def with function param in create op (#876)
- ide: goto def support for domains (#872)
- ide: goto def on multiranges & timestamp timezones (#870)
- ide: function signature in completion (#869)

### Changed

- ide: update cast rewrites to support `select type 'foo'` (#868)

### Fixed

- ide: fix column name for real type (#874)
- ide: fix goto def with cte & table of same name (#873)
- parser: fix unicode escape strings being parsed as byte strings (#871)
- ide: fix type alias goto def, bigint -> int8, smallint -> int2, etc. (#867)
- parser: fix parsing cast operator with array type (#866)

## v2.37.0 - 2026-01-18

### Added

- ide: cast function <-> cast operator code actions (#834)
- ide: values <-> select code actions (#846, #847)
- ide: insert schema code action (#855, #856)
- code completion
  - ide: delete from completion improvements (#861)
  - ide: completion for truncate, table, select (#857)
  - ide: code completion in playground & prettier upgrade (#859)
  - ide: code completion for schemas (#858)
- many goto def & hover improvements
  - ide: goto def for create/alter/drop role (#854)
  - ide: create/alter/drop event trigger (#852)
  - ide: listen/notify/unlisten (#851)
  - ide: goto def with create/drop trigger (#850)
  - ide: goto def/hover/document symbol support for prepare stmt (#849)
  - ide: add support for declare/fetch/move/close cursor (#848)
  - ide: better goto def support for returning clause in insert/update/delete (#828)
  - ide: improved goto def & hover for merge stmts (#830)
  - ide: goto def/hover for like and inherits clauses (#832)
  - ide: goto def nested table/values (#844)
  - ide: goto def with column list alias (#843)
  - ide: goto def on function using table as type (#842)
  - ide: goto def on named params & special functions (#841)
  - ide: goto def on extensions (#840)
- ide: inlay hints for select in insert stmt (#845)
- parser: improve error handling for unfinished select stmt (#838)
- playground: expand selection support (#829)

### Changed

- parser: update role grammar to use refs like names (#853)

### Fixed

- ide: fix default search path to include pg_catalog (#864)

## v2.36.0 - 2026-01-06

### Added

- ide: goto def support for merge (#826),(#825)
- ide: goto def truncate, lock, vacuum, alter table column, refresh (#823)
- ide: document symbol support for create view (#807)
- ide: goto def create/alter/drop server (#821)
- ide: goto def foreign tables (#820)
- ide: use previous token in more cases of punctuation (#819)
- ide: support hover with `*` in queries (#818)
- ide: goto def support for references column constraints & `select t.* from t;` (#817)
- ide: support find references for join using clause (#816)
- ide: goto def using clause in join (#815)
- ide: goto def for tablespace (#814)
- ide: better goto def with create table (#813)
- ide: mat view goto def/hover, agg/procedure/mat view doc symbols (#812)
- ide: better goto def support for types (#811)
- ide: composite field goto def & hover (#810)
- ide: document symbol support for CTEs (#806)
- ide: hover for views (#804)
- ide: goto def with create view (#802)
- vscode: restart server command (#808)

### Fixed

- ide: fix column name for special cased functions (#824)
- playground: fix dupe hover results in editor (#805)

## v2.35.0 - 2026-01-02

### Added

- ide: add goto def & hover support for types in casts (#799)
- ide: add initial goto def support for types (#798)
- ide: support ctes with update (#797)
- ide: hover with update (#796)
- ide: goto def with update (#795)
- ide: goto def with insert/delete & CTE (#794)
- ide: goto def for joins (#793)
- ide: goto def & hover with procedures (#792)
- ide: table alias goto def support (#791)
- ide: hover for create aggregate (#789)
- ide: goto def for aggregates (#788)
- ide: cte improvements, subqueries, values, union select (#787)
- ide: code action to remove redundant alias (#785)
- ide: add hover to cte table & columns (#784)
- ide: support more CTEs in goto def (#783)
- ide: goto def with cte & select (#782)
- ide: code action for making inferred column alias explicit (#781)
- playground: inlay hints, doc symbols, hover, goto def/refs, actions (#779)
- ide: add columns to document symbols (#778)
- ide: add document symbols (#777)
- ide: support hover & goto def for function call style columns in where (#776)
- ide: support func call syntax in select (#775)
- ide: support goto def on schema (#774)
- ide: support hover for delete, insert, and select targets (#773)
- ide: goto def & hover tables refs in from clause (#772)
- ide: inlay hints for insert & add goto def for hints (#771)
- ide: goto def for insert and delete (#770)
- ide: inlay hints for function calls (#769)
- ide: function call goto def and hover (#768)
- ide: add hover for create function (#767)
- ide: goto def with create & drop function (#766)
- ide: add hover for create index (#765)
- ide: add hover for create table (#764)
- ide: add hover for column in create index (#763)
- ide: goto def on create/drop index (#762)
- ide: add basic find refs support (#760)

### Fixed

- parser: fix parsing group by all in CTE (#780)
- ide: fix goto def with temp table (#761)

## v2.34.0 - 2025-12-22

### Added

- parser: add support for postgres 19's partition merge, partition split, and more. (#754)
- parser: handle missing exprs in case expr (#749)
- ide: goto def with `table` stmt (#748)
- ide: support `set search_path` (#747)

### Internal

- fix: Removed deprecated cargo_bin() function in snapbox (#746). Thanks @ranger-ross!

## v2.33.2 - 2025-12-16

### Fixed

- ci: try to fix npm trusted publishing (#742)

## v2.33.1 - 2025-12-16

### Fixed

- ci: npm trusted publishing (#741)

## v2.33.0 - 2025-12-16

### Added

- ide: goto def create temp table (#737)
- ide: basic goto def for create table/drop table (#736)
- ide: goto def on begin/commit/rollback (#734)
- ide: quote & unquote identifiers (#733)
- ide: add table <-> select rewrites (#728)
- ide: string rewrites (#725)

- parser: update grammar & ast (#727)

- use npm trusted publishing (#724). Thanks @chdsbd!

### Fixed

- linter: fix false positive with `create temp table t() on commit drop;` (#739)
- parser: fix reindex parsing (#726)

## v2.32.0 - 2025-12-04

### Added

- parser: special case functions like `extract` are now properly typed in the ast (#719).

### Fixed

- parser: fixed issue parsing some `insert`'s with `select`s and `conflict` clauses (#720, #721, #722).

## v2.31.0 - 2025-11-24

### Added

- linter: adding_foreign_key_constraint: allow when create table in transaction (#713)
- lsp: add code action for case else clause (#709). Thanks @cr4ftx!
- lsp: go to def for case exprs (#708)
- parser: fill out more ast nodes (#714)
- parser: add slice expr node to syntax tree (#707)
- parser: improve create function & create foreign table robustness (#704)
- parser: improve option & role lists (#702)
- parser: improve error recovery for update statements (#701)

### Fixed

- parser: fix nodes for casts so ast access works correctly (#711)
- linter: fix autofix for int & smallint with array types (#710)

## v2.30.0 - 2025-10-30

### Added

- linter: new rule `ban-uncommitted-transaction`

  Squawk now warns about missing `commit` statements like:

  ```sql
  begin;
  create table t(id bigint);
  ```

  ```
  warning[ban-uncommitted-transaction]: Transaction never committed or rolled back.
    ╭▸ stdin:1:1
    │
  1 │ begin;
    │ ━━━━━
    │
    ├ help: Add a `COMMIT` or `ROLLBACK` statement to complete the transaction.
    ╭╴
  2 ±
  3 + COMMIT;
    ╰╴
  ```

## v2.29.0 - 2025-10-19

### Added

- parser: improve error recovery for option lists in `reindex`, `prepare`,
  `vacuum`, `copy`, `drop database`, `create type`, `create function`,
  `create table`, `create index` (#684)

- parser: improved error recovery for CTEs (#683)

  ```sql
  with
    a as (
       select 1
    ) -- <-- missing a comma
    b as (
       select 3
    )
  select 2;
  ```

  squawk now identifies the missing comma correctly:

  ```
    error[syntax-error]: missing comma
    ╭▸ stdin:4:6
    │
  4 │     ) -- <-- missing a comma
    ╰╴     ━
  ```

- parser: improve error recovery of group by & distinct on (#695)

- vscode: improved commenting behavior (#690)

### Fixed

- linter: fixed false positive with `constraint-missing-not-valid` (#694)

- lexer: lex empty dollar quoted strings (`$$$$`) correctly (#691)

- linter: identify `table` statement as fast (#688)

- lsp: server logs no longer contain ansi codes which vscode garbles (#681)

## v2.28.1 - 2025-10-03

### Added

- lsp server: expand selection support. (#674)

### Fixed

- linter: fix require-timeout-settings false positives with `create table`
  statements that do not have foreign keys. (#675)

## v2.28.0 - 2025-10-02

### Added

- New rule: require-timeout-settings (#671)

  It's important to configure lock & statement timeouts to ensure safe migrations.
  See [Safety Requirements](https://squawkhq.com/docs/safe_migrations#safety-requirements)

  So the following will error:

  ```sql
  alter table t add column c boolean;
  ```

  but this is okay:

  ```sql
  set lock_timeout = '1s';
  set statement_timeout = '5s';
  alter table t add column c boolean;
  ```

  If you've already configured timeouts for your migrations, you can safely
  ignore this rule.

### Fixed

- parser: pg18 `like` clause in `create foreign table` now parses (#666)

- cli: parsing rule aliases i.e., prefer-timestamptz and prefer-timestamp-tz both work. (#668)

## v2.27.0 - 2025-09-23

### Added

- cli: rendering of diffs for suggestions in output. (#662)

  We now include a diff below the rule error.

  ```
  warning[require-concurrent-index-creation]: During normal index creation, table updates are blocked, but reads are still allowed.
     ╭▸ example.sql:10:1
     │
  10 │ CREATE INDEX "field_name_idx" ON "table_name" ("field_name");
     │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
     │
     ├ help: Use `concurrently` to avoid blocking writes.
     ╭╴
  10 │ CREATE INDEX concurrently "field_name_idx" ON "table_name" ("field_name");
     ╰╴             ++++++++++++
  ```

### Changed

- internal: bump rust to 1.90.0 (#659)
- syntax: fill out more of the ast (#658)

### Fixed

- parser: parsing some `set` related commands. (#657)

  The following now parse:

  ```sql
  set schema 'foo';
  set foo.bar from current;
  set bar from current;
  ```

## v2.26.0 - 2025-09-15

### Added

- linter: `adding-field-with-default` now allows more cases (#652).

  ```sql
  alter table t add column c text[] default array[]::text[];
  alter table t add column c timestamptz default current_timestamp;

  -- const/non-volatile binary expressions are also allowed
  alter table t add column c timestamptz default now() - interval '100 years';
  ```

### Changed

- cli now uses unicode for snippet annotations (#654).

### Fixed

- parser: parse materialized views using a paren select (#651).

  The following now parses:

  ```sql
  create materialized view v
  as (select * from t);
  ```

## v2.25.1 - 2025-09-03

### Fixed

github: fix api calls failing with 403. (#643)

## v2.25.0 - 2025-09-02

### Added

- linter: `--no-error-on-unmatched-pattern` argument to not exit with an error if no files are matched (default: false) (#639). Thanks @PascalFrenz!
- linter: gitlab reporter (#624). Thanks @benedikt-bartscher!

### Fixed

- linter: adding-field-with-default now checks that the postgres version is `<= 11` before reporting an error for non-volatile defaults (#637). Thanks @ermakov-oleg!

- linter: github commenting truncates when too large (#605). Thanks @ienugr!

- parser: parsing path's named `operator` now works (#640).

  Previously the following would error:

  ```sql
  create table operator();
  ```

- squawk_syntax: `ast::BinExpr` `lhs` & `rhs` properties now work correctly (#634).
- internal: bumped a bunch of outdated JS & Rust dependencies (#630), (#631), (#632), (#633).

## v2.24.0 - 2025-08-24

### Added

- linter: quick fixes for prefer-text-field (#621), ban-char-field (#620), prefer-bigint-over-int, prefer-bigint-over-small-int (#618), and prefer-timestamptz (#617).

### Fixed

- Fixed typos in linter docs (#623). Thanks @benedikt-bartscher!

- linter: fix ban-char-field to be case insensitive (#619).

## v2.23.0 - 2025-08-20

### Added

- github: support overriding api url for github enterprise usage (#611). Thanks @jvatic!

- lsp server: quick fix to open documentation for rule violation (#610)

- lsp server: quick fixes to ignore rules for a line or entire file (#613)

### Fixed

- linter: violations no longer include leading whitespace & comments in their range. (#612)

## v2.22.0 - 2025-08-07

### Added

- linter: add fixes for prefer-robust-stmts (currently LSP server only) (#602)

- playground: add quick fix support (#606)

### Fixed

- linter: fix comparison edge cases with identifiers (#600), (#601). Thanks @gilbsgilbs!

## v2.21.1 - 2025-07-23

### Fixed

- parser: bugged warning for invalid casts that was warning about all casts inside function calls. (#598)

## v2.21.0 - 2025-07-23

### Added

- parser: warn about `try_cast` and don't fail to parse casts that are invalid. (#593)

### Fixed

- vscode: invalid binary path on windows causing extension not to load. (#595)

## v2.20.0 - 2025-07-12

### Added

- GitHub annotations when run with `GITHUB_ACTIONS` set. (#589), (#590)

  This can be disabled by setting `SQUAWK_DISABLE_GITHUB_ANNOTATIONS`.

- Docs for `squawk-ignore-file`. (#588)

- Publishing to open vsx in CI. (#587)

## v2.19.0 - 2025-07-09

### Added

- linter: file level rule violation ignore comments. (#585)

  Now you can ignore all violations in a file via:

  ```sql
  -- squawk-ignore-file
  ```

  or ignore a specific rule for the file:

  ```sql
  -- squawk-ignore-file prefer-robust-stmts
  ```

  This works with the existing line level ignores:

  ```sql
  create table t (id int);
  -- squawk-ignore prefer-robust-stmts
  create table u (id int);
  ```

- vscode: incremental sync. (#583)

  No more debouncing of file updates making squawk in vscode snappier!

- vscode: tracing setting `squawk.trace.server` & output channel. (#584), (#585)

## v2.18.0 - 2025-07-03

### Added

- vscode: `Show tokens` command to get lexer output. (#579)
- vscode: `Show server` & `Stop server` commands. (#576)
- vscode: `show client logs` & `show syntax tree` commands. (#575)

## v2.17.0 - 2025-06-30

### Added

- Basic VSCode extension. (#567), (#569), (#571), (#572)

- Improved `json_table` parsing. (#564)

## v2.16.0 - 2025-06-27

### Added

- Parsing non-standard placeholders with format `:name`. (#560), (#561)
- Error recovery for `drop table` when there's extra commas or missing commas. (#556)
- Improved `order by` parsing. (#556)
- Error recovery for array exprs & improvements for constraints. (#557)
- Improved CTE parsing. (#558)
- Error recovery for type args & more forgiving create table args parsing. (#559)

### Changed

- Internal: bumped rust to 1.88.0

## v2.15.0 - 2025-06-21

### Added

- validation for missing types in `create table` args. (#550)

  The following now parses with an error:

  ```sql
  create table t (
    x int,
    description
  );
  ```

  ```
  error[syntax-error]: Missing column type
   --> stdin:3:14
    |
  3 |   description
    |              ^
    |
  ```

- Make `alter table` actions robust to missing commas. (#549)

  The following now parses with an error:

  ```sql
  alter table t
    validate constraint foo
    validate constraint b;
  ```

  ```
  error[syntax-error]: missing comma
   --> stdin:2:26
    |
  2 |   validate constraint foo
    |                          ^
    |
  ```

### Fixed

- Crash with trailing comma in select target list. (#551)

  The following now parses with an error:

  ```sql
  select a, from t;
  ```

  ```
  error[syntax-error]: unexpected trailing comma
  --> stdin:1:9
  |
  1 | select a, from t;
  |         ^
  |
  ```

- Parsing idents with `uescape`. (#533)

  The following now parses:

  ```sql
  select U&"d!0061t!+000061" UESCAPE '!';
  ```

## v2.14.0 - 2025-06-17

### Added

- The npm install script now checks an env var (`SQUAWK_LOCAL_CDNURL`), that
  defaults to `https://github.com/sbdchd/squawk/releases/download`, for
  downloading binaries. This should help when you want to use a cache or in case
  GitHub is down.

### Fixed

- The last of the pg regression suite errors. (#543), (#542)

- Precedence when parsing compound select statements. (#544)

  ```sql
  SELECT foo UNION SELECT bar ORDER BY baz;
  -- equal to:
  (SELECT foo UNION SELECT bar) ORDER BY baz;
  ```

## v2.13.0 - 2025-06-15

### Fixed

- parsing compound select statements & their trailing clauses, i.e. (#539)

  ```sql
  (select 1) limit 1;

  select * from (
    (select 1)
    union all
    (select 1)
  );
  ```

- join parsing to be more error resilient: (#538)

  ```
  error[syntax-error]: Join missing condition.
   --> stdin:2:23
    |
  2 | select * from t join u;
    |                       ^
    |
  error[syntax-error]: Join `using` clause is not allowed for cross joins.
    --> stdin:16:30
     |
  16 | select * from t cross join u using (id);
     |                              ^^^^^^^^^^
     |
  error[syntax-error]: Join condition is not allowed for cross joins.
    --> stdin:18:30
     |
  18 | select * from t cross join u on true;
     |                              ^^^^^^^
     |
  ```

## v2.12.0 - 2025-06-09

### Changed

- Relicensed: gpl3 -> apache or mit (#534)

### Fixed

- `json_table`, `table`, `values`, `group by` (#536)
- Cast expression issues (#533)
- Float lexing (#532)
- Unicode escaped quoted idents (#531)
- `xmltable` (#530)
- Many parser fixes for the pg regression test suite (#529), (#527), (#526), (#524), (#523), (#522)

## v2.11.0 - 2025-05-30

### Fixed

- Fix regression in linter rule `adding-not-nullable-field` from v2 rewrite. It wasn't erroring when it should have. (#520)

- Fix parser panic related to `select json_array(select from t);` (#515)

- Fix more parser errors in PG regression suite. `notnull` now parses! (#516)

- Fix more parser errors in PG regression suite part 2. Notably `ilike` is now supported. (#518)

## v2.10.0 - 2025-05-27

### Fixed

- Fix typo in rule name parsing causing `unused-ignore` to warn for `prefer-timestamp-tz`. (#511)

- Fix parsing window definition. (#510)

  Previously the following would error:

  ```sql
  WITH ranked_notifications AS (
    SELECT
      notification_id,
      ROW_NUMBER() OVER (
        PARTITION BY user_id, board_id ORDER BY created_at DESC
      ) AS rn
    FROM public.notification
    WHERE android_channel_id = 'watchlist'
  )
  UPDATE public.notification
  SET dismissed_at = current_timestamp
  WHERE notification_id IN (
    SELECT notification_id FROM ranked_notifications WHERE rn > 1
  );
  ```

## v2.9.0 - 2025-05-25

### Added

- Added back basic dump ast support via `squawk --debug=ast`. (#505)

## v2.8.0 - 2025-05-25

### Changed

- Renamed `ast::Item` to `ast::Stmt`. (#483)
- Split `select` into `select`, `tables`, and `values` statements. (#484)

### Fixed

- Fix parsing `select select`. (#499)

  Previously, the following would panic:

  ```sql
  select select
  ```

- Fix displaying warnings as errors. (#502)

  We were highlighting warnings using the error syntax (red `^` instead of yellow `-`). We also were rendering syntax errors as warnings instead of errors!

- Fix parsing aggregate args with modifiers like `distinct` or `all`. (#498) Thanks @psteinroe!

  Previously the following would error:

  ```sql
  select string_agg(distinct c, ',')
    filter (where length(c) > 1)
    from t;
  ```

- Fix parsing data sources within params. (#497) Thanks @psteinroe!

  Previously the following would error:

  ```sql
  select f1, count(*) from
    t1 x(x0,x1) left join (t1 left join t2 using(f1)) on (x0 = 0)
  ```

- Fix parsing alternative boolean keywords. (#493) Thanks @psteinroe!

  Previously the following would error:

  ```sql
  explain (costs off) select;
  ```

## v2.7.0 - 2025-05-14

### Fixed

- Fix parsing table constraint foreign key actions. (#480)

  Previously, the following would error:

  ```sql
  alter table foo
  add constraint foo_bar_id_fkey foreign key (bar_id)
  references bar (id) on update cascade on delete cascade;
  ```

## v2.6.0 - 2025-05-14

### Fixed

- Fix the GitHub commenting overwriting comments made by other bots sharing the same name, i.e., the default GitHub Action bot. (#477) Thanks @danxmoran!

## v2.5.0 - 2025-05-14

### Fixed

- Fixed parsing `create or replace view` (#474).

  Previously, the following would error:

  ```sql
  create or replace view my_view as
    select x from foo;
  ```

## v2.4.0 - 2025-05-13

### Fixed

- Fixed parsing `create view` with nested parens (#468).

## v2.3.0 - 2025-05-13

### Fixed

- Parsing `grant` and `revoke` statements with schema specified names, aka the following parses correctly: (#469)

  ```sql
  GRANT ALL ON SEQUENCE public.s TO u;
  ```

## v2.2.0 - 2025-05-12

### Added

- Style guide for linter error messages

### Fixed

- Error messages for `prefer-robust-statements` to be less confusing. We were saying to add `if not exists` every time, even when the statement didn't have that option.

- Fixed parsing nested compound select that has parens (#464).
  The following now parses:

  ```sql
  SELECT (
    (SELECT id FROM code_categories WHERE "language" = @language::char(4) ORDER BY "id" ASC LIMIT 1)
    UNION
    (SELECT id FROM code_categories WHERE "language" = 'nl-NL' ORDER BY "id" ASC LIMIT 1)
  ) LIMIT 1;
  ```

## v2.1.0 - 2025-05-08

### Added

- `ban-truncate-cascade` rule (#453)

## v2.0.0 - 2025-05-07

### Added

- [Ignore comments to disable a rule inline](https://squawkhq.com/docs/cli#disabling-rules-via-comments).
- Fancier lint violation formatting in the terminal using [annotate-snippets](https://github.com/rust-lang/annotate-snippets-rs).
- [WASM powered playground](https://play.squawkhq.com) to run Squawk locally in the browser.
- [New parser with error recovery](https://github.com/sbdchd/squawk/blob/master/crates/squawk_parser/src/grammar.rs) -- it doesn't fail if you're missing a comma, semicolon, etc! This also means we've removed the dependency on libpg_query.
- Dockerfile to run Squawk in a container (#422). Thanks @alphayax!

### Removed

- `prefer-big-int` rule, which has been deprecated in favor of `prefer-bigint-over-int` and `prefer-bigint-over-smallint` for a while now.

## v1.6.1 - 2025-05-02

### Fixed

- Fixed panic when formatting violations (#426).

## v1.6.0 - 2025-04-02

### Added

- Added `ban-alter-domain-with-add-constraint` and `ban-create-domain-with-constraint` (#418). Thanks @johnmastro!

## v1.5.5 - 2025-03-20

### Fixed

- Fixed adding-not-nullable-field incorrectly failing to check for nulls (#412). Thanks @schew2381!

## v1.5.4 - 2025-01-14

### Fixed

- Fixed building macOS Python wheels for x86 (#406). Thanks @ermakov-oleg!

## v1.5.3 - 2025-01-12

### Fixed

- Bump package version to set latest (#404).

## v1.5.2 - 2025-01-11

### Fixed

- Fixed accidental glibc upgrade (#401).

## v1.5.1 - 2025-01-10

### Fixed

- Fixed support for custom LIBPG_QUERY_PATH (#399).

## v1.5.0 - 2025-01-09

### Added

- Added warning to `adding-field-with-default` to warn about generated columns (#397).

### Fixed

- Fixed bug in `adding-required-field` where generated columns were incorrectly flagged (#397).

## v1.4.1 - 2024-10-10

### Fixed

- fix `start transaction` support (#386). Thanks @bmbferreira!

## v1.4.0 - 2024-09-24

### Added

- added support for linux arm64 builds (#382).

## v1.3.0 - 2024-09-21

### Added

- Add file violation count to summary report output (#378). Thanks @ermakov-oleg!

## v1.2.0 - 2024-09-08

### Added

- added support windows builds (#368). Thanks @ermakov-oleg!
- improved docs for "disallowed-unique-constraint" (#370). Thanks @teeyingyap!

### Fixed

- fixed "prefer-robust-stmts" to work with RLS (#367)

## v1.1.2 - 2024-06-26

### Fixed

- fix install for darwin-x86 (#361)

## v1.1.1 - 2024-06-16

### Fixed

- fix build for macos arm64 (#356)

## v1.1.0 - 2024-06-13

### Changed

- support configuration for "fail_on_violations" via `upload_to_github.fail_on_violations` (#353)
- support root flags within upload-to-github subcommand (#353)

## v1.0.0 - 2024-06-11

### Changed

- provided paths now support glob matching. `squawk 'migrations/*.sql'` (#352)

## v0.29.0 - 2024-05-30

### Added

- added `--excluded-paths` flag and `excluded_paths = ["example.sql"]` configuration option to ignore paths when searching for files (#350). Thanks @rdaniels6813!

## v0.28.0 - 2024-01-12

### Changed

- add exceptions for `ban-concurrent-index-creation-in-transaction` to handle golang-migrate. Thanks @janrueth! (#339)
- improve `disallowed-unique-constraint` to handle `alter table...add column... unique`. (#337)

## v0.27.0 - 2024-01-11

### Added

- added `ban-concurrent-index-creation-in-transaction` rule. Thanks @alixlahuec! (#335)

## v0.26.0 - 2023-12-12

### Changed

- `squawk upload-to-github` will always leave a pull request comment if files are evaluated. Previously if violations were resolved, stale warnings would be left in a comment. (#330)

## v0.25.0 - 2023-12-09

### Added

- added `squawk upload-to-github --fail-on-violations` flag to exit with error if violations are found (#327). Thanks @wmartins!

## v0.24.2 - 2023-11-07

### Fixed

- support parsing `alter database refresh collation` statements (#324)

## v0.24.1 - 2023-10-24

### Fixed

- support parsing `alter table set` statements (#321)

## v0.24.0 - 2023-04-11

### Added

- added `transaction-nesting` rule. Thanks @andrewsmith! (#303)
- added `adding-required-field` rule from `adding-not-nullable-field`. Thanks @andrewsmith! (#301)

### Changed

- functionality in `adding-not-nullable-field` for adding non-nullable fields was moved into `adding-required-field`. Thanks @andrewsmith! (#301)

## v0.23.0 - 2023-03-30

### Changed

- Only read from stdin when file paths are not provided. (#295)

## v0.22.0 - 2023-03-25

### Added

- added `ban-drop-table` rule. Thanks @borisrozumnuk! (#286)
- added `not-null-constraint` rule. Thanks @andrewsmith! (#288)

### Changed

- Upgrade libpg_query from 13 to 15. Thanks @andrewsmith! (#291)

### Fixed

- Fixed building Squawk on platforms where `c_char` is unsigned. Thanks @ods! (#285)
- Fixed Squawk compatibility with Nix. Thanks @andrewsmith! (#287)
- Fixed regression in parsing union queries. Fixed parsing call statement. (#293)

## v0.21.0 - 2023-02-14

### Fixed

- Better support non-volatile defaults for `adding-field-with-default`. (#278)
- Static link for openssl and glibc. (#283)

## v0.20.0 - 2023-01-31

### Added

- added `prefer-bigint-over-int` and `prefer-bigint-over-smallint` to replace `prefer-big-int`. Thanks @aldenquimby! (#273)

### Fixed

- Support TableLikeClause in table creation. Thanks @qoelet! (#271)
- Recognize most DROP statements within a transaction as robust. Thanks @andrewsmith! (#276)

## v0.19.0 - 2023-01-24

### Added

- added `--assume-in-transaction` flag and configuration option to indicate that each SQL file is wrapped in a transaction by an external tool. Thanks @andrewsmith! (#264)

## v0.18.0 - 2023-01-06

### Fixed

- error parsing multiple transactions in one file (#259)

## v0.17.0 - 2022-07-27

### Added

- added better error handling of invalid syntax. (#245)

## v0.16.0 - 2022-07-22

### Added

- added `prefer-big-int` rule to prefer 64 bit types over 32 bit types. (#238)
- added `prefer-identity` rule to prefer `identity` columns over `serial` columns. (#243)

## v0.15.0 - 2022-07-17

### Added

- added `prefer-timestamptz` rule to warn about using `timestamp` instead of `timestamptz`. (#230)

### Changed

- only apply `prefer-robust-stmts` to files with more than one SQL statement. (#231)

### Fixed

- catch another way to add foreign keys for `adding-foreign-key-constraint`. Thanks @adamrdavid! (#228)

## v0.14.0 - 2022-07-10

### Added

- added `pg_version` configuration option to support ignoring rules by Postgres version. Thanks @adamrdavid! (#219)

## v0.13.2 - 2022-06-16

### Changed

- internal: use rule IDs based on serde annotations of `RuleViolationKind`. (#218)

## v0.13.1 - 2022-06-15

### Fixed

- fix parsing enum values from configuration file. (#217)

## v0.13.0 - 2022-06-06

### Added

- added validation for configured rules. (#216)

### Changed

- Change help menu value names. (#216)

## v0.12.0 - 2022-05-27

### Added

- added configuration file (`.squawk.toml`) to specify excluded rules. (#213)

## v0.11.3 - 2022-05-11

### Fixed

- incorrectly silenced stdin

## v0.11.2 - 2022-05-11

### Fixed

- silence stdin if it's empty (#210)

## v0.11.1 - 2022-05-11

### Fixed

- duplicate messages being written when using GitHub Actions token authentication. (#209)

## v0.11.0 - 2022-05-11

### Added

- Support GitHub API authentication via GitHub Actions tokens. (#207)

## v0.10.0 - 2022-04-25

### Changed

- differentiate between `VOLATILE` and non-`VOLATILE` defaults in `adding-field-with-default` documentation (#201)

## v0.9.0 - 2022-02-26

### Added

- require-concurrent-index-deletion rule and removed deletion warnings from
  require-concurrency-index-creation. Thanks @K-Phoen! (#177)

## v0.8.2 - 2022-01-07

### Fixed

- errors parsing PG12 and later query syntax by upgrading to PG13 parser (#174)
- parsing alter constraint statement (#173)

## v0.8.1 - 2021-11-30

### Fixed

- copy pasta of rename-table into the ban-drop-column rule (#168)
- parsing an index without a name specified (#169)

## v0.8.0 - 2021-10-31

### Fixed

- false positives with disallowed-unique-constraint and adding-serial-primary-key-field. Thanks @qoelet! (#161)

## v0.7.3 - 2021-08-11

### Fixed

- false positives with require-concurrent-index rule (#157)

## v0.7.2 - 2021-08-02

### Fixed

- incorrect internal schema for "alter table" statements with function calls. Thanks @qoelet! (#154)

## v0.7.1 - 2021-05-30

### Changed

- allowing adding not null column with default for `adding-not-null-field`. (#144)

### Fixed

- incorrect internal schema for "create partition" statements. (#146)
- `upload-to-github` command not obeying top level `--exclude`s. (#142)

## v0.7.0 - 2021-05-19

### Added

- link to website for tty reporter when there are lint errors. (#120)
- `DROP INDEX` support for "require-concurrent-index-creation" and "prefer-robust-stmts". (#124)
- github comment now includes Squawk's version number. (#131)
- new `ban-drop-column` rule (#132)

### Changed

- updated "adding-not-null-field" to warn about making a column non-nullable with `NOT NULL`. See the ["adding-not-null-field" docs](https://squawkhq.com/docs/adding-not-nullable-field) for more information. (#101)

### Fixed

- false positive with `prefer-text-field` that wasn't allowing `varchar`
  without a length specified

## v0.6.0 - 2021-02-19

### Added

- added "debug" option for `--dump-ast` to print out tree using Rust's `Debug` formatter (#92)
- added new rule, "adding-foreign-key-constraint", to provide suggestions for safely adding foreign key constraints (#91)

### Changed

- updated "robust-stmts" suggestions with caveat about `IF NOT EXISTS` (#95)
- updated "constraint-missing-not-valid" to warn about adding a constraint as NOT VALID and then using "VALIDATE CONSTRAINT" in the same transaction (#97)
- updated "prefer-robust-stmts" with exception for using `DROP CONSTRAINT IF EXISTS` before `ADD CONSTRAINT` (#99)

### Fixed

- error reporting is more user friendly (#89, #90)

## v0.5.4 - 2021-01-08

### Fixed

- parsing of RangeVar with missing inh field

## v0.5.3 - 2021-01-04

### Fixed

- parsing of alter table with type cast

## v0.5.2 - 2020-10-26

### Fixed

- parsing of create table with primary key constraint on two fields

## v0.5.1 - 2020-10-07

### Fixed

- run `prefer-text-field` on alter table statements

## v0.5.0 - 2020-09-08

### Added

- new rule `adding-primary-key-field`

### Fixed

- parsing `->>` operator

## v0.4.1 - 2020-08-19

### Fixed

- parse function calls in alter table statements

## v0.4.0 - 2020-07-19

### Added

- new rule `ban-char-type`

## v0.3.0 - 2020-07-10

### Changed

- upload-to-github comment formatting to hopefully be more clear
- docs on crates.io for sub crates

## v0.2.3 - 2020-07-09

### Added

- new rule `prefer-robust-stmts`

## v0.2.2 - 2020-06-25

### Fixed

- upload-to-github commenting on PRs when no files provided (#30)

## v0.2.1 - 2020-06-25

### Changed

- remove `SQUAWK_GITHUB_BOT_NAME` env var for github upload, no longer needed (#27)

### Fixed

- false positive in unique constraint rule (#28)

## v0.2.0 - 2020-06-23

### Added

- logging, mainly around upload-to-github (#24)
- `--stdin-filepath` argument (#23)
- output a success message for CLI tty reporter (#22)

### Changed

- prefix env vars with SQUAWK\_ (#21)

### Fixed

- error level HTTP status codes not being errors (#20)

## v0.1.4 - 2020-06-21

### Added

- `upload-to-github` subcommand for outputting squawk results in a GitHub PR
  comment.
- print help menu when no options provided
- automatically detect stdin instead of using the `-` path

### Fixed

- off by one error in slicing problem SQL for the tty reporter

## v0.1.3 - 2020-06-12

### Added

- documentation for rules
- release binaries
- CI

## v0.1.0 - 2020-06-05

### Added

- Initial release
