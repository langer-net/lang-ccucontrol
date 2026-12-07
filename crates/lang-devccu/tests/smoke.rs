use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpStream};

use lang_devccu::{DevCcu, PASSWORD, USERNAME};

const SWSD_TYPE: &str = "<name>TYPE</name><value><string>HmIP-SWSD</string></value>";
const BSM_TYPE: &str = "<name>TYPE</name><value><string>HmIP-BSM</string></value>";

fn http(addr: SocketAddr, method: &str, path: &str, body: &str) -> String {
    let mut stream = TcpStream::connect(addr).unwrap();
    write!(
        stream,
        "{method} {path} HTTP/1.0\r\nHost: {addr}\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
    .unwrap();
    let mut response = Vec::new();
    stream.read_to_end(&mut response).unwrap();
    String::from_utf8_lossy(&response).into_owned()
}

fn list_devices(addr: SocketAddr) -> String {
    let body = r#"<?xml version="1.0"?><methodCall><methodName>listDevices</methodName><params></params></methodCall>"#;
    http(addr, "POST", "/", body)
}

fn login(addr: SocketAddr, username: &str, password: &str) -> String {
    let body = format!(
        r#"{{"jsonrpc":"1.1","id":1,"method":"Session.login","params":{{"username":"{username}","password":"{password}"}}}}"#
    );
    let response = http(addr, "POST", "/api/homematic.cgi", &body);
    assert!(response.starts_with("HTTP/1.0 200 OK"), "{response}");
    let (_, rest) = response
        .split_once(r#""result":""#)
        .unwrap_or_else(|| panic!("no string result in {response}"));
    let (session_id, _) = rest.split_once('"').unwrap();
    session_id.to_owned()
}

#[test]
fn lists_the_loaded_device_type() {
    let ccu = DevCcu::start(&["HmIP-SWSD"]).unwrap();
    let response = list_devices(ccu.xml_rpc());
    assert!(response.starts_with("HTTP/1.0 200 OK"), "{response}");
    assert!(response.contains(SWSD_TYPE), "{response}");
    assert!(!response.contains(BSM_TYPE), "{response}");
}

#[test]
fn json_rpc_accepts_the_fixture_credentials() {
    let ccu = DevCcu::start(&["HmIP-SWSD"]).unwrap();
    assert!(!login(ccu.json_rpc(), USERNAME, PASSWORD).is_empty());
    assert_eq!(login(ccu.json_rpc(), USERNAME, "not-the-password"), "");
}

#[test]
fn control_serves_the_scenario_api() {
    let ccu = DevCcu::start(&["HmIP-SWSD"]).unwrap();
    let response = http(ccu.control(), "GET", "/ports", "");
    assert!(response.starts_with("HTTP/1.0 200 OK"), "{response}");
    let expected = format!(
        r#"{{"jsonrpc":{},"xmlrpc":{}}}"#,
        ccu.json_rpc().port(),
        ccu.xml_rpc().port()
    );
    assert!(response.trim_end().ends_with(&expected), "{response}");
}

#[test]
fn drop_stops_the_server() {
    let ccu = DevCcu::start(&["HmIP-SWSD"]).unwrap();
    let addr = ccu.xml_rpc();
    drop(ccu);
    let err = TcpStream::connect(addr).unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::ConnectionRefused);
}

#[test]
fn two_fixtures_run_side_by_side() {
    let a = DevCcu::start(&["HmIP-SWSD"]).unwrap();
    let b = DevCcu::start(&["HmIP-SWSD"]).unwrap();
    assert!(list_devices(a.xml_rpc()).contains(SWSD_TYPE));
    assert!(list_devices(b.xml_rpc()).contains(SWSD_TYPE));
}
