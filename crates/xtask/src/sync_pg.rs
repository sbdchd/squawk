use crate::path::project_root;
use anyhow::Result;
use camino::{Utf8Path, Utf8PathBuf};
use regex::Regex;
use std::fs::{File, create_dir_all, remove_dir_all};
use std::io::{BufRead, Write};
use xshell::{Shell, cmd};

const SQL_REGRESSION_SUITE_DIR: &str = "postgres/regression_suite";
const PLPGSQL_REGRESSION_SUITE_DIR: &str = "postgres/plpgsql";
const KWLIST_PATH: &str = "postgres/kwlist.h";
const PL_RESERVED_KWLIST_PATH: &str = "postgres/pl_reserved_kwlist.h";
const PL_UNRESERVED_KWLIST_PATH: &str = "postgres/pl_unreserved_kwlist.h";

const START_END_MARKERS: &[(&str, &str, &str)] = &[
    (
        "limit.sql",
        "-- SKIP LOCKED and WITH TIES are incompatible",
        "FOR UPDATE SKIP LOCKED;",
    ),
    (
        "limit.sql",
        "-- should fail",
        "FETCH FIRST 2 ROW WITH TIES;",
    ),
    (
        "merge.sql",
        "MERGE INTO target t RANDOMWORD",
        "\tUPDATE SET balance = 0;",
    ),
    (
        "merge.sql",
        "-- incorrectly specifying INTO target",
        "\tINSERT INTO target DEFAULT VALUES;",
    ),
    (
        "merge.sql",
        "-- Multiple VALUES clause",
        "\tINSERT VALUES (1,1), (2,2);",
    ),
    (
        "merge.sql",
        "-- SELECT query for INSERT",
        "\tINSERT SELECT (1, 1);",
    ),
    (
        "merge.sql",
        "-- UPDATE tablename",
        "\tUPDATE target SET balance = 0;",
    ),
    (
        "for_portion_of.sql",
        "-- TO is used for the bound but not the INTERVAL:",
        "  WHERE id = '[1,2)';",
    ),
    (
        "create_operator.sql",
        "-- => is disallowed as an operator name now",
        ");",
    ),
    (
        "create_procedure.sql",
        "-- utility functions currently not supported here",
        "END;",
    ),
    (
        "plpgsql.sql",
        "    for r in select I fought the law, the law won LOOP",
        "    end loop;",
    ),
    (
        "plpgsql_varprops.sql",
        "  for x[1], y in select 1, 2 loop  -- fail (currently, unsupported syntax)",
        "  end loop;",
    ),
    (
        "merge.sql",
        "-- MATCHED/INSERT error",
        "\tINSERT DEFAULT VALUES;",
    ),
    (
        "merge.sql",
        "-- NOT MATCHED BY SOURCE/INSERT error",
        "\tINSERT DEFAULT VALUES;",
    ),
    (
        "merge.sql",
        "-- NOT MATCHED/UPDATE",
        "\tUPDATE SET balance = 0;",
    ),
    (
        "merge.sql",
        "-- NOT MATCHED BY TARGET/UPDATE",
        "\tUPDATE SET balance = 0;",
    ),
    (
        "create_table.sql",
        "-- only accept valid partitioning strategy",
        ") PARTITION BY MAGIC (a);",
    ),
    (
        "event_trigger.sql",
        "-- should fail, can't have arguments",
        "   execute procedure test_event_trigger('argument not allowed');",
    ),
    (
        "rowsecurity.sql",
        "-- try to create a policy of bogus type",
        "    USING (dlevel <= (SELECT seclv FROM uaccount WHERE pguser = current_user));",
    ),
    (
        "aggregates.sql",
        "select p, percentile_cont(p order by p) within group (order by x)  -- error",
        "group by p order by p;",
    ),
    (
        "triggers.sql",
        "create constraint trigger crtr",
        "  for each row execute procedure foo ();",
    ),
];

const AFTER_START_END_MARKERS: &[(&str, &str, &str)] = &[(
    "create_function_sql.sql",
    "-- Things that shouldn't work:",
    "    AS 'not even SQL';",
)];

const IGNORED_LINES: &[&str] = &[
    r#"SELECT JSON_TABLE('[]', '$');"#,
    "SELECT * FROM JSON_TABLE(NULL, '$' COLUMNS ());",
    r#"SELECT rank() OVER (PARTITION BY four, ORDER BY ten) FROM tenk1;"#,
    r#"SELECT q.* FROM (SELECT * FROM test_tablesample) as q TABLESAMPLE BERNOULLI (5);"#,
    r#"CREATE SEQUENCE tableam_seq_heap2 USING heap2;"#,
    "CREATE VIEW tableam_view_heap2 USING heap2 AS SELECT * FROM tableam_tbl_heap2;",
    "SELECT INTO tableam_tblselectinto_heap2 USING heap2 FROM tableam_tbl_heap2;",
    "INSERT INTO foo DEFAULT VALUES RETURNING WITH (nonsuch AS something) *;",
    "SELECT _1_000.5;",
    "CREATE SEQUENCE sequence_testx OWNED BY nobody;",
    "SELECT 123abc;",
    "SELECT 0x0o;",
    "SELECT 0.a;",
    "SELECT 0.0a;",
    "SELECT .0a;",
    "SELECT 0.0e1a;",
    "SELECT 0.0e;",
    "SELECT 0.0e+a;",
    "PREPARE p1 AS SELECT $1a;",
    "PREPARE p1 AS SELECT $2147483648;",
    r#"CREATE TABLE i_am_a_failure() USING "";"#,
    "SELECT 0b;",
    "ALTER INDEX attmp_idx ALTER COLUMN 0 SET STATISTICS 1000;",
    "SELECT 1b;",
    "SELECT 0b0x;",
    "SELECT 0o;",
    "SELECT 1o;",
    "SELECT 0o0x;",
    "SELECT 0x;",
    "SELECT 1x;",
    "SELECT 0x0y;",
    "SELECT 1_000_000;",
    "SELECT 1_2_3;",
    "SELECT 0x1EEE_FFFF;",
    "SELECT 0o2_73;",
    "SELECT 0b_10_0101;",
    "SELECT 1_000.000_005;",
    "SELECT 1_000.;",
    "SELECT .000_005;",
    "SELECT 1_000.5e0_1;",
    "SELECT _100;",
    "SELECT 100_;",
    "SELECT 100__000;",
    "SELECT 1_000_.5;",
    "SELECT 1_000._5;",
    "SELECT 1_000.5_;",
    "SELECT 1_000.5e_1;",
    "PREPARE p1 AS SELECT $0_1;",
    "EXPLAIN (COSTS OFF) :qry;",
    ":qry;",
    "create table foo (with baz);",
    "create table foo (with ordinality);",
    "SELECT customer_name FROM GRAPH_TABLE (myshop MATCH (c IS customers WHERE c.address = 'US')-[IS customer_orders] COLUMNS (c.name AS customer_name));  -- error",
    "SELECT * FROM GRAPH_TABLE (myshop MATCH COLUMNS (1 AS col));  -- error, empty match clause",
    ":show_data;",
    "alter trigger a on only grandparent rename to b;	-- ONLY not supported",
    "CREATE SUBSCRIPTION regress_testsub CONNECTION 'foo';",
    "CREATE SUBSCRIPTION regress_testsub PUBLICATION foo;",
    "SELECT U&'wrong: +0061' UESCAPE +;",
    "SELECT U&'wrong: +0061' UESCAPE '+';",
    "CREATE STATISTICS tst;",
    "CREATE STATISTICS tst ON a, b;",
    "CREATE STATISTICS tst ON a FROM (VALUES (x)) AS foo;",
    "CREATE STATISTICS tst ON a FROM foo NATURAL JOIN bar;",
    "CREATE STATISTICS tst ON a FROM (SELECT * FROM ext_stats_test) AS foo;",
    "CREATE STATISTICS tst ON a FROM ext_stats_test s TABLESAMPLE system (x);",
    "CREATE STATISTICS tst ON a FROM XMLTABLE('foo' PASSING 'bar' COLUMNS a text);",
    "CREATE STATISTICS tst ON a FROM JSON_TABLE(jsonb '123', '$' COLUMNS (item int));",
    "SELECT CAST('42' AS text COLLATE \"C\");",
    "SELECT * FROM JSON_TABLE(jsonb '1', '$' COLUMNS (a int exists empty object on empty));",
    "CREATE TABLE error_tbl (i int DEFAULT (100, ));",
    "    AS $$ SELECT x * 2 $$",
    "CREATE PROCEDURE ptestx(a VARIADIC int[], b OUT int) LANGUAGE SQL",
    "  AS $$ SELECT a[1] $$;",
    "CREATE STATISTICS alt_stat2 ON a FROM tftest(1);",
    "ALTER STATISTICS IF EXISTS ab1_a_b_stats SET STATISTICS 0;",
    "CHECKPOINT (WRONG);",
    "CHECKPOINT (MODE WRONG);",
    "CHECKPOINT (MODE FAST, FLUSH_UNLOGGED FALSE);",
    "CHECKPOINT (FLUSH_UNLOGGED);",
    "ALTER PUBLICATION testpub1_forschema ADD TABLES IN SCHEMA foo (a, b);",
    "CREATE PUBLICATION testpub_foralltables_excepttable2 FOR ALL TABLES EXCEPT (testpub_tbl1, testpub_tbl2);",
    "CREATE SCHEMA IF NOT EXISTS test_ns_schema_renamed -- fail, disallowed",
    "insert into insertconflicttest values (1) on conflict (key int4_ops (fillfactor=10)) do nothing;",
    "insert into insertconflicttest values (1) on conflict (key asc) do nothing;",
    "insert into insertconflicttest values (1) on conflict (key nulls last) do nothing;",
    "ALTER USER MAPPING FOR user SERVER ss4 OPTIONS (gotcha 'true'); -- ERROR",
    "ALTER FOREIGN DATA WRAPPER foo;                             -- ERROR",
    "ALTER SERVER s0;                                            -- ERROR",
    "ALTER USER MAPPING FOR user SERVER ss4 OPTIONS (gotcha 'true'); -- ERROR",
    "alter table atacc1 SET WITH OIDS;",
    "alter table atacc1 drop xmin;",
    "create view myview as select * from atacc1;",
    "CREATE INDEX IF NOT EXISTS ON onek USING btree(unique1 int4_ops);",
    "SELECT 10 !=-;",
    "CREATE TABLE withoid() WITH OIDS;",
    "CREATE TABLE fail_part PARTITION OF list_parted FOR VALUES IN ();",
    "update dposintatable set (f1[2])[1] = array[98];",
    "CREATE FOREIGN TABLE ft1 ();                                    -- ERROR",
    "SELECT JSON();",
    "SELECT JSON_SCALAR();",
    r#"select 'a\\bcd' as f1, 'a\\b\'cd' as f2, 'a\\b\'''cd' as f3, 'abcd\\'   as f4, 'ab\\\'cd' as f5, '\\\\' as f6;"#,
    r#"select 'a\\bcd' as f1, 'a\\b\'cd' as f2, 'a\\b\'''cd' as f3, 'abcd\\'   as f4, 'ab\\\'cd' as f5, '\\\\' as f6;"#,
    "copy (select * from test1) (t,id) to stdout;",
    "copy (select t into temp test3 from test1 where id=3) to stdout;",
    "DECLARE foo CURSOR FOR SELECT 1 INTO int4_tbl;",
    "COPY (SELECT 1 INTO frak UNION SELECT 2) TO 'blob';",
    "SELECT * FROM (SELECT 1 INTO f) bar;",
    "SELECT * FROM rank() OVER (ORDER BY random());",
    "CREATE VIEW foo AS SELECT 1 INTO int4_tbl;",
    "INSERT INTO int4_tbl SELECT 1 INTO f;",
    "REPACK (CONCURRENTLY) :toast_rel;",
    "ANALYZE (nonexistent-arg) does_not_exist;",
    r#"SELECT E'wrong: \u061';"#,
    r#"SELECT E'wrong: \U0061';"#,
    r#"SELECT U&'wrong: \061';"#,
    r#"SELECT U&'wrong: \+0061';"#,
    r#"SELECT U&'wrong: \db99';"#,
    r#"SELECT U&'wrong: \db99xy';"#,
    r#"SELECT U&'wrong: \db99\0061';"#,
    r#"SELECT U&'wrong: \+00db99\+000061';"#,
    r#"SELECT U&'wrong: \+2FFFFF';"#,
    r#"SELECT U&'wrong: \db99\\';"#,
    r#"SELECT E'wrong: \udb99';"#,
    r#"SELECT E'wrong: \udb99xy';"#,
    r#"SELECT E'wrong: \udb99\\';"#,
    r#"SELECT E'wrong: \udb99\u0061';"#,
    r#"SELECT E'wrong: \U0000db99\U00000061';"#,
    r#"SELECT E'wrong: \U002FFFFF';"#,
    "CREATE TABLE UNIQUE_EN_TBL(i int UNIQUE ENFORCED);",
    "CREATE TABLE UNIQUE_NOTEN_TBL(i int UNIQUE NOT ENFORCED);",
    "create domain d_fail as int4 constraint cc check (values > 1) deferrable;",
    "CREATE PUBLICATION testpub_parsertst FOR TABLES IN SCHEMA foo, test.foo;",
    "CREATE PUBLICATION testpub_syntax3 FOR TABLES IN SCHEMA testpub_rf_schema1, testpub_rf_schema1 WHERE (a = 123);",
    "ALTER PUBLICATION testpub1_forschema ADD TABLES IN SCHEMA foo, bar (a, b);",
    r#"SELECT x'0 ';"#,
    r#"SELECT x' 0';"#,
    r#"SELECT b' 0';"#,
    r#"SELECT b'0 ';"#,
    // We don't expand psql variables, so the body would otherwise parse as
    // the literal string `dobody`.
    "DO LANGUAGE plpgsql :'dobody';",
    "    Johnny Yuma;",
    "  return query select 10 into no_such_table;",
    "alter table renameColumn add column y int check (x > 0) not enforced enforced;",
    "CREATE TABLE error_tbl (b1 bool DEFAULT 1 IN (1, 2));",
    "ALTER TABLE unique_tbl ALTER CONSTRAINT unique_tbl_i_key NOT VALID;",
    "COPY x TO stdout WHERE a = 1;",
    "copy (select * from test1) from stdin;",
    "CREATE DOMAIN constraint_enforced_dom AS int CONSTRAINT the_constraint CHECK (value > 0) ENFORCED;",
    "CREATE DOMAIN constraint_not_enforced_dom AS int CONSTRAINT the_constraint CHECK (value > 0) NOT ENFORCED;",
    "ALTER DOMAIN constraint_enforced_dom ADD CONSTRAINT the_constraint CHECK (value > 0) ENFORCED;",
    "ALTER DOMAIN constraint_enforced_dom ADD CONSTRAINT the_constraint CHECK (value > 0) NOT ENFORCED;",
    "CREATE TABLE FKTABLE (tid int, id int, foo int, FOREIGN KEY (tid, foo) REFERENCES PKTABLE ON UPDATE SET NULL (foo));",
    "ALTER TABLE fktable ALTER CONSTRAINT fktable_fk_fkey NOT DEFERRABLE INITIALLY DEFERRED;",
    "ALTER TABLE fktable ALTER CONSTRAINT fktable_fk_fkey NOT VALID;",
    "ALTER TABLE fktable ALTER CONSTRAINT fktable_fk_fkey ENFORCED NOT ENFORCED;",
    "CREATE TEMP TABLE fktable2 (fk int references pktable ENFORCED NOT ENFORCED);",
    "CREATE TABLE gtest_err_8 (a int PRIMARY KEY, b int GENERATED BY DEFAULT AS (a * 2) STORED);",
    "CREATE TABLE gtest_err_8 (a int PRIMARY KEY, b int GENERATED BY DEFAULT AS (a * 2) VIRTUAL);",
    "SET search_path = null, null;",
    "CREATE PUBLICATION regress_pub_for_allsequences_alltables FOR ALL SEQUENCES, ALL TABLES, ALL TABLES;",
    "CREATE PUBLICATION regress_pub_for_allsequences_alltables FOR ALL SEQUENCES, ALL TABLES, ALL SEQUENCES;",
    "CREATE PUBLICATION testpub_syntax3 FOR TABLES IN SCHEMA testpub_rf_schema1 WHERE (a = 123);",
    "CREATE PUBLICATION testpub_forschema1 FOR CURRENT_SCHEMA;",
    "CREATE PUBLICATION testpub_forschema1 FOR TABLE CURRENT_SCHEMA;",
    "CREATE PUBLICATION testpub_error FOR pub_test2.tbl1;",
    "SELECT JSON_SERIALIZE();",
    "SELECT JSON_OBJECT(RETURNING text FORMAT JSON ENCODING INVALID_ENCODING);",
    "SELECT JSON_ARRAY(RETURNING text FORMAT JSON ENCODING INVALID_ENCODING);",
    "CREATE STATISTICS tst FROM sometab;",
    "CREATE STATISTICS tst ON y + z FROM ext_stats_test;",
    "CREATE STATISTICS tst ON (x, y) FROM ext_stats_test;",
    "SELECT * FROM XMLTABLE (ROW () PASSING null COLUMNS v1 timestamp __pg__is_not_null 1) AS f (v1);",
];

const VARIABLE_REPLACEMENTS: &[(&str, &str)] = &[
    (":reltoastname", "reltoastname"),
    (":temp_schema_name", "temp_schema_name"),
    (":toastrel", "toastrel"),
    (":newloid", "10101"),
    (":conflict_log_table", "conflict_log_table"),
    (":clt1", "clt1"),
    (":clt", "clt"),
    (r#" :""#, r#" ""#),
];

pub(crate) fn sync_pg() -> Result<()> {
    let clone_dir = clone_postgres()?;
    let (sha, date) = git_head_info(&clone_dir)?;

    sync_kwlist(
        &clone_dir,
        &sha,
        &date,
        "src/include/parser/kwlist.h",
        KWLIST_PATH,
    )?;
    sync_kwlist(
        &clone_dir,
        &sha,
        &date,
        "src/pl/plpgsql/src/pl_reserved_kwlist.h",
        PL_RESERVED_KWLIST_PATH,
    )?;
    sync_kwlist(
        &clone_dir,
        &sha,
        &date,
        "src/pl/plpgsql/src/pl_unreserved_kwlist.h",
        PL_UNRESERVED_KWLIST_PATH,
    )?;
    sync_regression_suite(&clone_dir)?;
    sync_plpgsql_suite(&clone_dir)?;

    println!("Cleaning up clone directory...");
    remove_dir_all(&clone_dir)?;

    Ok(())
}

fn clone_postgres() -> Result<Utf8PathBuf> {
    let clone_dir = Utf8PathBuf::try_from(std::env::temp_dir())
        .map_err(|_| anyhow::anyhow!("temp dir path is not valid UTF-8"))?
        .join("postgres_sparse_clone");

    if clone_dir.exists() {
        remove_dir_all(&clone_dir)?;
    }

    let sh = Shell::new()?;
    let url = "https://github.com/postgres/postgres.git";
    let clone_dir_str = clone_dir.as_str();

    println!("Cloning postgres repository with sparse checkout...");
    cmd!(
        sh,
        "git clone --filter=blob:none --depth=1 --sparse {url} {clone_dir_str}"
    )
    .run()?;

    println!("Setting up sparse checkout...");
    sh.change_dir(&clone_dir);
    cmd!(
        sh,
        "git sparse-checkout set --no-cone /src/test/regress/sql /src/pl/plpgsql/src/sql /src/include/parser/kwlist.h /src/pl/plpgsql/src/pl_reserved_kwlist.h /src/pl/plpgsql/src/pl_unreserved_kwlist.h"
    )
    .run()?;

    Ok(clone_dir)
}

fn git_head_info(clone_dir: &Utf8Path) -> Result<(String, String)> {
    let sh = Shell::new()?;
    sh.change_dir(clone_dir);
    let sha = cmd!(sh, "git rev-parse HEAD").read()?;
    let date = cmd!(sh, "git log -1 --format=%cI").read()?;
    Ok((sha, date))
}

fn sync_kwlist(
    clone_dir: &Utf8Path,
    sha: &str,
    date: &str,
    source_path: &str,
    dest_path: &str,
) -> Result<()> {
    println!("Syncing {source_path}...");
    let source = clone_dir.join(source_path);
    let file_content = std::fs::read_to_string(&source)?;

    let preamble = format!(
        r"// synced from:
//   commit: {sha}
//   committed at: {date}
//   file: https://github.com/postgres/postgres/blob/{sha}/{source_path}
//
// update via:
//   cargo xtask sync-pg

"
    );

    let kwlist_file = project_root().join(dest_path);
    let mut file = File::create(kwlist_file)?;
    file.write_all((preamble + &file_content).as_bytes())?;
    Ok(())
}

fn sync_regression_suite(clone_dir: &Utf8Path) -> Result<()> {
    sync_suite(
        &clone_dir.join("src/test/regress/sql"),
        &project_root().join(SQL_REGRESSION_SUITE_DIR),
        |filename| !filename.contains("psql") || filename == "plpgsql.sql",
    )
}

fn sync_plpgsql_suite(clone_dir: &Utf8Path) -> Result<()> {
    sync_suite(
        &clone_dir.join("src/pl/plpgsql/src/sql"),
        &project_root().join(PLPGSQL_REGRESSION_SUITE_DIR),
        |_| true,
    )
}

fn sync_suite(
    source_dir: &Utf8Path,
    output_dir: &Utf8Path,
    include: impl Fn(&str) -> bool,
) -> Result<()> {
    if output_dir.exists() {
        println!("Cleaning target directory: {output_dir:?}");
        remove_dir_all(output_dir)?;
    }
    create_dir_all(output_dir)?;

    let mut files: Vec<Utf8PathBuf> = vec![];
    for entry in std::fs::read_dir(source_dir)? {
        let entry = entry?;
        let path = Utf8PathBuf::try_from(entry.path())?;
        if path.extension() == Some("sql") && include(path.file_name().unwrap()) {
            files.push(path);
        }
    }

    files.sort();
    preprocess_files(&files, output_dir)
}

fn preprocess_files(files: &[Utf8PathBuf], output_dir: &Utf8Path) -> Result<()> {
    for (index, input_path) in files.iter().enumerate() {
        let filename = input_path.file_name().unwrap();
        let output_path = output_dir.join(filename);

        println!("[{}/{}] Processing {}...", index + 1, files.len(), filename);

        let input_file = File::open(input_path)?;
        let reader = std::io::BufReader::new(input_file);
        let mut processed_content = vec![];

        if let Err(e) = preprocess_sql(reader, &mut processed_content, filename) {
            eprintln!("Error: Failed to process file: {e}");
            continue;
        }

        let mut dest = File::create(&output_path)?;
        dest.write_all(&processed_content)?;
    }

    Ok(())
}

// The regression suite from postgres has a mix of valid and invalid sql. We
// don't have a good way to determine what is what, so we munge the data to
// comment out any problematic code.
pub(crate) fn preprocess_sql<R: BufRead, W: Write>(
    source: R,
    mut dest: W,
    filename: &str,
) -> Result<()> {
    let template_vars_regex = Regex::new(r"^:'([^']+)'|^:([a-zA-Z_][a-zA-Z0-9_]*)").unwrap();
    let mut in_copy_stdin = false;
    let mut in_bogus_cases = false;
    let mut in_copy_select_input = false;
    let mut looking_for_end: Option<&str> = None;
    let mut output = String::new();

    for line in source.lines() {
        let mut line = line?;
        let mut should_comment = false;

        if line.contains("bogus cases") {
            in_bogus_cases = true;
        } else if line.is_empty() {
            in_bogus_cases = false;
        }

        if line.contains("copy test3 from stdin\\;") {
            in_copy_select_input = true;
        } else if line.contains("select * from test3") {
            in_copy_select_input = false;
        }

        for &(marker_filename, start, end) in START_END_MARKERS {
            if filename == marker_filename && line.contains(start) {
                looking_for_end = Some(end);
            }
        }

        if let Some(end) = looking_for_end {
            should_comment = true;
            if line.contains(end) {
                looking_for_end = None;
            }
        }

        for &(marker_filename, start, end) in AFTER_START_END_MARKERS {
            if filename == marker_filename && line.contains(start) {
                looking_for_end = Some(end);
            }
        }

        let line_lower = line.to_ascii_lowercase();
        if (line_lower.starts_with("copy ") || line_lower.trim_start().starts_with("\\copy"))
            && (line_lower.contains("from stdin") || line_lower.contains("from stdout"))
        {
            in_copy_stdin = true;
        } else if in_copy_stdin {
            let is_terminator = line.trim() == "\\.";
            if is_terminator
                || line.starts_with("--")
                || ["copy", "begin", "rollback", "select"]
                    .iter()
                    .any(|prefix| line_lower.starts_with(prefix))
            {
                in_copy_stdin = false;
            }
            should_comment = !is_terminator;
        } else if line.starts_with("'show_data'") || line.starts_with(':') {
            should_comment = true;
        }

        if in_bogus_cases || in_copy_select_input {
            should_comment = true;
        }

        if IGNORED_LINES.iter().any(|&prefix| line.starts_with(prefix)) {
            should_comment = true;
        }

        if (line.contains("\\;") && !line.trim_start().starts_with('\\')) || line.starts_with("**")
        {
            should_comment = true;
        }

        if should_comment {
            line = format!("-- {line}");
        }

        output.push_str(&line);
        output.push('\n');
    }

    let processed = preprocess_sql_variables(&output, &template_vars_regex);
    dest.write_all(processed.as_bytes())?;

    Ok(())
}

fn preprocess_sql_variables(sql: &str, template_vars_regex: &Regex) -> String {
    let replace_sql = |sql: &str| {
        let mut sql = sql.to_owned();
        for &(from, to) in VARIABLE_REPLACEMENTS {
            sql = sql.replace(from, to);
        }
        sql
    };

    let mut result = String::new();
    let mut offset = 0;
    let mut sql_start = 0;
    for token in squawk_lexer::tokenize(sql) {
        let end = offset + token.len as usize;
        let text = &sql[offset..end];
        let verbatim = match token.kind {
            squawk_lexer::TokenKind::PsqlCommand { .. }
            | squawk_lexer::TokenKind::LineComment
            | squawk_lexer::TokenKind::BlockComment { .. }
            | squawk_lexer::TokenKind::Literal {
                kind: squawk_lexer::LiteralKind::DollarQuotedString { .. },
            } => true,
            squawk_lexer::TokenKind::Whitespace => text.contains('\n'),
            _ => false,
        };
        if verbatim {
            result.push_str(&replace_sql(&sql[sql_start..offset]));
            result.push_str(text);
            sql_start = end;
        }
        offset = end;
    }
    result.push_str(&replace_sql(&sql[sql_start..]));
    replace_template_vars(&result, template_vars_regex)
}

fn replace_template_vars(sql: &str, template_vars_regex: &Regex) -> String {
    let mut result = String::with_capacity(sql.len());
    let mut offset = 0;
    let mut consumed_until = 0;
    let mut bracket_depth = 0usize;

    for token in squawk_lexer::tokenize(sql) {
        let start = offset;
        offset += token.len as usize;
        if start < consumed_until {
            continue;
        }
        if token.kind == squawk_lexer::TokenKind::OpenBracket {
            bracket_depth += 1;
        } else if token.kind == squawk_lexer::TokenKind::CloseBracket {
            bracket_depth = bracket_depth.saturating_sub(1);
        } else if token.kind == squawk_lexer::TokenKind::Colon && bracket_depth == 0 {
            let remaining = &sql[start..];
            if remaining.starts_with("::") || remaining.starts_with(":=") {
                result.push_str(&remaining[..2]);
                consumed_until = start + 2;
                continue;
            }
            if let Some(caps) = template_vars_regex.captures(remaining) {
                let full = caps.get(0).unwrap();
                let name = caps.get(1).or_else(|| caps.get(2)).unwrap();
                result.push('\'');
                result.push_str(name.as_str());
                result.push('\'');
                consumed_until = start + full.end();
                continue;
            }
        }
        result.push_str(&sql[start..offset]);
    }

    result.shrink_to_fit();
    result
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    fn test_preprocess_sql(sql: &str) -> Result<String> {
        let input = sql.as_bytes();
        let mut output = Vec::new();
        let cursor = Cursor::new(input);
        preprocess_sql(cursor, &mut output, "")?;
        String::from_utf8(output).map_err(Into::into)
    }

    #[test]
    fn replacement() {
        let cases = [
            (
                "SELECT * FROM foo WHERE bar = :'foo' AND baz = :baz;",
                "SELECT * FROM foo WHERE bar = 'foo' AND baz = 'baz';",
            ),
            (
                "select array_dims('{1,2,3}'::dia);",
                "select array_dims('{1,2,3}'::dia);",
            ),
            (
                "SELECT to_char(now(), 'OF') as \"OF\", to_char(now(), 'TZH:TZM') as \"TZH:TZM\";",
                "SELECT to_char(now(), 'OF') as \"OF\", to_char(now(), 'TZH:TZM') as \"TZH:TZM\";",
            ),
            (
                "SELECT ('{{{1},{2},{3}},{{4},{5},{6}}}'::int[])[1][1:NULL][1];",
                "SELECT ('{{{1},{2},{3}},{{4},{5},{6}}}'::int[])[1][1:NULL][1];",
            ),
            ("d := $1::di;", "d := $1::di;"),
            (
                "SELECT JSON_OBJECT('foo': NULL::int FORMAT JSON);",
                "SELECT JSON_OBJECT('foo': NULL::int FORMAT JSON);",
            ),
            (
                "SELECT JSON_TABLE('[]', '$');",
                "-- SELECT JSON_TABLE('[]', '$');",
            ),
            (
                "SELECT CAST('42' AS text COLLATE \"C\");",
                "-- SELECT CAST('42' AS text COLLATE \"C\");",
            ),
            (
                "SELECT * FROM JSON_TABLE(jsonb '1', '$' COLUMNS (a int exists empty object on empty));",
                "-- SELECT * FROM JSON_TABLE(jsonb '1', '$' COLUMNS (a int exists empty object on empty));",
            ),
            (
                "CREATE TABLE error_tbl (i int DEFAULT (100, ));",
                "-- CREATE TABLE error_tbl (i int DEFAULT (100, ));",
            ),
            (
                "CREATE TABLE fail_part PARTITION OF list_parted FOR VALUES IN ();",
                "-- CREATE TABLE fail_part PARTITION OF list_parted FOR VALUES IN ();",
            ),
            (
                "CREATE PUBLICATION testpub_foralltables_excepttable2 FOR ALL TABLES EXCEPT (testpub_tbl1, testpub_tbl2);",
                "-- CREATE PUBLICATION testpub_foralltables_excepttable2 FOR ALL TABLES EXCEPT (testpub_tbl1, testpub_tbl2);",
            ),
            ("    AS $$ SELECT x * 2 $$", "--     AS $$ SELECT x * 2 $$"),
            (
                "CREATE PROCEDURE ptestx(a VARIADIC int[], b OUT int) LANGUAGE SQL",
                "-- CREATE PROCEDURE ptestx(a VARIADIC int[], b OUT int) LANGUAGE SQL",
            ),
            ("  AS $$ SELECT a[1] $$;", "--   AS $$ SELECT a[1] $$;"),
            (
                r#"ALTER DATABASE :"datname" REFRESH COLLATION VERSION;"#,
                r#"ALTER DATABASE "datname" REFRESH COLLATION VERSION;"#,
            ),
            (
                "-- comment with :placeholder should not be replaced",
                "-- comment with :placeholder should not be replaced",
            ),
            (
                "  -- indented comment with :foo",
                "  -- indented comment with :foo",
            ),
            (
                "SELECT 'ὀδυσσεύς' = 'ὈΔΥΣΣΕΎΣ' COLLATE case_sensitive;",
                "SELECT 'ὀδυσσεύς' = 'ὈΔΥΣΣΕΎΣ' COLLATE case_sensitive;",
            ),
            (
                "SELECT 'ὀδυσσεύς' WHERE name = :greek_name;",
                "SELECT 'ὀδυσσεύς' WHERE name = 'greek_name';",
            ),
            (
                "TRUNCATE TABLE :conflict_log_table;",
                "TRUNCATE TABLE conflict_log_table;",
            ),
            ("DROP TABLE :clt1;", "DROP TABLE clt1;"),
            (r#"select '"', :foo;"#, r#"select '"', 'foo';"#),
            (r#"select "'", :foo;"#, r#"select "'", 'foo';"#),
            ("select '[', :foo;", "select '[', 'foo';"),
            ("select ']', :foo;", "select ']', 'foo';"),
            (
                r#"select 'it''s "quoted"', :foo;"#,
                r#"select 'it''s "quoted"', 'foo';"#,
            ),
            (
                r#"select e'it\'s :hidden', :foo;"#,
                r#"select e'it\'s :hidden', 'foo';"#,
            ),
            (
                "select a[b[1]:upper], :foo;",
                "select a[b[1]:upper], 'foo';",
            ),
            (
                "select\n  a[-- bounds\n  1:upper],\n  :foo;",
                "select\n  a[-- bounds\n  1:upper],\n  'foo';",
            ),
            (
                "select /* ' [ :hidden */ :foo;",
                "select /* ' [ :hidden */ 'foo';",
            ),
            (
                "select $$' [ :hidden$$, :foo;",
                "select $$' [ :hidden$$, 'foo';",
            ),
            (
                "select :'ὀδυσσεύς', :foo::text;",
                "select 'ὀδυσσεύς', 'foo'::text;",
            ),
            (
                "ALTER TABLE :clt ADD COLUMN extra_info text;",
                "ALTER TABLE clt ADD COLUMN extra_info text;",
            ),
            (
                "select $$\nx = :foo\n$$;\nselect :bar;",
                "select $$\nx = :foo\n$$;\nselect 'bar';",
            ),
            ("select 'a\n\\echo :foo';", "select 'a\n\\echo :foo';"),
            (
                "copy t from stdin;\n1\n \\.\nselect 1;",
                "copy t from stdin;\n-- 1\n \\.\nselect 1;",
            ),
        ];

        for (input, expected) in &cases {
            let result = test_preprocess_sql(input).unwrap();
            assert_eq!(result, format!("{}\n", *expected));
        }
    }
}
