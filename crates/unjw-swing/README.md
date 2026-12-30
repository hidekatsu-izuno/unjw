# Swing for unjw

Build the compiler with `--features swing`. The default build excludes this
crate. Use the feature when converting a JAR to Wasm or running a JAR
directly. The application needs no Swing dependency JAR. Swing objects and
listeners live in the same WasmGC instance as the application.

```sh
tools/low-load cargo build --offline --locked --bin unjw --features swing
tools/low-load bash tests/compare-swing.sh
```

The Java 25 catalogue contains 2,001 classes. It includes Basic, Synth,
Metal, Nimbus, the auxiliary UI delegates in `javax.swing.plaf.multi`, and
the local helpers under `javax.swing.internal`. Releases 8, 11, 17 and 21
use the 37 classes of the existing [model subset](../../java/swing/swing-models.list).
The catalogue records the available definitions. Actual support for
display, input and drawing depends on unjw's AWT backend.

## Implementation

[The local Java tree](../../java/swing/src/main/java) is the sole source of
the port. The checked-in Rust definitions in `src/ported` contain the
symbols, typed stack operations, control flow, annotations and exception
handlers of each class. They are mechanically translated, with one Rust
source per Java compilation unit that emits classes. The compiler selects
definitions by name and release. The Rust emitter uses the existing
classfile interface for verification and lowering to Wasm. It reconstructs
the selected method bytecode in memory. The range model's
`setRangeProperties` has a direct [Rust Wasm emitter](src/range.rs).
The original Java tree remains available for comparison and regeneration.

No JDK or Python process runs as part of building this crate. No JDK Swing
classes, Java source files or prebuilt JARs are read at application conversion
time. Resources are copied from the same checkout.

## Maintaining the generated definitions

Run from the checkout root with JDK 25.0.2. The importer compiles only the
explicit source list in this repository. It reads the temporary compiler
output, never a JDK source archive or a module image. Changes to the
compiler version can change the generated instruction sequence.

```sh
tools/low-load python3 crates/unjw-swing/tools/port.py
tools/low-load cargo test --offline --manifest-path crates/unjw-swing/Cargo.toml --target-dir target --lib
```

To verify exclusion, rebuild the default CLI and run the negative test.

```sh
tools/low-load cargo build --offline --locked --bin unjw
tools/low-load bash tests/compare-swing.sh disabled
```

See [LICENSE](LICENSE) and [additional license information](ADDITIONAL_LICENSE_INFO).
