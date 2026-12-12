use matrix_calculator::cli::{parse_ui_args, UiConfig};
use matrix_calculator::web::MatrixServer;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::thread;

fn with_server_request(raw_req: &str) -> (String, String) {
    let server = MatrixServer::bind("127.0.0.1:0").expect("bind ephemeral port");
    let addr = server.local_addr().expect("local addr");
    let handle = thread::spawn(move || {
        server.accept_one().expect("accept one connection");
    });

    let mut stream = TcpStream::connect(addr).expect("client should connect");
    stream
        .write_all(raw_req.as_bytes())
        .expect("client should write request");
    stream.flush().expect("client should flush");

    let mut response = String::new();
    stream
        .read_to_string(&mut response)
        .expect("client should read response");

    handle.join().expect("server thread should finish cleanly");

    let (headers, body) = response
        .split_once("\r\n\r\n")
        .expect("HTTP response must contain header/body separator");
    (headers.to_string(), body.to_string())
}

#[test]
fn http_get_root_and_health() {
    let (headers, body) = with_server_request("GET / HTTP/1.1\r\nHost: localhost\r\n\r\n");
    assert!(headers.starts_with("HTTP/1.1 200 OK"));
    assert!(headers.contains("Content-Type: text/html; charset=utf-8"));
    assert!(body.contains("<title>Matrix Calculator"));
    assert!(body.contains("/api/calculate"));

    let (headers, body) =
        with_server_request("GET /api/health HTTP/1.1\r\nHost: localhost\r\n\r\n");
    assert!(headers.starts_with("HTTP/1.1 200 OK"));
    assert!(headers.contains("Content-Type: application/json"));
    assert_eq!(body, r#"{"status":"ok","engine":"rust"}"#);
}

#[test]
fn http_post_calculate_all_operations() {
    let server = MatrixServer::bind("127.0.0.1:0").expect("bind server");
    let cases = [
        (
            r#"{"op":"add","a":[[1,2],[3,4]],"b":[[5,6],[7,8]]}"#,
            r#""data":[[6,8],[10,12]]"#,
        ),
        (
            r#"{"op":"sub","a":[[5,6],[7,8]],"b":[[1,2],[3,4]]}"#,
            r#""data":[[4,4],[4,4]]"#,
        ),
        (
            r#"{"op":"mul","a":[[1,2,3],[4,5,6]],"b":[[7,8],[9,10],[11,12]]}"#,
            r#""data":[[58,64],[139,154]]"#,
        ),
        (
            r#"{"op":"scale","scalar":-2,"a":[[1,-2],[0,3]]}"#,
            r#""data":[[-2,4],[0,-6]]"#,
        ),
        (
            r#"{"op":"transpose","a":[[1,2,3],[4,5,6]]}"#,
            r#""data":[[1,4],[2,5],[3,6]]"#,
        ),
    ];

    for (json_body, expected_snippet) in cases {
        let req = format!(
            "POST /api/calculate HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            json_body.len(),
            json_body
        );
        let addr = server.local_addr().unwrap();
        let req_clone = req.clone();
        let client_handle = thread::spawn(move || {
            let mut stream = TcpStream::connect(addr).unwrap();
            stream.write_all(req_clone.as_bytes()).unwrap();
            stream.flush().unwrap();
            let mut resp = String::new();
            stream.read_to_string(&mut resp).unwrap();
            resp
        });

        server.accept_one().unwrap();
        let resp = client_handle.join().unwrap();
        let (headers, body) = resp.split_once("\r\n\r\n").unwrap();
        assert!(headers.starts_with("HTTP/1.1 200 OK"), "headers: {headers}");
        assert!(body.contains(r#""ok":true"#), "body: {body}");
        assert!(body.contains(expected_snippet), "body: {body}");
    }
}

#[test]
fn http_errors_and_status_codes() {
    let mismatch = r#"{"op":"add","a":[[1,2]],"b":[[1],[2]]}"#;
    let req = format!(
        "POST /api/calculate HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\n\r\n{}",
        mismatch.len(),
        mismatch
    );
    let (headers, body) = with_server_request(&req);
    assert!(headers.starts_with("HTTP/1.1 400 Bad Request"));
    assert!(body.contains(r#""ok":false"#));
    assert!(body.contains("incompatible dimensions for addition"));

    let invalid_json = "{not valid json";
    let req = format!(
        "POST /api/calculate HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\n\r\n{}",
        invalid_json.len(),
        invalid_json
    );
    let (headers, body) = with_server_request(&req);
    assert!(headers.starts_with("HTTP/1.1 400 Bad Request"));
    assert!(body.contains(r#""ok":false"#));

    let (headers, _) = with_server_request("GET /missing HTTP/1.1\r\nHost: localhost\r\n\r\n");
    assert!(headers.starts_with("HTTP/1.1 404 Not Found"));

    let (headers, _) =
        with_server_request("GET /api/calculate HTTP/1.1\r\nHost: localhost\r\n\r\n");
    assert!(headers.starts_with("HTTP/1.1 405 Method Not Allowed"));

    let (headers, _) =
        with_server_request("OPTIONS /api/calculate HTTP/1.1\r\nHost: localhost\r\n\r\n");
    assert!(headers.starts_with("HTTP/1.1 204 No Content"));
}

#[test]
fn parse_ui_args_variants() {
    let args = |items: &[&str]| items.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();

    assert_eq!(
        parse_ui_args(&args(&[])),
        Ok(UiConfig {
            host: "127.0.0.1".to_string(),
            port: 8080,
            port_explicit: false,
            open_browser: true,
        })
    );
    assert_eq!(
        parse_ui_args(&args(&["--port", "3000"])),
        Ok(UiConfig {
            host: "127.0.0.1".to_string(),
            port: 3000,
            port_explicit: true,
            open_browser: true,
        })
    );
    assert_eq!(
        parse_ui_args(&args(&["-p", "9090", "--no-open"])),
        Ok(UiConfig {
            host: "127.0.0.1".to_string(),
            port: 9090,
            port_explicit: true,
            open_browser: false,
        })
    );
    assert_eq!(
        parse_ui_args(&args(&["4000"])),
        Ok(UiConfig {
            host: "127.0.0.1".to_string(),
            port: 4000,
            port_explicit: true,
            open_browser: true,
        })
    );
    assert_eq!(
        parse_ui_args(&args(&["--host", "0.0.0.0", "--port=5050", "--no-open"])),
        Ok(UiConfig {
            host: "0.0.0.0".to_string(),
            port: 5050,
            port_explicit: true,
            open_browser: false,
        })
    );

    assert!(parse_ui_args(&args(&["--port", "0"])).is_err());
    assert!(parse_ui_args(&args(&["--port", "abc"])).is_err());
    assert!(parse_ui_args(&args(&["--port"])).is_err());
    assert!(parse_ui_args(&args(&["--unknown"])).is_err());
}
