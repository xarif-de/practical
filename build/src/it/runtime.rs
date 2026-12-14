//! The server stays responsive while a request computes: a view's expansion runs on tokio's blocking pool
//! (`events::offload`), so even one async worker (production: CPU limit 1000m) answers /healthz meanwhile.

use crate::testkit::{TestApp, vevent};
use std::io::{Read, Write};
use std::time::Instant;

/// A view expanding three series `ical::skip_ahead` cannot shorten (MINUTELY with BYDAY since 2000: each runs up to
/// `ical::EXPAND_BUDGET`), served on a real socket by a runtime with ONE worker; /healthz asked back to back from OS
/// threads meanwhile. The old code expanded on the worker: every probe waited for the whole view.
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn healthz_answers_during_a_heavy_view() {
    let app = TestApp::new().await;
    app.user("alice", "Alice").await;
    let cal = app.calendar("alice", "S", "#336699", &["VEVENT"]).await;
    for n in 0..3 {
        let id = format!("m{n}");
        app.put_ics("alice", &cal, &id, &vevent(&id, "Minute", "DTSTART:20000101T000000Z\nDTEND:20000101T000030Z\nRRULE:FREQ=MINUTELY;BYDAY=MO,TU,WE,TH,FR,SA,SU")).await;
    }
    let cookie = app.login("alice").await.cookie_header();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let router = app.router.clone();
    let srv = tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let get = move |path: &str, cookie: &str| -> (f64, String) {
        let t = Instant::now();
        let mut s = std::net::TcpStream::connect(addr).unwrap();
        write!(s, "GET {path} HTTP/1.1\r\nHost: localhost\r\nAccept: application/json\r\nCookie: {cookie}\r\nConnection: close\r\n\r\n").unwrap();
        let mut b = String::new();
        s.read_to_string(&mut b).unwrap();
        (t.elapsed().as_secs_f64() * 1e3, b.lines().next().unwrap_or("").to_string())
    };
    let (heavy_ms, worst, n) = tokio::task::spawn_blocking(move || {
        let done = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let d2 = done.clone();
        let heavy = std::thread::spawn(move || {
            let r = get("/api/events?start=2026-12-14&end=2026-12-15", &cookie);
            d2.store(true, std::sync::atomic::Ordering::SeqCst);
            r
        });
        let (mut worst, mut n) = (0f64, 0usize);
        while !done.load(std::sync::atomic::Ordering::SeqCst) {
            let (ms, st) = get("/healthz", "");
            assert!(st.contains("200"), "healthz: {st}");
            worst = worst.max(ms);
            n += 1;
        }
        let (ms, st) = heavy.join().unwrap();
        assert!(st.contains("200"), "view: {st}");
        (ms, worst, n)
    })
    .await
    .unwrap();
    srv.abort();
    eprintln!("view {heavy_ms:.0} ms; /healthz worst {worst:.0} ms over {n} probes");
    assert!(heavy_ms > 200.0, "the view is not heavy enough to prove anything: {heavy_ms:.0} ms");
    assert!(worst < 200f64.max(heavy_ms / 4.0), "/healthz waited {worst:.0} ms behind a {heavy_ms:.0} ms view");
}
