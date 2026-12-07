//! `EchoWing` HTTP alert sink tests against a stand-in server.

#![allow(clippy::unwrap_used, reason = "test helpers fail loudly")]

use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    sync::mpsc,
    thread,
    time::Duration,
};

use serlog::{Entry, Error, Level, Record, Sink, layout::Pattern, sinks::EchoWing};

fn serve(answers: Vec<u16>) -> (String, mpsc::Receiver<(String, String)>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/api/v1/notify", listener.local_addr().unwrap());
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        for status in answers {
            let (stream, _) = listener.accept().unwrap();
            let mut r = BufReader::new(stream.try_clone().unwrap());
            let mut head = String::new();
            let mut len = 0;
            loop {
                let mut line = String::new();
                r.read_line(&mut line).unwrap();
                if line == "\r\n" {
                    break;
                }
                if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    len = v.trim().parse().unwrap();
                }
                head.push_str(&line);
            }
            let mut raw = vec![0; len];
            r.read_exact(&mut raw).unwrap();
            let body = String::from_utf8(raw).unwrap();
            (&stream)
                .write_all(
                    format!(
                        "HTTP/1.1 {status} X\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                    )
                    .as_bytes(),
                )
                .unwrap();
            let _ = tx.send((head, body));
        }
    });
    (url, rx)
}

#[test]
fn sends_batch_and_checks_ready() {
    let (url, got) = serve(vec![200, 200]);
    let ew = EchoWing::new(url)
        .user_id("ops")
        .app_id("demo")
        .channel("mail")
        .channel("qq")
        .connect();
    ew.ready().unwrap();
    let (head, _) = got.recv_timeout(Duration::from_secs(10)).unwrap();
    assert!(head.to_ascii_lowercase().starts_with("get /health"));

    assert!(!ew.enabled(Level::WARN, "x"));
    assert!(ew.enabled(Level::ERROR, "x"));
    assert!(ew.enabled(Level::FATAL, "x"));

    let lay = "{level} {msg}".parse::<Pattern>().unwrap().into();
    let entries = [
        Entry::new(
            Record::new(Level::ERROR, "sync", format_args!("disk full")),
            &lay,
        ),
        Entry::new(
            Record::new(Level::FATAL, "sync", format_args!("mirror stalled")),
            &lay,
        ),
    ];
    ew.emit_batch(&entries).unwrap();
    let (head, body) = got.recv_timeout(Duration::from_secs(10)).unwrap();
    let lower = head.to_ascii_lowercase();
    assert!(lower.starts_with("post /api/v1/notify"));
    assert!(lower.contains("x-userid: ops"));
    assert!(lower.contains("x-appid: demo"));
    assert!(body.contains("\"urgency\":\"urgent\""));
    assert!(body.contains("ERROR disk full"));
}

#[test]
fn tells_retryable_answers_from_refusals() {
    let (url, _) = serve(vec![503, 400]);
    let ew = EchoWing::new(url);
    let lay = Pattern::message().into();
    let e = Entry::new(Record::new(Level::ERROR, "t", format_args!("boom")), &lay);
    assert!(matches!(ew.emit(&e), Err(Error::Other(_))));
    assert!(matches!(ew.emit(&e), Err(Error::Rejected(_))));
}
