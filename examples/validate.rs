//! Standalone validation example for ps-brush-parser.
//!
//! Parses 15 POSIX/bash shell cases using `ps_brush_parser::Parser`, prints PASS
//! with counts on success, or exits non-zero on any failure.

use std::io::Cursor;

use ps_brush_parser::{Parser, ParserOptions};

const CASES: &[(&str, &str)] = &[
    // 1. Simple compound with `;`
    ("compound-semicolon", "echo one; echo two; echo three"),
    // 2. Compound with `&&`
    ("compound-and", "cd /tmp && ls -la"),
    // 3. Compound with `||`
    ("compound-or", "cd /tmp || echo failed"),
    // 4. Mixed ;, &&, ||
    ("compound-mixed", "test -d src && cd src || exit 1; pwd"),
    // 5. Pipeline with `| head -40`
    ("pipeline-head", "rg -n pattern src | head -40"),
    // 6. stderr redirect `2>/dev/null`
    ("redirect-stderr", "rg -n pattern src 2>/dev/null"),
    // 7. stdout redirect `> foo.rs`
    ("redirect-stdout", "cat src/main.rs > foo.rs"),
    // 8. Both redirects on same command
    ("redirect-both", "rg -n pat src 2>/dev/null > foo.rs"),
    // 9. Quoted sed range with semicolon inside single quotes
    ("quoted-sed-range", "sed -n '1,10p;20,30p' src/a.rs"),
    // 10. Quoted grep pattern with spaces (single quotes)
    ("quoted-grep-single", "grep 'hello world' src/a.rs"),
    // 11. Quoted grep pattern with spaces (double quotes)
    ("quoted-grep-double", "grep -n \"foo bar baz\" src/a.rs"),
    // 12. cd dir && rg -n -C 8 pat src/a.rs
    ("cd-and-rg-context", "cd dir && rg -n -C 8 pat src/a.rs"),
    // 13. Brace group with compound operators
    ("brace-group", "{ echo a; echo b; } && echo ok"),
    // 14. Subshell with pipeline and redirect
    ("subshell-pipeline", "(cat src/a.rs | head -40) 2>/dev/null > foo.rs"),
    // 15. Quoted sed range with spaces and trailing pipeline
    ("quoted-sed-pipeline", "sed -n '1,10p;20,30p' src/a.rs | head -40"),
];

fn main() {
    let options = ParserOptions::default();
    let mut parsed = 0usize;
    let mut failed = 0usize;

    for (name, source) in CASES {
        let reader = Cursor::new(source.as_bytes());
        let mut parser = Parser::new(reader, &options);
        match parser.parse_program() {
            Ok(program) => {
                if program.complete_commands.is_empty() && !source.trim().is_empty() {
                    eprintln!("FAIL {name}: parsed empty program for {source:?}");
                    failed += 1;
                } else {
                    parsed += 1;
                }
            }
            Err(err) => {
                eprintln!("FAIL {name}: {err} (input: {source:?})");
                failed += 1;
            }
        }
    }

    let total = CASES.len();
    if failed == 0 && parsed == total {
        println!("PASS: {parsed}/{total} cases parsed successfully");
    } else {
        eprintln!("FAIL: {failed}/{total} cases failed ({parsed} passed)");
        std::process::exit(1);
    }
}
