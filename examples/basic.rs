use tracing::debug;
use tracing::info;
use tracing::instrument;
use tracing::warn;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

fn main() {
    let termfmt = tracing_termfmt::Builder::default().event_new_span().build();

    tracing_subscriber::registry()
        .with(termfmt.formatter.layer())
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
