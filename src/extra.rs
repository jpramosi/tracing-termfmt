use std::collections::HashSet;
use std::path::PathBuf;

use tracing_appender::non_blocking::NonBlocking;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::filter::Builder as EnvFilterBuilder;
use tracing_subscriber::filter::Directive;
use tracing_subscriber::filter::ParseError;

pub trait EnvFilterExtra {
    /// A helper to keep default/fallback filter directives and merge it
    /// with the passed environment variable `RUST_LOG`.
    fn with_directives(self, directives: &[&str]) -> Result<EnvFilter, ParseError>;
}

impl EnvFilterExtra for EnvFilterBuilder {
    fn with_directives(self, directives: &[&str]) -> Result<EnvFilter, ParseError> {
        let env_var = "RUST_LOG";
        let mut filter = self.with_env_var(env_var).from_env_lossy();
        let mut targets = HashSet::with_capacity(20);

        fn is_global_level(d: &str) -> bool {
            d == "trace" || d == "debug" || d == "info" || d == "error"
        }

        let mut has_global = false;
        if let Ok(rust_log) = std::env::var(env_var) {
            for d in rust_log.split(",") {
                let mut dsplit = d.splitn(2, "=");
                let target = match dsplit.next() {
                    Some(v) => v,
                    None => continue,
                };
                if dsplit.next().is_none() && is_global_level(d) {
                    has_global = true;
                }
                targets.insert(target.to_string());
            }
        }

        for d in directives {
            let mut dsplit = d.splitn(2, "=");
            let target = match dsplit.next() {
                Some(v) => v,
                None => continue,
            };

            // skip if global level already set
            if dsplit.next().is_none() && is_global_level(d) && has_global {
                continue;
            }

            // skip if level for target already set
            if targets.contains(target) {
                continue;
            }

            filter = filter.add_directive(d.parse::<Directive>()?);
        }

        Ok(filter)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
#[cfg_attr(feature = "schematic", derive(schematic::Config))]
#[cfg_attr(not(feature = "schematic"), derive(Default))]
pub enum Rotation {
    #[cfg_attr(feature = "schematic", setting(default))]
    #[cfg_attr(not(feature = "schematic"), default)]
    Daily,
    Hourly,
    Minutely,
    Never,
}

impl From<Rotation> for rolling::Rotation {
    fn from(item: Rotation) -> Self {
        match item {
            Rotation::Daily => rolling::Rotation::DAILY,
            Rotation::Hourly => rolling::Rotation::HOURLY,
            Rotation::Minutely => rolling::Rotation::MINUTELY,
            Rotation::Never => rolling::Rotation::NEVER,
        }
    }
}

/// File appender configuration.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "schematic", derive(schematic::Config))]
pub struct FileAppenderConfig {
    /// File log rotation.
    #[cfg_attr(feature = "serde", serde(default))]
    pub rotation: Rotation,

    /// `Optional` Keeps the last x log files on disk.
    #[cfg_attr(feature = "schematic", setting(default = 7))]
    pub max_files: Option<usize>,

    /// Directory to write logs to.
    #[cfg_attr(feature = "schematic", setting(default = "logs/"))]
    pub dir: PathBuf,
}

impl FileAppenderConfig {
    fn default_max_files() -> usize {
        7
    }
}

/// Creates a non-blocking tracing appender with
/// an writer guard from a configuration.
pub fn file_appender(
    name: &str,
    log_ext: &str,
    config: &FileAppenderConfig,
) -> (NonBlocking, WorkerGuard) {
    tracing_appender::non_blocking(
        tracing_appender::rolling::Builder::new()
            .rotation(config.rotation.clone().into())
            .max_log_files(
                config
                    .max_files
                    .unwrap_or(FileAppenderConfig::default_max_files()),
            )
            .filename_prefix(name)
            .filename_suffix(log_ext)
            .build(config.dir.clone())
            .expect("Could not create log file appender"),
    )
}
