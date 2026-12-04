use base64::Engine;
use serapis_agent_protocol::rpc::{Method, Response};
use serapis_cli::commands::{
    decode_screenshot, launch_request, screenshot_request, status_request,
};

#[test]
fn a_status_request_asks_for_get_status() {
    let request = status_request(1);
    assert_eq!(request.id, 1);
    assert_eq!(request.method, Method::GetStatus);
    assert_eq!(request.params, "{}");
    assert!(request.deadline_ms > 0);
}

#[test]
fn a_launch_request_carries_the_package() {
    let request = launch_request(2, "com.example.app");
    assert_eq!(request.method, Method::LaunchApp);
    let params: serde_json::Value = serde_json::from_str(&request.params).unwrap();
    assert_eq!(params["package"], "com.example.app");
}

#[test]
fn a_screenshot_request_asks_for_the_screenshot() {
    let request = screenshot_request(3);
    assert_eq!(request.method, Method::GetScreenshot);
}

#[test]
fn a_screenshot_response_is_base64_decoded() {
    let png = b"\x89PNG\r\n\x1a\n".to_vec();
    let encoded = base64::engine::general_purpose::STANDARD.encode(&png);
    let result = serde_json::to_string(&encoded).unwrap();
    let response = Response {
        id: 3,
        ok: true,
        error: None,
        result: Some(result),
    };

    assert_eq!(decode_screenshot(&response).unwrap(), png);
}

#[test]
fn an_error_response_is_reported_instead_of_decoded() {
    let response = Response {
        id: 3,
        ok: false,
        error: Some("boom".to_owned()),
        result: None,
    };

    assert_eq!(decode_screenshot(&response).unwrap_err(), "boom");
}
