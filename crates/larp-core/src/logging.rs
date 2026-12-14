//! One tracing setup for every binary.
//!
//! Filter with `LARP_LOG` (falls back to `RUST_LOG`), e.g.
//! `LARP_LOG=larp_loader=trace,info`. A plain release build logs info
//! and above whatever the filter asks for; a build with the `diagnostics`
//! feature can log every level and by default logs the layer's own debug
//! lines too.
//!
//! # Levels
//!
//! - `error`: something failed and has consequences the layer cannot
//!   cover (the device is removed, a call with no fallback fails).
//! - `warn`: something went wrong or is not supported and the layer fell
//!   back in a way that may show (a feature refused, a file missing, a view
//!   left null). Once per kind, with a count if it repeats; never for an
//!   expected event.
//! - `info`, what a release build shows: what is running (build, console,
//!   title, device, the settings and switches in effect, the upscaler),
//!   milestones (the world is running, the title exited), and the periodic
//!   frame line with the presents' timing. A few dozen lines at the start,
//!   then a few lines each report.
//! - `debug`, what a diagnostics build shows: the periodic reports of
//!   counters, once-per-kind notes, the debugging switches' states, and
//!   events that come at most a few hundred times a run.
//! - `trace`: one line per object, call or frame beyond that; shown only
//!   when `LARP_LOG` asks for it.
//!
//! # Form
//!
//! - A message starts with its subject and a colon (`copy queue: ...`,
//!   `pipelines: ...`): the thing it is about, in plain words, not the
//!   module, which the target already names.
//! - Then what happened, in plain words. A report says what it counts and
//!   over what (`per frame`, `since the last line`).
//! - Every number has a label and a unit (`sent 12.3 MB/frame`,
//!   `waited 0.4 ms`); identifiers are fields (`hash=...`).
//! - No history and no commentary: no "as before", run names, or why the
//!   code is as it is. That is for comments.
//! - A count that shows a wrong premise when it is not 0 says `expected 0`.
//! - A long report continues on lines indented two spaces; no line much
//!   past 200 characters.

use tracing_subscriber::EnvFilter;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

/// The most verbose level this build can log.
const CAP: LevelFilter = if cfg!(feature = "diagnostics") {
    LevelFilter::TRACE
} else {
    LevelFilter::INFO
};

/// The filter without `LARP_LOG`: info, and in a diagnostics build the
/// debug lines of the layer's own crates (every target starting `larp`).
const DEFAULT: &str = if cfg!(feature = "diagnostics") {
    "info,larp=debug"
} else {
    "info"
};

// Play sets a separate destination. Only these modules' structured diagnostics
// are included. Skip SDK free text, unrelated game logs and user paths.
struct LimitedLog {
    file: std::fs::File,
    remaining: usize,
}

impl std::io::Write for LimitedLog {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if bytes.len() <= self.remaining {
            self.file.write_all(bytes)?;
            self.remaining -= bytes.len();
        } else if self.remaining > 0 {
            self.remaining = 0;
            self.file.write_all(b"Frame Warp log limit reached.\n")?;
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.file.flush()
    }
}

fn session_log() -> Option<std::sync::Mutex<LimitedLog>> {
    let path = std::env::var_os("LARP_FRAME_WARP_LOG").map(std::path::PathBuf::from)?;
    if !std::env::args_os().nth(1).is_some_and(|arg| arg == "run") {
        return None;
    }
    let file = std::fs::File::create(path).map_err(|err| eprintln!("Frame Warp log unavailable: {err}")).ok()?;
    Some(std::sync::Mutex::new(LimitedLog { file, remaining: 2 * 1024 * 1024 }))
}

pub fn init() {
    use tracing_subscriber::Layer;
    let session = session_log().map(|writer| {
        tracing_subscriber::fmt::layer()
            .with_ansi(false)
            .with_writer(writer)
            .with_filter(tracing_subscriber::filter::filter_fn(|meta| {
                matches!(meta.target(), "larp_gpu::frame_warp" | "larp_gpu::xefg" | "frame_warp_session")
                    && meta.fields().field("text").is_none()
            }))
    });
    let filter = std::env::var("LARP_LOG")
        .or_else(|_| std::env::var("RUST_LOG"))
        .ok()
        .and_then(|v| EnvFilter::try_new(v).ok())
        .unwrap_or_else(|| EnvFilter::new(DEFAULT));
    // The same lines into `play.log` in `LARP_DATA_DIR` (one per run, made
    // anew), when that is set: a launcher that keeps no console output left
    // nothing to read after a crash or a freeze.
    let file = std::env::var_os("LARP_DATA_DIR")
        .filter(|_| std::env::args_os().nth(1).is_some_and(|arg| arg == "run"))
        .map(|dir| std::path::Path::new(&dir).join("play.log"))
        .and_then(|path| std::fs::File::create(path).ok())
        .map(|file| {
            tracing_subscriber::fmt::layer()
                .with_target(true)
                .with_ansi(false)
                .with_writer(std::sync::Mutex::new(file))
        });
    let _ = tracing_subscriber::registry()
        .with(CAP)
        .with(filter)
        .with(
            tracing_subscriber::fmt::layer()
                .with_target(true)
                .with_writer(std::io::stderr),
        )
        .with(file)
        .with(session)
        .try_init();
}
