//! Command line entry point for the nonce gap tracker.

use std::env;
use std::fs::File;
use std::io::{BufReader, Write};
use std::process::ExitCode;

use nonce_tracker::{jsonl, Tracker};

fn usage() -> &'static str {
    "usage: nonces <txs.jsonl> [--address 0xabc]\n"
}

fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(code) => code,
        Err(message) => {
            let mut stderr = std::io::stderr();
            let _ = writeln!(stderr, "error: {message}");
            let _ = stderr.write_all(usage().as_bytes());
            ExitCode::from(2)
        }
    }
}

fn run(args: Vec<String>) -> Result<ExitCode, String> {
    let mut path: Option<String> = None;
    let mut address: Option<String> = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--address" => {
                index += 1;
                let value = args.get(index).ok_or("--address needs a value")?;
                address = Some(value.clone());
            }
            flag if flag.starts_with("--") => return Err(format!("unknown flag {flag}")),
            value => {
                if path.replace(value.to_string()).is_some() {
                    return Err("only one log path is accepted".to_string());
                }
            }
        }
        index += 1;
    }

    let path = path.ok_or("missing log path")?;
    let file = File::open(&path).map_err(|err| format!("{path}: {err}"))?;
    let records = jsonl::read_records(BufReader::new(file)).map_err(|err| err.to_string())?;

    let mut tracker = Tracker::new();
    let mut skipped = 0usize;
    for record in records {
        let fields = match record {
            Ok(fields) => fields,
            Err(_) => {
                skipped += 1;
                continue;
            }
        };
        let (Some(addr), Some(raw_nonce)) = (fields.get("address"), fields.get("nonce")) else {
            skipped += 1;
            continue;
        };
        let Ok(nonce) = raw_nonce.parse::<u64>() else {
            skipped += 1;
            continue;
        };
        if let Some(filter) = address.as_deref() {
            if addr != filter {
                continue;
            }
        }
        tracker.record(addr, nonce);
    }

    let reports = match address.as_deref() {
        Some(filter) => tracker.report(filter).into_iter().collect::<Vec<_>>(),
        None => tracker.reports(),
    };

    let mut stdout = std::io::stdout().lock();
    if reports.is_empty() {
        match address.as_deref() {
            Some(filter) => {
                let _ = writeln!(stdout, "no records for {filter}");
            }
            None => {
                let _ = writeln!(stdout, "log contained no usable records");
            }
        }
    }
    for report in &reports {
        let _ = writeln!(
            stdout,
            "{} highest={} gaps={} duplicates={}",
            report.address,
            report.highest,
            report.gaps.len(),
            report.duplicates
        );
        for gap in &report.gaps {
            let _ = writeln!(
                stdout,
                "  gap expected={} observed={} missing={}",
                gap.expected,
                gap.observed,
                gap.missing()
            );
        }
    }
    let _ = writeln!(
        stdout,
        "accounts={} gaps={} skipped={}",
        reports.len(),
        tracker.gap_count(),
        skipped
    );
    Ok(ExitCode::SUCCESS)
}
