#![forbid(unsafe_code)]
//! SigmaOS-networking — endpoint/DNS/connection CLI.
//!
//! Commands:
//!   endpoint <host:port>        parse + display an Endpoint
//!   resolve <name> --addr IP [--addr IP ...]
//!                              resolve via StaticResolver
//!   conn <host:port> [--send N --recv N] [--disconnect]
//!                              drive Connection state machine

use networking::addr::Endpoint;
use networking::conn::Connection;
use networking::dns::{Resolver, StaticResolver};
use std::net::IpAddr;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: networking endpoint|resolve|conn ...");
        return ExitCode::from(2);
    }
    match args[0].as_str() {
        "endpoint" => {
            let Some(s) = args.get(1) else {
                eprintln!("usage: networking endpoint <host:port>");
                return ExitCode::from(2);
            };
            match s.parse::<Endpoint>() {
                Ok(ep) => {
                    println!("host={} port={} display={}", ep.host, ep.port, ep);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "resolve" => {
            let Some(name) = args.get(1) else {
                eprintln!("usage: networking resolve <name> --addr IP [--addr IP ...]");
                return ExitCode::from(2);
            };
            let mut r = StaticResolver::new();
            let mut addrs = Vec::new();
            let mut i = 2;
            while i < args.len() {
                if args[i] == "--addr" {
                    if let Some(ip) = args.get(i + 1) {
                        match ip.parse::<IpAddr>() {
                            Ok(a) => addrs.push(a),
                            Err(_) => {
                                eprintln!("bad ip: {ip}");
                                return ExitCode::from(2);
                            }
                        }
                    }
                    i += 1;
                }
                i += 1;
            }
            r.add(name, addrs);
            match r.resolve(name) {
                Ok(ips) => {
                    for ip in ips {
                        println!("{ip}");
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "conn" => {
            let Some(ep_s) = args.get(1) else {
                eprintln!(
                    "usage: networking conn <host:port> [--send N] [--recv N] [--disconnect]"
                );
                return ExitCode::from(2);
            };
            let ep: Endpoint = match ep_s.parse() {
                Ok(e) => e,
                Err(e) => {
                    eprintln!("bad endpoint: {e}");
                    return ExitCode::from(2);
                }
            };
            let mut c = Connection::new(ep);
            println!("state={}", c.state());
            if let Err(e) = c.connect() {
                eprintln!("connect failed: {e}");
                return ExitCode::FAILURE;
            }
            println!("connected -> {}", c.state());
            let mut send_n = 0u64;
            let mut recv_n = 0u64;
            let mut disconnect = false;
            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "--send" => {
                        send_n = args.get(i + 1).and_then(|s| s.parse().ok()).unwrap_or(0);
                        i += 1;
                    }
                    "--recv" => {
                        recv_n = args.get(i + 1).and_then(|s| s.parse().ok()).unwrap_or(0);
                        i += 1;
                    }
                    "--disconnect" => disconnect = true,
                    other => {
                        eprintln!("unexpected arg: {other}");
                        return ExitCode::from(2);
                    }
                }
                i += 1;
            }
            let chunk = [0x5Au8; 100];
            for _ in 0..send_n {
                if let Err(e) = c.send(&chunk) {
                    eprintln!("send failed: {e}");
                    break;
                }
            }
            let mut rbuf = [0u8; 100];
            for _ in 0..recv_n {
                match c.recv(&mut rbuf) {
                    Ok(0) => break,
                    Ok(_) => {}
                    Err(e) => {
                        eprintln!("recv failed: {e}");
                        break;
                    }
                }
            }
            println!(
                "sent={} recv={} state={}",
                c.bytes_sent(),
                c.bytes_recv(),
                c.state()
            );
            if disconnect {
                match c.disconnect() {
                    Ok(()) => println!("disconnected -> {}", c.state()),
                    Err(e) => {
                        eprintln!("disconnect failed: {e}");
                        return ExitCode::FAILURE;
                    }
                }
            }
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("unknown command: {}", args[0]);
            ExitCode::from(2)
        }
    }
}
