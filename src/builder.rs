use std::sync::Arc;

use jiff::tz::TimeZone;
use tracing_subscriber::EnvFilter;

use crate::context::Context;
use crate::context::Dispatched;
use crate::context::Pin;
use crate::context::Target;
use crate::context::TimestampFormat;
use crate::formatter::EventFormatter;
use crate::layer::TraceLayer;

/// The core to build layer and formatter.
#[derive(Default, Debug, Clone)]
pub struct Builder {
    config: Context,
}

pub struct TermfmtLayers {
    pub formatter: EventFormatter,
    pub trace: TraceLayer,
}

impl TermfmtLayers {}

impl Builder {
    /// Emits an event with the span its attributes:
    /// ```log
    /// 01:00:00.000  INFO [tracing_termfmt::tests] - arg1="a" arg2="b"
    /// 01:00:00.000  INFO [tracing_termfmt::tests|func1] - message
    /// ```
    pub fn event_new_span(mut self) -> Self {
        self.config.event_span_new = true;
        self
    }

    /// Measures the execution time of an active span til its destruction:
    /// ```log
    /// 01:00:00.000  INFO [tracing_termfmt::tests|func1] - message
    /// 01:00:00.000  INFO [tracing_termfmt::tests] - 1s
    /// ```
    pub fn event_span_timing(mut self) -> Self {
        self.config.event_span_timing = true;
        self
    }

    /// Pins an attribute from a span to all emitted events and its children:
    /// ```log
    /// 01:00:00.000  INFO [tracing_termfmt::tests] - level 0
    /// 01:00:00.000  INFO ["a"] [tracing_termfmt::tests|func1] - level 1
    /// 01:00:00.000  INFO ["a"] [tracing_termfmt::tests|func2] - level 2
    /// 01:00:00.000  INFO ["a"][3] [tracing_termfmt::tests|func3] - level 3
    /// 01:00:00.000  INFO ["a"] [tracing_termfmt::tests|func2] - level 2
    /// ```
    pub fn pin(mut self, pin: Pin) -> Self {
        self.config.pins.push(pin.into());
        self
    }

    /// Sets the output type for the target:
    /// ```log
    /// Default:    01:00:00.000  INFO [tracing_termfmt::tests::nested|func1] - message
    /// Disabled:   01:00:00.000  INFO - message
    /// Truncated:  01:00:00.000  INFO [tracing_termfmt|func1] - message
    /// ```
    pub fn target(mut self, target: Target) -> Self {
        self.config.target = target;
        self
    }

    /// Build with a dispatcher, usually a subscriber will be wrapped.\
    /// This can help to avoid re-entrancy issues.
    pub fn with_dispatcher(mut self, dispatcher: impl Dispatched) -> Self {
        self.config.with_dispatcher = Arc::new(dispatcher);
        self
    }

    pub fn with_filter(mut self, filter: EnvFilter) -> Self {
        self.config.with_filter = filter;
        self
    }

    /// Emit events with its trace id:
    /// ```log
    /// 06:24:16.899  INFO [basic] - preparing to shave yaks number_of_yaks=3
    /// 06:24:16.900  INFO [XQ0619] [basic::yak_shave|look_for_yaks] - looking for yaks yaks=3
    /// 06:24:16.900  INFO [XQ0619>8LFHRS] [basic::yak_shave|shave_all] - shaving yaks yaks=3
    /// 06:24:16.900 DEBUG [8LFHRS>TWVVXY] [basic::yak_shave|shave] - hello! I'm gonna shave a yak. excitement="yay!"
    /// 06:24:16.900  INFO [TWVVXY] [basic::yak_shave|shave] - yak shaved
    /// ```
    pub fn with_id(mut self) -> Self {
        self.config.with_id = true;
        self
    }

    /// Set the [`timestamp`][TimestampFormat] format.
    pub fn with_timestamp(mut self, format: TimestampFormat) -> Self {
        self.config.with_timestamp = format;
        self
    }

    pub fn with_timezone(mut self, zone: TimeZone) -> Self {
        self.config.with_timezone = zone;
        self
    }

    pub fn build(self) -> TermfmtLayers {
        let formatter = EventFormatter {
            config: self.config.clone(),
        };
        let trace = TraceLayer {
            config: self.config.clone(),
        };
        TermfmtLayers { formatter, trace }
    }
}
