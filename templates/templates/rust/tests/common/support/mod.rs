#![allow(dead_code)]

use std::io::Write;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

pub fn record_test(id: &str) {
    let file = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open("test-rust-record.txt");
    if let Ok(mut file) = file {
        let _ = file.write_all(format!("{id}\n").as_bytes());
    }
}

pub fn httpbin_url() -> String {
    std::env::var("HTTPBIN_URL").unwrap_or_else(|_| "http://localhost:35123".to_string())
}

pub fn test_service_url() -> String {
    std::env::var("API_TEST_SERVICE_URL").unwrap_or_else(|_| "http://localhost:35456".to_string())
}

pub fn unique_id() -> String {
    use std::hash::{BuildHasher, Hasher};
    let hasher = std::collections::hash_map::RandomState::new().build_hasher();
    format!("{:016x}", hasher.finish())
}

pub struct Canned {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl Canned {
    pub fn json(status: u16, body: &str) -> Self {
        Canned {
            status,
            headers: vec![("content-type".to_string(), "application/json".to_string())],
            body: body.to_string(),
        }
    }

    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.headers.retain(|(existing, _)| existing != name);
        self.headers.push((name.to_string(), value.to_string()));
        self
    }
}

pub type RequestLog = Arc<Mutex<Vec<String>>>;

pub async fn serve(responses: Vec<Canned>) -> (String, RequestLog) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let log: RequestLog = Arc::default();
    let seen = log.clone();
    let origin = base.clone();
    tokio::spawn(async move {
        let mut responses = responses.into_iter();
        loop {
            let Ok((mut socket, _)) = listener.accept().await else {
                return;
            };
            let request = read_request(&mut socket).await;
            seen.lock().unwrap().push(request);
            let canned = responses
                .next()
                .unwrap_or_else(|| Canned::json(500, "{}"));
            let body = canned.body.replace("{ORIGIN}", &origin);
            let mut head = format!("HTTP/1.1 {} Status\r\n", canned.status);
            for (name, value) in &canned.headers {
                head.push_str(&format!("{name}: {value}\r\n"));
            }
            head.push_str(&format!(
                "content-length: {}\r\nconnection: close\r\n\r\n",
                body.len()
            ));
            let _ = socket.write_all(head.as_bytes()).await;
            let _ = socket.write_all(body.as_bytes()).await;
            let _ = socket.shutdown().await;
        }
    });
    (base, log)
}

pub async fn read_request(socket: &mut tokio::net::TcpStream) -> String {
    let mut data = Vec::new();
    let mut chunk = [0u8; 8192];
    loop {
        let Ok(read) = socket.read(&mut chunk).await else {
            break;
        };
        if read == 0 {
            break;
        }
        data.extend_from_slice(&chunk[..read]);
        let text = String::from_utf8_lossy(&data);
        let Some(end) = text.find("\r\n\r\n") else {
            continue;
        };
        let expected = text[..end]
            .lines()
            .find_map(|line| {
                let (name, value) = line.split_once(':')?;
                name.eq_ignore_ascii_case("content-length")
                    .then(|| value.trim().parse::<usize>().ok())?
            })
            .unwrap_or(0);
        if data.len() >= end + 4 + expected {
            break;
        }
    }
    String::from_utf8_lossy(&data).into_owned()
}

pub fn request_line(request: &str) -> &str {
    request.lines().next().unwrap_or_default()
}

pub fn request_header<'a>(request: &'a str, name: &str) -> Option<&'a str> {
    request
        .split("\r\n\r\n")
        .next()?
        .lines()
        .skip(1)
        .find_map(|line| {
            let (found, value) = line.split_once(':')?;
            found.eq_ignore_ascii_case(name).then(|| value.trim())
        })
}

pub fn request_body(request: &str) -> &str {
    request.split_once("\r\n\r\n").map_or("", |(_, body)| body)
}
