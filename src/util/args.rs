use clap::{Parser, Subcommand};

use crate::task::Task;

use super::IntHasher;
use std::{collections::HashSet, ops::BitOr};

use eyre::Result;
use self_update::Status;

pub struct Args {
    pub delay: u64,
    pub extras: HashSet<u32, IntHasher>,
    pub interval: u64,
    pub progress: bool,
    pub quiet: bool,
    pub debug: bool,
    pub requests_per_second: u32,
}

pub enum ArgsResult {
    Args(Args, Option<Task>),
    Export(Option<String>, Option<String>),
    Update(Result<Status>),
}

impl Args {
    pub fn parse() -> ArgsResult {
        let ArgsCli {
            extra,
            interval,
            initial_delay,
            progress,
            quiet,
            debug,
            task,
            rate,
            command,
        } = ArgsCli::parse();

        match command {
            Some(ArgCommand::Update) => {
                return ArgsResult::Update(update());
            }
            Some(ArgCommand::ExportMedals { json, sql }) => {
                return ArgsResult::Export(json, sql);
            }
            None => {}
        }

        let task = task.into_iter().reduce(Task::bitor);

        let delay = initial_delay.unwrap_or_else(|| task.is_none() as u64);

        let args = Args {
            delay,
            extras: extra.into_iter().collect(),
            interval,
            progress,
            quiet,
            debug,
            requests_per_second: rate,
        };

        ArgsResult::Args(args, task)
    }
}

#[derive(Parser)]
#[command(author, about = DESCRIPTION, version)]
struct ArgsCli {
    #[arg(short, long, value_name = "USER_ID")]
    extra: Vec<u32>,
    #[arg(short, long, default_value_t = 12, value_name = "HOURS")]
    interval: u64,
    #[arg(long, value_name = "MINUTES")]
    initial_delay: Option<u64>,
    #[arg(short, long, action)]
    progress: bool,
    #[arg(short, long, action)]
    quiet: bool,
    #[arg(long, action)]
    debug: bool,
    #[arg(short, long, default_value_t = 10)]
    rate: u32,
    #[arg(short, long)]
    task: Vec<Task>,
    #[command(subcommand)]
    command: Option<ArgCommand>,
}

#[derive(Subcommand)]
enum ArgCommand {
    /// Export osu! medals locally without requiring an Osekai database.
    ExportMedals {
        /// JSON output path
        #[arg(long, value_name = "PATH")]
        json: Option<String>,
        /// SQL output path
        #[arg(long, value_name = "PATH")]
        sql: Option<String>,
    },
    /// Check for an update and install it
    Update,
}

#[cfg(any(target_os = "windows", target_os = "linux"))]
fn update() -> Result<Status> {
    use eyre::WrapErr;

    #[cfg(target_os = "windows")]
    let target = "x86_64-pc-windows-msvc";

    #[cfg(target_os = "linux")]
    let target = "x86_64-unknown-linux-musl";

    self_update::backends::github::Update::configure()
        .repo_owner("Osekai")
        .repo_name("scripts-rust")
        .bin_name("osekai-scripts")
        .show_download_progress(true)
        .show_output(true)
        .current_version(env!("CARGO_PKG_VERSION"))
        .no_confirm(true)
        .target(target)
        .build()
        .wrap_err("Failed to build update")?
        .update()
        .wrap_err("Failed to apply update")
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn update() -> Result<Status> {
    panic!("Updating is currently only supported on Windows and Linux.")
}

static DESCRIPTION: &str = concat!(
    r#"
Script to gather medal, user, and badge data, process it, and upload it to osekai.

Local medal export:
  export-medals --json medals.json --sql medals.sql

Task values:
  - medals: A full list of medals will be retrieved and uploaded.
  - rarity: Retrieve leaderboard users to calculate medal rarities.
  - ranking: Process all users and upload them.
  - badges: Collect badges of all available users and upload them.

Version: "#,
    env!("CARGO_PKG_VERSION")
);
