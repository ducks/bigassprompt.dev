use bap_core::{Error, OUTPUT, init, load, persist, render};
use clap::{CommandFactory, Parser, Subcommand, error::ErrorKind};
use std::{
    io::{self, Write},
    path::PathBuf,
    process::ExitCode,
};

#[derive(Parser)]
#[command(
    name = "bap",
    version,
    about = "Compose local Markdown skills into BIGASSPROMPT.md"
)]
struct Args {
    /// Select a manifest (default bap.toml in the current directory)
    #[arg(long, global = true)]
    manifest_path: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    /// Create a starter project in this directory
    #[command(after_help = "Example: bap init")]
    Init,
    /// Show validated IDs and paths in compilation order
    #[command(after_help = "Example: bap list --manifest-path examples/bootstrap/bap.toml")]
    List,
    /// Check the manifest and all sources
    #[command(after_help = "Example: bap validate")]
    Validate,
    /// Compile local instructions
    #[command(after_help = "Example: bap build --check")]
    Build {
        /// Print Markdown without writing
        #[arg(long, conflicts_with = "check")]
        stdout: bool,
        /// Fail if output is missing or stale
        #[arg(long)]
        check: bool,
    },
}
fn run(args: Args) -> Result<(), Box<dyn std::error::Error>> {
    let cwd = std::env::current_dir()?;
    if matches!(args.command, Command::Init) {
        if args.manifest_path.is_some() {
            Args::command()
                .error(
                    ErrorKind::ArgumentConflict,
                    "init does not accept --manifest-path",
                )
                .exit()
        }
        init(&cwd)?;
        return Ok(());
    }
    let project = load(&cwd.join(args.manifest_path.unwrap_or_else(|| "bap.toml".into())))?;
    let count = project.skills.len();
    let noun = if count == 1 { "skill" } else { "skills" };
    match args.command {
        Command::Init => unreachable!(),
        Command::List => {
            let mut out = io::stdout().lock();
            for doc in project.skills {
                writeln!(out, "{}\t{}", doc.id, doc.path)?
            }
        }
        Command::Validate => eprintln!("valid project, {count} {noun}"),
        Command::Build { stdout, check } => {
            let data = render(
                &project.name,
                project.description.as_deref(),
                &project.skills,
            );
            if stdout {
                io::stdout().lock().write_all(data.as_bytes())?
            } else {
                let status = persist(&project.root, data.as_bytes(), check)?;
                let action = match status {
                    bap_core::Status::Created => "created",
                    bap_core::Status::Updated => "updated",
                    bap_core::Status::Unchanged => "unchanged",
                };
                eprintln!("{OUTPUT} {action}, {count} {noun}, {} bytes", data.len());
            }
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(Args::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            if matches!(
                e.downcast_ref::<Error>(),
                Some(Error::Missing | Error::Stale)
            ) {
                ExitCode::from(3)
            } else {
                ExitCode::FAILURE
            }
        }
    }
}
