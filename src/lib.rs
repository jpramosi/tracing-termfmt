#![doc = include_str!("../README.md")]
#![doc(html_root_url = "https://docs.rs/tracing-termfmt/")]
pub(crate) mod builder;
pub(crate) mod context;
/// Extra utilities for handling different tracing use cases.
pub mod extra;
pub(crate) mod formatter;
pub(crate) mod layer;

pub use builder::Builder;
pub use context::DefaultEventDispatcher;
pub use context::Dispatched;
pub use context::EventDispatcher;
pub use context::Pin;
pub use context::Rfc3339Format;
pub use context::Target;
pub use context::TimestampFormat;
pub use formatter::EventFormatter;
pub use layer::NewSpan;
pub use layer::TraceData;
pub use layer::TraceLayer;

#[cfg(test)]
mod tests {
    use std::fmt;
    use std::io;
    use std::sync::Arc;
    use std::sync::Mutex;

    use insta::assert_snapshot;
    use jiff::tz::TimeZone;
    use tracing::Dispatch;
    use tracing::Level;
    use tracing::dispatcher;
    use tracing::span;
    use tracing_log::LogTracer;
    use tracing_subscriber::Layer;
    use tracing_subscriber::fmt::MakeWriter;
    use tracing_subscriber::layer::SubscriberExt;

    use crate::Builder;
    use crate::EventDispatcher;
    use crate::Pin;
    use crate::TimestampFormat;
    use crate::context::Rfc3339Format;
    use crate::context::Target;

    #[derive(Clone, Debug)]
    struct MockWriter {
        buf: Arc<Mutex<Vec<u8>>>,
    }

    #[derive(Clone, Debug)]
    struct MockMakeWriter {
        buf: Arc<Mutex<Vec<u8>>>,
    }

    impl MockMakeWriter {
        fn new() -> Self {
            Self {
                buf: Arc::new(Mutex::new(Vec::new())),
            }
        }

        fn get_content(&self) -> String {
            let buf = self.buf.lock().unwrap();
            std::str::from_utf8(&buf[..]).unwrap().to_owned()
        }
    }

    impl MockWriter {
        fn new(buf: Arc<Mutex<Vec<u8>>>) -> Self {
            Self { buf }
        }
    }

    impl io::Write for MockWriter {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.buf.lock().unwrap().write(buf)
        }

        fn flush(&mut self) -> io::Result<()> {
            self.buf.lock().unwrap().flush()
        }
    }

    impl<'a> MakeWriter<'a> for MockMakeWriter {
        type Writer = MockWriter;

        fn make_writer(&'a self) -> Self::Writer {
            MockWriter::new(self.buf.clone())
        }
    }

    fn register<F>(writer: MockMakeWriter, b: F) -> Dispatch
    where
        F: Fn(Builder) -> Builder,
    {
        let event_dispatch = EventDispatcher::default();
        let termfmt = b(Builder::default()
            .with_dispatcher(event_dispatch.clone())
            .with_timezone(TimeZone::UTC))
        .build();
        let filter = termfmt.formatter.filter();

        let formatter_layer = tracing_subscriber::fmt::layer()
            .with_ansi(false)
            .with_writer(writer)
            .event_format(termfmt.formatter)
            .boxed()
            .with_filter(filter);

        let subscriber = tracing_subscriber::Registry::default()
            .with(formatter_layer)
            .with(termfmt.trace);

        let dispatcher = Dispatch::new(subscriber);
        event_dispatch.with(dispatcher.clone())
    }

    #[test]
    fn builder_event_new_span() {
        let mock_writer = MockMakeWriter::new();
        let dispatcher = register(mock_writer.clone(), |b| b.event_new_span());

        dispatcher::with_default(&dispatcher, || {
            let _func1 = span!(Level::INFO, "func1", arg1 = "a", arg2 = "b").entered();
            tracing::info!("message");
        });

        assert_snapshot!(mock_writer.get_content());
    }

    #[test]
    fn builder_event_span_timing() {
        let mock_writer = MockMakeWriter::new();
        let dispatcher = register(mock_writer.clone(), |b| b.event_span_timing());

        dispatcher::with_default(&dispatcher, || {
            let _func1 = span!(Level::INFO, "func1", arg1 = "a", arg2 = "b").entered();
            tracing::info!("message");
        });

        assert_snapshot!(mock_writer.get_content());
    }

    #[test]
    fn builder_pin() {
        let mock_writer = MockMakeWriter::new();
        let msg = register(mock_writer.clone(), |b| b);

        fn on_format_pin(
            fmt: &mut dyn fmt::Write,
            name: &str,
            value: &dyn fmt::Debug,
        ) -> Result<(), fmt::Error> {
            write!(fmt, "<{}={:?}>", name, value)
        }

        let handler = register(mock_writer.clone(), |b| {
            b.pin(Pin::handler("arg1", on_format_pin))
        });
        let key_value = register(mock_writer.clone(), |b| b.pin(Pin::key_value("arg1")));
        let value = register(mock_writer.clone(), |b| b.pin(Pin::value("arg1")));

        fn test() {
            tracing::info!("level 0");
            {
                let _func1 = span!(Level::INFO, "func1", arg1 = "a", arg2 = "b").entered();
                tracing::info!("level 1");
                let _func2 = span!(Level::INFO, "func2", int1 = 1, int2 = 2).entered();
                tracing::info!("level 2");
                {
                    let _func3 = span!(Level::INFO, "func3", arg1 = 3).entered();
                    tracing::info!("level 3");
                }
                tracing::info!("level 2");
            }
            tracing::info!("level 0");
        }

        dispatcher::with_default(&msg, || tracing::info!("\n\nPin::handler"));
        dispatcher::with_default(&handler, test);

        dispatcher::with_default(&msg, || tracing::info!("\n\nPin::key_value"));
        dispatcher::with_default(&key_value, test);

        dispatcher::with_default(&msg, || tracing::info!("\n\nPin::value"));
        dispatcher::with_default(&value, test);

        assert_snapshot!(mock_writer.get_content());
    }

    #[test]
    fn builder_target() {
        let mock_writer = MockMakeWriter::new();
        let default = register(mock_writer.clone(), |b| b.target(Target::Default));
        let disabled = register(mock_writer.clone(), |b| b.target(Target::Disabled));
        let truncated = register(mock_writer.clone(), |b| b.target(Target::Truncated));

        mod nested {
            use super::*;

            pub fn func() {
                let _func1 = span!(Level::INFO, "func1", arg1 = "a", arg2 = "b").entered();
                tracing::info!("message");
            }
        }

        dispatcher::with_default(&default, || {
            nested::func();
        });

        dispatcher::with_default(&disabled, || {
            nested::func();
        });

        dispatcher::with_default(&truncated, || {
            nested::func();
        });

        assert_snapshot!(mock_writer.get_content());
    }

    #[test]
    fn builder_with_id() {
        let mock_writer = MockMakeWriter::new();
        let dispatcher = register(mock_writer.clone(), |b| b.with_id());

        dispatcher::with_default(&dispatcher, || {
            tracing::info!("level 0");
            {
                let _func1 = span!(Level::INFO, "func1", arg1 = "a", arg2 = "b").entered();
                tracing::info!("level 1");
                let _func2 = span!(Level::INFO, "func2", int1 = 1, int2 = 2).entered();
                tracing::info!("level 2");
                tracing::info!("level 2");
                {
                    let _func3 = span!(Level::INFO, "func3", arg1 = 3).entered();
                    tracing::info!("level 3");
                    tracing::info!("level 3");
                }
                tracing::info!("level 2");
            }
            tracing::info!("level 0");
        });

        assert_snapshot!(mock_writer.get_content());
    }

    #[test]
    fn builder_with_timestamp() {
        let mock_writer = MockMakeWriter::new();
        let msg = register(mock_writer.clone(), |b| b);

        for tz in [TimeZone::UTC, TimeZone::get("Europe/Berlin").unwrap()] {
            dispatcher::with_default(&msg, || {
                tracing::info!("\n\n{:?}", tz);
            });

            let custom = register(mock_writer.clone(), |b| {
                b.with_timestamp(TimestampFormat::Custom("CUSTOM=%H:%M:%S"))
                    .with_timezone(tz.clone())
            });
            let rfc2822 = register(mock_writer.clone(), |b| {
                b.with_timestamp(TimestampFormat::Rfc2822)
                    .with_timezone(tz.clone())
            });
            let rfc3339_offset = register(mock_writer.clone(), |b| {
                b.with_timestamp(TimestampFormat::Rfc3339(Rfc3339Format::Offset))
                    .with_timezone(tz.clone())
            });
            let rfc3339_suffix = register(mock_writer.clone(), |b| {
                b.with_timestamp(TimestampFormat::Rfc3339(Rfc3339Format::Suffix))
                    .with_timezone(tz.clone())
            });
            let rfc9557 = register(mock_writer.clone(), |b| {
                b.with_timestamp(TimestampFormat::Rfc9557)
                    .with_timezone(tz.clone())
            });
            let short = register(mock_writer.clone(), |b| {
                b.with_timestamp(TimestampFormat::Short)
                    .with_timezone(tz.clone())
            });

            pub fn func() {
                let _func1 = span!(Level::INFO, "func1", arg1 = "a", arg2 = "b").entered();
                tracing::info!("message");
            }

            dispatcher::with_default(&custom, || {
                func();
            });

            dispatcher::with_default(&rfc2822, || {
                func();
            });

            dispatcher::with_default(&rfc3339_offset, || {
                func();
            });

            dispatcher::with_default(&rfc3339_suffix, || {
                func();
            });

            dispatcher::with_default(&rfc9557, || {
                func();
            });

            dispatcher::with_default(&short, || {
                func();
            });
        }

        assert_snapshot!(mock_writer.get_content());
    }

    #[test]
    fn log_crate_integration() {
        LogTracer::init().unwrap();
        let mock_writer = MockMakeWriter::new();
        let subscriber = register(mock_writer.clone(), |b| b.target(Target::Default));

        mod nested {
            use super::*;

            pub fn func() {
                log::info!("message");
                let _func1 = span!(Level::INFO, "func1", arg1 = "a", arg2 = "b").entered();
                log::info!("message");
            }
        }

        dispatcher::with_default(&subscriber, || {
            nested::func();
        });

        assert_snapshot!(mock_writer.get_content());
    }

    #[test]
    #[cfg(not(target_os = "windows"))]
    fn report_location_unix() {
        let mock_writer = MockMakeWriter::new();
        let dispatcher = register(mock_writer.clone(), |b| b);

        dispatcher::with_default(&dispatcher, || {
            let _func1 = span!(Level::INFO, "func1", arg1 = "a", arg2 = "b").entered();
            tracing::warn!("message");
        });

        assert_snapshot!(mock_writer.get_content());
    }

    #[test]
    #[cfg(target_os = "windows")]
    fn report_location_windows() {
        let mock_writer = MockMakeWriter::new();
        let dispatcher = register(mock_writer.clone(), |b| b.event_new_span());

        dispatcher::with_default(&dispatcher, || {
            let _func1 = span!(Level::INFO, "func1", arg1 = "a", arg2 = "b").entered();
            tracing::info!("message");
        });

        assert_snapshot!(mock_writer.get_content());
    }
}
