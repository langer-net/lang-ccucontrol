use std::io::{self, BufRead, BufReader};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::process::{Child, Command, Stdio};
use std::thread;

pub const USERNAME: &str = "Admin";
pub const PASSWORD: &str = "devccu";

const HOST: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);
const LAUNCHER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/godevccu");

pub struct DevCcu {
    child: Child,
    xml_rpc: SocketAddr,
    json_rpc: SocketAddr,
    control: SocketAddr,
}

impl DevCcu {
    pub fn start(device_types: &[&str]) -> io::Result<DevCcu> {
        let mut child = Command::new(LAUNCHER)
            .args(["-mode", "openccu", "-host", &HOST.to_string()])
            .args([
                "-xml-rpc-port",
                "0",
                "-json-rpc-port",
                "0",
                "-control-port",
                "0",
            ])
            .args(["-username", USERNAME, "-password", PASSWORD])
            .args(["-devices", &device_types.join(",")])
            .args(["-ports-json", "-"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;

        let stderr = child.stderr.take().expect("stderr is piped");
        thread::spawn(move || {
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                eprintln!("{line}");
            }
        });

        let mut stdout = BufReader::new(child.stdout.take().expect("stdout is piped"));
        let mut line = String::new();
        let ports = match stdout.read_line(&mut line) {
            Ok(0) => Err(io::Error::other(
                "the launcher exited before reporting them; see its stderr output",
            )),
            Ok(_) => parse_ports(&line),
            Err(e) => Err(e),
        };
        let (xml_rpc, json_rpc, control) = match ports {
            Ok(ports) => ports,
            Err(e) => {
                let _ = child.kill();
                let status = child.wait()?;
                return Err(io::Error::other(format!(
                    "godevccu did not report its ports ({status}): {e}"
                )));
            }
        };
        thread::spawn(move || io::copy(&mut stdout, &mut io::sink()));

        Ok(DevCcu {
            child,
            xml_rpc,
            json_rpc,
            control,
        })
    }

    pub fn xml_rpc(&self) -> SocketAddr {
        self.xml_rpc
    }

    pub fn json_rpc(&self) -> SocketAddr {
        self.json_rpc
    }

    pub fn control(&self) -> SocketAddr {
        self.control
    }
}

impl Drop for DevCcu {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn parse_ports(line: &str) -> io::Result<(SocketAddr, SocketAddr, SocketAddr)> {
    let invalid = || {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("bad ports line {line:?}"),
        )
    };
    let body = line
        .trim()
        .strip_prefix('{')
        .and_then(|s| s.strip_suffix('}'))
        .ok_or_else(invalid)?;
    let (mut xml_rpc, mut json_rpc, mut control) = (None, None, None);
    for field in body.split(',') {
        let (key, value) = field.split_once(':').ok_or_else(invalid)?;
        let port: u16 = value.trim().parse().map_err(|_| invalid())?;
        let slot = match key.trim().trim_matches('"') {
            "xmlrpc" => &mut xml_rpc,
            "jsonrpc" => &mut json_rpc,
            "control" => &mut control,
            _ => continue,
        };
        *slot = Some(SocketAddr::new(HOST, port));
    }
    match (xml_rpc, json_rpc, control) {
        (Some(x), Some(j), Some(c)) => Ok((x, j, c)),
        _ => Err(invalid()),
    }
}
