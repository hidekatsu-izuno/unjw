# Optional JMX over RMI

Enable `remote-rmi` both when converting the application and when running
the resulting Wasm. Default builds omit the crate and its host import.
The Rust implementation handles JRMP negotiation, method dispatch, stubs
and connection leases. It also assigns peer slots, schedules each accept
round and checks the object input limits.
The [Rust adapter](../../src/wasm/bytecode/link/remote_rmi.rs) links guest
sockets, object streams, TLS, authentication and MBean calls. Network
access follows the same policy as the rest of the guest application.

From the checkout root, build and test with an OpenJDK client.

```sh
tools/low-load cargo test --offline --target-dir target --manifest-path crates/unjw-remote-rmi/Cargo.toml
tools/low-load cargo build --offline --locked --bin unjw --features remote-rmi
tools/low-load bash tests/compare-optional-java.sh remote-rmi
tools/low-load bash tests/compare-management-services.sh
```

For Java compilation, put the [API signatures](src/api.rs) on the
compilation class path only. The example below writes a declaration with
no executable code. Package only the application classes. The linker
provides the endpoint when the feature is enabled.

```sh
tools/low-load rustc --edition 2024 crates/unjw-remote-rmi/examples/javac-api.rs -o target/javac-rmi-api
tools/low-load target/javac-rmi-api target/java/rmi-api
tools/low-load javac --release 11 -cp target/java/rmi-api -d target/java/rmi-app \
    tests/fixtures/OptionalJmxServer.java tests/fixtures/SslRmiHandshakeProbe.java
tools/low-load jar cfe target/java/rmi-app.jar OptionalJmxServer -C target/java/rmi-app .
tools/low-load target/debug/unjw wasm --java-version 25 target/java/rmi-app.jar -o target/java/rmi-app.wasm
```

To check the default build, run the following commands.

```sh
tools/low-load cargo build --offline --locked --bin unjw
tools/low-load bash tests/compare-optional-java.sh remote-rmi-disabled
```

The built-in registry uses a Wasm-local namespace, including for loopback
addresses. To accept connections, explicitly construct
`unjw.management.RemoteJmxServer` with a concrete address, port,
MBean server connection and JMX authenticator. The constructor opens the
socket. Call `serve()` on an application-owned thread, or call `serveOnce()`
in a loop. Close the server when finished. Enabling the feature alone opens no
ports.

The registry and connector share one port. The client URL is
`service:jmx:rmi:///jndi/rmi://127.0.0.1:PORT/jmxrmi` for IPv4 loopback.
The [server fixture](../../tests/fixtures/OptionalJmxServer.java) and
[OpenJDK client](../../tests/fixtures/OptionalJmxClient.java) use disposable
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
