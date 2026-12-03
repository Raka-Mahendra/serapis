use serapis_agent_protocol::rpc::{Method, Request, Response, decode_request, encode_request};

#[test]
fn a_request_round_trips_with_its_id_and_method() {
    let request = Request {
        id: 7,
        method: Method::LaunchApp,
        params: r#"{"package":"org.example"}"#.to_owned(),
        deadline_ms: 30_000,
    };

    let bytes = encode_request(&request).unwrap();
    let decoded = decode_request(&bytes).unwrap();
    assert_eq!(decoded, request);
}

#[test]
fn a_response_carries_the_same_id_it_answered() {
    let response = Response {
        id: 7,
        ok: false,
        error: Some("package not found".to_owned()),
        result: None,
    };
    let bytes = serapis_agent_protocol::rpc::encode_response(&response).unwrap();
    let decoded = serapis_agent_protocol::rpc::decode_response(&bytes).unwrap();

    assert_eq!(decoded.id, 7);
    assert!(!decoded.ok);
}
