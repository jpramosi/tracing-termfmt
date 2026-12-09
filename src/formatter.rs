use std::fmt;
use std::sync::Arc;

use jiff::Timestamp;
use jiff::fmt::rfc2822;
use tracing::Event;
use tracing::Level;
use tracing::Subscriber;
use tracing_log::NormalizeEvent;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::Layer;
use tracing_subscriber::Registry;
use tracing_subscriber::filter::Filtered;
use tracing_subscriber::fmt::FmtContext;
use tracing_subscriber::fmt::FormatEvent;
use tracing_subscriber::fmt::FormatFields;
use tracing_subscriber::fmt::format;
use tracing_subscriber::fmt::format::Writer;
use tracing_subscriber::registry::LookupSpan;

use crate::context::Context;
use crate::context::Rfc3339Format;
use crate::context::Target;
use crate::context::TimestampFormat;
use crate::layer::NewSpan;
use crate::layer::PinData;
use crate::layer::TraceData;

/// An implementation of [FormatEvent](https://docs.rs/tracing-subscriber/latest/tracing_subscriber/fmt/format/trait.FormatEvent.html) to format tracing events into a concise format.
#[derive(Default)]
pub struct EventFormatter {
    pub(crate) config: Context,
}

impl EventFormatter {
    pub fn filter(&self) -> EnvFilter {
        self.config.with_filter.clone()
    }

    pub fn layer(self) -> Filtered<Box<dyn Layer<Registry> + Send + Sync>, EnvFilter, Registry> {
        let filter = self.filter();
        tracing_subscriber::fmt::layer()
            .with_ansi(true)
            .with_writer(anstream::stdout)
            .event_format(self)
            .boxed()
            .with_filter(filter)
    }
}

fn truncate_target(target: &str) -> &str {
    let p = target;
    &p[..p.find(':').unwrap_or(p.len())]
}

impl<S, N> FormatEvent<S, N> for EventFormatter
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    N: for<'a> FormatFields<'a> + 'static,
{
    fn format_event(
        &self,
        ctx: &FmtContext<'_, S, N>,
        mut writer: format::Writer<'_>,
        event: &Event<'_>,
    ) -> fmt::Result {
        const COLOR_BLUE: &str = "\x1B[34m";
        const COLOR_MAGENTA: &str = "\x1B[35m";
        const COLOR_RED: &str = "\x1B[31m";
        const COLOR_YELLOW: &str = "\x1B[33m";
        const COLOR_RESET: &str = "\x1B[39m";

        #[cfg(test)]
        let zdt = Timestamp::default().to_zoned_datetime(self.config.with_timezone.clone());
        #[cfg(not(test))]
        let zdt = Timestamp::now().to_zoned_datetime(self.config.with_timezone.clone());

        let now = match self.config.with_timestamp {
            TimestampFormat::Custom(f) => zdt.strftime(f).to_string(),
            TimestampFormat::Rfc2822 => rfc2822::to_string(&zdt).unwrap_or("N/A".into()),
            TimestampFormat::Rfc3339(ref format) => match format {
                Rfc3339Format::Offset => zdt
                    .timestamp()
                    .display_with_offset(zdt.offset())
                    .to_string(),
                Rfc3339Format::Suffix => zdt.timestamp().to_string(),
            },
            TimestampFormat::Rfc9557 => zdt.to_string(),
            TimestampFormat::Short => zdt.strftime("%H:%M:%S%.3f").to_string(),
        };

        let meta;
        let mut metadata = event.metadata();
        if let Some(v) = event.normalized_metadata() {
            meta = v;
            metadata = &meta;
        };
        let level = metadata.level();
        let span = event
            .parent()
            .and_then(|id| ctx.span(id))
            .or_else(|| ctx.lookup_current());
        let new_span_data = span
            .as_ref()
            .and_then(|s| s.extensions_mut().remove::<NewSpan>());

        write!(writer, "{}", now)?;

        match *level {
            Level::ERROR => {
                write!(writer, " {COLOR_RED}{level}{COLOR_RESET}")?;
            }
            Level::WARN => {
                write!(writer, "  {COLOR_YELLOW}{level}{COLOR_RESET}")?;
            }
            Level::INFO => {
                write!(writer, "  {level}")?;
            }
            Level::DEBUG => {
                write!(writer, " {COLOR_BLUE}{level}{COLOR_RESET}")?;
            }
            Level::TRACE => {
                write!(writer, " {COLOR_MAGENTA}{level}{COLOR_RESET}")?;
            }
        }

        if !self.config.pins.is_empty()
            && let Some(span) = span.as_ref()
            && let Some(pin) = span.extensions().get::<PinData>()
        {
            write!(writer, " {}", pin.0)?;
        }

        if self.config.with_id
            && let Some(data) = span
                .as_ref()
                .and_then(|s| s.extensions().get::<Arc<TraceData>>().cloned())
            && self.config.with_id
        {
            write!(writer, " [")?;
            if let Some(parent) = new_span_data.as_ref().and_then(|d| d.parent.clone()) {
                write!(writer, "{:X}>", parent.trace_id)?;
            }
            write!(writer, "{:X}", data.trace_id)?;
            write!(writer, "]")?;
        }

        match self.config.target {
            Target::Default | Target::Truncated => {
                write!(writer, " [")?;

                if self.config.target == Target::Truncated {
                    write!(writer, "{}", truncate_target(metadata.target()))?;
                } else {
                    write!(writer, "{}", metadata.target())?;
                }

                if let Some(span) = &span {
                    write!(writer, "|{}", span.name())?;
                }

                write!(writer, "]")?;
            }
            Target::Disabled => {}
        }

        let fmt_message = |w: Writer<'_>| -> fmt::Result { ctx.format_fields(w, event) };

        match *level {
            Level::ERROR => {
                let file = metadata.file().unwrap_or_default();
                let line = metadata.line().unwrap_or(0);
                write!(writer, " - {COLOR_RED}")?;
                write!(writer, "<{file}:{line}> ")?;
                fmt_message(writer.by_ref())?;
                write!(writer, "{COLOR_RESET}")?;
            }
            Level::WARN => {
                let file = metadata.file().unwrap_or_default();
                let line = metadata.line().unwrap_or(0);
                write!(writer, " - {COLOR_YELLOW}")?;
                write!(writer, "<{file}:{line}> ")?;
                fmt_message(writer.by_ref())?;
                write!(writer, "{COLOR_RESET}")?;
            }
            Level::INFO => {
                write!(writer, " - ")?;
                fmt_message(writer.by_ref())?;
            }
            Level::DEBUG => {
                write!(writer, " - {COLOR_BLUE}")?;
                fmt_message(writer.by_ref())?;
                write!(writer, "{COLOR_RESET}")?;
            }
            Level::TRACE => {
                write!(writer, " - {COLOR_MAGENTA}")?;
                fmt_message(writer.by_ref())?;
                write!(writer, "{COLOR_RESET}")?;
            }
        }

        writeln!(writer)
    }
}
