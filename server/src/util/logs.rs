use tracing::Level;
use tracing_appender::{
    non_blocking::WorkerGuard,
    rolling::{RollingFileAppender, Rotation},
};
use tracing_subscriber::{
    Layer, Registry,
    filter::filter_fn,
    fmt::{self},
    layer::SubscriberExt,
    util::SubscriberInitExt,
};

type LayerType = Box<dyn Layer<Registry> + Send + Sync + 'static>;

fn create_file_logger(level: Level, rotate: bool) -> (LayerType, WorkerGuard) {
    let mut builder = RollingFileAppender::builder()
        .rotation(Rotation::NEVER)
        .filename_prefix(level.as_str().to_lowercase())
        .filename_suffix("log");

    if rotate {
        builder = builder.rotation(Rotation::DAILY).max_log_files(50);
    }

    let appender = builder.build("logs").unwrap();
    let (non_blocking, guard) = tracing_appender::non_blocking(appender);
    let layer = fmt::layer()
        .with_target(false)
        .with_ansi(false)
        .with_writer(non_blocking)
        .with_filter(filter_fn(move |m| m.level() == &level));

    (Box::new(layer), guard)
}

pub fn init_logger() -> (WorkerGuard, WorkerGuard, WorkerGuard) {
    let (info_layer, info_guard) = create_file_logger(Level::INFO, true);
    let (warn_layer, warn_guard) = create_file_logger(Level::WARN, false);
    let (error_layer, error_guard) = create_file_logger(Level::ERROR, false);

    let stdout_layer = fmt::layer()
        .with_target(false)
        .with_writer(std::io::stdout)
        .with_filter(filter_fn(|m| m.level() <= &Level::INFO));

    let layers: Vec<LayerType> = vec![info_layer, warn_layer, error_layer, Box::new(stdout_layer)];

    tracing_subscriber::registry().with(layers).init();

    (info_guard, warn_guard, error_guard)
}
