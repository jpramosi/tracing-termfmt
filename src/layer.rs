#[cfg(not(test))]
use std::cell::RefCell;
use std::sync::Arc;
use std::time::Instant;

#[cfg(not(test))]
use rand::RngExt;
#[cfg(not(test))]
use rand::rngs::ThreadRng;
use tracing::Event;
use tracing::Subscriber;
use tracing::field;
use tracing::field::Field;
use tracing::field::Visit;
use tracing::span::Attributes;
use tracing::span::Id;
use tracing_subscriber::Layer;
use tracing_subscriber::layer;
use tracing_subscriber::registry::ExtensionsMut;
use tracing_subscriber::registry::LookupSpan;
use tracing_subscriber::registry::SpanRef;

use crate::context::Context;

#[cfg(test)]
thread_local! {
    static RNG: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::default();
}
#[cfg(not(test))]
thread_local! {
    static RNG: RefCell<ThreadRng> = RefCell::new(rand::rng());
}

#[derive(Clone)]
pub(crate) struct PinData(pub(crate) String);

impl Default for PinData {
    fn default() -> Self {
        Self(String::with_capacity(128))
    }
}

struct Visitor<'a> {
    config: &'a Context,
    pins: &'a mut PinData,
    had_pins: &'a mut bool,
}

impl<'a> Visit for Visitor<'a> {
    fn record_debug(&mut self, field: &Field, value: &dyn core::fmt::Debug) {
        use std::fmt::Write;

        for p in &self.config.pins {
            if p.name() == field.name() {
                *self.had_pins = true;

                if p.on_format_pin(&mut self.pins.0, field.name(), value)
                    .is_ok()
                {
                    let _ = write!(self.pins.0, " ");
                }

                break;
            }
        }
    }
}

pub type TraceId = u32;

/// The shared trace data that can also be accessed by third-party
/// [Layer](https://docs.rs/tracing-subscriber/latest/tracing_subscriber/layer/trait.Layer.html)
/// implementations via extensions.
#[derive(Default, Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct TraceData {
    pub trace_id: TraceId,
    pub start_time: Option<Instant>,
}

#[derive(Default, Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct NewSpan {
    /// Data for current span.
    pub current: Arc<TraceData>,
    /// Parent span data.
    pub parent: Option<Arc<TraceData>>,
}

/// Gathers additional trace data for tracing spans.\
/// Must be used together with a tracing-termfmt formatter.
#[derive(Default, Clone)]
pub struct TraceLayer {
    pub(crate) config: Context,
}

impl TraceLayer {
    fn handle_span_attributes<S>(&self, span: &SpanRef<'_, S>, attrs: &Attributes<'_>) -> PinData
    where
        S: Subscriber + for<'a> LookupSpan<'a>,
    {
        // get pin data from parent if it exists
        let mut pins = span
            .parent()
            .and_then(|p| p.extensions().get::<PinData>().cloned())
            .unwrap_or_default();

        // record pin data
        let mut had_pins = false;
        let mut visitor = Visitor {
            config: &self.config,
            pins: &mut pins,
            had_pins: &mut had_pins,
        };
        attrs.record(&mut visitor);

        // truncate: ", " / " "
        if had_pins {
            pins.0.truncate(pins.0.len().saturating_sub(1));
        }

        pins
    }

    fn handle_trace_data<S>(&self, span: &SpanRef<'_, S>, extensions: &mut ExtensionsMut<'_>)
    where
        S: Subscriber + for<'a> LookupSpan<'a>,
    {
        #[cfg(test)]
        let trace_id = RNG.with(|rng| rng.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
        #[cfg(not(test))]
        let trace_id = RNG.with(|rng| rng.borrow_mut().random::<TraceId>());

        let start_time = if self.config.event_span_timing {
            Some(Instant::now())
        } else {
            None
        };
        let current = Arc::new(TraceData {
            trace_id,
            start_time,
        });
        extensions.insert(current.clone());

        let parent = span
            .parent()
            .and_then(|p| p.extensions().get::<Arc<TraceData>>().cloned());

        extensions.insert(NewSpan { current, parent });
    }
}

impl<S> Layer<S> for TraceLayer
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    fn on_new_span(&self, attrs: &Attributes<'_>, id: &Id, ctx: layer::Context<'_, S>) {
        let span = ctx.span(id).expect("span should exist");
        let mut extensions = span.extensions_mut();
        let pins = self.handle_span_attributes(&span, attrs);

        extensions.insert(pins);
        self.handle_trace_data(&span, &mut extensions);

        if self.config.event_span_new && ctx.enabled(span.metadata()) {
            let meta = span.metadata();
            let event = Event::new_child_of(id, meta, attrs.values());
            {
                drop(extensions);
                drop(span);
                self.config.with_dispatcher.dispatch(event);
            }
        }
    }

    fn on_close(&self, id: Id, ctx: layer::Context<'_, S>) {
        if !self.config.event_span_timing {
            return;
        }
        let span = ctx.span(&id).expect("span should exist");
        if !ctx.enabled(span.metadata()) {
            return;
        }

        #[cfg(not(test))]
        let start_time = match span
            .extensions()
            .get::<Arc<TraceData>>()
            .and_then(|d| d.start_time)
        {
            Some(v) => v,
            None => return,
        };

        #[cfg(test)]
        let elapsed = std::time::Duration::from_secs(1);
        #[cfg(not(test))]
        let elapsed = start_time.elapsed();

        let meta = span.metadata();
        let fields = field::FieldSet::new(&["message"], meta.callsite());
        let field_values = [(
            &fields
                .field("message")
                .expect("field 'message' not set in fields"),
            Some(&format!("{:?}", elapsed) as &dyn field::Value),
        )];

        let values = fields.value_set(&field_values);
        let meta = span.metadata();
        let event = Event::new_child_of(id, meta, &values);
        {
            drop(span);
            self.config.with_dispatcher.dispatch(event);
        }
    }
}
