//! Tests only: a portable child program for the check, direct-run and
//! terminal tests (`tests/check_command.rs`, `tests/check_tool.rs`,
//! `tests/pty.rs`), reached as `env!("CARGO_BIN_EXE_trainer-test-helper")`.
//! It stands in for the `/bin/sh` scripts those tests used, so they run on
//! Windows too. Packages copy only `trainer`; nothing ships this.
//!
//! The arguments are steps, run in order:
//!
//! | Step | Does |
//! |---|---|
//! | `out TEXT` | prints TEXT and a newline on stdout |
//! | `print TEXT` | prints TEXT on stdout, no newline |
//! | `err TEXT` | prints TEXT and a newline on stderr |
//! | `bytes N C` | prints N copies of the character C on stdout |
//! | `lines N PREFIX` | prints `PREFIX0` to `PREFIX<N-1>`, one per line |
//! | `env NAME` | prints NAME's value and a newline, or `<unset>` |
//! | `envdump` | prints every variable as `NAME=VALUE`, one per line |
//! | `cwd` | prints the working folder |
//! | `pidfile PATH` | writes its own process id to PATH |
//! | `sleep MS` | sleeps MS milliseconds |
//! | `echo-stdin` | prints `got:LINE` for each non-empty line read, until end of input or `quit` |
//! | `spawn [ STEPS ]` | starts itself with STEPS, sharing stdout and stderr, and goes on without waiting |
//! | `exit CODE` | exits with CODE |
//!
//! After the last step it exits 0.

use std::io::{BufRead, Write};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    run(&args);
}

fn run(args: &[String]) {
    let mut i = 0;
    let arg = |i: usize| -> &str {
        args.get(i)
            .map(String::as_str)
            .unwrap_or_else(|| fail(&format!("step {} needs an argument", args[i - 1])))
    };
    let number = |i: usize| -> u64 {
        arg(i)
            .parse()
            .unwrap_or_else(|_| fail(&format!("{} is not a number", arg(i))))
    };
    let stdout = std::io::stdout();
    while i < args.len() {
        match args[i].as_str() {
            "out" => {
                println!("{}", arg(i + 1));
                i += 2;
            }
            "print" => {
                print!("{}", arg(i + 1));
                i += 2;
            }
            "err" => {
                eprintln!("{}", arg(i + 1));
                i += 2;
            }
            "bytes" => {
                let n = number(i + 1);
                let c = arg(i + 2).chars().next().unwrap_or('x').to_string();
                let chunk = c.repeat(8192);
                let mut out = stdout.lock();
                let mut left = n as usize;
                while left > 0 {
                    let take = left.min(8192);
                    if out.write_all(&chunk.as_bytes()[..take * c.len()]).is_err() {
                        return;
                    }
                    left -= take;
                }
                i += 3;
            }
            "lines" => {
                let n = number(i + 1);
                let prefix = arg(i + 2);
                let mut out = stdout.lock();
                for k in 0..n {
                    let _ = writeln!(out, "{prefix}{k}");
                }
                i += 3;
            }
            "env" => {
                let name = arg(i + 1);
                match std::env::var_os(name) {
                    Some(v) => println!("{}", v.to_string_lossy()),
                    None => println!("<unset>"),
                }
                i += 2;
            }
            "envdump" => {
                for (k, v) in std::env::vars_os() {
                    println!("{}={}", k.to_string_lossy(), v.to_string_lossy());
                }
                i += 1;
            }
            "cwd" => {
                let dir = std::env::current_dir().unwrap_or_else(|e| fail(&e.to_string()));
                println!("{}", dir.display());
                i += 1;
            }
            "pidfile" => {
                // Written whole then renamed, so a reader never sees it half done.
                let path = std::path::PathBuf::from(arg(i + 1));
                let tmp = path.with_extension("tmp");
                std::fs::write(&tmp, std::process::id().to_string())
                    .and_then(|()| std::fs::rename(&tmp, &path))
                    .unwrap_or_else(|e| fail(&e.to_string()));
                i += 2;
            }
            "sleep" => {
                std::thread::sleep(std::time::Duration::from_millis(number(i + 1)));
                i += 2;
            }
            "echo-stdin" => {
                let _ = stdout.lock().flush();
                for line in std::io::stdin().lock().lines() {
                    let Ok(line) = line else { break };
                    let line = line.trim();
                    if line == "quit" {
                        break;
                    }
                    if !line.is_empty() {
                        println!("got:{line}");
                        let _ = stdout.lock().flush();
                    }
                }
                i += 1;
            }
            "spawn" => {
                if arg(i + 1) != "[" {
                    fail("spawn takes [ STEPS ]");
                }
                let (mut depth, start) = (0usize, i + 2);
                let mut end = start;
                loop {
                    match args.get(end).map(String::as_str) {
                        None => fail("spawn's [ has no ]"),
                        Some("[") => depth += 1,
                        Some("]") if depth == 0 => break,
                        Some("]") => depth -= 1,
                        _ => {}
                    }
                    end += 1;
                }
                let _ = stdout.lock().flush();
                let me = std::env::current_exe().unwrap_or_else(|e| fail(&e.to_string()));
                // Never waited for: the point is a child that outlives this step.
                #[allow(clippy::zombie_processes)]
                std::process::Command::new(me)
                    .args(&args[start..end])
                    .stdin(std::process::Stdio::null())
                    .spawn()
                    .unwrap_or_else(|e| fail(&e.to_string()));
                i = end + 1;
            }
            "exit" => {
                let _ = stdout.lock().flush();
                std::process::exit(number(i + 1) as i32);
            }
            other => fail(&format!("unknown step {other}")),
        }
    }
    let _ = stdout.lock().flush();
}

fn fail(why: &str) -> ! {
    eprintln!("trainer-test-helper: {why}");
    std::process::exit(101)
}
