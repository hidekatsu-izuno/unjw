# Optional Java libraries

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

* `swing-models` builds the subset in [swing-models.list](swing-models.list)
  for applications that only need those classes.
* `swing` also includes Swing components and Basic, Metal, Nimbus, Synth,
  Motif and Multi look and feels. Build it with JDK 25. The compiler uses
  `--patch-module java.desktop` for access to JDK internals. Windows, Aqua
  and GTK are excluded. The installed list contains Metal, Nimbus and
  CDE/Motif. Basic is an abstract base, Synth supports custom styles and
  Multi multiplexes UI delegates. The system default falls back to the
  cross-platform look and feel unless `swing.systemlaf` is set.

OpenJDK normally loads Swing from its own java.desktop module. The test
patches that module with the built JAR to exercise the packaged look and
feels in headless mode. Wasm testing covers the model subset. Including
the Java sources does not supply the AWT peers and JDK internal services
needed for a full GUI on Wasm.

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
retain their original headers. See [LICENSE](../LICENSE) for GPLv2 with
the Classpath Exception.

## Verification

```sh
tools/low-load bash tests/compare-rmi-registry-host.sh 8 25
tools/low-load bash tests/compare-optional-java.sh swing
tools/low-load bash tests/compare-optional-java.sh remote-rmi
```
