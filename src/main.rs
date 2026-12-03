#![warn(clippy::all, nonstandard_style, rust_2018_idioms, unused)]

#[macro_use]
extern crate eyre;

#[macro_use]
extern crate tracing;

use std::path::Path;

use eyre::{Context as _, Report, Result};
use self_update::Status;
use task::Task;
use tokio::{runtime::Builder as RuntimeBuilder, signal};
use util::ArgsResult;
use eyre::{Context as _, ContextCompat as _, Report, Result};

use crate::util::Args;

use self::context::Context;

mod client;
mod config;
mod context;
mod database;
mod export;
mod logging;
mod model;
mod schedule;
mod server;
mod task;
mod util;

fn main() {
    let (args, task) = match Args::parse() {
        ArgsResult::Args(args, task) => (args, Some(task)),
        ArgsResult::Export(json, sql) => {
            if let Err(err) = export_medals(json, sql) {
                eprintln!("{err:?}");
                std::process::exit(1);
            }
            return;
        }
        ArgsResult::Update(res) => {
            match res {
                Ok(Status::Updated(version)) => println!("Updated to version {version}!"),
                Ok(Status::UpToDate(_)) => println!("Already up-to-date!"),
                Err(err) => eprintln!("{err:?}"),
            }
            return;
        }
    };

    let _log_worker_guard = logging::init(args.quiet);

    let runtime = RuntimeBuilder::new_current_thread()
        .enable_all()
        .build()
        .expect("failed to build runtime");

    if let Err(err) = runtime.block_on(async_main(args, task.flatten())) {
        error!(?err, "Critical error in main");
    }
}

fn export_medals(json: Option<String>, sql: Option<String>) -> Result<()> {
    let runtime = RuntimeBuilder::new_current_thread()
        .enable_all()
        .build()
        .context("failed to build export runtime")?;

    runtime.block_on(async {
        let client = client::Client::new();
        let bytes = client.get_user_webpage()
            .await
            .context("failed to request osu! medal page")?;

        let html = String::from_utf8(bytes)
            .context("osu! medal page was not valid UTF-8")?;
        let document = scraper::Html::parse_fragment(&html);
        let divs = scraper::Selector::parse("div").expect("valid selector");

        let initial_data = document
            .select(&divs)
            .find_map(|div| div.value().attr("data-initial-data"))
            .context("could not find osu! achievements data in the page")?;

        let scraped: model::ScrapedUser = serde_json::from_str(initial_data)
            .context("failed to deserialize osu! achievements data")?;

        let json_path = json.unwrap_or_else(|| "medals.json".to_owned());
        let sql_path = sql.unwrap_or_else(|| "medals.sql".to_owned());

        export::write_json(Path::new(&json_path), &scraped.medals)?;
        export::write_sql(Path::new(&sql_path), &scraped.medals)?;

        println!("Exported {} medals to {} and {}", scraped.medals.len(), json_path, sql_path);
        Ok::<(), eyre::Report>(())
    })
}

async fn async_main(mut args: Args, task: Option<Task>) -> Result<()> {
    if let Err(err) = dotenvy::dotenv() {
        println!("No .env file found; normal database tasks require it.");
    }

    config::init(&mut args).context("failed to initialize config")?;

    let ctx = Context::new(args.requests_per_second)
        .await
        .context("failed to create context")?;

    tokio::select! {
        _ = run(ctx, args, task) => {},
        res = signal::ctrl_c() => match res {
            Ok(_) => info!("Received Ctrl+C"),
            Err(err) => error!(err = ?Report::new(err), "Failed to await Ctrl+C"),
        }
    }

    info!("Shutting down");
    Ok(())
}

async fn run(ctx: Context, args: Args, task: Option<Task>) {
    if let Some(task) = task {
        ctx.run_once(task, args).await
    } else {
        ctx.loop_forever(args).await
    }
}
