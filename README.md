<div align="center">

# `tracing-termfmt`

**Terminal formatter for tracing-subscriber**

[![Crates.io](https://img.shields.io/crates/v/tracing-termfmt.svg)](https://crates.io/crates/tracing-termfmt)
[![Docs](https://docs.rs/tracing-termfmt/badge.svg)](https://docs.rs/tracing-termfmt)
[![dependency status](https://deps.rs/repo/github/jpramosi/tracing-termfmt/status.svg)](https://deps.rs/repo/github/jpramosi/tracing-termfmt)
[![Build status](https://github.com/jpramosi/tracing-termfmt/workflows/CI/badge.svg)](https://github.com/jpramosi/tracing-termfmt/actions)
</div>

`tracing-termfmt` is a library to be used with [tracing](https://crates.io/crates/tracing)'s framework to provide a concise output suitable for easy reading, but also allows more advanced [capabilities](#capabilities) on-demand.\
Perfect for developers that like the simple output of the [log](https://crates.io/crates/log) crate, but wish for example events with better diagnostic on the terminal with an own optional file logger or telemetry layer.

## Example

A short excerpt from the full [example](https://github.com/jpramosi/tracing-termfmt/tree/main/examples/basic.rs):
```rust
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

    // yak_shave::look_for_yaks(number_of_yaks);
    // info!("all yaks are happy now.");
}
```

Outputs:
```log
00:46:53.408  INFO [basic] - preparing to shave yaks number_of_yaks=3
00:46:53.408  INFO [basic::yak_shave] - number_of_yaks=3
00:46:53.408  INFO [basic::yak_shave|look_for_yaks] - looking for yaks yaks=3
00:46:53.409  INFO [basic::yak_shave|look_for_yaks] - number_of_yaks=3
00:46:53.409  INFO [basic::yak_shave|shave_all] - shaving yaks yaks=3
00:46:53.409  INFO [basic::yak_shave|shave_all] - yak=1
00:46:53.409 DEBUG [basic::yak_shave|shave] - hello! I'm gonna shave a yak. excitement="yay!"
00:46:53.409  INFO [basic::yak_shave|shave] - yak shaved
00:46:53.409  INFO [basic::yak_shave|shave_all] - yak=2
00:46:53.409 DEBUG [basic::yak_shave|shave] - hello! I'm gonna shave a yak. excitement="yay!"
00:46:53.409  WARN [basic::yak_shave|shave] - <examples/basic.rs:30> could not locate a razor!
00:46:53.409  INFO [basic::yak_shave|shave_all] - yak=3
00:46:53.409 DEBUG [basic::yak_shave|shave] - hello! I'm gonna shave a yak. excitement="yay!"
00:46:53.409  INFO [basic::yak_shave|shave] - yak shaved
00:46:53.409  INFO [basic::yak_shave|look_for_yaks] - yak shaving completed. all_yaks_shaved=false
00:46:53.409  INFO [basic] - all yaks are happy now.
```

## Capabilities

<details>
  <summary>Enable id tracing</summary>

```rust
let termfmt = tracing_termfmt::Builder::default()
    .with_id() // <-
    .build();
```
```log
06:24:16.899  INFO [basic] - preparing to shave yaks number_of_yaks=3
06:24:16.900  INFO [XQ0619] [basic::yak_shave|look_for_yaks] - looking for yaks yaks=3
06:24:16.900  INFO [XQ0619>8LFHRS] [basic::yak_shave|shave_all] - shaving yaks yaks=3
06:24:16.900 DEBUG [8LFHRS>TWVVXY] [basic::yak_shave|shave] - hello! I'm gonna shave a yak. excitement="yay!"
06:24:16.900  INFO [TWVVXY] [basic::yak_shave|shave] - yak shaved
06:24:16.900 DEBUG [8LFHRS>76NY4O] [basic::yak_shave|shave] - hello! I'm gonna shave a yak. excitement="yay!"
06:24:16.900  WARN [76NY4O] [basic::yak_shave|shave] - <examples/basic.rs:26> could not locate a razor!
06:24:16.900 DEBUG [8LFHRS>AHBOBT] [basic::yak_shave|shave] - hello! I'm gonna shave a yak. excitement="yay!"
06:24:16.900  INFO [AHBOBT] [basic::yak_shave|shave] - yak shaved
06:24:16.900  INFO [XQ0619] [basic::yak_shave|look_for_yaks] - yak shaving completed. yaks_shaved=false
06:24:16.900  INFO [basic] - all yaks are happy now.
```
</details>

<details>
  <summary>Emit events on new spans</summary>

```rust
let termfmt = tracing_termfmt::Builder::default()
    .event_new_span() // <-
    .build();
```
```log
06:24:46.358  INFO [basic] - preparing to shave yaks number_of_yaks=3
06:24:46.359  INFO [basic::yak_shave] - number_of_yaks=3
06:24:46.359  INFO [basic::yak_shave|look_for_yaks] - looking for yaks yaks=3
06:24:46.359  INFO [basic::yak_shave|look_for_yaks] - number_of_yaks=3
06:24:46.359  INFO [basic::yak_shave|shave_all] - shaving yaks yaks=3
06:24:46.359  INFO [basic::yak_shave|shave_all] - yak=1
06:24:46.359 DEBUG [basic::yak_shave|shave] - hello! I'm gonna shave a yak. excitement="yay!"
06:24:46.359  INFO [basic::yak_shave|shave] - yak shaved
06:24:46.359  INFO [basic::yak_shave|shave_all] - yak=2
06:24:46.359 DEBUG [basic::yak_shave|shave] - hello! I'm gonna shave a yak. excitement="yay!"
06:24:46.359  WARN [basic::yak_shave|shave] - <examples/basic.rs:26> could not locate a razor!
06:24:46.359  INFO [basic::yak_shave|shave_all] - yak=3
06:24:46.359 DEBUG [basic::yak_shave|shave] - hello! I'm gonna shave a yak. excitement="yay!"
06:24:46.359  INFO [basic::yak_shave|shave] - yak shaved
06:24:46.359  INFO [basic::yak_shave|look_for_yaks] - yak shaving completed. yaks_shaved=false
06:24:46.359  INFO [basic] - all yaks are happy now.
```
</details>

<details>
  <summary>Emit timings on spans</summary>

```rust
let termfmt = tracing_termfmt::Builder::default()
    .event_span_timing() // <-
    .build();
```
```log
06:25:57.905  INFO [basic] - preparing to shave yaks number_of_yaks=3
06:25:57.906  INFO [basic::yak_shave|look_for_yaks] - looking for yaks yaks=3
06:25:57.906  INFO [basic::yak_shave|shave_all] - shaving yaks yaks=3
06:25:57.906 DEBUG [basic::yak_shave|shave] - hello! I'm gonna shave a yak. excitement="yay!"
06:25:57.906  INFO [basic::yak_shave|shave] - yak shaved
06:25:57.906  INFO [basic::yak_shave|shave_all] - 46.428µs
06:25:57.906 DEBUG [basic::yak_shave|shave] - hello! I'm gonna shave a yak. excitement="yay!"
06:25:57.906  WARN [basic::yak_shave|shave] - <examples/basic.rs:26> could not locate a razor!
06:25:57.906  INFO [basic::yak_shave|shave_all] - 45.506µs
06:25:57.906 DEBUG [basic::yak_shave|shave] - hello! I'm gonna shave a yak. excitement="yay!"
06:25:57.906  INFO [basic::yak_shave|shave] - yak shaved
06:25:57.906  INFO [basic::yak_shave|shave_all] - 39.835µs
06:25:57.906  INFO [basic::yak_shave|look_for_yaks] - 251.916µs
06:25:57.906  INFO [basic::yak_shave|look_for_yaks] - yak shaving completed. yaks_shaved=false
06:25:57.906  INFO [basic::yak_shave] - 338.851µs
06:25:57.906  INFO [basic] - all yaks are happy now.
```
</details>

<details>
  <summary>Pin an attribute to the emitted events</summary>

```rust
use tracing_termfmt::Pin;

let termfmt = tracing_termfmt::Builder::default()
    .pin(Pin::value("yak")) // <- can be used multiple times
    .pin(Pin::key_value("yak")) // or without name
    .build();
```
```log
06:28:52.921  INFO [basic] - preparing to shave yaks number_of_yaks=3
06:28:52.921  INFO  [basic::yak_shave|look_for_yaks] - looking for yaks yaks=3
06:28:52.921  INFO  [basic::yak_shave|shave_all] - shaving yaks yaks=3
06:28:52.921 DEBUG [yak=1] [basic::yak_shave|shave] - hello! I'm gonna shave a yak. excitement="yay!"
06:28:52.921  INFO [yak=1] [basic::yak_shave|shave] - yak shaved
06:28:52.921 DEBUG [yak=2] [basic::yak_shave|shave] - hello! I'm gonna shave a yak. excitement="yay!"
06:28:52.921  WARN [yak=2] [basic::yak_shave|shave] - <examples/basic.rs:27> could not locate a razor!
06:28:52.922 DEBUG [yak=3] [basic::yak_shave|shave] - hello! I'm gonna shave a yak. excitement="yay!"
06:28:52.922  INFO [yak=3] [basic::yak_shave|shave] - yak shaved
06:28:52.922  INFO  [basic::yak_shave|look_for_yaks] - yak shaving completed. yaks_shaved=false
06:28:52.922  INFO [basic] - all yaks are happy now.
```
</details>

For more details see the [builder documentation](https://docs.rs/tracing_termfmt/latest/tracing_termfmt/builder/struct.Builder.html)

