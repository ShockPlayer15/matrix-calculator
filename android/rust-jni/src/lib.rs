use jni::objects::{JClass, JString};
use jni::sys::jstring;
use jni::JNIEnv;
use matrix_calculator::Matrix;
use std::panic::{catch_unwind, AssertUnwindSafe};

const MAX_UI_DIM: usize = 8;

/// Escapes a Rust string safely for inclusion inside a JSON string literal.
fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str(r#"\""#),
            '\\' => out.push_str(r#"\\"#),
            '\n' => out.push_str(r#"\n"#),
            '\r' => out.push_str(r#"\r"#),
            '\t' => out.push_str(r#"\t"#),
            '\x08' => out.push_str(r#"\b"#),
            '\x0c' => out.push_str(r#"\f"#),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn error_json(msg: &str) -> String {
    format!(r#"{{"ok":false,"error":"{}"}}"#, json_escape(msg))
}

fn format_json_number(v: f64) -> String {
    if !v.is_finite() || v == 0.0 {
        return "0".to_string();
    }
    format!("{v}")
}

/// Evaluates a JSON calculation request using the core Rust `Matrix` engine.
pub fn calculate_response_json(request_json: &str) -> String {
    match matrix_calculator::web::calculate_json(request_json) {
        Ok(json) => json,
        Err(err) => error_json(&err),
    }
}

/// Parses raw pasted matrix text into a JSON matrix grid (clamped at 8x8 for mobile UI).
pub fn parse_matrix_response_json(input: &str) -> String {
    let mat = match Matrix::parse(input) {
        Ok(m) => m,
        Err(err) => return error_json(&err.to_string()),
    };

    if mat.rows() > MAX_UI_DIM || mat.cols() > MAX_UI_DIM {
        return error_json(&format!(
            "Matrix is {}x{}; mobile grid supports up to {}x{}.",
            mat.rows(),
            mat.cols(),
            MAX_UI_DIM,
            MAX_UI_DIM
        ));
    }

    let mut out = String::new();
    out.push_str(r#"{"ok":true,"rows":"#);
    out.push_str(&mat.rows().to_string());
    out.push_str(r#","cols":"#);
    out.push_str(&mat.cols().to_string());
    out.push_str(r#","data":["#);
    for r in 0..mat.rows() {
        if r > 0 {
            out.push(',');
        }
        out.push('[');
        for c in 0..mat.cols() {
            if c > 0 {
                out.push(',');
            }
            let val = mat.get(r, c).unwrap_or(0.0);
            out.push_str(&format_json_number(val));
        }
        out.push(']');
    }
    out.push_str("]}");
    out
}

/// Returns the Rust engine version string exposed to Android.
pub fn engine_version_str() -> &'static str {
    "Rust Matrix Engine v0.1.2"
}

fn into_jstring<'local>(env: &mut JNIEnv<'local>, value: &str) -> jstring {
    match env.new_string(value) {
        Ok(s) => s.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_shockplayer15_matrixcalculator_NativeEngine_calculateJson<
    'local,
>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    request: JString<'local>,
) -> jstring {
    let response = catch_unwind(AssertUnwindSafe(|| {
        let input: String = match env.get_string(&request) {
            Ok(java_str) => java_str.into(),
            Err(err) => return error_json(&format!("JNI string read error: {err}")),
        };
        calculate_response_json(&input)
    }))
    .unwrap_or_else(|_| error_json("Internal Rust engine panic"));

    into_jstring(&mut env, &response)
}

#[no_mangle]
pub extern "system" fn Java_com_shockplayer15_matrixcalculator_NativeEngine_parseMatrixJson<
    'local,
>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    input_jstr: JString<'local>,
) -> jstring {
    let response = catch_unwind(AssertUnwindSafe(|| {
        let input: String = match env.get_string(&input_jstr) {
            Ok(java_str) => java_str.into(),
            Err(err) => return error_json(&format!("JNI string read error: {err}")),
        };
        parse_matrix_response_json(&input)
    }))
    .unwrap_or_else(|_| error_json("Internal Rust engine panic"));

    into_jstring(&mut env, &response)
}

#[no_mangle]
pub extern "system" fn Java_com_shockplayer15_matrixcalculator_NativeEngine_engineVersion<
    'local,
>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    let ver = catch_unwind(AssertUnwindSafe(engine_version_str)).unwrap_or("Rust Matrix Engine");
    into_jstring(&mut env, ver)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculate_response_handles_all_ops_and_errors() {
        let add = calculate_response_json(r#"{"op":"add","a":[[1,2],[3,4]],"b":[[5,6],[7,8]]}"#);
        assert!(add.contains(r#""ok":true"#));
        assert!(add.contains(r#""data":[[6,8],[10,12]]"#));

        let sub = calculate_response_json(r#"{"op":"sub","a":[[5,6],[7,8]],"b":[[1,2],[3,4]]}"#);
        assert!(sub.contains(r#""data":[[4,4],[4,4]]"#));

        let mul = calculate_response_json(
            r#"{"op":"mul","a":[[1,2,3],[4,5,6]],"b":[[7,8],[9,10],[11,12]]}"#,
        );
        assert!(mul.contains(r#""data":[[58,64],[139,154]]"#));

        let scale = calculate_response_json(r#"{"op":"scale","scalar":2.5,"a":[[2,-4]]}"#);
        assert!(scale.contains(r#""data":[[5,-10]]"#));

        let trans = calculate_response_json(r#"{"op":"transpose","a":[[1,2,3],[4,5,6]]}"#);
        assert!(trans.contains(r#""rows":3,"cols":2"#));
        assert!(trans.contains(r#""data":[[1,4],[2,5],[3,6]]"#));

        let mismatch = calculate_response_json(r#"{"op":"add","a":[[1,2]],"b":[[1],[2]]}"#);
        assert!(mismatch.contains(r#""ok":false"#));
        assert!(mismatch.contains("incompatible dimensions for addition"));

        let bad_json = calculate_response_json("{oops");
        assert!(bad_json.contains(r#""ok":false"#));
    }

    #[test]
    fn parse_matrix_response_handles_valid_oversize_and_invalid() {
        let ok = parse_matrix_response_json("[1, 2, 3; 4, 5, 6]");
        assert_eq!(
            ok,
            r#"{"ok":true,"rows":2,"cols":3,"data":[[1,2,3],[4,5,6]]}"#
        );

        let too_big = parse_matrix_response_json("1 2 3 4 5 6 7 8 9");
        assert!(too_big.contains(r#""ok":false"#));
        assert!(too_big.contains("up to 8x8"));

        let invalid = parse_matrix_response_json("1 x; 2 3");
        assert!(invalid.contains(r#""ok":false"#));
        assert!(invalid.contains("failed to parse number"));
    }

    #[test]
    fn engine_version_matches_release() {
        assert_eq!(engine_version_str(), "Rust Matrix Engine v0.1.2");
    }
}
