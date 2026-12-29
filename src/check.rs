//! Explicit local integration check for a developer-selected, trusted project.
use crate::{model::*, server};
use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};
pub fn check(args: &[String]) -> Result<()> {
    if args.len() < 4 {
        return Err("usage: --check-project FOLDER PORT [revision] [path]".into());
    }
    let id = 1;
    let p = Project {
        id,
        name: "Integration".into(),
        port: args[3].parse()?,
        root: PathBuf::from(&args[2]),
        path: args.get(5).cloned().unwrap_or("/".into()),
    };
    let count = history(&p, "").ok().and_then(|v| {
        v["commits"].as_array().map(|rows| {
            if rows.iter().any(|r| r["local"].is_boolean()) {
                let ready = rows
                    .iter()
                    .filter(|r| r["local"] == true)
                    .filter_map(|r| r["hash"].as_str())
                    .collect::<Vec<_>>();
                println!("available {}", ready.join(" "));
            }
            rows.len()
        })
    });
    println!("history {count:?}");
    let cfg = Config {
        projects: vec![p.clone()],
        ..Default::default()
    };
    let mut s = server::Session::start(
        &cfg,
        id,
        args.get(4).map(String::as_str).unwrap_or_default(),
    )?;
    let now = Instant::now();
    loop {
        thread::sleep(Duration::from_millis(100));
        match s.tick() {
            Err(e) => {
                eprintln!("{}", s.log());
                return Err(e);
            }
            Ok(true) => println!("{:?} {} {}", now.elapsed(), s.state, s.port),
            _ => (),
        }
        if s.state == "running" {
            break;
        }
    }
    let port = s.port;
    let get = || -> Result<()> {
        let mut sock = TcpStream::connect(("127.0.0.1", port))?;
        sock.set_read_timeout(Some(Duration::from_secs(60)))?;
        write!(
            sock,
            "GET {} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n",
            p.path, port
        )?;
        let mut response = Vec::new();
        sock.read_to_end(&mut response)?;
        let text = String::from_utf8_lossy(&response);
        println!(
            "{} bytes {}",
            text.lines().next().unwrap_or_default(),
            text.len()
        );
        if !text.starts_with("HTTP/1.1 200") {
            return Err("unexpected status".into());
        }
        if let Ok(expected) = std::env::var("WEBDECK_EXPECT") {
            if !text.contains(&expected) {
                return Err("wrong page".into());
            }
        }
        Ok(())
    };
    if let Err(e) = get() {
        eprintln!("{}", s.log());
        return Err(e);
    }
    s.pause()?;
    println!("paused");
    {
        let mut sock = TcpStream::connect(("127.0.0.1", port))?;
        sock.set_read_timeout(Some(Duration::from_millis(350)))?;
        sock.write_all(b"GET / HTTP/1.0\r\n\r\n")?;
        if sock.read(&mut [0u8; 32]).is_ok() {
            return Err("server did not pause".into());
        }
    }
    s.resume();
    get()?;
    if std::env::var_os("WEBDECK_HOLD").is_some() {
        for _ in 0..1800 {
            thread::sleep(Duration::from_millis(100));
            if home().join("end-test").exists() {
                break;
            }
        }
    }
    let owned = s.directory().to_owned();
    drop(s);
    if TcpListener::bind(("127.0.0.1", port)).is_err() {
        return Err("port not released".into());
    }
    if owned.exists() {
        return Err("session not removed".into());
    }
    println!("stopped and cleaned");
    Ok(())
}
