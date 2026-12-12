use matrix_calculator::cli::{run_args, run_interactive};
use matrix_calculator::{Matrix, MatrixError};
use std::io::Cursor;

fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_string()).collect()
}

fn run_interactive_script(script: &str) -> String {
    let mut reader = Cursor::new(script.as_bytes());
    let mut out = Vec::new();
    run_interactive(&mut reader, &mut out).expect("interactive session should not fail I/O");
    String::from_utf8(out).expect("output should be valid UTF-8")
}

#[test]
fn public_api_end_to_end() {
    let a = Matrix::from_rows(vec![vec![1.0, 2.0], vec![3.0, 4.0]]).unwrap();
    let b = Matrix::from_rows(vec![vec![5.0, 6.0], vec![7.0, 8.0]]).unwrap();

    assert_eq!(
        (&a + &b).unwrap(),
        Matrix::from_rows(vec![vec![6.0, 8.0], vec![10.0, 12.0]]).unwrap()
    );
    assert_eq!(
        (&b - &a).unwrap(),
        Matrix::from_rows(vec![vec![4.0, 4.0], vec![4.0, 4.0]]).unwrap()
    );
    assert_eq!(
        (&a * &b).unwrap(),
        Matrix::from_rows(vec![vec![19.0, 22.0], vec![43.0, 50.0]]).unwrap()
    );

    let c = Matrix::from_rows(vec![vec![1.0, 2.0, 3.0]]).unwrap();
    assert_eq!(
        &a + &c,
        Err(MatrixError::DimensionMismatch {
            op: "addition",
            left: (2, 2),
            right: (1, 3),
        })
    );
}

#[test]
fn cli_one_shot_operations() {
    let mut out = Vec::new();
    run_args(&args(&["add", "1 2; 3 4", "5 6; 7 8"]), &mut out).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "┌  6   8 ┐\n└ 10  12 ┘\n");

    let mut out = Vec::new();
    run_args(&args(&["sub", "5 6; 7 8", "1 2; 3 4"]), &mut out).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "┌ 4  4 ┐\n└ 4  4 ┘\n");

    let mut out = Vec::new();
    run_args(
        &args(&["mul", "1 2 3; 4 5 6", "7 8; 9 10; 11 12"]),
        &mut out,
    )
    .unwrap();
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "┌  58   64 ┐\n└ 139  154 ┘\n"
    );

    let mut out = Vec::new();
    run_args(&args(&["scale", "2", "[1, -2; 3, 4]"]), &mut out).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "┌ 2  -4 ┐\n└ 6   8 ┘\n");

    let mut out = Vec::new();
    run_args(&args(&["transpose", "1 2 3; 4 5 6"]), &mut out).unwrap();
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "┌ 1  4 ┐\n│ 2  5 │\n└ 3  6 ┘\n"
    );

    let mut out = Vec::new();
    run_args(&args(&["--help"]), &mut out).unwrap();
    assert!(String::from_utf8(out).unwrap().contains("USAGE:"));
}

#[test]
fn cli_one_shot_errors() {
    let mut out = Vec::new();
    let err = run_args(&args(&["add", "1 2; 3 4", "1 2 3"]), &mut out).unwrap_err();
    assert!(err.contains("incompatible dimensions for addition"));

    let mut out = Vec::new();
    let err = run_args(&args(&["mul", "1 2; 3 4", "1 2 3"]), &mut out).unwrap_err();
    assert!(err.contains("incompatible dimensions for multiplication"));

    let mut out = Vec::new();
    let err = run_args(&args(&["add", "1 foo; 3 4", "1 2; 3 4"]), &mut out).unwrap_err();
    assert!(err.contains("invalid matrix A"));

    let mut out = Vec::new();
    let err = run_args(&args(&["scale", "NaN", "1 2"]), &mut out).unwrap_err();
    assert!(err.contains("must be finite"));

    let mut out = Vec::new();
    let err = run_args(&args(&["unknown", "1"]), &mut out).unwrap_err();
    assert!(err.contains("unknown command"));
}

#[test]
fn interactive_add_sub_mul_and_ans() {
    // 1) Add two 2x2 matrices using default B dimensions (blank line),
    // 2) Subtract Matrix B from `ans`,
    // 3) Multiply `ans` (2x2) by a 2x1 matrix,
    // 4) Quit cleanly.
    let script = "\
1
2 2
1 2
3 4

5 6
7 8
2
ans
2 2
1 1
1 1
3
ans
2 1
2
3
6
";
    let output = run_interactive_script(script);

    assert!(output.contains("Result (2x2):"));
    assert!(output.contains("┌  6   8 ┐\n└ 10  12 ┘"));
    assert!(output.contains("┌ 5   7 ┐\n└ 9  11 ┘"));
    assert!(output.contains("Result (2x1):"));
    assert!(output.contains("┌ 31 ┐\n└ 51 ┘"));
    assert!(output.contains("Goodbye!"));
}

#[test]
fn interactive_retry_mismatch_cancel_and_eof() {
    // Test:
    // - `ans` before any result exists
    // - Invalid row count and non-numeric token retry (only that row re-prompted)
    // - Dimension mismatch for multiplication rejected BEFORE element entry
    // - `cancel` during row entry returns to menu
    // - EOF terminates cleanly
    let script = "\
3
ans
2 3
1 2
1 2 nope
1 2 3
4 5 6
2 2
3 1
cancel
6
";
    let output = run_interactive_script(script);

    assert!(output.contains("No previous result ('ans') is available yet."));
    assert!(output.contains("Expected 3 number(s), got 2. Please re-enter row 1."));
    assert!(output.contains("failed to parse number at row 1, column 3"));
    assert!(output.contains("Dimension mismatch: rows must equal 3 to multiply (got 2x2)."));
    assert!(output.contains("Cancelled."));
    assert!(output.contains("Goodbye!"));

    // EOF directly at menu and EOF mid-matrix both exit cleanly without hanging.
    let eof_menu = run_interactive_script("");
    assert!(eof_menu.contains("=== Matrix Calculator ==="));

    let eof_mid = run_interactive_script("1\n2 2\n1 2\n");
    assert!(eof_mid.contains("Row 2 (2 numbers):"));
}
