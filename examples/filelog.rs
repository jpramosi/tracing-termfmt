use tracing::debug;
use tracing::info;
use tracing::instrument;
use tracing::warn;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_termfmt::extra::FileAppenderConfig;
use tracing_termfmt::extra::Rotation;

fn main() {
    // initialize stdout layer
    let termfmt = tracing_termfmt::Builder::default().build();
    let bin_name = env!("CARGO_BIN_NAME");

    // optionally use file logger layer with logfmt format
    let logfile_config = Some(FileAppenderConfig {
        rotation: Rotation::Daily,
        max_files: Some(7),
        dir: "./logs/".into(),
    });
    let mut _fileguard = None; // <- must be hold
    let mut filelogger = None;
    if let Some(config) = logfile_config {
        let (writer, g) = tracing_termfmt::extra::file_appender(bin_name, "log", &config);
        _fileguard = Some(g);
        filelogger = Some(
            tracing_logfmt::builder()
                .with_span_path(false)
                .layer()
                .with_writer(writer),
        );
    }

    tracing_subscriber::registry()
        .with(termfmt.formatter.layer())
        .with(filelogger)
        .with(termfmt.trace)
        .init();

    let number_of_yaks = 3;
    info!(number_of_yaks, "preparing to shave yaks");

    yak_shave::look_for_yaks(number_of_yaks);
    info!("all yaks are happy now.");
}

mod yak_shave {
    use super::*;

    #[instrument]
    pub fn shave(yak: usize) -> Result<(), Box<dyn std::error::Error + 'static>> {
        debug!(excitement = "yay!", "hello! I'm gonna shave a yak.");
        if yak == 2 {
            warn!("could not locate a razor!");
            return Err("no razor found".into());
        }
        info!("yak shaved");
        Ok(())
    }

    #[instrument]
    pub fn shave_all(number_of_yaks: usize) -> usize {
        info!(message = "shaving yaks", yaks = number_of_yaks);
        let mut shaved = 0;
        for yak in 1..=number_of_yaks {
            if shave(yak).is_ok() {
                shaved += 1;
            }
        }
        shaved
    }

    #[instrument]
    pub fn look_for_yaks(number_of_yaks: usize) {
        info!(message = "looking for yaks", yaks = number_of_yaks);

        let yaks_shaved = shave_all(number_of_yaks);
        info!(
            all_yaks_shaved = yaks_shaved == number_of_yaks,
            "yak shaving completed."
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run() {
        main();
    }
}
