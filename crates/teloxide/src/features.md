## Cargo features

| Feature              | Description |
|----------------------|-------------|
| `webhooks`           | Enables general webhook utilities (almost useless on its own). |
| `webhooks-axum`      | Enables webhook implementation based on axum framework. |
| `macros`             | Re-exports macros from [`teloxide-macros`]. |
| `ctrlc_handler`      | Enables the [`DispatcherBuilder::enable_ctrlc_handler`] function (**enabled by default**). |
| `throttle`           | Enables the [`Throttle`](adaptors::Throttle) bot adaptor. |
| `cache-me`           | Enables the [`CacheMe`](adaptors::CacheMe) bot adaptor. |
| `trace-adaptor`      | Enables the [`Trace`](adaptors::Trace) bot adaptor. |
| `erased`             | Enables the [`ErasedRequester`](adaptors::ErasedRequester) bot adaptor. |
| `full`               | Enables all the features. |
| `rustls`             | Enables the [`rustls`] TLS implementation (**enabled by default**). |

[`teloxide-macros`]: https://github.com/teloxide/teloxide-macros
[`rustls`]: https://docs.rs/rustls

[`DispatcherBuilder::enable_ctrlc_handler`]: dispatching::DispatcherBuilder::enable_ctrlc_handler
