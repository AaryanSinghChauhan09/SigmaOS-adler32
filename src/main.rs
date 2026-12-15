#![forbid(unsafe_code)]
//! adler32 — Adler-32 checksum tool for SigmaOS.
//!
//! Usage:
//!   adler32 <file>...              Print "<hex>  <file>" per file (cksum style)
//!   adler32 --stdin                Read stdin, print checksum
//!   adler32 -c <file> <hex>        Verify a file against an expected hex
//!   adler32 --verify <sumfile>     Verify lines "<hex>  <file>" (md5sum style)
//!
//! Incremental state, history, and statistics live in Adler32Calculator.

use adler32::{Adler32Calculator, Adler32State};
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;
use std::process::ExitCode;

fn checksum_file(path: &Path) -> io::Result<u32> {
    let mut f = File::open(path)?;
    let mut state = Adler32State::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        state.update(&buf[..n]);
    }
    Ok(state.checksum())
}

fn checksum_stdin() -> io::Result<u32> {
    let mut state = Adler32State::new();
    let mut buf = [0u8; 64 * 1024];
    let stdin = io::stdin();
    let mut lock = stdin.lock();
    loop {
        let n = lock.read(&mut buf)?;
        if n == 0 {
            break;
        }
        state.update(&buf[..n]);
    }
    Ok(state.checksum())
}

const USAGE: &str = "usage: adler32 <file>... | --stdin | -c <file> <hex> | --verify <sumfile>";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }

    match args[0].as_str() {
        "--stdin" => match checksum_stdin() {
            Ok(sum) => {
                println!("{:08x}  -", sum);
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("adler32: stdin: {e}");
                ExitCode::FAILURE
            }
        },
        "-c" => {
            if args.len() < 3 {
                usage();
            }
            match checksum_file(Path::new(&args[1])) {
                Ok(sum) => {
                    let got = format!("{sum:08x}");
                    if got.eq_ignore_ascii_case(&args[2]) {
                        println!("{}: OK", args[1]);
                        ExitCode::SUCCESS
                    } else {
                        println!(
                            "{}: FAILED\nexpected: {}\ngot:      {}",
                            args[1], args[2], got
                        );
                        ExitCode::FAILURE
                    }
                }
                Err(e) => {
                    eprintln!("adler32: {}: {e}", args[1]);
                    ExitCode::FAILURE
                }
            }
        }
        "--verify" => {
            if args.len() < 2 {
                usage();
            }
            let text = match std::fs::read_to_string(&args[1]) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("adler32: {}: {e}", args[1]);
                    return ExitCode::FAILURE;
                }
            };
            let mut ok = true;
            let mut checked = 0u32;
            for line in text.lines() {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                // formats: "<hex>  <file>" or "<hex> *<file>"
                let mut it = line.split_whitespace();
                let Some(sum) = it.next() else { continue };
                let Some(file) = it.next() else { continue };
                let file = file.trim_start_matches('*');
                checked += 1;
                match checksum_file(Path::new(file)) {
                    Ok(got) => {
                        if format!("{got:08x}").eq_ignore_ascii_case(sum) {
                            println!("{file}: OK");
                        } else {
                            println!("{file}: FAILED");
                            ok = false;
                        }
                    }
                    Err(e) => {
                        println!("{file}: FAILED open or read ({e})");
                        ok = false;
                    }
                }
            }
            eprintln!("adler32: {checked} file(s) checked");
            if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        "--help" | "-h" => help(),
        _ => {
            let mut calc = Adler32Calculator::new();
            let mut failed = false;
            for f in &args[..] {
                match checksum_file(Path::new(f)) {
                    Ok(sum) => {
                        let data = std::fs::read(f).unwrap_or_default();
                        calc.calculate(&data);
                        println!("{sum:08x}  {f}");
                    }
                    Err(e) => {
                        eprintln!("adler32: {f}: {e}");
                        failed = true;
                    }
                }
            }
            // exercise history/stats API for embedders
            let _ = calc.get_statistics();
            if failed {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            }
        }
    }
}
