use crate::matrix::Matrix;
use std::io::{self, BufRead, Write};

const USAGE_TEXT: &str = "\
Matrix Calculator

USAGE:
  matrix_calculator                      Launch the native desktop GUI window
  matrix_calculator gui                  Launch the native desktop GUI window (alias: ui)
  matrix_calculator cli                  Start interactive terminal REPL mode (alias: repl)
  matrix_calculator web [OPTIONS]        Start the local Web UI server (alias: serve)
  matrix_calculator <COMMAND> <ARGS...>  Run a single calculation

COMMANDS:
  gui                                    Launch the native desktop GUI window (alias: ui)
  cli                                    Start interactive terminal REPL mode (alias: repl)
  web [--port <PORT>] [--host <HOST>] [--no-open]
                                         Launch the local Web UI server (default 127.0.0.1:8080)
  add <A> <B>                            Add two matrices (same dimensions)
  sub <A> <B>                            Subtract matrix B from matrix A (same dimensions)
  mul <A> <B>                            Multiply matrix A by matrix B (A.cols == B.rows)
  scale <k> <A>                          Multiply matrix A by scalar k
  transpose <A>                          Transpose matrix A
  help, -h, --help                       Show this help message

MATRIX FORMAT:
  Rows separated by ';' or newlines; elements separated by spaces or commas.
  Optional '[' and ']' brackets are ignored.
  Examples:
    matrix_calculator
    matrix_calculator cli
    matrix_calculator web --port 8080 --no-open
    matrix_calculator add \"1 2; 3 4\" \"5 6; 7 8\"
    matrix_calculator mul \"[1, 2, 3; 4, 5, 6]\" \"7 8; 9 10; 11 12\"
    matrix_calculator scale 2.5 \"1 -2; 3 4\"";

/// Returns the CLI help and usage string.
pub fn usage() -> &'static str {
    USAGE_TEXT
}

/// Configuration for the Web UI server parsed from `ui`/`serve` CLI arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiConfig {
    pub host: String,
    pub port: u16,
    pub port_explicit: bool,
    pub open_browser: bool,
}

/// Parses arguments passed after `ui` or `serve`.
pub fn parse_ui_args(args: &[String]) -> Result<UiConfig, String> {
    let mut host = "127.0.0.1".to_string();
    let mut port: u16 = 8080;
    let mut port_explicit = false;
    let mut open_browser = true;
    let mut i = 0;

    while i < args.len() {
        let arg = args[i].as_str();
        match arg {
            "--port" | "-p" => {
                i += 1;
                let val = args
                    .get(i)
                    .ok_or_else(|| format!("missing value after '{arg}'"))?;
                port = parse_port(val)?;
                port_explicit = true;
            }
            "--host" => {
                i += 1;
                let val = args
                    .get(i)
                    .ok_or_else(|| "missing value after '--host'".to_string())?;
                if val.trim().is_empty() {
                    return Err("host cannot be empty".to_string());
                }
                host = val.trim().to_string();
            }
            "--no-open" => {
                open_browser = false;
            }
            _ if arg.starts_with("--port=") => {
                let val = &arg["--port=".len()..];
                port = parse_port(val)?;
                port_explicit = true;
            }
            _ if arg.starts_with("--host=") => {
                let val = arg["--host=".len()..].trim();
                if val.is_empty() {
                    return Err("host cannot be empty".to_string());
                }
                host = val.to_string();
            }
            _ if arg.starts_with('-') => {
                return Err(format!("unknown option {:?} for 'ui'.\n\n{}", arg, usage()));
            }
            _ => {
                if port_explicit {
                    return Err(format!(
                        "unexpected argument {:?} for 'ui'.\n\n{}",
                        arg,
                        usage()
                    ));
                }
                port = parse_port(arg)?;
                port_explicit = true;
            }
        }
        i += 1;
    }

    Ok(UiConfig {
        host,
        port,
        port_explicit,
        open_browser,
    })
}

fn parse_port(raw: &str) -> Result<u16, String> {
    let port: u16 = raw.trim().parse().map_err(|_| {
        format!(
            "invalid port {:?}: expected an integer from 1 to 65535",
            raw
        )
    })?;
    if port == 0 {
        return Err("invalid port \"0\": expected an integer from 1 to 65535".to_string());
    }
    Ok(port)
}

/// Runs a one-shot CLI subcommand with arguments (excluding argv[0]).
pub fn run_args<W: Write>(args: &[String], out: &mut W) -> Result<(), String> {
    if args.is_empty() {
        writeln!(out, "{}", usage()).map_err(|e| e.to_string())?;
        return Ok(());
    }

    let cmd = args[0].as_str();
    match cmd {
        "help" | "-h" | "--help" => {
            writeln!(out, "{}", usage()).map_err(|e| e.to_string())?;
            Ok(())
        }
        "add" => {
            if args.len() != 3 {
                return Err(format!(
                    "'add' expects 2 matrix arguments (<A> <B>), got {}.\n\n{}",
                    args.len() - 1,
                    usage()
                ));
            }
            let a = Matrix::parse(&args[1]).map_err(|e| format!("invalid matrix A: {e}"))?;
            let b = Matrix::parse(&args[2]).map_err(|e| format!("invalid matrix B: {e}"))?;
            let res = a.add(&b).map_err(|e| e.to_string())?;
            writeln!(out, "{res}").map_err(|e| e.to_string())
        }
        "sub" => {
            if args.len() != 3 {
                return Err(format!(
                    "'sub' expects 2 matrix arguments (<A> <B>), got {}.\n\n{}",
                    args.len() - 1,
                    usage()
                ));
            }
            let a = Matrix::parse(&args[1]).map_err(|e| format!("invalid matrix A: {e}"))?;
            let b = Matrix::parse(&args[2]).map_err(|e| format!("invalid matrix B: {e}"))?;
            let res = a.sub(&b).map_err(|e| e.to_string())?;
            writeln!(out, "{res}").map_err(|e| e.to_string())
        }
        "mul" => {
            if args.len() != 3 {
                return Err(format!(
                    "'mul' expects 2 matrix arguments (<A> <B>), got {}.\n\n{}",
                    args.len() - 1,
                    usage()
                ));
            }
            let a = Matrix::parse(&args[1]).map_err(|e| format!("invalid matrix A: {e}"))?;
            let b = Matrix::parse(&args[2]).map_err(|e| format!("invalid matrix B: {e}"))?;
            let res = a.mul(&b).map_err(|e| e.to_string())?;
            writeln!(out, "{res}").map_err(|e| e.to_string())
        }
        "scale" => {
            if args.len() != 3 {
                return Err(format!(
                    "'scale' expects 2 arguments (<scalar> <matrix>), got {}.\n\n{}",
                    args.len() - 1,
                    usage()
                ));
            }
            let scalar: f64 = args[1]
                .trim()
                .parse()
                .map_err(|_| format!("invalid scalar {:?}: expected a finite number", args[1]))?;
            if !scalar.is_finite() {
                return Err(format!("invalid scalar {:?}: must be finite", args[1]));
            }
            let a = Matrix::parse(&args[2]).map_err(|e| format!("invalid matrix: {e}"))?;
            let res = a.scale(scalar).map_err(|e| e.to_string())?;
            writeln!(out, "{res}").map_err(|e| e.to_string())
        }
        "transpose" => {
            if args.len() != 2 {
                return Err(format!(
                    "'transpose' expects 1 matrix argument (<A>), got {}.\n\n{}",
                    args.len() - 1,
                    usage()
                ));
            }
            let a = Matrix::parse(&args[1]).map_err(|e| format!("invalid matrix: {e}"))?;
            let res = a.transpose();
            writeln!(out, "{res}").map_err(|e| e.to_string())
        }
        other => Err(format!("unknown command {:?}.\n\n{}", other, usage())),
    }
}

enum InputLine {
    Line(String),
    Eof,
}

enum PromptOutcome<T> {
    Value(T),
    Cancelled,
    Eof,
}

#[derive(Clone, Copy)]
enum DimensionConstraint {
    None,
    Exact(usize, usize),
    RowsEqual(usize),
}

fn read_line_trimmed<R: BufRead>(reader: &mut R) -> io::Result<InputLine> {
    let mut buf = String::new();
    let bytes = reader.read_line(&mut buf)?;
    if bytes == 0 {
        return Ok(InputLine::Eof);
    }
    Ok(InputLine::Line(buf.trim().to_string()))
}

fn parse_dimensions(input: &str) -> Result<(usize, usize), String> {
    let normalized = input.replace(['x', 'X', '*', ','], " ");
    let parts: Vec<&str> = normalized.split_whitespace().collect();
    if parts.len() != 2 {
        return Err("Please enter two positive integers (e.g. '2 3' or '2x3').".to_string());
    }
    let rows: usize = parts[0]
        .parse()
        .map_err(|_| format!("Invalid row count {:?}.", parts[0]))?;
    let cols: usize = parts[1]
        .parse()
        .map_err(|_| format!("Invalid column count {:?}.", parts[1]))?;
    if rows == 0 || cols == 0 {
        return Err("Dimensions must both be at least 1.".to_string());
    }
    Ok((rows, cols))
}

fn validate_constraint(
    dims: (usize, usize),
    constraint: DimensionConstraint,
) -> Result<(), String> {
    match constraint {
        DimensionConstraint::None => Ok(()),
        DimensionConstraint::Exact(exp_r, exp_c) => {
            if dims == (exp_r, exp_c) {
                Ok(())
            } else {
                Err(format!(
                    "Dimension mismatch: matrix must be {}x{} (got {}x{}).",
                    exp_r, exp_c, dims.0, dims.1
                ))
            }
        }
        DimensionConstraint::RowsEqual(exp_rows) => {
            if dims.0 == exp_rows {
                Ok(())
            } else {
                Err(format!(
                    "Dimension mismatch: rows must equal {} to multiply (got {}x{}).",
                    exp_rows, dims.0, dims.1
                ))
            }
        }
    }
}

fn prompt_matrix<R: BufRead, W: Write>(
    reader: &mut R,
    out: &mut W,
    label: &str,
    constraint: DimensionConstraint,
    last_result: Option<&Matrix>,
) -> io::Result<PromptOutcome<Matrix>> {
    let (rows, cols) = loop {
        let mut hints = Vec::new();
        if let DimensionConstraint::Exact(r, c) = constraint {
            hints.push(format!("default: {r} {c}"));
        } else if let DimensionConstraint::RowsEqual(r) = constraint {
            hints.push(format!("rows must equal {r}"));
        }
        if last_result.is_some() {
            hints.push("or 'ans'".to_string());
        }
        hints.push("'cancel'".to_string());

        write!(
            out,
            "Enter dimensions for {label} (rows cols) [{}]: ",
            hints.join(", ")
        )?;
        out.flush()?;

        let line = match read_line_trimmed(reader)? {
            InputLine::Eof => return Ok(PromptOutcome::Eof),
            InputLine::Line(s) => s,
        };

        if line.eq_ignore_ascii_case("cancel") {
            return Ok(PromptOutcome::Cancelled);
        }

        if line.eq_ignore_ascii_case("ans") {
            match last_result {
                Some(prev) => {
                    if let Err(msg) = validate_constraint(prev.shape(), constraint) {
                        writeln!(out, "  {msg}")?;
                        continue;
                    }
                    return Ok(PromptOutcome::Value(prev.clone()));
                }
                None => {
                    writeln!(out, "  No previous result ('ans') is available yet.")?;
                    continue;
                }
            }
        }

        let dims = if line.is_empty() {
            if let DimensionConstraint::Exact(r, c) = constraint {
                (r, c)
            } else {
                writeln!(out, "  Please enter dimensions (e.g. '2 3').")?;
                continue;
            }
        } else {
            match parse_dimensions(&line) {
                Ok(d) => d,
                Err(msg) => {
                    writeln!(out, "  {msg}")?;
                    continue;
                }
            }
        };

        if let Err(msg) = validate_constraint(dims, constraint) {
            writeln!(out, "  {msg}")?;
            continue;
        }
        break dims;
    };

    let mut rows_vec = Vec::with_capacity(rows);
    for r in 0..rows {
        loop {
            write!(out, "  Row {} ({cols} numbers): ", r + 1)?;
            out.flush()?;

            let line = match read_line_trimmed(reader)? {
                InputLine::Eof => return Ok(PromptOutcome::Eof),
                InputLine::Line(s) => s,
            };

            if line.eq_ignore_ascii_case("cancel") {
                return Ok(PromptOutcome::Cancelled);
            }

            match Matrix::parse_row(&line, r) {
                Ok(parsed_row) => {
                    if parsed_row.len() != cols {
                        writeln!(
                            out,
                            "  Expected {cols} number(s), got {}. Please re-enter row {}.",
                            parsed_row.len(),
                            r + 1
                        )?;
                        continue;
                    }
                    rows_vec.push(parsed_row);
                    break;
                }
                Err(e) => {
                    writeln!(out, "  {e}. Please re-enter row {}.", r + 1)?;
                }
            }
        }
    }

    match Matrix::from_rows(rows_vec) {
        Ok(m) => Ok(PromptOutcome::Value(m)),
        Err(e) => {
            writeln!(out, "  Error constructing matrix: {e}")?;
            Ok(PromptOutcome::Cancelled)
        }
    }
}

fn prompt_scalar<R: BufRead, W: Write>(
    reader: &mut R,
    out: &mut W,
) -> io::Result<PromptOutcome<f64>> {
    loop {
        write!(out, "Enter scalar k (or 'cancel'): ")?;
        out.flush()?;

        let line = match read_line_trimmed(reader)? {
            InputLine::Eof => return Ok(PromptOutcome::Eof),
            InputLine::Line(s) => s,
        };

        if line.eq_ignore_ascii_case("cancel") {
            return Ok(PromptOutcome::Cancelled);
        }

        match line.parse::<f64>() {
            Ok(val) if val.is_finite() => {
                let normalized = if val == 0.0 { 0.0 } else { val };
                return Ok(PromptOutcome::Value(normalized));
            }
            _ => {
                writeln!(
                    out,
                    "  Invalid scalar {:?}. Please enter a finite number.",
                    line
                )?;
            }
        }
    }
}

/// Runs the interactive matrix calculator REPL.
pub fn run_interactive<R: BufRead, W: Write>(reader: &mut R, out: &mut W) -> io::Result<()> {
    writeln!(out, "=== Matrix Calculator ===")?;
    writeln!(
        out,
        "Tip: run with no arguments or 'gui' to launch the native desktop GUI."
    )?;
    let mut last_result: Option<Matrix> = None;

    loop {
        writeln!(out)?;
        writeln!(out, "Select an operation:")?;
        writeln!(out, "  1. Add (A + B)")?;
        writeln!(out, "  2. Subtract (A - B)")?;
        writeln!(out, "  3. Multiply (A * B)")?;
        writeln!(out, "  4. Scalar Multiply (k * A)")?;
        writeln!(out, "  5. Transpose (A^T)")?;
        writeln!(out, "  6. Quit")?;
        if let Some(ref ans) = last_result {
            writeln!(
                out,
                "  (Tip: enter 'ans' at dimension prompt to reuse last {}x{} result)",
                ans.rows(),
                ans.cols()
            )?;
        }
        write!(out, "> ")?;
        out.flush()?;

        let choice = match read_line_trimmed(reader)? {
            InputLine::Eof => break,
            InputLine::Line(s) => s.to_ascii_lowercase(),
        };

        enum Op {
            Add,
            Sub,
            Mul,
            Scale,
            Transpose,
        }

        let op = match choice.as_str() {
            "1" | "+" | "add" => Op::Add,
            "2" | "-" | "sub" | "subtract" => Op::Sub,
            "3" | "*" | "mul" | "multiply" => Op::Mul,
            "4" | "s" | "scale" => Op::Scale,
            "5" | "t" | "transpose" => Op::Transpose,
            "6" | "q" | "quit" | "exit" => {
                writeln!(out, "Goodbye!")?;
                break;
            }
            "" => continue,
            _ => {
                writeln!(
                    out,
                    "Invalid selection {:?}. Choose 1-6 (or +, -, *, s, t, q).",
                    choice
                )?;
                continue;
            }
        };

        let computed: Option<Matrix> = match op {
            Op::Add => {
                let a = match prompt_matrix(
                    reader,
                    out,
                    "Matrix A",
                    DimensionConstraint::None,
                    last_result.as_ref(),
                )? {
                    PromptOutcome::Value(m) => m,
                    PromptOutcome::Cancelled => {
                        writeln!(out, "Cancelled.")?;
                        continue;
                    }
                    PromptOutcome::Eof => break,
                };
                let b = match prompt_matrix(
                    reader,
                    out,
                    "Matrix B",
                    DimensionConstraint::Exact(a.rows(), a.cols()),
                    last_result.as_ref(),
                )? {
                    PromptOutcome::Value(m) => m,
                    PromptOutcome::Cancelled => {
                        writeln!(out, "Cancelled.")?;
                        continue;
                    }
                    PromptOutcome::Eof => break,
                };
                match a.add(&b) {
                    Ok(res) => Some(res),
                    Err(e) => {
                        writeln!(out, "Error: {e}")?;
                        None
                    }
                }
            }
            Op::Sub => {
                let a = match prompt_matrix(
                    reader,
                    out,
                    "Matrix A",
                    DimensionConstraint::None,
                    last_result.as_ref(),
                )? {
                    PromptOutcome::Value(m) => m,
                    PromptOutcome::Cancelled => {
                        writeln!(out, "Cancelled.")?;
                        continue;
                    }
                    PromptOutcome::Eof => break,
                };
                let b = match prompt_matrix(
                    reader,
                    out,
                    "Matrix B",
                    DimensionConstraint::Exact(a.rows(), a.cols()),
                    last_result.as_ref(),
                )? {
                    PromptOutcome::Value(m) => m,
                    PromptOutcome::Cancelled => {
                        writeln!(out, "Cancelled.")?;
                        continue;
                    }
                    PromptOutcome::Eof => break,
                };
                match a.sub(&b) {
                    Ok(res) => Some(res),
                    Err(e) => {
                        writeln!(out, "Error: {e}")?;
                        None
                    }
                }
            }
            Op::Mul => {
                let a = match prompt_matrix(
                    reader,
                    out,
                    "Matrix A",
                    DimensionConstraint::None,
                    last_result.as_ref(),
                )? {
                    PromptOutcome::Value(m) => m,
                    PromptOutcome::Cancelled => {
                        writeln!(out, "Cancelled.")?;
                        continue;
                    }
                    PromptOutcome::Eof => break,
                };
                let b = match prompt_matrix(
                    reader,
                    out,
                    "Matrix B",
                    DimensionConstraint::RowsEqual(a.cols()),
                    last_result.as_ref(),
                )? {
                    PromptOutcome::Value(m) => m,
                    PromptOutcome::Cancelled => {
                        writeln!(out, "Cancelled.")?;
                        continue;
                    }
                    PromptOutcome::Eof => break,
                };
                match a.mul(&b) {
                    Ok(res) => Some(res),
                    Err(e) => {
                        writeln!(out, "Error: {e}")?;
                        None
                    }
                }
            }
            Op::Scale => {
                let k = match prompt_scalar(reader, out)? {
                    PromptOutcome::Value(v) => v,
                    PromptOutcome::Cancelled => {
                        writeln!(out, "Cancelled.")?;
                        continue;
                    }
                    PromptOutcome::Eof => break,
                };
                let a = match prompt_matrix(
                    reader,
                    out,
                    "Matrix A",
                    DimensionConstraint::None,
                    last_result.as_ref(),
                )? {
                    PromptOutcome::Value(m) => m,
                    PromptOutcome::Cancelled => {
                        writeln!(out, "Cancelled.")?;
                        continue;
                    }
                    PromptOutcome::Eof => break,
                };
                match a.scale(k) {
                    Ok(res) => Some(res),
                    Err(e) => {
                        writeln!(out, "Error: {e}")?;
                        None
                    }
                }
            }
            Op::Transpose => {
                let a = match prompt_matrix(
                    reader,
                    out,
                    "Matrix A",
                    DimensionConstraint::None,
                    last_result.as_ref(),
                )? {
                    PromptOutcome::Value(m) => m,
                    PromptOutcome::Cancelled => {
                        writeln!(out, "Cancelled.")?;
                        continue;
                    }
                    PromptOutcome::Eof => break,
                };
                Some(a.transpose())
            }
        };

        if let Some(res) = computed {
            writeln!(out)?;
            writeln!(out, "Result ({}x{}):", res.rows(), res.cols())?;
            writeln!(out, "{res}")?;
            last_result = Some(res);
        }
    }

    Ok(())
}
