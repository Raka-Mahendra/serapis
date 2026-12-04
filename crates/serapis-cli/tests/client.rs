#![cfg(unix)]

use std::io::{Read, Write};
use std::os::unix::net::UnixListener;
use std::time::{SystemTime, UNIX_EPOCH};

use serapis_agent_protocol::rpc::{Method, Request, Response, encode_response};
use serapis_cli::client::call;

fn unique_socket() -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("serapis-cli-{}-{nanos}.sock", std::process::id()))
}

#[test]
fn call_returns_the_response_from_the_socket() {
    let path = unique_socket();
    let listener = UnixListener::bind(&path).unwrap();

    let expected = Response {
        id: 7,
        ok: true,
        error: None,
        result: Some("\"ready\"".to_owned()),
    };
    let server_response = expected.clone();
    let server_path = path.clone();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut header = [0u8; 4];
        stream.read_exact(&mut header).unwrap();
        let length = u32::from_le_bytes(header) as usize;
        let mut body = vec![0u8; length];
        stream.read_exact(&mut body).unwrap();
        stream
            .write_all(&encode_response(&server_response).unwrap())
            .unwrap();
        std::fs::remove_file(&server_path).ok();
    });

    let request = Request {
        id: 7,
        method: Method::GetStatus,
        params: "{}".to_owned(),
        deadline_ms: 5_000,
    };

    assert_eq!(call(&path, &request).unwrap(), expected);
    server.join().unwrap();
}
