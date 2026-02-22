// driver/src/main.rs
mod cli;
mod format;
mod pipeline;

use cli::Options;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    let opt: Options = match cli::parse_args(&args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("dclang: error: {e}");
            eprintln!("run `dclang --help` for usage");
            std::process::exit(2);
        }
    };

    if opt.help {
        cli::print_help(&opt.color);
        return;
    }
    if opt.version {
        cli::print_version();
        return;
    }

    let code = match pipeline::run(opt) {
        Ok(()) => 0,
        Err(_) => 1,
    };
    std::process::exit(code);
}
