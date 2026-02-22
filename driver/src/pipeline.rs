// driver/src/pipeline.rs
use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::cli::{ColorWhen, Mode, Options};
use crate::format::Paint;

pub fn run(opt: Options) -> Result<(), String> {
    let paint = Paint::new(opt.color);

    let output = opt.output.clone().unwrap_or_else(|| {
        if opt.mode == Mode::Exe {
            PathBuf::from("a.out")
        } else {
            crate::cli::default_output_for(&opt.inputs[0], opt.mode)
        }
    });

    println!("{}", paint.hdr("dclang 0.1.0 — DecentClang Compiler"));
    println!();

    let total = Instant::now();
    let mut timings: Vec<(&'static str, Duration)> = Vec::new();

    let mut stage = |name: &'static str, ms: u64| {
        let s = Instant::now();
        std::thread::sleep(Duration::from_millis(ms));
        let d = s.elapsed();
        timings.push((name, d));
        println!(
            "  {:<12} {}",
            name,
            paint.dim(&format!("{:.2} ms", d.as_secs_f64() * 1000.0))
        );
    };

    stage("Lexing", 12);
    stage("Parsing", 14);

    if std::env::var("DCLANG_FAKE_ERROR").is_ok() {
        println!();
        eprintln!("{} {}", paint.err("error:"), "mismatched types");
        eprintln!("  --> {}:{}", "examples/broken.oat", "12:15");
        eprintln!("   |");
        eprintln!("12 |     return x + true;");
        eprintln!(
            "   |               {}",
            paint.caret("^^^^^ expected `int`, found `bool`")
        );
        eprintln!(
            "{} {}",
            paint.note("note:"),
            "try converting `true` to an integer"
        );
        return Err("compilation failed".into());
    }

    stage("Typecheck", 16);
    stage("Lowering", 10);
    stage("Codegen", 18);

    let total_d = total.elapsed();

    if opt.timings {
        println!();
        println!("{}", paint.hdr("Stage Timings"));
        println!(
            "  {:<12} {}",
            "Total",
            paint.dim(&format!("{:.2} ms", total_d.as_secs_f64() * 1000.0))
        );
    }

    if opt.verbose {
        println!();
        eprintln!("{} {}", paint.note("note:"), "verbose mode enabled");
        eprintln!(
            "{} {}",
            paint.note("note:"),
            format!("mode={:?} output={}", opt.mode, output.display())
        );
        if opt.emit_ir || opt.emit_asm || opt.out_dir.is_some() {
            eprintln!(
                "{} {}",
                paint.note("note:"),
                format!(
                    "artifacts: emit_ir={} emit_asm={} out_dir={}",
                    opt.emit_ir,
                    opt.emit_asm,
                    opt.out_dir
                        .as_ref()
                        .map(|p| p.display().to_string())
                        .unwrap_or_else(|| "<none>".into())
                )
            );
        }
    }

    println!();
    println!("{} {}", paint.ok("✔"), paint.ok("Compilation succeeded."));

    if opt.mode == Mode::Obj {
        println!("{}", paint.dim(&format!("output: {}", output.display())));
    } else if opt.mode == Mode::Asm {
        println!("{}", paint.dim(&format!("output: {}", output.display())));
    } else {
        println!("{}", paint.dim(&format!("output: {}", output.display())));
    }

    Ok(())
}
