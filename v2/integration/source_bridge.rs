#![forbid(unsafe_code)]
use asolaria_hbi_hbp::{agt, encode_row, parse_row, sha256, sha256_hex, verify_chain, IdxPointer, ReceiptChain};
use gitram_fabric::{admit, coverage, partition, Admission, Partition, Receipt, Unit, WorkKey};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

const PUBLIC_PATH: &str = "/gitram/v2/receipt";
const ORACLE: &str = include_str!(env!("HILBRA_ORACLE_PATH"));

fn private_text(value: &str) -> bool {
    let lower = value.to_lowercase();
    if ORACLE.lines().map(str::trim).filter(|s| !s.is_empty() && !s.starts_with('#'))
        .any(|s| lower.contains(s)) {
        return true;
    }
    let mut digits = 0;
    for ch in value.chars() {
        if ch.is_ascii_digit() {
            digits += 1;
            if digits >= 14 {
                return true;
            }
        } else {
            digits = 0;
        }
    }
    false
}

// Only the exact synthetic fixture is eligible for public serving; deny wins.
// Full digest, not a short AGT prefix, is used as the join key.
fn route(method: &str, path: &str, row: &str, digest: &str) -> (u16, String) {
    if method != "GET" {
        return (405, String::new());
    }
    if private_text(path) || private_text(row) {
        return (403, String::new());
    }
    if digest != sha256_hex(row.as_bytes()) {
        return (503, String::new());
    }
    if path != format!("{PUBLIC_PATH}/{digest}") {
        return (404, String::new());
    }
    (200, row.to_owned())
}

fn invariants(state: &[u8], v: &[hebc::Velocity; hebc::K]) -> [i64; 5] {
    let i = hebc::compute_integer_invariants(state, v);
    [i.mass, i.px, i.py, i.pz, i.energy_2x]
}

// An actual local TCP round trip, using ephemeral port and bounded reads.
fn request<F>(path: &str, handler: F) -> String
where
    F: FnOnce(TcpStream) + Send + 'static,
{
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let worker = thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
        stream.set_write_timeout(Some(Duration::from_secs(10))).unwrap();
        handler(stream);
    });
    let mut client = TcpStream::connect(address).unwrap();
    client.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    client.set_write_timeout(Some(Duration::from_secs(10))).unwrap();
    write!(client, "GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n").unwrap();
    let mut response = String::new();
    client.read_to_string(&mut response).unwrap();
    worker.join().unwrap();
    response
}

#[test]
fn original_sources_join_and_fail_closed() {
    assert!(ORACLE.lines().map(str::trim).filter(|s| !s.is_empty() && !s.starts_with('#')).count() >= 40);
    let grants = admit([0; 5], [0, 0, 0, 20, 0], 0, 0, Admission::Elastic).unwrap();
    assert_eq!(grants, [0, 0, 0, 18, 0]);
    let units = [Unit { id: 0, cost: 1 }];
    assert_eq!(partition(&units, 1, Partition::Balanced).unwrap()[0].units, units);

    let v = hebc::make_velocities();
    let gates = hebc::make_collisions(&v);
    let dest = hebc::make_stream_destinations(&v);
    let mut state = vec![0; hebc::N];
    let mut scratch = vec![0; hebc::N];
    hebc::unpack_room_stubs(&hebc::generate_synthetic_stubs(), &mut state);
    let initial = state.clone();
    let conserved = invariants(&state, &v);
    hebc::step_universe_forward(&mut state, &mut scratch, &gates, &dest, 0);
    assert_eq!(conserved, invariants(&state, &v));
    let forward = state.clone();
    hebc::step_universe_backward(&mut state, &mut scratch, &gates, &dest, 0);
    assert_eq!(state, initial);
    let key = WorkKey {
        namespace: sha256(b"gitram-v2-synthetic-hebc"),
        source: sha256(b"06bcd697a011ebd2a4696220803a1a261f643d22"),
        input: sha256(&initial),
        contract: sha256(b"one-tick-five-invariants-reverse"),
        toolchain: sha256(b"rust-1.81.0"),
        algorithm: sha256(b"hebc-d3q27-canonical"),
        unit: 0,
    };
    let receipt = Receipt { key, output: sha256(&forward) };
    assert_eq!(coverage(&[key], &[receipt]), Ok(()));
    assert!(coverage(&[key], &[receipt, receipt]).is_err());

    let output = sha256_hex(&forward);
    let row = encode_row("GITRAM_SYNTHETIC", &[("channels", &hebc::N.to_string()), ("tick", "1"), ("output_sha256", &output), ("reverse", "PASS"), ("invariants", "PASS")]);
    let (tag, fields) = parse_row(&row);
    assert_eq!(tag, "GITRAM_SYNTHETIC");
    assert!(fields.contains(&("json".to_owned(), "0".to_owned())));
    let mut chain = ReceiptChain::new();
    let sealed = chain.append(&row);
    let anchor = chain.head().to_owned();
    assert!(verify_chain(&[sealed.clone()]));
    assert!(sealed.ends_with(&anchor));
    assert!(!verify_chain(&[format!("{sealed}x")]));
    let prefix = "GITRAM_INDEX|json=0\n";
    let blob = format!("{prefix}{sealed}\n");
    let pointer = IdxPointer { pid: agt(sealed.as_bytes()), off: prefix.len() as u64, len: sealed.len() as u64 };
    let index = pointer.encode();
    let (_, idx_fields) = parse_row(&index);
    assert!(idx_fields.contains(&("pid".to_owned(), pointer.pid.clone())));
    let start = pointer.off as usize;
    let end = start + pointer.len as usize;
    assert_eq!(&blob.as_bytes()[start..end], sealed.as_bytes());

    // Public projection is synthetic only, and still applies both oracle tests.
    let full = sha256_hex(row.as_bytes());
    let path = format!("{PUBLIC_PATH}/{full}");
    assert_eq!(route("GET", &path, &row, &full).0, 200);
    assert_eq!(route("POST", &path, &row, &full).0, 405);
    assert_eq!(route("GET", "/bank/test", &row, &full).0, 403);
    assert_eq!(route("GET", &path, "password=test", &full).0, 403);
    assert_eq!(route("GET", &path, "n=12345678901234", &full).0, 403);
    assert_eq!(route("GET", &path, &row, "wrong").0, 503);
    assert_eq!(route("GET", "/unknown", &row, &full).0, 404);
    let public_row = row.clone();
    let expected_path = path.clone();
    let response = request(&path, move |mut stream| {
        let mut buf = [0; 1024];
        let n = stream.read(&mut buf).unwrap();
        let text = std::str::from_utf8(&buf[..n]).unwrap();
        let mut words = text.split_whitespace();
        let method = words.next().unwrap_or("");
        let target = words.next().unwrap_or("");
        assert_eq!(target, expected_path);
        let (status, body) = route(method, target, &public_row, &full);
        write!(stream, "HTTP/1.1 {status} OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
    });
    assert!(response.starts_with("HTTP/1.1 200"));
    assert_eq!(response.split_once("\r\n\r\n").unwrap().1, row);

    // Also exercise the original HTTP-0 server, not a replacement implementation.
    let response = request("/fabric/catalog", move |stream| {
        hebc::server::handle_client(stream, &forward, 1, &output, conserved[0], conserved[4]).unwrap();
    });
    assert!(response.starts_with("HTTP/1.1 200"));
    assert!(response.contains("json=0"));
    println!("GITRAM_FABRIC|channels={}|ticks=1|reversal=PASS|invariants=5|hbp=PASS|hbi=PASS|hilbra_policy=PASS|http0=PASS|scope=synthetic|json=0", hebc::N);
}
