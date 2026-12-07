use std::fmt;
use std::sync::Arc;
use std::sync::OnceLock;

use jiff::tz::TimeZone;
use tracing::Dispatch;
use tracing::Event;
use tracing::Metadata;
use tracing::field::ValueSet;
use tracing::level_filters::LevelFilter;
use tracing_subscriber::EnvFilter;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rfc3339Format {
    /// `1970-01-01T01:00:00+01:00`
    Offset,
    /// `1970-01-01T00:00:00Z`
    Suffix,
}

#[derive(Default, Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum TimestampFormat {
    /// See the [strtime](https://docs.rs/jiff/latest/jiff/fmt/strtime/index.html#conversion-specifications)
    /// module for the supported escape sequences.
    Custom(&'static str),
    /// `Thu, 1 Jan 1970 01:00:00 +0100`
    Rfc2822,
    /// See [`Rfc3339Format`]
    Rfc3339(Rfc3339Format),
    /// `1970-01-01T01:00:00+01:00[Europe/Berlin]`
    Rfc9557,
    /// `01:00:00.000`
    #[default]
    Short,
}

pub trait PinFormat: fmt::Debug + Send + Sync + 'static {
    fn name(&self) -> &str;

    fn on_format_pin(
        &self,
        fmt: &mut dyn fmt::Write,
        name: &str,
        value: &dyn fmt::Debug,
    ) -> Result<(), fmt::Error>;
}

struct PinHandler<F>(&'static str, F)
where
    F: Fn(&mut dyn fmt::Write, &str, &dyn fmt::Debug) -> Result<(), fmt::Error>
        + Send
        + Sync
        + 'static;

impl<F> fmt::Debug for PinHandler<F>
where
    F: Fn(&mut dyn fmt::Write, &str, &dyn fmt::Debug) -> Result<(), fmt::Error>
        + Send
        + Sync
        + 'static,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PinHandler").field("0", &self.0).finish()
    }
}

impl<F> PinFormat for PinHandler<F>
where
    F: Fn(&mut dyn fmt::Write, &str, &dyn fmt::Debug) -> Result<(), fmt::Error>
        + Send
        + Sync
        + 'static,
{
    #[inline]
    fn name(&self) -> &str {
        self.0
    }

    #[inline]
    fn on_format_pin(
        &self,
        fmt: &mut dyn fmt::Write,
        name: &str,
        value: &dyn fmt::Debug,
    ) -> Result<(), fmt::Error> {
        self.1(fmt, name, value)
    }
}

#[derive(Debug)]
struct PinKeyValue(&'static str);

impl PinFormat for PinKeyValue {
    #[inline]
    fn name(&self) -> &str {
        self.0
    }

    #[inline]
    fn on_format_pin(
        &self,
        fmt: &mut dyn fmt::Write,
        _name: &str,
        value: &dyn fmt::Debug,
    ) -> Result<(), fmt::Error> {
        write!(fmt, "[{}={:?}]", self.0, value)
    }
}

#[derive(Debug)]
struct PinValue(&'static str);

impl PinFormat for PinValue {
    #[inline]
    fn name(&self) -> &str {
        self.0
    }

    #[inline]
    fn on_format_pin(
        &self,
        fmt: &mut dyn fmt::Write,
        _name: &str,
        value: &dyn fmt::Debug,
    ) -> Result<(), fmt::Error> {
        write!(fmt, "[{:?}]", value)
    }
}

/// Pin for recorded span attributes.
#[derive(Clone)]
pub struct Pin(Arc<dyn PinFormat>);

impl Pin {
    pub fn handler<F>(name: &'static str, cb: F) -> Self
    where
        F: Fn(&mut dyn fmt::Write, &str, &dyn fmt::Debug) -> Result<(), fmt::Error>
            + Send
            + Sync
            + 'static,
    {
        // note: maybe let user pass a fields formatter
        Self(Arc::new(PinHandler(name, cb)))
    }

    pub fn key_value(name: &'static str) -> Self {
        Self(Arc::new(PinKeyValue(name)))
    }

    pub fn value(name: &'static str) -> Self {
        Self(Arc::new(PinValue(name)))
    }
}

impl From<Pin> for Arc<dyn PinFormat> {
    fn from(value: Pin) -> Self {
        value.0
    }
}

#[derive(Default, Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Target {
    #[default]
    Default,
    Disabled,
    Truncated,
}

pub trait Dispatched: Send + Sync + 'static + fmt::Debug {
    /// Constructs a new `Event` with the specified metadata and set of values.
    fn dispatch(&self, metadata: &'static Metadata<'static>, fields: &ValueSet<'_>) {
        Event::dispatch(metadata, fields);
    }
}

/// Default event dispatcher used in the trace layer implementation.
#[derive(Default, Debug, Clone)]
pub struct DefaultEventDispatcher;

impl Dispatched for DefaultEventDispatcher {}

/// Lazy initialized event dispatcher for usage
/// with in a [dispatcher](Dispatch) wrapped subscriber.\
/// See also tests in module ./src/lib.rs
#[derive(Default, Debug, Clone)]
pub struct EventDispatcher(Arc<OnceLock<Dispatch>>);

impl EventDispatcher {
    #[must_use]
    pub fn with(&self, dispatcher: Dispatch) -> Dispatch {
        self.0
            .set(dispatcher.clone())
            .expect("cannot initialize EventDispatcher more than once");
        dispatcher
    }
}

impl Dispatched for EventDispatcher {
    fn dispatch(&self, metadata: &'static Metadata<'static>, fields: &ValueSet<'_>) {
        if let Some(dispatch) = self.0.get() {
            dispatch.event(&Event::new(metadata, fields));
        } else {
            panic!("EventDispatcher is not initialized, use \".with()\"");
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Context {
    pub(crate) event_span_new: bool,
    pub(crate) event_span_timing: bool,
    pub(crate) target: Target,
    pub(crate) with_dispatcher: Arc<dyn Dispatched>,
    pub(crate) with_filter: EnvFilter,
    pub(crate) with_id: bool,
    pub(crate) with_timestamp: TimestampFormat,
    pub(crate) with_timezone: TimeZone,
    pub(crate) pins: Vec<Arc<dyn PinFormat>>,
}

impl Default for Context {
    fn default() -> Self {
        Self {
            event_span_new: false,
            event_span_timing: false,
            target: Target::default(),
            with_dispatcher: Arc::new(DefaultEventDispatcher),
            with_filter: EnvFilter::builder()
                .with_default_directive(LevelFilter::TRACE.into())
                .from_env_lossy(),
            with_id: false,
            with_timestamp: TimestampFormat::default(),
            with_timezone: TimeZone::system(),
            pins: Vec::with_capacity(20),
        }
    }
}
