use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::time::Duration;

use chrono::Local;
use clap::Parser;
use notify::event::{CreateKind, ModifyKind, RemoveKind, RenameMode};
use notify::{
    Config, Event, EventKind, PollWatcher, RecommendedWatcher, RecursiveMode, Watcher,
};

#[derive(Debug, Parser)]
#[command(
    name = "directory-watcher",
    version,
    about = "Watch a directory recursively and print timestamped filesystem events."
)]
struct Cli {
    /// Directory path to watch recursively
    #[arg(value_name = "PATH", default_value = ".")]
    path: PathBuf,

    /// Prefer polling mode instead of native filesystem notifications
    #[arg(long)]
    poll: bool,

    /// Debounce / polling interval in milliseconds
    #[arg(long, value_name = "MILLISECONDS", default_value_t = 500)]
    debounce_ms: u64,
}

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let cli = Cli::parse();

    if cli.debounce_ms == 0 {
        return Err("--debounce-ms must be greater than 0".to_string());
    }

    let watched_path = normalize_path(&cli.path)?;

    if !watched_path.exists() {
        return Err(format!(
            "path does not exist: {}",
            watched_path.to_string_lossy()
        ));
    }

    if !watched_path.is_dir() {
        return Err(format!(
            "path is not a directory: {}",
            watched_path.to_string_lossy()
        ));
    }

    println!("Starting directory watcher");
    println!("  Path: {}", watched_path.to_string_lossy());
    println!(
        "  Mode: {}",
        if cli.poll {
            "polling"
        } else {
            "native notifications"
        }
    );
    println!("  Debounce: {} ms", cli.debounce_ms);
    println!("  Recursive: true");
    println!("Press Ctrl+C to stop.\n");

    let (tx, rx) = channel();
    let config = Config::default().with_poll_interval(Duration::from_millis(cli.debounce_ms));

    let mut watcher = create_watcher(cli.poll, tx, config)
        .map_err(|error| format!("failed to initialize watcher: {error}"))?;

    watcher
        .watch(&watched_path, RecursiveMode::Recursive)
        .map_err(|error| {
            format!(
                "failed to watch {}: {error}",
                watched_path.to_string_lossy()
            )
        })?;

    loop {
        match rx.recv() {
            Ok(Ok(event)) => print_event(&event),
            Ok(Err(error)) => eprintln!("[{}] watch error: {}", timestamp(), error),
            Err(error) => {
                return Err(format!("watch channel closed unexpectedly: {error}"));
            }
        }
    }
}

fn create_watcher(
    poll: bool,
    tx: std::sync::mpsc::Sender<notify::Result<Event>>,
    config: Config,
) -> notify::Result<Box<dyn Watcher>> {
    if poll {
        PollWatcher::new(tx, config).map(|watcher| Box::new(watcher) as Box<dyn Watcher>)
    } else {
        RecommendedWatcher::new(tx, config).map(|watcher| Box::new(watcher) as Box<dyn Watcher>)
    }
}

fn normalize_path(path: &Path) -> Result<PathBuf, String> {
    std::fs::canonicalize(path)
        .map_err(|error| format!("failed to resolve path {}: {error}", path.to_string_lossy()))
}

fn print_event(event: &Event) {
    let kind = describe_event_kind(&event.kind);
    let paths = if event.paths.is_empty() {
        "<no path>".to_string()
    } else {
        event
            .paths
            .iter()
            .map(|path| path.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join(" -> ")
    };

    println!("[{}] {:<10} {}", timestamp(), kind, paths);
}

fn timestamp() -> String {
    Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

fn describe_event_kind(kind: &EventKind) -> &'static str {
    match kind {
        EventKind::Create(CreateKind::Any) | EventKind::Create(_) => "created",
        EventKind::Modify(ModifyKind::Name(RenameMode::Any))
        | EventKind::Modify(ModifyKind::Name(_)) => "renamed",
        EventKind::Modify(ModifyKind::Any) | EventKind::Modify(_) => "modified",
        EventKind::Remove(RemoveKind::Any) | EventKind::Remove(_) => "removed",
        _ => "other",
    }
}