# Swing models for unjw

Enable `swing` to use the Rust API through `unjw::swing`. Default builds
exclude this crate. The implementation is handwritten from the
[local Swing tree](../../java/swing/src/main/java). Building it requires
neither a JDK nor generated class files.

The current subset covers button states, bounded ranges, lists, selection intervals,
combo boxes, tables, mutable trees, listener notifications, layout size
requirements, UTF-16 plain text edits and undo history. These APIs use Rust values and callbacks.

The Java binding currently covers the range model constructors, properties,
and change notifications. The compiler supplies declarations when the
application has no definition of its own. The host import `swing-range`
calls the Rust model to validate and update properties. The Wasm adapter
stores the returned values in the guest heap and invokes Java listeners.
Enable the feature both when converting an application and when running it.
Other Swing classes still require the separate library. Components,
painting, Metal and Nimbus remain to be ported.

```sh
tools/low-load cargo build --offline --locked --bin unjw --features swing
tools/low-load bash tests/compare-swing.sh
tools/low-load cargo test --offline --manifest-path crates/unjw-swing/Cargo.toml --target-dir target -- --include-ignored
```

The ignored comparison test needs javac and java. It patches java.desktop
with the model sources from this checkout and compares the output of
OptionalSwing and SwingRange with calls to the Rust models.

See [LICENSE](LICENSE) and [additional license information](ADDITIONAL_LICENSE_INFO).
