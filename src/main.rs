use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "trainer",
    version,
    about = "Offline browser-based training framework"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run the local training app
    Local,
    /// Validate one or more module paths
    Validate {
        #[arg(required = true)]
        paths: Vec<PathBuf>,
    },
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Command::Local => println!("not yet implemented"),
        Command::Validate { paths } => {
            let mut failed = false;
            for path in &paths {
                let r = trainer::validate::validate_module(path);
                for d in &r.diagnostics {
                    println!("{d}");
                }
                if r.diagnostics.is_empty() {
                    let id = r.module_id.as_deref().unwrap_or("?");
                    println!("ok: {id} — {} lessons", r.lessons_checked);
                } else {
                    println!("{} problems", r.diagnostics.len());
                    failed = true;
                }
            }
            if failed {
                std::process::exit(1);
            }
        }
    }
}
