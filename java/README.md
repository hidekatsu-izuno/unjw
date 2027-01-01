# Java modules

Use JDK 25 and Maven from the checkout root.

```sh
tools/low-load mvn -f java/pom.xml clean verify
tools/low-load mvn -f java/pom.xml -pl openjdk,jakartaeetcl,others test
```

The `openjdk`, `jakartaeetcl` and `others` modules
bind test compilation and JUnit Jupiter execution to the Maven test lifecycle.
These test modules do not produce library JARs.

The [others](others/src/test/java/others) module contains original JUnit 5
regression tests for gaps identified in the [API audit](../docs/api-audit/README.md).
Run it independently with `tools/low-load mvn -f java/pom.xml -pl others test`.

The default build runs the groups listed in each module’s `testIncludes`.
Many source directories define classes with the same name and need separate
compilations. To add a group, specify a pattern relative to `src/test/java`.
Use `clean` between selections to clear previously compiled tests.

```sh
tools/low-load mvn -f java/pom.xml -pl openjdk clean test \
    '-Dextra.tests=junit5/test/jdk/java/math/BigInteger/ByteArrayConstructorTest.java'
```

## Licenses

| Module | License and notices |
| --- | --- |
| others | [Apache License 2.0](others/LICENSE) |
| Swing (Rust) | [LICENSE](../crates/unjw-swing/LICENSE), [additional information](../crates/unjw-swing/ADDITIONAL_LICENSE_INFO) |
| openjdk | [LICENSE](openjdk/LICENSE), [additional information](openjdk/ADDITIONAL_LICENSE_INFO), [assembly exception](openjdk/ASSEMBLY_EXCEPTION), [Apache 2.0](openjdk/LICENSE-APACHE-2.0) |
| jakartaeetcl | [LICENSE](jakartaeetcl/LICENSE), [NOTICE](jakartaeetcl/NOTICE), [Apache 2.0](jakartaeetcl/LICENSE-APACHE-2.0) |

Consult each file’s header for the applicable terms.

## Java compatibility tests

The JUnit 5 sources live in [jakartaeetcl/src/test/java/junit5](jakartaeetcl/src/test/java/junit5) and
[openjdk/src/test/java/junit5](openjdk/src/test/java/junit5). The original copyright headers and license
files accompany the source trees. These are development tests. They do not
establish Jakarta EE certification.

### Coverage and limits

* [Jakarta EE Platform TCK 11.0.1](https://github.com/jakartaee/platform-tck/tree/jakartaeetck-11.0.1)
  covers the Java tests under `tcks` and `tools` in that source release.
  Existing Jupiter bodies are retained. The converted TestNG methods use
  Jupiter annotations. Container deployments still require the appropriate
  Arquillian extensions, server, resources and porting configuration. Separate
  component TCKs published outside this repository are outside this inventory.
* [OpenJDK 25 GA](https://github.com/openjdk/jdk/tree/jdk-25%2B36/test)
  covers `test` and `make/langtools/test`. The inventory includes the 25,078 IDs discovered by jtreg 7.5.2+1 in jdk, langtools, hotspot/jtreg, jaxp,
  docs, lib-test and failure_handler/test. Group variants may share one file.
  Native gtest sources, make build tests and JMH benchmarks have no Java port here.

The [Jakarta](jakartaeetcl/conversion.tsv) and [OpenJDK](openjdk/conversion.tsv) tables
map source paths to output paths. Multiple outputs use a semicolon separator.
The methods column estimates declarations or scenarios before parameter
expansion. It cannot be summed to count successful tests.

| Form | Meaning |
| --- | --- |
| jupiter | Existing Jupiter source |
| main, shared | The Java entry point body becomes a Jupiter method. Shared bodies come from a separate source file. |
| annotations, junit3, inherited | Converted annotations, naming conventions or tests inherited from another class |
| compiler | JUnit checks compiler exit status and, when specified, diagnostics against the original fixture |
| manual, jstat, vector | Handwritten or specialized translations |
| shell-java | Java portion of a shell scenario. Shell setup and external assertions still need porting. |
| linked, support | A descriptor referring to another output, or a helper without standalone tests |

**The port is incomplete.** Check `needs-review` before selecting cases.

The default Maven run uses the host JDK to test the selected groups.
JUnit skips cases that require external JDK tools, HotSpot counters, private
OpenJDK clock state, javac-specific diagnostics, compiler plugins, annotation
processing rounds or module patches. The Jakarta selection skips JMS, the
default WebSocket client provider and the embedded GlassFish deployment.
JSON Patch assertions also run directly without starting the servlet container.
The [compatibility inventory](../docs/COMPATIBILITY.md) describes the runtime
boundaries. These selections do not run the tests in WebAssembly.

To include the reference-only cases on JDK 25 with GlassFish Embedded 8.0.0,
use the same module selection with the following property.

```sh
tools/low-load mvn -f java/pom.xml -pl openjdk,jakartaeetcl clean test -Dunjw.reference=true
```

The default selection includes the concurrency and java.time TCKs, API
tests and compiler cases. Tests registering global time zone providers
run in separate JVMs.

Compiler cases that resolve `javax.swing.JComponent` use the JDK 25
`java.desktop` module on the host. Enable the `swing` feature for guest
execution. The Maven reactor builds test modules only.

The Jakarta module uses GlassFish Embedded 8.0.0. The JSON Patch servlet
test deploys a temporary web application and checks its HTTP response over
loopback. Most Jakarta tests require additional infrastructure. The two
Persistence trees contain different implementations of the same classes.
The `platform-tck` profile compiles both variants, including their respective
support classes. It places them in `target/platform-inside` and
`target/platform-outside`. This compile check leaves the default Surefire
selection unchanged. It requires Maven access to the TCK dependencies on
the first run.

```sh
tools/low-load mvn -f java/pom.xml -pl jakartaeetcl -Pplatform-tck clean test-compile
```

The Jakarta inventory includes 3,539 source mappings for tests and 581 for
Persistence support classes. The CDI base class is adapted from
`jakarta.enterprise:cdi-tck-core-impl:4.1.0` and uses the Arquillian Jupiter
extension.

A source mapping does not mean the test has been compiled or its behavior
verified. VM options, OS restrictions, extra builds, test data, agents,
module patches, HotSpot compiler settings, auxiliary processes and manual
interactions require separate configuration. For example, a VM option in a
display name does not set that option. Container injection and external
data providers need additional adaptation. Some original tests call `System.exit`, change global
state or need substantial resources. Run compatible groups in isolated JVMs.

Compiler tests create their inputs in a JUnit temporary directory.
Bytecode fixtures under `openjdk/src/test/resources/test/hotspot` require
asmtools and the companion Java classes. The test modules contain selected
support sources. Some groups still require additional libraries or resources.

## Optional Rust libraries

For external JMX over RMI, see [unjw-remote-rmi](../crates/unjw-remote-rmi/).
For Swing, build [unjw-swing](../crates/unjw-swing/) with the CLI.

```sh
tools/low-load cargo build --offline --locked --features swing --bin unjw
tools/low-load bash tests/compare-swing.sh OptionalSwing
```

Metal is the default look and feel. Nimbus is the other installed choice.
Basic, Synth and the standard `javax.swing.plaf.multi` classes support these
delegates and auxiliary UIs. Application jars contain only application code.

## Swing comparison sources

The [reference script](../tests/extract-swing-reference.sh) extracts the
project's former Java module from Git history into the test directory.
Comparisons need a checkout containing commit `83139b2fd4adccea1b69c1ea91f163a533d64f78d42f788fb7145fd051021eea`
and JDK 25. The host runs the reference as a `java.desktop` patch with a
[test launcher](../tests/fixtures/swing-host/SwingHost.java) for AWT
callbacks. The [dependency check](../tests/fixtures/OptionalSwingDependencies.java)
checks the reference against publicly exported APIs. The Rust build and
the guest use neither the patch nor the launcher.

### Reference provenance

Sources are from OpenJDK 25.0.2 `java.desktop` in `lib/src.zip`. Icons,
sounds and text resources come from the same JDK's `java.desktop.jmod`.
The sources include fixes from [OpenJDK 25.0.5.1](https://github.com/openjdk/jdk25u/tree/jdk-25.0.5.1-ga)
for listener deserialization (JDK-8386013), menu layout and keyboard input
(JDK-8365379, JDK-8361606), caret visibility (JDK-8377727) and Synth
progress bar painting (JDK-8373946).

Additional OpenJDK fixes cover
[HTML accessibility listeners](https://bugs.openjdk.org/browse/JDK-8380790),
[look and feel key lookup](https://bugs.openjdk.org/browse/JDK-8390296),
[vertical navigation in detached views](https://bugs.openjdk.org/browse/JDK-8391985)
and [literal text in HTML clipboard data](https://bugs.openjdk.org/browse/JDK-8393918).
Table fixes cover [hit testing above the first row](https://bugs.openjdk.org/browse/JDK-6291631),
editing after [row deletion](https://bugs.openjdk.org/browse/JDK-6575588),
[a model refresh](https://bugs.openjdk.org/browse/JDK-4777756) or
[disabling the table](https://bugs.openjdk.org/browse/JDK-6669521),
[comparator lookup during column insertion](https://bugs.openjdk.org/browse/JDK-8299722),
and [filtered selection after row insertion](https://bugs.openjdk.org/browse/JDK-8366188).
Other fixes restore property change notifications for [component alignment](https://bugs.openjdk.org/browse/JDK-8156844)
and [tab icons](https://bugs.openjdk.org/browse/JDK-8156778), preserve [text area tab width](https://bugs.openjdk.org/browse/JDK-6482679)
when a document changes, and reject [invalid spinner list entries](https://bugs.openjdk.org/browse/JDK-6471791).
The reference also fixes [row width after table updates](https://bugs.openjdk.org/browse/JDK-6220071),
[default editor kit installation](https://bugs.openjdk.org/browse/JDK-4406437),
and [alphabetic HTML list markers](https://bugs.openjdk.org/browse/JDK-6512801).
The [headless regression tests](../tests/fixtures/OptionalSwingRegressions.java)
run against the temporary reference JAR.

The model subset omits `java.io.Serial` annotations for Java 8. UIManager
omits OS-specific look and feel registration and selection. Source files
retain their original headers. See [LICENSE](../crates/unjw-swing/LICENSE) for GPLv2 with
the Classpath Exception.

## Verification

```sh
tools/low-load bash tests/compare-rmi-registry-host.sh 8 25
tools/low-load bash tests/compare-optional-java.sh swing
```
