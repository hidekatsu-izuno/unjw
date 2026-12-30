# Java modules

Use JDK 25 and Maven from the checkout root.

```sh
tools/low-load mvn -f java/pom.xml clean verify
tools/low-load mvn -f java/pom.xml -pl openjdk,jakartaeetcl test
```

The reactor builds `remote-rmi/target/unjw-remote-rmi.jar` and
`swing/target/unjw-swing.jar`. The `openjdk` and `jakartaeetcl` modules
bind test compilation and JUnit Jupiter execution to the Maven test lifecycle.
Neither module produces a library JAR.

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
| remote-rmi | [LICENSE](remote-rmi/LICENSE) |
| swing | [LICENSE](swing/LICENSE), [additional information](swing/ADDITIONAL_LICENSE_INFO) |
| openjdk | [LICENSE](openjdk/LICENSE), [additional information](openjdk/ADDITIONAL_LICENSE_INFO), [assembly exception](openjdk/ASSEMBLY_EXCEPTION), [Apache 2.0](openjdk/LICENSE-APACHE-2.0) |
| jakartaeetcl | [LICENSE](jakartaeetcl/LICENSE), [NOTICE](jakartaeetcl/NOTICE), [Apache 2.0](jakartaeetcl/LICENSE-APACHE-2.0) |

Consult each file’s header for the applicable terms. The library JARs
include their module’s license and additional notices under `META-INF`.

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

## Optional Java libraries

These libraries are built separately from the Rust runtime. They use Java
APIs and have no private Wasm imports. Build the selected libraries from the checkout
root with a JDK that supports the selected release targets.

```sh
tools/low-load bash java/build.sh remote-rmi swing
```

| Argument | Output | Class file target |
| --- | --- | --- |
| `remote-rmi` | `target/java/unjw-remote-rmi.jar` | Java 11 |
| `swing` | `target/java/unjw-swing.jar` | JDK 25 |
| `swing-models` | `target/java/unjw-swing-models.jar` | Java 8 |

Use the selected JAR on the compilation class path. For an application JAR,
put the dependency beside it and add its relative path to the manifest.
For a WAR, put it in `WEB-INF/lib/`. The default Wasm build links the
dependency into the application. No dependency JAR is needed at runtime.

```sh
# From the checkout root after building remote-rmi
mkdir -p target/java/app
javac --release 11 -cp target/java/unjw-remote-rmi.jar \
    -d target/java/app tests/fixtures/OptionalJmxServer.java tests/fixtures/SslRmiHandshakeProbe.java
printf 'Main-Class: OptionalJmxServer\nClass-Path: unjw-remote-rmi.jar\n\n' > target/java/app.mf
jar cfm target/java/app.jar target/java/app.mf -C target/java/app .
target/debug/unjw wasm --java-version 25 target/java/app.jar -o target/java/app.wasm
```

## JMX over RMI

The built-in registry uses a Wasm-local namespace, including for loopback
addresses. To accept connections, explicitly construct
`unjw.management.RemoteJmxServer` with a concrete address, port,
MBean server connection and JMX authenticator. The constructor opens the
socket. Call `serve()` on an application-owned thread, or call `serveOnce()`
in a loop. Close the server when finished. Merely adding the JAR opens no
ports.

The registry and connector share one port. The client URL is
`service:jmx:rmi:///jndi/rmi://127.0.0.1:PORT/jmxrmi` for IPv4 loopback.
The [server fixture](../tests/fixtures/OptionalJmxServer.java) and
[OpenJDK client](../tests/fixtures/OptionalJmxClient.java) use disposable
test credentials.

This is a partial JRMP implementation. It supports authentication, connection
IDs, domain and MBean discovery, metadata and attribute reads. It does not
implement the full OpenJDK management agent, remote writes, operation
invocation, notification forwarding, arbitrary query objects, or JFR.

The server tracks JRMP leases for its exported JMX connections. Explicit
close and release of the last remote reference remove the connection.
The accept loop also expires unregistered or unrenewed connections after
ten minutes. Keep calling `serveOnce()` if managing the loop yourself.

**Use only on a trusted test network.** The four-argument constructor uses
plaintext TCP. Credentials and responses are unencrypted in this mode.
Pass an initialized `SSLContext` as the fifth argument for mutual TLS on
both the registry and the connector. The client must supply a certificate,
configure its default TLS context and set `com.sun.jndi.rmi.factory.socket`
to an `SslRMIClientSocketFactory`. JMX authentication is still required.
Every authenticated client gets
the same access to the supplied MBean server connection. Supply a restricted
view if necessary. The server does not provide per-user authorization.
Do not expose it to an untrusted network.

## Swing

Choose one Swing JAR. Both contain the list, combo box, bounded range,
selection, table and tree models and events.

* `swing-models` builds the subset in [swing-models.list](swing/swing-models.list)
  for applications that only need those classes.
* `swing` includes Swing components and the Metal and Nimbus look and feels.
  Basic and Synth supply their base classes. The standard `javax.swing.plaf.multi`
  package combines the current UI with auxiliary UIs registered through
  `UIManager.addAuxiliaryLookAndFeel`. Metal and Nimbus are the only installed
  choices, with Metal as the default. The JAR excludes Motif, Windows, Aqua and GTK.

Build the full library with JDK 25. The compiler patches `java.desktop`
because that module owns `javax.swing`. Swing uses public AWT APIs and keeps
its own helpers in `javax.swing.internal`. The [dependency check](../tests/fixtures/OptionalSwingDependencies.java)
checks the compiled JAR against unqualified JDK exports before running the
comparison. It also checks the full JAR for missing public and protected
Swing types and members against the unpatched JDK. The JAR contains no `sun.*` or `com.sun.*` packages.

The [comparison script](../tests/compare-optional-java.sh) patches the host
module with the JAR and a [test launcher](../tests/fixtures/swing-host/SwingHost.java).
OpenJDK 25's AWT requires callbacks for key stroke creation and component
serialization. The launcher registers them only for the host tests. Running
the full JAR as a standalone patch to OpenJDK is unsupported.

Repaint requests use the AWT event queue and Swing double buffering.
File choosers use Java files, symbolic links and look and feel icons. Native
shell folders, embedded native frames, private touch metadata and per-window
accelerated buffers are outside this implementation. Wasm testing covers
the model subset. Swing drawing and windows on Wasm remain unsupported.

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
The Swing JAR also fixes [row width after table updates](https://bugs.openjdk.org/browse/JDK-6220071),
[default editor kit installation](https://bugs.openjdk.org/browse/JDK-4406437),
and [alphabetic HTML list markers](https://bugs.openjdk.org/browse/JDK-6512801).
The [headless regression tests](../tests/fixtures/OptionalSwingRegressions.java)
run against the full Swing JAR.

The model subset omits `java.io.Serial` annotations for Java 8. UIManager
omits OS-specific look and feel registration and selection. Source files
retain their original headers. See [LICENSE](swing/LICENSE) for GPLv2 with
the Classpath Exception.

## Verification

```sh
tools/low-load bash tests/compare-rmi-registry-host.sh 8 25
tools/low-load bash tests/compare-optional-java.sh swing
tools/low-load bash tests/compare-optional-java.sh remote-rmi
```
