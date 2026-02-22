// driver/src/cli.rs
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Exe,
    Obj,
    Asm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorWhen {
    Auto,
    Always,
    Never,
}

#[derive(Debug)]
pub struct Options {
    pub mode: Mode,
    pub output: Option<PathBuf>,
    pub inputs: Vec<PathBuf>,
    pub include_dirs: Vec<String>,
    pub defines: Vec<String>,
    pub lib_dirs: Vec<String>,
    pub libs: Vec<String>,
    pub verbose: bool,
    pub timings: bool,
    pub help: bool,
    pub version: bool,
    pub color: ColorWhen,
    pub emit_ir: bool,
    pub emit_asm: bool,
    pub out_dir: Option<PathBuf>,
}

pub fn print_version() {
    println!("dclang 0.1.0");
}

pub fn default_output_for(input: &Path, mode: Mode) -> PathBuf {
    let stem = input.file_stem().unwrap_or_default().to_string_lossy();
    match mode {
        Mode::Obj => PathBuf::from(format!("{stem}.o")),
        Mode::Asm => PathBuf::from(format!("{stem}.s")),
        Mode::Exe => PathBuf::from("a.out"),
    }
}

pub fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut opt = Options {
        mode: Mode::Exe,
        output: None,
        inputs: vec![],
        include_dirs: vec![],
        defines: vec![],
        lib_dirs: vec![],
        libs: vec![],
        verbose: false,
        timings: false,
        help: false,
        version: false,
        color: ColorWhen::Auto,
        emit_ir: false,
        emit_asm: false,
        out_dir: None,
    };

    let mut i = 1;
    while i < args.len() {
        let a = &args[i];

        match a.as_str() {
            "--help" | "-h" => {
                opt.help = true;
            }
            "--version" => {
                opt.version = true;
            }
            "-v" => opt.verbose = true,
            "--time" | "--timings" => opt.timings = true,
            "-c" => opt.mode = Mode::Obj,
            "-S" => opt.mode = Mode::Asm,
            "--emit-ir" => opt.emit_ir = true,
            "--emit-asm" => opt.emit_asm = true,
            "--color" => {
                i += 1;
                if i >= args.len() {
                    return Err("expected value after --color (auto|always|never)".into());
                }
                opt.color = match args[i].as_str() {
                    "auto" => ColorWhen::Auto,
                    "always" => ColorWhen::Always,
                    "never" => ColorWhen::Never,
                    _ => return Err("invalid --color value (auto|always|never)".into()),
                };
            }
            "--out-dir" => {
                i += 1;
                if i >= args.len() {
                    return Err("expected dir after --out-dir".into());
                }
                opt.out_dir = Some(PathBuf::from(&args[i]));
            }
            "-o" => {
                i += 1;
                if i >= args.len() {
                    return Err("expected filename after -o".into());
                }
                opt.output = Some(PathBuf::from(&args[i]));
            }
            _ if a.starts_with("-I") => {
                let val = if a.len() > 2 {
                    a[2..].to_string()
                } else {
                    i += 1;
                    if i >= args.len() {
                        return Err("expected dir after -I".into());
                    }
                    args[i].clone()
                };
                opt.include_dirs.push(val);
            }
            _ if a.starts_with("-D") => {
                let val = if a.len() > 2 {
                    a[2..].to_string()
                } else {
                    String::new()
                };
                if val.is_empty() {
                    return Err("expected macro after -D".into());
                }
                opt.defines.push(val);
            }
            _ if a.starts_with("-L") => {
                let val = if a.len() > 2 {
                    a[2..].to_string()
                } else {
                    i += 1;
                    if i >= args.len() {
                        return Err("expected dir after -L".into());
                    }
                    args[i].clone()
                };
                opt.lib_dirs.push(val);
            }
            _ if a.starts_with("-l") => {
                let val = if a.len() > 2 {
                    a[2..].to_string()
                } else {
                    String::new()
                };
                if val.is_empty() {
                    return Err("expected lib name after -l".into());
                }
                opt.libs.push(val);
            }
            _ if a.starts_with('-') => {}
            _ => opt.inputs.push(PathBuf::from(a)),
        }

        i += 1;
    }

    if opt.help || opt.version {
        return Ok(opt);
    }

    if opt.inputs.is_empty() {
        return Err("no input files".into());
    }
    if opt.inputs.len() > 1 && opt.mode != Mode::Exe {
        return Err("multiple inputs supported only in default (link) mode for now".into());
    }

    Ok(opt)
}

pub fn print_help(color: &ColorWhen) {
    use crate::format::{Paint, Table};

    let paint = Paint::new(*color);
    let mut t = Table::new(24);

    println!();
    println!("{}", paint.hdr("Usage:"));
    println!(
        "  {} {}",
        paint.cmd("dclang"),
        paint.dim("[OPTIONS] <input.c>...")
    );
    println!();

    println!("{}", paint.hdr("Modes:"));
    t.row(
        paint.flag("(default)"),
        "Compile + link to an executable (a.out)",
    );
    t.row(paint.flag("-c"), "Compile only; emit object file (.o)");
    t.row(paint.flag("-S"), "Compile only; emit assembly (.s)");
    print!("{t}");
    println!();

    println!("{}", paint.hdr("Options:"));
    let mut o = Table::new(24);
    o.row(paint.flag("-o <file>"), "Write output to <file>");
    o.row(paint.flag("-I <dir>"), "Add include directory");
    o.row(paint.flag("-D <name[=val]>"), "Define macro");
    o.row(paint.flag("-L <dir>"), "Add library search directory");
    o.row(paint.flag("-l <name>"), "Link with library");
    o.row(paint.flag("-v"), "Verbose output");
    o.row(paint.flag("--time"), "Print stage timings");
    o.row(
        paint.flag("--emit-ir"),
        "Emit intermediate representation (stub)",
    );
    o.row(paint.flag("--emit-asm"), "Emit assembly output (stub)");
    o.row(
        paint.flag("--out-dir <dir>"),
        "Write emitted artifacts into <dir>",
    );
    o.row(
        paint.flag("--color <when>"),
        "Coloring (auto, always, never)",
    );
    o.row(paint.flag("--help"), "Print help");
    o.row(paint.flag("--version"), "Print version info");
    print!("{o}");
    println!();

    println!("{}", paint.hdr("Examples:"));
    println!(
        "  {} {}",
        paint.cmd("dclang"),
        paint.dim("examples/fact.oat")
    );
    println!(
        "  {} {}",
        paint.cmd("dclang --time"),
        paint.dim("examples/fact.oat")
    );
    println!(
        "  {} {}",
        paint.cmd("dclang -c"),
        paint.dim("examples/fact.oat -o fact.o")
    );
    println!(
        "  {} {}",
        paint.cmd("dclang -S"),
        paint.dim("examples/fact.oat -o fact.s")
    );
    println!(
        "  {} {}",
        paint.cmd("dclang -v"),
        paint.dim("examples/fact.oat")
    );
    println!(
        "  {} {}",
        paint.cmd("DCLANG_FAKE_ERROR=1 dclang"),
        paint.dim("examples/broken.oat")
    );
    println!();
}
