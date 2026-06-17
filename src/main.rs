use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080").expect("REASON");
    println!("listening on {}", listener.local_addr().unwrap());
    loop {
        let (steam, soc_addr) = listener.accept().unwrap();
        println!("new connection {}", soc_addr);
        handle_connection(steam);
    }
}

#[derive(Debug)]
struct StatusLine {
    version: String,
    method: String,
    path: String,
}

impl StatusLine {
    fn new() -> StatusLine {
        StatusLine {
            version: String::new(),
            method: String::new(),
            path: String::new(),
        }
    }
}

fn handle_connection(mut stream: TcpStream) {
    let mut content = Vec::new();
    let mut status_line = StatusLine::new();
    let mut headers: HashMap<&str, &str> = HashMap::new();
    let mut body: Vec<u8> = Vec::new();
    let mut buf = [0; 1024];
    let mut search_from = 0;
    loop {
        let n = stream.read(&mut buf).unwrap();
        if n == 0 {
            break;
        }
        content.extend_from_slice(&buf[..n]);

        if let Some(pos) = find_headers_end(&content, search_from) {
            body = content.split_off(pos + 4);
            parse_headers(&content, &mut status_line, &mut headers);
            break;
        }
        search_from += n;
    }
    let content_length = headers["Content-Length"].parse::<usize>().unwrap();

    body.reserve(content_length.saturating_sub(body.len()));

    while body.len() < content_length {
        let n = stream.read(&mut buf).unwrap();
        if n == 0 {
            break;
        }
        body.extend_from_slice(&buf[..n]);
    }
    println!("{:?}", std::str::from_utf8(&body).unwrap());
    let res_headers = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\n\r\n",
        &body.len()
    );
    stream.write_all(res_headers.as_bytes()).unwrap();
    stream.write_all(&body).unwrap();
}

fn find_headers_end(buf: &[u8], search_from: usize) -> Option<usize> {
    let start = search_from.saturating_sub(3);

    for i in start..buf.len().saturating_sub(4) {
        if buf[i] == b'\r' && buf[i + 1] == b'\n' && buf[i + 2] == b'\r' && buf[i + 3] == b'\n' {
            return Some(i);
        }
    }

    None
}

fn parse_headers<'a>(
    content: &'a [u8],
    status_line: &mut StatusLine,
    headers: &mut HashMap<&'a str, &'a str>,
) {
    let content = std::str::from_utf8(&content).unwrap();
    let mut lines = content.split("\r\n");
    let stat_line = lines.next().unwrap();
    let mut tokens = stat_line.split(" ");
    status_line.method = tokens.next().unwrap().to_string();
    status_line.path = tokens.next().unwrap().to_string();
    status_line.version = tokens.next().unwrap().to_string();
    loop {
        let line = lines.next().unwrap();
        if line.len() == 0 {
            break;
        }
        let tokens = line.split_once(":").unwrap();
        let key = tokens.0;
        let value = tokens.1;
        headers.insert(key.trim(), value.trim());
    }

    println!("{:?}", stat_line);
    println!("{:#?}", headers);
}
