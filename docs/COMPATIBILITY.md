# unjw compatibility and API support

This document covers Java SE and Jakarta API declarations, differences from
OpenJDK and Jakarta specifications, and limitations of archive conversion,
WasmGC and WASI. See the [CLI reference](../README.md#unjw-arguments)
for usage and [OpenJDK issues](ISSUES_OpenJDK.md) for behavior reproduced
on OpenJDK itself.

- **Older vs. newer JDK acceptance**: When an older JDK rejects an input and a later JDK processes it successfully with the same API, unjw may also accept that input for older targets. This does not apply when both releases succeed with different results.

## Topics

- [API support](#api-support)
  - [Java SE packages](#java-se-packages)
  - [Jakarta packages](#jakarta-packages)
  - [JDK compatibility extensions](#jdk-compatibility-extensions)
- [API inventories](#api-inventories)
- [Tomcat context settings](#tomcat-context-settings)
- [REST resource dispatch](#rest-resource-dispatch)
- [RMI](#rmi)
  - [Local JMX and OpenTelemetry](#local-jmx-and-opentelemetry)
- [Browser display](#browser-display)
- [Headless AWT](#headless-awt)
  - [Fonts and Java2D](#fonts-and-java2d)
- [Headless printing and sound](#headless-printing-and-sound)
- [JAR and WAR loading](#jar-and-war-loading)
- [Run an application from a binary archive](#run-an-application-from-a-binary-archive)
  - [Wasm scripts](#wasm-scripts)
  - [Strings and streams](#strings-and-streams)
  - [ZIP and JAR processing](#zip-and-jar-processing)
  - [Character encodings](#character-encodings)
  - [Threads and synchronization](#threads-and-synchronization)
  - [Class loading and modules](#class-loading-and-modules)
- [Compile a static method from a binary archive](#compile-a-static-method-from-a-binary-archive)
- [Link existing Wasm artifacts](#link-existing-wasm-artifacts)
- [WASI HTTP](#wasi-http)
  - [Servlets from binary WARs](#servlets-from-binary-wars)
  - [JSP compilation](#jsp-compilation)
  - [Jakarta XML Binding](#jakarta-xml-binding)
  - [Jakarta Validation](#jakarta-validation)
  - [Dependency injection and CDI](#dependency-injection-and-cdi)
  - [Jakarta namespace compatibility](#jakarta-namespace-compatibility)
  - [Servlet lifecycle callbacks](#servlet-lifecycle-callbacks)
  - [HTTP clients](#http-clients)
- [JSON Processing and XML in binary archives](#json-processing-and-xml-in-binary-archives)
- [Cryptography and TLS in binary archives](#cryptography-and-tls-in-binary-archives)
- [JDBC](#jdbc)
  - [Disconnected row sets](#disconnected-row-sets)
- [Preferences](#preferences)
- [Files in WASI mounts](#files-in-wasi-mounts)
- [Java compiler APIs](#java-compiler-apis)
- [Formatting and localization](#formatting-and-localization)
- [jdk.unsupported](#jdkunsupported)

## API support

Each count shows **matching declarations / reference declarations** in the
runtime's virtual classfiles. A dash means the reference declares no members
in that category. Matching all declarations does not guarantee matching behavior.
See [Topics](#topics) for known differences and limitations.

The [Java SE comparison](../tests/JavaSeDeclarations.java) covers packages
exported without qualification by modules required by `java.se`. It counts
public and protected declarations with visible enclosing types, excluding
synthetic members and bridge methods. Types must match by module, binary
name, visibility and kind. Members must match by declaring type, JVM name,
descriptor, static status and visibility. A public declaration can satisfy
a protected one. The comparison does not check inherited substitutes,
generic signatures, declared exceptions, annotations or headless behavior.

**Preview APIs** are outside the compatibility target for releases where
they are in preview. The comparison excludes preview types and members,
including nested types of preview classes. Java 25 includes the final versions of
`java.lang.foreign` and `java.lang.ScopedValue`. This policy leaves the
existing language preview switches unchanged.

**Current exclusions from the Java SE inventory** include `javax.swing`,
`java.awt.datatransfer`, `java.awt.desktop`, `java.awt.dnd`, `java.awt.event`,
`java.awt.im` and all their subpackages. The Java SE counts exclude these
packages, desktop controls, windowing types and selected operations on
`Toolkit`. The inventory covers all public and protected declarations on
`GraphicsDevice` and `GraphicsConfiguration`.

The [headless desktop stubs](#headless-awt) for
`java.awt.desktop` are available from Java 9 and remain outside the inventory.
Their concrete operations throw `UnsupportedOperationException`.

The inventory includes [RMI](#rmi). unjw supports local
RMI identifiers, leases, exceptions, explicit and dynamic stubs,
`MarshalledObject`, `javax.rmi.ssl` socket factories, local JMX server management, and
[OpenTelemetry context, W3C propagation, application logs and no-op metrics](#local-jmx-and-opentelemetry).
JRMP clients can manage registry references and call external services through
remote interfaces packaged with the client. Clients can pass existing service
proxies as arguments and receive them in return values. Wasmtime builds multi-interface
proxies on demand. Outbound JMX supports plain TCP and TLS. Hosting a JMX
listener requires the optional Java library. Telemetry export remains pending.

See [browser sessions](../README.md#serve-a-browser-session) for the current
limits of interactive AWT during migration to the Rust runtime.
Headless rendering, image processing, fonts, print output and JavaBeans
remain in scope. See [Headless AWT](#headless-awt)
for the boundaries.

The references are [OpenJDK 25](#java-se-packages) and Jakarta Servlet 6.1, Annotations 3.0,
Dependency Injection 2.0, JSON Processing 2.1, CDI 4.1, Validation 3.1, Tags 3.0,
EL 6.0, Pages 4.0, Transactions 2.0, WebSocket 2.2, XML Binding 4.0,
Authentication 3.1 and RESTful Web Services 4.0. The CDI counts
include the full API. unjw targets CDI Lite. For Servlet archives that
select alternatives in `beans.xml`, use
`unjw wasm --cdi-xml-alternatives app.war -o app.wasm`.
This enables XML class and stereotype selections per bean archive.

Every registered `jakarta.*` runtime type also accepts its `javax.*` name
by default. Both names resolve to the same class. For additional Jakarta
types in the archive, unjw infers aliases unless a legacy class or Java SE
package takes precedence. See [namespace compatibility](#jakarta-namespace-compatibility).
Use `--disable-javax-to-jakarta` to disable this mapping when compiling or running
an archive. Java SE packages such as `javax.crypto` retain their original names.

To list packages by module, run `tools/low-load bash tests/compare-java-se.sh`
with JDK 25. Append a TSV output path to save missing types and missing
members of matched types. See [Testing](../README.md#testing) to refresh both tables.

<!-- api-support:start -->

### Java SE packages

Generated with OpenJDK 25.0.2+10-69 by `bash tests/compare-java-se.sh`.

| Module | Package | Types | Methods + constructors | Fields | Runtime notes |
|---|---|---:|---:|---:|---|
|  | **Java SE 25 total** | 3,125/3,125 | 27,605/27,605 | 5,438/5,438 | 158/158 packages have at least one matching type. |
| `java.desktop` | `java.applet` | 5/5 | 48/48 | — | Construction in `run` throws `HeadlessException`. `AudioClip` playback is silent. |
| `java.desktop` | `java.awt` | 58/58 | 615/615 | 394/394 | Requests that require graphics acceleration throw `AWTException`. Scaled images accept successive frames on redraw. See [browser display](#browser-display) for interactive support. |
| `java.desktop` | `java.awt.color` | 7/7 | 45/45 | 152/152 | ICC profile I/O is limited to the five bundled profiles. Arbitrary device profiles are unsupported. |
| `java.desktop` | `java.awt.font` | 20/20 | 216/216 | 199/199 | See [text layout limitations](#headless-awt) for mixed styles and bidirectional text. |
| `java.desktop` | `java.awt.geom` | 36/36 | 602/602 | 106/106 |  |
| `java.desktop` | `java.awt.image` | 55/55 | 781/781 | 86/86 | `ColorConvertOp` rounding can differ from OpenJDK. Arbitrary ICC tables and `RescaleOp` conversions between different band counts are unsupported. Support is partial for high-precision conversions, custom palettes over 8 bits, `LookupOp` color space conversions and automatic resolution selection during drawing. |
| `java.desktop` | `java.awt.image.renderable` | 7/7 | 98/98 | 3/3 |  |
| `java.desktop` | `java.awt.print` | 10/10 | 68/68 | 6/6 | Headless rasterization at 72 dpi. Each page is an IPP Print-Job. |
| `java.desktop` | `java.beans` | 41/41 | 274/274 | 8/8 | Custom persistence delegates and indexed properties have partial support. Headless applet construction fails before `AppletInitializer` callbacks. |
| `java.desktop` | `java.beans.beancontext` | 23/23 | 168/168 | 20/20 | Persistence is incomplete. |
| `java.base` | `java.io` | 86/86 | 833/833 | 89/89 | Host paths require WASI directory preopens. Headless processes have no console. Object serialization is partial. |
| `java.base` | `java.lang` | 128/128 | 1,538/1,538 | 666/666 | Threads use cooperative scheduling. `ProcessHandle` sees the runtime and its direct children. Linux redirects use guest mounts. Class loading is partial. |
| `java.base` | `java.lang.annotation` | 12/12 | 20/20 | 15/15 |  |
| `java.base` | `java.lang.classfile` | 102/102 | 674/674 | 429/429 | Stack map generation has limits for parameter type changes, multi-value stacks, reference merges and loops requiring repeated analysis. Jump widening, generation policies, buffered transforms and debug output are incomplete. Some builder methods bypass transforms. `multianewarray` rejects invalid dimensions immediately. OpenJDK 25 can defer rejection. |
| `java.base` | `java.lang.classfile.attribute` | 55/55 | 246/246 | 16/16 |  |
| `java.base` | `java.lang.classfile.constantpool` | 26/26 | 111/111 | 17/17 |  |
| `java.base` | `java.lang.classfile.instruction` | 37/37 | 125/125 | 9/9 |  |
| `java.base` | `java.lang.constant` | 12/12 | 91/91 | 77/77 | Dynamic constant canonicalization covers null, enum and primitive class bootstraps. |
| `java.base` | `java.lang.foreign` | 25/25 | 244/244 | 17/17 | The linker models a 64-bit guest ABI. File mappings are limited to `Integer.MAX_VALUE` bytes. Scalar downcalls require the [native-access build](#native-access). Automatic arenas use the shared Cleaner. |
| `java.instrument` | `java.lang.instrument` | 6/6 | 28/28 | — | Agents can register transformers, but the runtime does not rewrite bytecode. |
| `java.base` | `java.lang.invoke` | 25/25 | 279/279 | 52/52 | Reflection exposes `Proxy` as the superclass of runtime lambdas. |
| `java.management` | `java.lang.management` | 20/20 | 159/159 | 13/13 | Compilation counters include Wasmtime compilation. BufferPoolMXBean estimates accumulate direct and mapped allocations because WasmGC does not report reclamation. |
| `java.base` | `java.lang.module` | 19/19 | 136/136 | 12/12 | Class loading from custom `ModuleReader` instances is unsupported. |
| `java.base` | `java.lang.ref` | 7/7 | 22/22 | — |  |
| `java.base` | `java.lang.reflect` | 34/34 | 273/273 | 73/73 | Dynamic lookup is partial. |
| `java.base` | `java.lang.runtime` | 3/3 | 24/24 | — |  |
| `java.base` | `java.math` | 4/4 | 147/147 | 28/28 | `parallelMultiply` uses the same multiplication path as `multiply`. |
| `java.base` | `java.net` | 66/66 | 667/667 | 98/98 | TLS layering requires a native TCP socket. Basic proxy authentication is disabled by default for CONNECT. Automatic `URLConnection` caching and Unix socket channels are unavailable. |
| `java.net.http` | `java.net.http` | 22/22 | 162/162 | 7/7 |  |
| `java.base` | `java.net.spi` | 5/5 | 10/10 | 4/4 |  |
| `java.base` | `java.nio` | 14/14 | 362/362 | 2/2 | `ByteBuffer.allocateDirect` uses a WasmGC array. |
| `java.base` | `java.nio.channels` | 56/56 | 269/269 | 7/7 | Explicit INET and INET6 TCP channels use WASI Preview 2. Default Linux channels use native sockets for multicast and socket options. |
| `java.base` | `java.nio.channels.spi` | 6/6 | 47/47 | — |  |
| `java.base` | `java.nio.charset` | 12/12 | 92/92 | 14/14 | Java 8 excludes the X11-only `x-COMPOUND_TEXT` charset. |
| `java.base` | `java.nio.charset.spi` | 1/1 | 3/3 | — |  |
| `java.base` | `java.nio.file` | 47/47 | 226/226 | 26/26 | WASI directory preopens restrict paths and file stores, including ZIP and JAR access. |
| `java.base` | `java.nio.file.attribute` | 25/25 | 86/86 | 34/34 | Native attributes depend on the host filesystem. The Linux provider does not expose an ACL view. |
| `java.base` | `java.nio.file.spi` | 2/2 | 33/33 | — |  |
| `java.rmi` | `java.rmi` | 20/20 | 42/42 | 1/1 |  |
| `java.rmi` | `java.rmi.dgc` | 3/3 | 10/10 | — | After a failed lease renewal, the next stub call attempts to reconnect. |
| `java.rmi` | `java.rmi.registry` | 3/3 | 14/14 | 1/1 | Hosted registries use IPv4 loopback for standard registry handles. |
| `java.rmi` | `java.rmi.server` | 27/27 | 114/114 | 12/12 | `getClientHost()` reports loopback during dispatch. |
| `java.base` | `java.security` | 94/94 | 615/615 | 27/27 | `getInstanceStrong` selects OpenSSL-backed NativePRNG. There is no built-in DRBG engine. Automatic selection of custom signature providers, dynamic installation via `system.scope` and serialization of legacy identities are incomplete. |
| `java.base` | `java.security.cert` | 54/54 | 390/390 | 30/30 | Application PKIX checkers run after OpenSSL path validation. OCSP settings and LDAP or URI store parameters do not trigger network retrieval. |
| `java.base` | `java.security.interfaces` | 19/19 | 44/44 | 8/8 | Multi-prime RSA generation is unsupported. |
| `java.base` | `java.security.spec` | 35/35 | 146/146 | 26/26 |  |
| `java.sql` | `java.sql` | 55/55 | 1,055/1,055 | 189/189 | Applications supply JDBC drivers. Database access is partial. |
| `java.base` | `java.text` | 35/35 | 471/471 | 88/88 | Custom date number formats and the default time zone name table have partial support. Complex collation rules, localized patterns and exact hash values need further comparison. |
| `java.base` | `java.text.spi` | 6/6 | 21/21 | — | Locale matching ignores extensions. |
| `java.base` | `java.time` | 19/19 | 748/748 | 43/43 | Time zone names cover 25 locale tags per release. |
| `java.base` | `java.time.chrono` | 21/21 | 375/375 | 17/17 |  |
| `java.base` | `java.time.format` | 8/8 | 107/107 | 34/34 | `formatTo` exposes partial output to `StringBuilder` and buffers writes to other `Appendable` implementations. `localizedBy` resolves Unicode `tz` keywords using versioned CLDR data for Java 11, 17, 21 and 25. Custom temporal fields, other locale extensions and localized templates have limited coverage. |
| `java.base` | `java.time.temporal` | 16/16 | 115/115 | 58/58 |  |
| `java.base` | `java.time.zone` | 6/6 | 62/62 | 3/3 |  |
| `java.base` | `java.util` | 134/134 | 2,108/2,108 | 126/126 | Time zone names cover 25 locale tags per release. With `URLClassLoader`, `ServiceLoader` searches visible boot-layer module providers before classpath resources. |
| `java.base` | `java.util.concurrent` | 73/73 | 1,157/1,157 | 12/12 | Tasks share the cooperative Java scheduler. Fork/join timers can run late when all workers are busy. Per-task executors use a zero-keepalive pool. |
| `java.base` | `java.util.concurrent.atomic` | 16/16 | 319/319 | — |  |
| `java.base` | `java.util.concurrent.locks` | 14/14 | 201/201 | — |  |
| `java.base` | `java.util.function` | 43/43 | 79/79 | — |  |
| `java.base` | `java.util.jar` | 8/8 | 73/73 | 20/20 | Archive resources are embedded in Wasm. Class resources expose virtual classfiles. |
| `java.logging` | `java.util.logging` | 17/17 | 184/184 | 18/18 | File handlers use WASI preopened directories. Custom log managers and some configuration properties remain unsupported. |
| `java.prefs` | `java.util.prefs` | 9/9 | 104/104 | 5/5 | [Preferences](#preferences) dispatch listener callbacks synchronously. |
| `java.base` | `java.util.random` | 7/7 | 90/90 | — |  |
| `java.base` | `java.util.regex` | 4/4 | 73/73 | 9/9 | Pattern syntax is partial. |
| `java.base` | `java.util.spi` | 10/10 | 33/33 | — |  |
| `java.base` | `java.util.stream` | 21/21 | 297/297 | 3/3 | Java 25 gatherers buffer outputs. `mapConcurrent` uses cooperative virtual threads. Parallel stream partitioning is partial. |
| `java.base` | `java.util.zip` | 21/21 | 210/210 | 30/30 |  |
| `java.desktop` | `javax.accessibility` | 28/28 | 186/186 | 163/163 |  |
| `java.compiler` | `javax.annotation.processing` | 13/13 | 54/54 | 1/1 | Archive conversion does not run annotation processors. |
| `java.base` | `javax.crypto` | 35/35 | 253/253 | 9/9 | Multi-party DH and explicit agreement parameters are unavailable. KEM and KDF require application providers. |
| `java.base` | `javax.crypto.interfaces` | 4/4 | 8/8 | 3/3 |  |
| `java.base` | `javax.crypto.spec` | 22/22 | 97/97 | 4/4 |  |
| `java.desktop` | `javax.imageio` | 11/11 | 273/273 | 61/61 | Factory-created image types use AWT color and sample models. Writers produce single images. Classic TIFF requires Java 11 or later. Explicit cache directories must be preopened. |
| `java.desktop` | `javax.imageio.event` | 5/5 | 24/24 | — |  |
| `java.desktop` | `javax.imageio.metadata` | 6/6 | 165/165 | 31/31 | Codec-specific metadata is incomplete. |
| `java.desktop` | `javax.imageio.plugins.bmp` | 1/1 | 4/4 | — | The default BMP writer produces 24-bit images. |
| `java.desktop` | `javax.imageio.plugins.jpeg` | 4/4 | 28/28 | 8/8 |  |
| `java.desktop` | `javax.imageio.plugins.tiff` | 12/12 | 84/84 | 392/392 | TIFF writers require opaque RGB for JPEG compression and 1-bit data for CCITT compression. |
| `java.desktop` | `javax.imageio.spi` | 11/11 | 81/81 | 24/24 |  |
| `java.desktop` | `javax.imageio.stream` | 11/11 | 205/205 | 4/4 | Seekable stream caches use guest memory. |
| `java.compiler` | `javax.lang.model` | 3/3 | 15/15 | 26/26 |  |
| `java.compiler` | `javax.lang.model.element` | 29/29 | 143/143 | 44/44 |  |
| `java.compiler` | `javax.lang.model.type` | 18/18 | 48/48 | 22/22 |  |
| `java.compiler` | `javax.lang.model.util` | 50/50 | 262/262 | 9/9 |  |
| `java.management` | `javax.management` | 73/73 | 477/477 | 31/31 | Reflective metadata rejects nested annotation values. Remote query serialization and complex MXBean conversions are incomplete. |
| `java.management` | `javax.management.loading` | 3/3 | 6/6 | — |  |
| `java.management` | `javax.management.modelmbean` | 12/12 | 125/125 | — |  |
| `java.management` | `javax.management.monitor` | 10/10 | 129/129 | 21/21 | Periodic sampling uses the runtime timer and cooperative thread scheduler. |
| `java.management` | `javax.management.openmbean` | 25/25 | 212/212 | 16/16 | General MXBean conversion is incomplete. |
| `java.management` | `javax.management.relation` | 27/27 | 223/223 | 14/14 |  |
| `java.management` | `javax.management.remote` | 18/18 | 75/75 | 13/13 | Built-in RMI transport is unavailable. |
| `java.management.rmi` | `javax.management.remote.rmi` | 9/9 | 137/137 | 5/5 | Local RMI stubs fail the optional `jmx.remote.x.check.stub` check before credentials are sent. Replay is limited to 1,000 notifications per connection. URL discovery, automatic polling and cross-process transport are incomplete. |
| `java.management` | `javax.management.timer` | 3/3 | 54/54 | 5/5 |  |
| `java.naming` | `javax.naming` | 41/41 | 273/273 | 36/36 | Applications supply initial context providers. |
| `java.naming` | `javax.naming.directory` | 18/18 | 165/165 | 10/10 | Directory operations require an application provider. |
| `java.naming` | `javax.naming.event` | 7/7 | 24/24 | 11/11 |  |
| `java.naming` | `javax.naming.ldap` | 22/22 | 118/118 | 13/13 | Applications supply LDAP and StartTLS providers. |
| `java.naming` | `javax.naming.ldap.spi` | 2/2 | 5/5 | — |  |
| `java.naming` | `javax.naming.spi` | 12/12 | 32/32 | 3/3 | Java 8 creates an initial context factory per lookup. Java 11 and later reuse it per provider in the deployment. |
| `java.base` | `javax.net` | 2/2 | 13/13 | — |  |
| `java.base` | `javax.net.ssl` | 43/43 | 313/313 | 12/12 | TLS uses the platform providers described below. Handshake listeners run synchronously. Disabling session creation requires resumption. |
| `java.desktop` | `javax.print` | 25/25 | 90/90 | 78/78 | The WASI HTTP host submits to the printer selected by `--ipp-uri`. |
| `java.desktop` | `javax.print.attribute` | 26/26 | 139/139 | 4/4 |  |
| `java.desktop` | `javax.print.attribute.standard` | 77/77 | 338/338 | 339/339 | IPP submission uses job names and copy counts. |
| `java.desktop` | `javax.print.event` | 8/8 | 26/26 | 6/6 | Remote job monitoring is unavailable. |
| `java.rmi` | `javax.rmi.ssl` | 2/2 | 13/13 | — |  |
| `java.scripting` | `javax.script` | 12/12 | 119/119 | 15/15 |  |
| `java.base` | `javax.security.auth` | 8/8 | 41/41 | — |  |
| `java.base` | `javax.security.auth.callback` | 10/10 | 47/47 | 14/14 |  |
| `java.security.jgss` | `javax.security.auth.kerberos` | 8/8 | 91/91 | 7/7 | `KeyTab` reads files from WASI mounts on demand without caching keys. KDC refresh is unavailable. |
| `java.base` | `javax.security.auth.login` | 15/15 | 45/45 | 4/4 | Application-supplied configurations and login modules. No host login configuration. |
| `java.base` | `javax.security.auth.spi` | 1/1 | 5/5 | — |  |
| `java.base` | `javax.security.auth.x500` | 2/2 | 18/18 | 3/3 |  |
| `java.base` | `javax.security.cert` | 7/7 | 32/32 | — |  |
| `java.security.sasl` | `javax.security.sasl` | 10/10 | 43/43 | 14/14 | EXTERNAL and PLAIN clients, plus CRAM-MD5 client and server via OpenSSL. No GSSAPI, NTLM or DIGEST-MD5. |
| `java.desktop` | `javax.sound` | 1/1 | 6/6 | — | Clips remain inactive without an audio device. |
| `java.desktop` | `javax.sound.midi` | 28/28 | 223/223 | 48/48 | No device playback. |
| `java.desktop` | `javax.sound.midi.spi` | 4/4 | 22/22 | — |  |
| `java.desktop` | `javax.sound.sampled` | 34/34 | 219/219 | 45/45 | No mixers are available. |
| `java.desktop` | `javax.sound.sampled.spi` | 4/4 | 29/29 | — |  |
| `java.sql` | `javax.sql` | 19/19 | 198/198 | — |  |
| `java.sql.rowset` | `javax.sql.rowset` | 12/12 | 270/270 | 15/15 | Writing changes back to a database is incomplete. |
| `java.sql.rowset` | `javax.sql.rowset.serial` | 10/10 | 135/135 | — |  |
| `java.sql.rowset` | `javax.sql.rowset.spi` | 8/8 | 38/38 | 18/18 |  |
| `java.compiler` | `javax.tools` | 24/24 | 150/150 | 32/32 | The compiler and [documentation tool](../tests/compare-documentation-tool.sh) run without a JDK. Documentation is limited to basic class pages and an index. Custom doclets and independent module layers are unsupported. Platform class patching is incomplete. Some code generation errors lack source positions. |
| `java.transaction.xa` | `javax.transaction.xa` | 3/3 | 16/16 | 39/39 |  |
| `java.xml` | `javax.xml` | 1/1 | — | 16/16 |  |
| `java.xml` | `javax.xml.catalog` | 8/8 | 26/26 | 7/7 | File access requires guest directory grants. Catalog chains are limited to 64 levels. |
| `java.xml.crypto` | `javax.xml.crypto` | 15/15 | 65/65 | 4/4 |  |
| `java.xml.crypto` | `javax.xml.crypto.dom` | 3/3 | 22/22 | — |  |
| `java.xml.crypto` | `javax.xml.crypto.dsig` | 18/18 | 98/98 | 58/58 | Digest input is retained only when reference caching is enabled. Signing preprocessed octet streams requires an empty list of remaining transforms. |
| `java.xml.crypto` | `javax.xml.crypto.dsig.dom` | 2/2 | 12/12 | — |  |
| `java.xml.crypto` | `javax.xml.crypto.dsig.keyinfo` | 8/8 | 35/35 | 6/6 | External key retrieval is unsupported. |
| `java.xml.crypto` | `javax.xml.crypto.dsig.spec` | 12/12 | 21/21 | 4/4 |  |
| `java.xml` | `javax.xml.datatype` | 6/6 | 98/98 | 38/38 | Calendar and duration arithmetic uses fixed-width integers. Custom provider discovery and arbitrary-precision arithmetic are incomplete. |
| `java.xml` | `javax.xml.namespace` | 2/2 | 13/13 | — |  |
| `java.xml` | `javax.xml.parsers` | 6/6 | 90/90 | — | XInclude expansion and schema validation of SAX events remain incomplete. |
| `java.xml` | `javax.xml.stream` | 15/15 | 197/197 | 27/27 | Named factories consult system properties and archived services. Namespace repair is incomplete. |
| `java.xml` | `javax.xml.stream.events` | 14/14 | 59/59 | — |  |
| `java.xml` | `javax.xml.stream.util` | 4/4 | 66/66 | — |  |
| `java.xml` | `javax.xml.transform` | 12/12 | 73/73 | 12/12 | XSLT 1.0 support is partial. |
| `java.xml` | `javax.xml.transform.dom` | 3/3 | 20/20 | 2/2 |  |
| `java.xml` | `javax.xml.transform.sax` | 5/5 | 33/33 | 4/4 |  |
| `java.xml` | `javax.xml.transform.stax` | 2/2 | 13/13 | 2/2 |  |
| `java.xml` | `javax.xml.transform.stream` | 2/2 | 29/29 | 2/2 |  |
| `java.xml` | `javax.xml.validation` | 7/7 | 56/56 | — | Validation buffers input. Automatic downloads and built-in streaming validation are unavailable. |
| `java.xml` | `javax.xml.xpath` | 14/14 | 60/60 | 14/14 | Operator limits approximate JDK counting. |
| `java.security.jgss` | `org.ietf.jgss` | 8/8 | 115/115 | 35/35 | Credential acquisition and authenticated message protection are unavailable. |
| `java.xml` | `org.w3c.dom` | 29/29 | 177/177 | 48/48 |  |
| `java.xml` | `org.w3c.dom.bootstrap` | 1/1 | 4/4 | 1/1 |  |
| `java.xml` | `org.w3c.dom.events` | 8/8 | 36/36 | 8/8 | Listeners stay scoped to their registering document across adoption. |
| `java.xml` | `org.w3c.dom.ls` | 11/11 | 56/56 | 14/14 | Parsing and serialization are synchronous. HTTP output does not confirm delivery. |
| `java.xml` | `org.w3c.dom.ranges` | 3/3 | 26/26 | 7/7 |  |
| `java.xml` | `org.w3c.dom.traversal` | 4/4 | 23/23 | 16/16 |  |
| `java.xml` | `org.w3c.dom.views` | 2/2 | 2/2 | — |  |
| `java.xml` | `org.xml.sax` | 17/17 | 122/122 | — |  |
| `java.xml` | `org.xml.sax.ext` | 8/8 | 55/55 | — |  |
| `java.xml` | `org.xml.sax.helpers` | 10/10 | 160/160 | 2/2 |  |

### Jakarta packages

| Package | Types | Methods + constructors | Fields | Runtime notes |
|---|---:|---:|---:|---|
| **Jakarta total** | 905/905 | 4,797/4,797 | 543/543 | 63/63 packages have at least one matching type. |
| `jakarta.annotation` | 9/9 | 14/14 | 2/2 |  |
| `jakarta.annotation.security` | 5/5 | 3/3 | — |  |
| `jakarta.annotation.sql` | 2/2 | 19/19 | — |  |
| `jakarta.decorator` | 2/2 | — | — |  |
| `jakarta.el` | 36/36 | 227/227 | — |  |
| `jakarta.enterprise.context` | 22/22 | 38/38 | 17/17 |  |
| `jakarta.enterprise.context.control` | 2/2 | 2/2 | — |  |
| `jakarta.enterprise.context.spi` | 4/4 | 9/9 | — | Automatic context persistence is unsupported. |
| `jakarta.enterprise.event` | 10/10 | 27/27 | 7/7 | Async notification can run inline when the host cannot schedule workers. |
| `jakarta.enterprise.inject` | 29/29 | 52/52 | 7/7 | XML alternatives are opt-in per deployment. |
| `jakarta.enterprise.inject.build.compatible.spi` | 36/36 | 270/270 | — | Build-compatible extensions run in an isolated Wasmtime store. Support for `MetaAnnotations`, `BeanInfo`, `ObserverInfo` and `InterceptorInfo` is partial. |
| `jakarta.enterprise.inject.literal` | 4/4 | 5/5 | 4/4 |  |
| `jakarta.enterprise.inject.se` | 2/2 | 22/22 | — | Service discovery uses the application archive. A container provider is required. |
| `jakarta.enterprise.inject.spi` | 54/54 | 213/213 | 14/14 | Extension markers affect `BeanManager` queries. Java reflection still shows the original declarations. |
| `jakarta.enterprise.inject.spi.configurator` | 11/11 | 106/106 | — |  |
| `jakarta.enterprise.invoke` | 2/2 | 4/4 | — | Applications supply invoker implementations. |
| `jakarta.enterprise.lang.model` | 4/4 | 49/49 | 14/14 |  |
| `jakarta.enterprise.lang.model.declarations` | 8/8 | 78/78 | 6/6 |  |
| `jakarta.enterprise.lang.model.types` | 10/10 | 57/57 | 15/15 |  |
| `jakarta.enterprise.util` | 4/4 | 12/12 | 1/1 |  |
| `jakarta.inject` | 6/6 | 2/2 | — |  |
| `jakarta.json` | 23/23 | 192/192 | 22/22 |  |
| `jakarta.json.spi` | 1/1 | 35/35 | 1/1 | The built-in provider can be replaced through `ServiceLoader`. |
| `jakarta.json.stream` | 9/9 | 69/69 | 11/11 |  |
| `jakarta.security.auth.message` | 9/9 | 26/26 | 8/8 |  |
| `jakarta.security.auth.message.callback` | 14/14 | 42/42 | — |  |
| `jakarta.security.auth.message.config` | 9/9 | 28/28 | 1/1 | An explicit factory takes precedence over the Java security property. |
| `jakarta.security.auth.message.module` | 2/2 | 4/4 | — | The servlet container does not dispatch to authentication modules. |
| `jakarta.servlet` | 45/45 | 378/378 | 36/36 |  |
| `jakarta.servlet.annotation` | 11/11 | 43/43 | 4/4 | Deployment annotations are scanned at compile time. |
| `jakarta.servlet.descriptor` | 3/3 | 17/17 | — |  |
| `jakarta.servlet.http` | 22/22 | 224/224 | 55/55 | The host manages sessions and HTTP transport. See [Tomcat context settings](#tomcat-context-settings) for redirects and session cookies. |
| `jakarta.servlet.jsp` | 12/12 | 94/94 | 18/18 | JSP pages compile at build time. Scriptlets and custom tags have [limited support](#jsp-runtime-factory). |
| `jakarta.servlet.jsp.el` | 4/4 | 24/24 | — |  |
| `jakarta.servlet.jsp.jstl.core` | 8/8 | 70/70 | 21/21 |  |
| `jakarta.servlet.jsp.jstl.fmt` | 2/2 | 10/10 | — |  |
| `jakarta.servlet.jsp.jstl.sql` | 3/3 | 9/9 | — |  |
| `jakarta.servlet.jsp.jstl.tlv` | 2/2 | 6/6 | — |  |
| `jakarta.servlet.jsp.tagext` | 26/26 | 160/160 | 28/28 |  |
| `jakarta.transaction` | 19/19 | 56/56 | 17/17 | Transactions support one-phase commit with a single XA resource. Distributed recovery and CDI transaction interception are unavailable. |
| `jakarta.validation` | 52/52 | 185/185 | 11/11 | See [validation coverage and limits](#jakarta-validation). |
| `jakarta.validation.bootstrap` | 2/2 | 4/4 | — | Application resolvers and archive providers take precedence over the built-in provider. |
| `jakarta.validation.constraints` | 45/45 | 105/105 | 7/7 |  |
| `jakarta.validation.constraintvalidation` | 2/2 | 3/3 | 2/2 |  |
| `jakarta.validation.executable` | 3/3 | 7/7 | 6/6 | REST routes invoke [validation](#jakarta-validation) automatically. [CDI executable validation](../src/wasm/bytecode/bean_validation/interception.rs) checks arguments and return values for selected signatures. |
| `jakarta.validation.groups` | 3/3 | 3/3 | — |  |
| `jakarta.validation.metadata` | 18/18 | 53/53 | 7/7 | [Constraint searches and executable metadata](#jakarta-validation). Partial behavior. |
| `jakarta.validation.spi` | 3/3 | 14/14 | — |  |
| `jakarta.validation.valueextraction` | 9/9 | 14/14 | — | Support for value extraction is partial. |
| `jakarta.websocket` | 42/42 | 144/144 | 16/16 | Built-in client for programmatic and annotated endpoints on Java 11+ (tested on Java 25). |
| `jakarta.websocket.server` | 8/8 | 37/37 | 4/4 | HTTP upgrade and frame dispatch are unavailable. |
| `jakarta.ws.rs` | 45/45 | 179/179 | 25/25 | [WAR dispatch](#rest-resource-dispatch) supports a subset of regular expressions in resource paths. |
| `jakarta.ws.rs.client` | 17/17 | 261/261 | 1/1 | Transport requires an application provider. |
| `jakarta.ws.rs.container` | 13/13 | 83/83 | 1/1 | WARs do not register filters automatically. |
| `jakarta.ws.rs.core` | 42/42 | 452/452 | 127/127 | Input stream handling is incomplete. |
| `jakarta.ws.rs.ext` | 16/16 | 54/54 | 1/1 | Built-in delegate and application providers. See [REST](#rest-resource-dispatch). |
| `jakarta.ws.rs.sse` | 9/9 | 49/49 | 2/2 | Applications supply the event stream transport. |
| `jakarta.xml.bind` | 30/30 | 252/252 | 14/14 | See [XML binding limits](#jakarta-xml-binding). |
| `jakarta.xml.bind.annotation` | 40/40 | 67/67 | 10/10 |  |
| `jakarta.xml.bind.annotation.adapters` | 7/7 | 17/17 | — |  |
| `jakarta.xml.bind.attachment` | 2/2 | 9/9 | — | Applications supply attachments. JAXB provides a minimal object-backed `DataHandler`. |
| `jakarta.xml.bind.helpers` | 8/8 | 99/99 | — |  |
| `jakarta.xml.bind.util` | 3/3 | 10/10 | — | `JAXBSource` and `JAXBResult` buffer XML in memory. |

<!-- api-support:end -->

### Jakarta implementation boundaries

The package table counts API declarations. The following services need an application provider or additional container support.

| Area | Built into unjw | Requires an application provider or additional support |
|---|---|---|
| [WebSocket](../src/wasm/bytecode/websocket/config.rs) | Endpoint configuration, client provider discovery and WAR route discovery | The built-in client accepts programmatic endpoints and a subset of annotated clients. Servlet Upgrade and server frame dispatch are unavailable. |
| [REST](#rest-resource-dispatch) | WAR resource dispatch and response handling | Synchronous HTTP requests have a built-in client. The built-in SSE client uses the same WebTarget transport. The built-in RuntimeDelegate supplies builders and header conversions. |
| [CDI](../src/wasm/bytecode/cdi/se.rs) | WAR dependency injection and lifecycle support | Standalone `SeContainerInitializer` needs a provider. Applications supply invokers. |
| [Authentication](../tests/fixtures/JakartaAuthFactoryProbe.java) | Factory selection, callbacks and policy objects | Applications supply the factory and modules. Automatic Servlet dispatch is unavailable. |
| [Validation](#jakarta-validation) | Built-in validator and precompiled XML mappings | Runtime selections are limited to linked bean declarations. |
| [NoSQL](#jakarta-nosql) (separate from the package table) | API and CDI integration | An external provider implements database operations and mapping. |

### JDK compatibility extensions

The following counts cover public declarations in the three packages exported
by OpenJDK 25's `jdk.unsupported` module. They are separate from the Java SE
inventory. See [JDK compatibility limits](#jdkunsupported).

| Package | Types | Methods + constructors | Fields | Runtime notes |
| --- | ---: | ---: | ---: | --- |
| `com.sun.nio.file` | 4/4 | 9/9 | 9/9 | Linux watch registration accepts sensitivity hints. File providers can still reject individual options. |
| `sun.misc` | 3/3 | 96/96 | 22/22 | Signal handlers run asynchronously on guest daemon threads. `Unsafe` uses checked guest addresses, shared arena storage on Java 25 and the same park permits as `LockSupport`. |
| `sun.reflect` | 1/1 | 14/14 | — | Serialization constructors invoke the selected superclass constructor. Java 25 default serialization handles use guest stream callbacks for linked application classes. |

## API inventories

- Preview APIs are outside the compatibility target while they are in preview (based on the reference JDK's `PreviewFeature` metadata).
- Four-argument `FileChannel.map`: each mapping is subject to the NIO `Integer.MAX_VALUE` byte size limit.
- In standard builds, `SymbolLookup` has no host symbols and the linker cannot load libraries or call external functions. See [optional native access](#native-access).
- Guest addresses (`ValueLayout.ADDRESS` / `MemorySegment.ofAddress`): copying numeric address bytes to an unrelated scope does not transfer the retained target reference, and ordinary address loads only resolve targets retained by that scope.
- Address target views: report the global scope, but unjw additionally enforces the original allocation's lifetime and thread checks on access; unmapped targets (including null pointers) can report a length while rejecting data access, and target views are limited to the signed 32-bit WasmGC array size range.
- `MemorySegment.reinterpret`: a slice can grow only up to the end of the underlying allocation, with access checks covering both the original allocation and the new scope; raw guest address lookup excludes automatic arenas and direct buffers (only existing views of their backing arrays can be resized).
- `Arena`: allocations are limited by WasmGC array sizes and the runtime heap, guest addresses cannot be passed to host native libraries as pointers, and automatic cleanup timing depends on GC. A cleanup callback that retains the arena prevents its collection.
- Jakarta WebSocket uses an application provider when registered. Without one, the built-in client uses the Java HTTP transport on Java 11+ for `connectToServer` with a programmatic `Endpoint` instance or a public concrete subclass with a public no-argument constructor. Programmatic clients can supply a message type explicitly. The new single-argument overload resolves concrete `Whole<T>` and `Partial<T>` handlers from classfile signatures, including inherited bindings. Use explicit types for lambdas and erased signatures. Public concrete `@ClientEndpoint` classes can receive whole and partial `String`, `byte[]` and `ByteBuffer` messages, plus `PongMessage`. Client sessions preserve the request URI and query, even where Tomcat 11.0.27 returns null. Idle expiry sends 1001 and reports 1006 locally. WebSocket annotations are local to their declaring class. `@OnMessage.maxMessageSize` applies to whole messages in bytes. Partial handlers ignore this attribute. A positive async send timeout sets a deadline in milliseconds. Expiry fails the send and closes the affected connection because a frame may be partially written. Zero and negative values disable the deadline. Extensions and Servlet upgrades remain unsupported.
  - [Client configurators](../tests/fixtures/WebSocketConfiguratorProbe.java) can be supplied through the builder or `@ClientEndpoint`. The request map initially contains the preferred subprotocols, if any, under `Sec-WebSocket-Protocol`. Applications can change this offer and add headers subject to the HTTP transport's restrictions. The transport generates Host, Connection, Upgrade, Sec-WebSocket-Key and Sec-WebSocket-Version separately. The callback cannot inspect these generated fields. Only successful handshakes invoke `afterResponse`, before `onOpen`. On HTTP 403, unjw throws `WebSocketHandshakeException` (an `IOException`) with the response status. Tomcat 11.0.27 throws `DeploymentException`. A missing public no-argument configurator constructor produces a `DeploymentException` without Tomcat’s nested `NoSuchMethodException`. A throwing constructor exposes its original exception directly as the cause, omitting Tomcat’s intermediate `InvocationTargetException`.
  - [WAR discovery](../tests/compare-websocket-war.sh) records public concrete `@ServerEndpoint` classes and paths in the Wasm module. For automatic deployment, equivalent paths, missing public no-argument constructors, duplicate callbacks and unsupported callback signatures fail conversion. When a [ServerApplicationConfig](../tests/compare-websocket-selection.sh) is present, the application selects endpoints at startup. Each selector receives candidates from its own archive. The container combines the returned classes and programmatic configurations and checks the resulting paths for conflicts before serving requests. [Explicit registration](../tests/compare-websocket-registration.sh) through both `ServerContainer.addEndpoint` overloads is available to startup listeners via the `jakarta.websocket.server.ServerContainer` context attribute. When a Servlet initializer, application selector and context listener submit the same annotated endpoint, it is registered once. Explicit configuration objects still undergo path conflict checks. A conflicting route raises `DeploymentException`. Registration currently ends at startup. Incoming WebSocket dispatch and `upgradeHttpToWebSocket` remain unsupported.
  - The current session appears in `getOpenSessions()` during `onOpen`. A handler change during a fragmented message takes effect on the next message. Session attributes remain available during `onClose`. After that callback, `isOpen()` returns false, `close()` is idempotent and other session operations throw `IllegalStateException`. The [client session test](../tests/fixtures/WebSocketClientProbe.java) covers this lifecycle on Java 25.
  - [Terminal transport errors](../tests/fixtures/WebSocketTerminalProbe.java) trigger `onError` followed by one local `onClose` with code 1006, even if the error handler throws. Recoverable decoder failures keep the connection open.
  - If [`onOpen` fails](../tests/fixtures/WebSocketOpeningFailureProbe.java), unjw reports the original exception to `onError`, attempts a close with code 1001 and an empty reason, and reports 1006 locally. The caller receives a `DeploymentException` with the original cause. In the same scenario Tomcat 11.0.27 sent code 1002 with the application exception message and threw `IllegalArgumentException`.
  - The client passes a supplied `ClientEndpointConfig.getSSLContext()` to the HTTP client for that connection. A null context retains the default. The [two-connection TLS test](../tests/fixtures/WebSocketContextProbe.java) passed on Java 25.
  - When the endpoint lacks an error handler or `onError` itself throws, the built-in client reports the exception class to standard error. The diagnostic omits the payload and exception message.
  - The new [codec support](../tests/fixtures/WebSocketCodecProbe.java) covers Text, Binary, TextStream and BinaryStream via client annotations or configuration. Stream codecs buffer a whole message. Annotated custom message parameters require the declared decoder output type.
  - Batching defaults to off. The new opt-in 8 KiB buffer is shared by Basic and Async. `flushBatch()`, disabling batching and control frames drain it. Batched sends complete on local acceptance.
  - `getSendStream()` and `getSendWriter()` now buffer one fragment and reserve the data channel until close. Stream sends, inferred handlers and annotated subclasses passed the loopback comparison. With a 7-byte annotation and a larger session buffer, unjw closes on `😀あx` with 1009 where Tomcat 11.0.27 replies.
  - The loopback tests passed for annotated integer and boolean conversions, standard and custom codecs, batching and error reporting. The `Reader` and `InputStream` handlers receive one fully buffered message and retain the session buffer limit. `@OnMessage.maxMessageSize` does not apply to these stream parameters. The [loopback comparison](../tests/compare-websocket-container.sh) uses Tomcat 11.0.27 on Java 25.
- Jakarta Transactions: the standalone Transactions API JAR does not provide a coordinator; distributed recovery and automatic interception of `@Transactional` methods remain unsupported.
- `AuthConfigFactory.getFactory()`: returns `null` when neither an explicitly installed factory nor the `authconfigprovider.factory` security property is set; automatic Servlet authentication module dispatch is pending.

## Tomcat context settings

- `META-INF/context.xml`: read only from the outer WAR archive (UTF-8) at compile time, so changes require recompilation; external Tomcat configuration files and Spring Boot property binding are outside this mechanism.
- `sendRedirectBody` defaults to `false`. When enabled, `sendRedirect` with buffer clearing writes an English HTML link using the response character encoding. Directory redirects from the default servlet use the same setting. With `clearBuffer=false`, the existing body is preserved. The [redirect comparison](../tests/tomcat-context.py) covers HTTP/1.0 and HTTP/1.1, including HTML escaping and UTF-16BE. Localized redirect messages are not implemented.
- `contextGetResourceRequiresSlash` defaults to `false`. With `true`, a relative path passed to `ServletContext.getResource` throws `MalformedURLException` and `getResourceAsStream` returns `null`. The setting does not affect `getResourcePaths`, which always requires a leading slash for non-null paths.
- Tomcat `Context` configuration: only a subset of [Tomcat Context configuration](https://tomcat.apache.org/tomcat-11.0-doc/config/context.html) is supported; other root attributes have no effect, `WatchedResource` is ignored, and unsupported child elements such as `Valve` or `Resource` are rejected at compile time.

## REST resource dispatch

- The [delegate tests](../tests/fixtures/RestDelegateProbe.java) cover an explicit instance, service metadata, the system property, and rediscovery after reset. The [built-in delegate](../tests/fixtures/RestBuiltinDelegateProbe.java) provides URI, link, response and variant builders and header conversion for media types, entity tags, cache control, cookies and links. The [SE configuration builder](../tests/fixtures/RestConfigurationProbe.java) snapshots its properties on build. The [comparison suite](../tests/compare-rest-interfaces.sh) checks the following differences from Jersey 4.0.0 directly in unjw. The [variant builder](https://jakarta.ee/specifications/webprofile/11/apidocs/jakarta/ws/rs/core/Variant.VariantListBuilder.html) resets after build and leaves the returned list intact. Reusing a configuration builder leaves earlier configurations unchanged. An unset [SSL context](https://jakarta.ee/specifications/webprofile/11/apidocs/jakarta/ws/rs/SeBootstrap.Configuration.html) resolves to `SSLContext.getDefault()`.
- The [built-in response](../tests/fixtures/RestResponseProbe.java) supports in-memory entities, typed cookies and links. Header maps use case-insensitive names. Reading a single header formats only its values. [Response stream tests](../tests/fixtures/RestBodyProbe.java) cover byte arrays, strings with a declared charset, raw streams, buffering and close failures. `GenericType` selects the raw class. Conversion of parameterized elements and custom message body readers remain incomplete.
- REST delegate, client and SSE discovery checks application service providers, then the guest's `java.home/lib/jaxrs.properties`, then system properties. An inaccessible or malformed file is ignored. The built-in delegate is the last fallback. The synchronous client reuses a guest HttpClient per REST client on Java 11 and later. Java 8 uses HttpURLConnection. [Standalone configuration](../tests/fixtures/RestConfigurationProbe.java) resolves an omitted port or `-1` to 8080 for HTTP and 8443 for HTTPS. Explicit port zero is preserved for OS allocation. URI builders support templates, resource paths, matrix parameters and query parameters.
- [Standalone REST entity providers](../tests/compare-rest-server-providers.sh) use explicit Application class and singleton registrations. A class implementing both reader and writer shares an instance. Client registrations and unregistered `@Provider` classes do not participate in standalone resource method selection. For methods sharing a path and HTTP verb, the standalone server and WAR use the same media selection rules. Content-Type selects compatible inputs before Accept ranks outputs. Incompatible inputs yield 415 and unacceptable outputs yield 406 before parameter conversion.
- [Parameter converters](../tests/fixtures/RestParameterResource.java) apply to resource method arguments. Standalone applications register a `ParamConverterProvider` class or singleton. WAR discovery accepts public `@Provider` classes implementing that interface directly with a public no-argument constructor. Providers take precedence over built-in conversions for path, query, header, matrix, cookie and URL-encoded form values. Both servers parse form fields independently of the query string and honor the request charset. Invalid form escapes return 400. Multipart parameters use the separate part handling described below. For `List<T>`, `Set<T>` and `SortedSet<T>` with a concrete class T, conversion applies to each element. Defaults are converted on initialization unless the converter class has `@ParamConverter.Lazy`. A missing primitive without a default receives zero or false.
- [Standalone and WAR resource injection](../tests/fixtures/RestInjectionResource.java) uses the same converter selection for public constructor arguments, mutable public instance fields, public setters and nested `@BeanParam` objects. A setter supplies its method annotations and its argument type. Each generated servlet caches the converter and eager default per declaring class, member signature and argument index. Both servers select the longest public constructor whose arguments have supported injection sources. Standalone class registrations receive a fresh resource per request. For an existing singleton, only the resource method arguments receive request values. A method-level `@BeanParam` creates a new bean on each call.
- Following [Jakarta REST 4.0, section 3.2](https://jakarta.ee/specifications/restful-ws/4.0/jakarta-restful-ws-spec-4.0), conversion failures produce 400 for headers and cookies and 404 for path, query and matrix values. A converter can supply a response by throwing `WebApplicationException`.
- The built-in [SSE client](../tests/compare-rest-sse.sh) reads UTF-8 incrementally. Each event has a 2 MiB limit by default. Set `WebTarget.property("unjw.rest.maxEventBytes", bytes)` to change it. The limit counts the nonempty lines including their line endings, excluding the blank separator. An oversized event triggers `onError` with a ProcessingException and closes the connection. Complete events preceding it remain deliverable.
- The [standalone HTTP and HTTPS SSE server](../tests/compare-rest-sse-server.sh) supports injected Sse and SseEventSink parameters and broadcasting. A send completes when Hyper consumes the frame. This does not guarantee delivery to the peer. Each connection queues up to 64 events with a 2 MiB budget for encoded frames including the frame in progress. Overflow or 10 seconds without progress on a pending send closes only that connection and fails outstanding sends. Idle streams have no send deadline. Normal close drains queued frames. Java callbacks run sequentially, so waiting synchronously for completion can delay other requests. On standalone HTTPS the Java handshake runs before the response driver takes ownership of the stream. The driver closes the socket when streaming ends.
- [WAR SSE](../tests/compare-rest-sse-war.sh) uses the same send limits. A void resource method can retain its injected sink and send from another request. Filters can set headers on the standard response. A wrapped response causes UnsupportedOperationException before the resource method runs (HTTP 500 with the default error handler), since deferred writes cannot yet pass through the wrapper. The WAR test covers HTTP/1.1 and cleartext HTTP/2 with both core Wasm and WASI HTTP components. Overflow fails the server-side send stage. A client can observe end of stream without an HTTP/2 reset. [Another stream on the same connection](../tests/fixtures/rest_sse_http2.mjs) can still subscribe and receive events.
- A normal end of stream or HTTP 204 triggers completion. An invalid response triggers `onError` with a WebApplicationException. HTTP 503 with a valid Retry-After schedules another request. A [read failure](../tests/compare-rest-sse-reconnect.sh) retries with Last-Event-ID when available. The default delay is 500 ms, configurable via `reconnectingEvery` or a server retry field. The cooperative scheduler can delay cancellation during a blocking read.
- [Standalone REST](../tests/compare-rest-server.sh) accepts an Application class or instance through `SeBootstrap.start`. The guest binds a ServerSocket or SSLServerSocket using the configured host, port and SSLContext. The Servlet HTTP connection driver parses requests and sends responses in the same process. `Instance.configuration().port()` reports the assigned port. A bind failure completes the start stage exceptionally. `stop()` closes the listener and cancels pending reads. The built-in HTTP and HTTPS listeners each admit up to 256 concurrent reads, counting completed requests awaiting dispatch. The Java application handles one request at a time. The built-in HTTPS listener starts concurrent HTTP reads only after JSSE completes each handshake in the guest. A slow handshake can still delay acceptance. Custom listeners retain sequential acceptance and reads.
- The compiler prelinks per-method invocation adapters for small, closed applications with resolvable public resource methods. Application registration at startup still determines which endpoints are public. Public interface defaults with a single inherited declaration can be prelinked. Class declarations take precedence. Split deployments, possible runtime class definitions, archives with more than 128 classes, competing interface declarations and bridge methods retain reflective dispatch.
- Standalone dispatch uses the [same path template parser](../src/wasm/archive_runtime/rest.rs) as WAR deployment. Exact routes take priority. Parameters support `@PathParam`, `@QueryParam`, `@HeaderParam`, and `@DefaultValue` with strings, booleans and numeric primitives or their wrappers. For strings and supported wrapper types, `List<T>`, `Set<T>` and `SortedSet<T>` receive unmodifiable collections. A missing parameter yields an empty collection unless a default is specified. One unannotated String, byte array or multipart `List<EntityPart>` can receive the body. The server buffers up to 2 MiB by default, including chunked requests. Set `unjw.rest.maxRequestBytes` to a nonnegative integer on the configuration builder to change the byte limit. Larger requests receive HTTP 413 before resource invocation.
- Standalone exception handling uses explicitly registered `ExceptionMapper<T>` classes or singleton instances. The closest exception superclass wins, with the lowest numeric `@Priority` breaking ties. The mapper type must be resolvable from the compiled classes. A null mapping returns 204. Mapper failures return 500 without invoking another mapper. Without a matching provider, `WebApplicationException` retains its response. Numeric conversion errors map to 404 for path and query parameters and 400 for headers.
- The server invokes Java resource methods sequentially and closes each connection after the reply. A missing path defaults to 404, a method mismatch to 405 with Allow, and a null result to 204. Explicit HEAD and OPTIONS handlers take precedence over GET without a response body and automatic OPTIONS with Allow. A REST Response supplies its status, repeated headers and entity. Hyper manages connection headers and framing. Byte arrays, including those wrapped in `GenericEntity`, retain their bytes and default to `application/octet-stream`. Standalone servers run the explicitly registered REST providers and filters described above. Servlet deployment services and Servlet security constraints do not apply to standalone mode.
- The [HTTP client test](../tests/compare-rest-transport.sh) verifies client and target configuration, URI templates and query parameters, GET, text POST, response charset, HTTP error bodies, invalidation after close, and rejection by `--allow-outgoing`. Built-in request body conversions cover strings, byte arrays and multipart form data. Loopback HTTP and HTTPS tests use a temporary CA and verify that the untrusted server is rejected before the test CA is enabled. On Java 11 and later the [mutual TLS test](../tests/compare-rest-tls-stores.sh) exercises both orders of keyStore and trustStore and resets the managers with sslContext. HTTPS requests reject custom hostname verifiers and, on Java 8, explicit TLS contexts. `Invocation.submit`, `async()` and `rx()` reuse the same transport through guest CompletableFuture tasks. The builder accepts an application-owned ExecutorService. The default pool uses cooperative scheduling. Cancellation before execution skips the request. Cancellation during I/O does not guarantee interruption. Callback result types must be resolvable from compiled classes. The built-in reactive invoker supports CompletionStage. For other invokers, `rx(Class)` consults registered `RxInvokerProvider` instances in priority order and passes the configured executor. An unsupported invoker class causes IllegalStateException.
- [Client entity providers](../tests/compare-rest-writers.sh) can be registered by class or instance. The client uses the provider's resolvable type argument, class-level `@Produces` or `@Consumes`, and registration priority. A writer can modify headers for one invocation. Its output is buffered in memory before transmission. A reader receives the response stream and the requested type. Call `bufferEntity()` before reading to repeat the conversion. These registrations do not apply to standalone servers or EntityPart. Registered [reader and writer interceptors](../src/wasm/bytecode/rest/client/provider/interceptors.rs) run in ascending numeric priority. Each call to `proceed()` advances the chain. The final provider sees the updated type, annotations, media type and stream. Filters and interceptors share properties for one invocation. A returned InputStream stays readable until closed by the caller or the response.
- [Client filters](../tests/compare-rest-filters.sh) can be registered by class or instance. The client orders request filters by increasing priority and response filters by decreasing priority. Responses returned by `abortWith` pass through response filters without making an HTTP request. The builder also imports filter registrations from third-party Configuration objects. [Feature configuration](../src/wasm/bytecode/rest/client/provider/features.rs) processes nested registrations on a private copy before publishing the configuration. A feature returning false is not enabled. Request filters can wrap the outbound stream before serialization. Response filters can replace the response stream before reading.
- The built-in [EntityPart builder](../tests/fixtures/RestPartProbe.java) accepts strings, byte arrays and input streams. Raw streams remain the caller's responsibility. Typed reads close the stream even on conversion failure. Standalone parts discover application classes explicitly annotated with `@Provider` with resolvable type arguments and a usable no-argument constructor. The writer runs during `EntityPart.Builder.build()` and the reader during typed access. Client registrations are separate.
- The [REST client](../tests/compare-rest-multipart.sh) and [standalone and WAR servers](../tests/compare-rest-multipart-server.sh) support `multipart/form-data` lists. Use `GenericType<List<EntityPart>>` for typed client reads and declare a server result as `List<EntityPart>` or use a Response with an explicit multipart media type. For multipart methods, a scalar `@FormParam` binds the first matching part to String, InputStream or EntityPart. String conversion uses the part charset or UTF-8 by default. The sender closes each stream after reading. REST buffers the body in memory and uses the Servlet parser's limit of 50 parts and 512 bytes of headers per part when decoding. The standalone request size limit also applies. Invalid framing returns 400 on the server or raises ProcessingException on the client.
- The [REST contract comparisons](../tests/compare-rest-interfaces.sh) use Jersey only as an OpenJDK reference provider. The guest checks the [Jakarta REST ResponseBuilder contract](https://jakarta.ee/specifications/restful-ws/4.0/apidocs/jakarta.ws.rs/jakarta/ws/rs/core/response.responsebuilder) for status codes outside 100–599 and checks that a cloned builder can change a header independently. Jersey 4.0.0 accepts status 600 and shares the cloned header list in these tests. A separate guest assertion checks a quoted semicolon in a Link title because this Jersey version rejects that header.
- WAR resource methods can return `Response` or throw `WebApplicationException`. Both paths forward status, media type and repeated headers through the servlet response. The transport manages framing. Supported entities include strings, bytes, JSON-P values and `StreamingOutput`, including values wrapped in `GenericEntity`. A null result produces 204. The [WAR writer tests](../tests/compare-rest-multipart-server.sh) cover direct return values and wrapped entities. The servlet receives header changes made by the writer before it sends the body.
- Pending WAR features include dynamic provider selection, singleton providers, server filters and interceptors, CDI resource construction, and combining form parameters with a raw entity.
- A WAR may declare one direct subclass of `Application` annotated with `@ApplicationPath`. Default or empty registration selects the discovered public root resources and providers. A nonempty literal `getClasses()` set selects only the listed classes, including providers without `@Provider`. The linker recognizes `Set.of`, `Collections.singleton` and `Collections.emptySet` with class literals. For a WAR without server providers, the runtime reads dynamic class and instance registrations once at startup. Discovery requires both sets to be empty. [Singleton resources](../tests/rest/SingletonApi.java) retain their identity across requests and paths, including instances with no public constructor. Multiple instances of the same class and singleton registration with request injection are rejected. Only selected classes participate in media negotiation. Unselected resources return 404. Unknown registrations and conflicting methods selected together fail startup. Other dynamic registrations and overridden `getProperties()` fail conversion. [The selection test](../tests/compare-rest-selected.sh) checks that other resources and providers remain inactive. Use `--jersey` to run the shared HTTP cases against Jersey. The WAR discovery and startup rejection checks require unjw. The standalone `EntityPart` builder retains its own annotation lookup.
- WAR discovery accepts public `@Provider` classes with a public no-argument constructor that implement `ExceptionMapper<T>` with a concrete exception type. Discovery follows application superclasses and interfaces and substitutes their type arguments. Public concrete classes with a public no-argument constructor can also directly implement `MessageBodyReader` or `MessageBodyWriter` or both. WAR reader selection passes the parameter type, annotations, request headers and Servlet input stream to the chosen provider. Other provider shapes fail compilation so a request filter cannot be silently omitted.
- Jersey 4.0.0 fails to resolve the exception type of the test application’s StockMapper. The [reference server](../tests/rest/MapperTypes.java) explicitly declares the two inherited mapper types and inherits the application methods. The WARs contain only the original providers.
- For exceptions thrown by the resource method, the closest mapped superclass wins. Lower `@Priority` numbers win for identical types. Each selected mapper uses a shared instance initialized on first use. A null mapped response yields 204. A runtime exception thrown by the mapper yields 500 without invoking a second mapper. Exceptions during parameter binding, resource construction and response writing bypass this mapping.
- [REST path templates](../src/wasm/http/servlet/binary_annotations/rest/template.rs) use the same Java regex parser at build time and at run time for the selected Java release. Repeated path variable names are rejected. Numeric backreferences count the enclosing captures in the combined path. Prefer named backreferences inside a variable. The [ordered NFA](../crates/unjw-regex/src/engine/pike.rs) merges equivalent paths for eligible expressions. Other expressions, including backreferences and lookarounds, can still incur expensive backtracking on untrusted paths. There is no forced match timeout.
- Overlapping path matching: for `codes/{id:[0-9]{2,4}}` vs. `codes/{code}` on `codes/0042`, unjw prioritizes the explicit pattern under Jakarta REST 4.0 matching order, whereas Jersey 4.0.0 selected the generic method.
- Duplicate media types: methods sharing a path and HTTP verb with duplicate input and output type sets cause a compilation error.
- Injection and `@BeanParam`: non-public injection points and members on non-public superclasses are unsupported, constructor ties follow classfile order, and `@BeanParam` cycles or combinations of nested form inputs with a raw body fail during WAR compilation.
- `@MatrixParam` reads the final request path segment. Literal semicolons delimit parameters before percent decoding, and a plus in the path remains a plus. Servlet routing still uses the normalized path. `@Encoded` on a resource class, method or parameter preserves the received spelling of path, query, matrix and URL-encoded form values. Names are decoded for lookup. Invalid form escapes still produce HTTP 400. Path matching uses the decoded path, so this option does not change which paths the Servlet container accepts.
- REST collection binding supports `List<T>`, `Set<T>` and `SortedSet<T>` for a concrete element class with a supported scalar conversion. Values are collected separately by source. Lists keep duplicates, sets deduplicate after conversion, and sorted sets use natural order. Missing inputs produce an empty collection or a single converted default. The generated servlet exposes unmodifiable views. Raw collections, nested parameterized elements, unresolved variables and wildcards fail WAR compilation.
- Form, cookie, and body handling: `application/x-www-form-urlencoded` parsing uses the Servlet parser and its size limits (defaulting to UTF-8 when no charset is specified), cookie lookup preserves percent escapes, and `String`/`byte[]` entity bodies are consumed once before parameter lookup and materialized in memory.
- Content negotiation: media selection (`@Produces` / `Accept`) compares only type and subtype; media parameters such as profiles are not used to distinguish candidates.
- CDI and REST honor an empty `@ValidateOnExecution(type={})` as `NONE`, even when the declaring type enables validation. With explicit kinds, `NONE` is ignored. [Jakarta Validation 3.1 §11.1.2](https://jakarta.ee/specifications/bean-validation/3.1/jakarta-validation-spec-3.1) forbids combining `IMPLICIT` with other kinds. unjw reports this as a `ValidationException` before invoking the affected constrained method or constructor when automatic validation is enabled.
- Validation follows the original method declaration’s `@ValidateOnExecution` policy. A generic interface can supply REST binding annotations through a javac bridge, including a bridge forwarding to an inherited implementation. A local REST annotation suppresses inheritance of the REST contract. Conflicting policies on parallel interfaces remain unresolved. Setting `enabled="false"` disables executable checks even with an explicit `ALL` while resource bean validation still runs.
- Fallback error handling: unsupported HTTP methods and error bodies use Servlet behavior.

## RMI

- The runtime supports outbound JRMP and client-side distributed garbage collection. Standard RMI exports and registries are local to the guest. Incoming JRMP calls to locally exported application services and server-side distributed garbage collection for these exports are unsupported.
- `RMIClassLoader` does not download classes from a remote codebase.
- `MarshalledObject` requires classes to be available locally; remote codebase loading and replacing exported objects with stubs are unsupported.
- `RemoteServer.getClientHost()` returns `127.0.0.1` during local dispatch, `RemoteServer` call logging (`sun.rmi.server.call`) uses the runtime's own date format for the output prefix, and creating an `RMISecurityManager` leaves `System.getSecurityManager()` `null`.
- Local direct calls with incompatible client and server signatures do not emulate the full JRMP byte stream.
- Per-export deserialization filters on local calls can observe the internal `unjw.internal.RmiCallToken` descriptor, and class names and byte counts in these filters can differ from JRMP streams.
- External `Registry.lookup` and `Naming.lookup` calls accept up to 256 distinct remote interfaces, and remote interfaces and serializable `RMIClientSocketFactory` classes must be packaged in the client archive.
- Outgoing external JRMP calls write a `null` codebase for each class descriptor.
- External `RegistryImpl_Stub` references are only recognized with `UnicastRef` or `UnicastRef2` and a `null` codebase; external generated service stubs require the matching `_Stub` class and remote interface in the client JAR, and the wire descriptor must extend `RemoteStub` directly and have no persistent fields.
- Local exports and handles with nonserializable client socket factories cannot be bound externally.
- Custom `RMIClientSocketFactory` implementations for external calls must return a connected runtime TCP or TLS socket; overrides providing independent Java input and output streams are unsupported.
- External registry operations open a connection lazily and close it after each single-operation JRMP exchange, with limits of 16 MiB per response, 100,000 names per `list()` result, a 5-second connect timeout, and a 10-second exchange timeout.
- Client-side DGC uses a minimum renewal interval of 50 ms. Standard TLS and application-provided socket factories reuse the established JRMP stream, renewing at least every 30 seconds. Duplicate standard TLS references share a lease. If the stream fails, a later guest invocation can reconnect through the factory. During idle periods the server may collect a reference before the next call.
- `LocateRegistry.getRegistry` resolves local registries by port before falling back to external JRMP calls.
- Standard registries stay inside the guest. They bind no OS port, including on loopback. The [registry isolation test](../tests/compare-rmi-registry-host.sh) verifies this while a registry is live. External JMX listeners require the [remote-rmi feature](../crates/unjw-remote-rmi/).
- `SslRMIClientSocketFactory` enables HTTPS endpoint identification by default on all targets (including older JDK targets with different defaults), controllable via `jdk.rmi.ssl.client.enableEndpointIdentification`.

### Local JMX and OpenTelemetry

- RMI connector clients support registry discovery under `/jndi/`. After a `NoSuchObjectException`, an MBean operation can reconnect and retry once. The connector restores notification subscriptions on the new channel. Other I/O failures do not replay the operation. A directly supplied `RMIServer` instance can receive the original `jmx.remote.credentials` again. A URL-based connection with non-null `jmx.remote.credentials` or `java.naming.security.credentials` closes before another lookup. This prevents sending credentials to a replacement server.
- Connections on one `RMIServerImpl` share event history. Each fetch applies the requesting connection’s current subscriptions and filters. On first use, `jmx.remote.x.notification.buffer.size` in the server environment takes precedence over the guest system property. The default is 1,000 events. Capacities above 1,073,741,823 raise `OutOfMemoryError` because the backing array stores two references per event. Capture starts when the buffer initializes, including registered broadcasters and subsequent registrations. Separate `RMIServerImpl` endpoints on the same MBeanServer still have independent histories.
- Outbound JMX/RMI clients can use an explicit registry lookup or an RMI registry URL under `/jndi/` with guest network permission. The [OpenJDK 25 interoperability test](../tests/compare-jmx-external.sh) covers plain and mutually authenticated TLS endpoints discovered through a plain loopback registry. The standard runtime does not open a JMX listener.
- With `jmx.remote.x.check.stub=true`, the client checks the server stub before passing credentials and the returned connection stub before requesting its ID. Both require a network reference in `UnicastRef2` format with the exact standard `SslRMIClientSocketFactory`. The setting does not secure the bootstrap registry connection.
- JMX RMI server forwarders: connection initialization does not yet combine the server's class loader repository with the supplied default loader as OpenJDK does.
- MXBean conversion of nested application types and exception translation remain incomplete.
- `JMXServiceURL` supports object streams. Restoring a URL validates its four serialized fields and reconstructs the display string without opening a connection. Named IPv6 scopes use the guest's `NetworkInterface` view. Network restrictions that hide interfaces also prevent name resolution. Numeric scopes work without enumerating interfaces.
- JMX connector servers support basic `SubjectDelegationPermission` name matching. The standard runtime keeps connector servers local to the guest.
- Platform MBean server: exposes only selected Memory attributes (backed by `ManagementFactory`'s `MemoryMXBean`).
- Standard MBeans and descriptors: annotation-derived fields and MXBean type conversion remain incomplete.
- `StandardMBean` and `StandardEmitterMBean`: explicit management interface selection relies on class references visible in the deployment.
- `MBeanServerBuilder`: the delegate reports unjw implementation metadata and uses the runtime's server ID format.
- JMX queries: remote expression serialization and formatting of compound expressions remain incomplete.
- JMX permissions: grant no additional access to host resources (only permission values and implication relationships are modeled).
- `MBeanInfo`: unjw recomputes the `MBeanInfo` hash on each call.
- JMX timers: remote delivery remains unsupported (local timers use the guest `java.util.Timer` scheduler).
- Runtime class selection: direct calls, reflection, and Servlet discovery ignore application definitions shadowed by enabled runtime classes (including annotations on them), and the reserved `java.*` namespace remains unavailable for application definitions.
- OpenTelemetry uses application classes by default. `--enable-opentelemetry` selects the bundled API during JAR or WAR conversion. To switch providers, regenerate the Wasm from the original archive. An existing Wasm rejects both provider flags, including flags in the `run` array of `unjw.config.json`.
- Auxiliary Wasm modules generated at runtime inherit the selected OpenTelemetry provider. Reconvert older Wasm files if a call across modules fails to resolve an internal telemetry class.
- [Executor context propagation](../tests/fixtures/otel/TelemetryExecutorProbe.java) covers `Executor`, `ExecutorService` and `ScheduledExecutorService`. `Context.wrap` binds a fixed context. `Context.taskWrapping` captures the submitting thread’s context for each submission, except for fixed-rate and fixed-delay tasks. Those run in the worker’s context, as in OpenTelemetry Java 1.68.0.
- With the bundled API, `unjw run --otlp-endpoint https://collector.example:4318 app.wasm` enables [OTLP/HTTP JSON](https://opentelemetry.io/docs/specs/otlp/) for runtime spans at `/v1/traces` and application logs at `/v1/logs` under the configured base path. The endpoint must pass `--allow-outgoing` restrictions. Credentials, queries and fragments in the URL are rejected. No endpoint is inferred from the guest environment.
- A command span covers execution through exit. A Servlet span covers dispatch through response headers, including the HTTP method and response status. Automatic spans omit request paths, queries, headers, arguments, and exception text. The exporter batches up to 128 Servlet spans and log records, drops records if the 2,048-entry queue fills, and waits up to three seconds at shutdown. Export errors do not change the command exit code or the Servlet response. Failed batches are not retried.
- The bundled `GlobalOpenTelemetry.get().getLogsBridge()` exports string and structured bodies, severity, event names, timestamps, scope metadata and string, boolean, integer and double attributes, including arrays of these types. Structured `Value` bodies and attributes preserve byte strings, empty values, nested arrays and ordered key-value lists with repeated keys. Nested values have no fixed depth limit. The Java 1.68.0 [array marshaler](https://github.com/open-telemetry/opentelemetry-java/blob/v1.68.0/exporters/otlp/common/src/main/java/io/opentelemetry/exporter/internal/otlp/ArrayAnyValueMarshaler.java) recursively visits each element. Direct conversion of a cyclic list raised `StackOverflowError` in our Java 25 probe. unjw detects ancestor references iteratively before enqueueing and throws a catchable Java `StackOverflowError` from `emit()`. In Java SDK configurations with asynchronous conversion, the exception may instead occur on the exporter thread. Applications should omit sensitive values from these fields. Without an endpoint, or when using explicit `noop()` providers, the bridge retains no records. Exception details and trace correlation remain unsupported.
- The bundled tracer creates no new trace IDs. Application metrics and spans are not exported. Observable callbacks are neither retained nor invoked.
- OpenTelemetry baggage and context diagnostics: on a null getter or a malformed percent escape in a baggage value, unjw returns the fallback context or skips the malformed entry without emitting the reference JVM's `stderr` warning.

## Browser display

`wasm --web --main-class=CLASS` and `wasm --web --applet-class=CLASS` link entries in a plain
JAR directly to the Rust runtime. For these Web builds, `run` runs
Wasm on the server and exchanges display updates and input with the HTML
client over WebSocket. The server accepts one session at a time and
defaults to loopback without authentication or TLS.

- Browser screen queries use the current viewport (up to 4096 CSS pixels
  per axis), 96 CSS pixels per inch and the default RGB color model.
  The same queries in headless mode throw `HeadlessException`.
- The [browser graphics environment](../tests/fixtures/BrowserWindowState.java)
  exposes one screen. Its configuration, display mode, center point and
  maximum window bounds use the viewport. Windows and their children share
  the screen configuration. Uniform window opacity is supported.
  `setFullScreenWindow` saves the window bounds and expands the window to
  the current viewport. Passing null restores the bounds. Exclusive mode,
  per-pixel window translucency and hardware display changes are unavailable.
- Applets receive viewport dimensions before `init`, then `start`. They
  receive `stop` and `destroy` when the session disconnects.
  Both `resize` overloads update the component before calling an installed
  `AppletStub.appletResize`. Repeating the same size sends no notification.
- [Frames](../tests/fixtures/BrowserWindowState.java) support explicit bounds,
  visibility, closing, moving, resizing, minimum dimensions, minimization,
  maximization on either axis and restoration. A window state listener receives
  the old and new state. Browser measurements supply maximized dimensions,
  leaving the requested normal bounds available for restoration.
  `Frame.setMaximizedBounds` overrides the position and size on maximized
  axes. Each `Integer.MAX_VALUE` field keeps its viewport default, and
  `null` resets the whole rectangle. Setting a window minimum grows an
  undersized window immediately and constrains subsequent size requests.
- [Containers](../tests/compare-awt-container-events.sh) support indexed insertion,
  removal, moving children between parents, ancestry queries and snapshots
  of the child list. Container listeners see each change after the parent
  link has been updated. Layouts include flow, grid, border, card, grid bag and
  null layouts. Frames default to `BorderLayout`, panels and applets to
  `FlowLayout`. Grid placement gives positive row counts priority and
  recalculates the column count on each display update. Border constraints
  use left-to-right orientation. CSS controls final pixel sizes and clamps
  negative gaps to zero. [Preferred and minimum sizes](../tests/compare-awt-layout-size.sh)
  are computed on the server for flow, grid, card, border and grid bag layouts.
  These queries include container insets and respect explicit sizes and custom
  layout manager overrides. Flow layout supports baseline measurements.
  [Layout object streams](../tests/compare-awt-layout-serial.sh) preserve
  `FlowLayout` alignment and baseline settings, `GridLayout` dimensions,
  `BorderLayout` gaps and `GridBagConstraints` values. Cloning grid bag
  constraints retains subclass fields and copies the insets independently.
  [Canvas streams](../tests/compare-awt-canvas-serial.sh) preserve references
  from multiple standalone `BorderLayout` constraints to the same detached
  `Canvas`. Reassigning a child managed by that layout clears its previous
  constraint. Canvas streams include
  component bounds, explicit sizes, name, visibility, enabled and focus
  settings, colors, font, orientation and serializable event listeners.
  Restored canvases start detached from the display. The JDK 21 and 25
  comparison covers custom canvas subclasses and listeners shared across
  component, hierarchy and mouse wheel registrations. Attached popup menus
  and peer fonts are omitted. Other component types and supporting objects
  such as custom cursors can still require additional stream support.
  [Control streams](../tests/compare-awt-control-serial.sh) preserve label
  text and alignment, button action commands, checkbox state, shared groups,
  scrollbar orientation, range and increments, and serializable action, item
  and adjustment listeners. A restored scrollbar starts with no drag in
  progress. Changing its orientation updates the accessible state. Reading
  a `Label`, `Button`, `Checkbox` or `Scrollbar` in headless mode throws
  `HeadlessException`. The WebSocket
  client displays `Label.LEFT`, `CENTER` and `RIGHT` using CSS text alignment.
  [Browser controls](../tests/fixtures/BrowserControls.java) use native HTML
  radio inputs for grouped checkboxes. The server assigns the group ID
  during rendering, so restored groups and changes via `setCheckboxGroup`
  use the current session's IDs.
  [Container and panel streams](../tests/compare-awt-panel-serial.sh)
  rebuild the parent and sibling links in child order without firing
  addition events. Layout constraints keep references to the restored
  children. Container listeners and serializable focus traversal policies
  retain shared references. The stream records focus cycle roots, policy
  providers and implicit down-cycle traversal. Native lightweight dispatchers
  are omitted. Each child and layout manager needs its own stream support.
  [Browser layout tests](../tests/fixtures/BrowserLayouts.java) exercise
  the restored settings before display and after a change in orientation.
  Explicit `doLayout()` and `layoutContainer()` calls assign child bounds
  for flow, grid, border, card and grid bag layouts even before display and in
  headless mode. Grid bag placement records the origin, dimensions and weights
  for subsequent queries. The server measures component baselines with
  internal padding and uses `Component.BaselineResizeBehavior` when aligning
  on, above or below a row baseline. For `OTHER`, the layout queries the
  baseline at the proposed size and retries with a shorter height when a
  vertically resizable component would extend past the bottom of its cell.
  `BorderLayout` sets the available width or height before asking for each
  edge component’s preferred size. Its constraint and component lookups
  retain relative positions. Page and line constraints take precedence over
  physical positions and follow changes in orientation.
  Standalone implementations of `LayoutManager` and `LayoutManager2` receive
  child registration and removal callbacks. `doLayout()` runs the manager in
  the guest even through a `Component` reference. Components and menus expose
  a shared `getTreeLock()` monitor for explicit synchronization in guest code.
  The browser uses those child bounds and reports container size
  changes for another layout pass. Automatic placement for subclasses of
  built-in managers still follows the built-in rules. Native peer measurements
  and GridBag baseline sizing can differ from OpenJDK.
- `CardLayout` supports gaps, named cards, first/last and cyclic next/previous
  navigation. Reusing a name updates the target of `show` while navigation
  follows container order. Removing the visible card selects the next one.
  `GridBagLayout` stores independent copies of constraints and insets, drops
  them on removal and exposes the stored value via `lookupConstraints`. HTML layout uses spans,
  weights, anchors, fill, padding and column/row overrides. The browser
  limits each axis to 4096 tracks. Grids can use custom baselines and
  left-to-right or right-to-left component orientation. After a browser
  layout report, `getLayoutDimensions`, `getLayoutWeights`,
  `getLayoutOrigin` and `location` use the last measured grid. Before the
  first report, axes are empty and the origin is zero.
- [Pointer queries](../tests/fixtures/BrowserPointer.java) use the last browser
  sample in whole CSS pixels. `MouseInfo` exposes the virtual screen and
  three logical buttons. `PointerInfo.getLocation()` returns a fresh point.
  Before the first sample, after leaving the page or on loss of window focus,
  `getPointerInfo()` returns null. `Component.getMousePosition()` includes
  children. `Container.getMousePosition(false)` requires a direct hit.
  These queries use the browser hit test even without Java mouse listeners.
  [Headless queries](../tests/fixtures/HeadlessEnvironmentProbe.java) throw
  `HeadlessException`.
- Child bounds use whole CSS pixels relative to the parent content area.
  `getComponentAt` returns the direct child and `findComponentAt` descends
  into visible children. Hit tests honor overrides of `contains` and `inside`.
  Measurements normally arrive asynchronously and leave explicit preferred
  sizes intact.
- [Container order](../tests/compare-awt-container-events.sh) puts index zero
  in front. `setComponentZOrder` within one parent preserves the component
  peer and layout constraints and sends a hierarchy event without a remove
  and add pair. Moving between parents requires the same enclosing window.
  In [fixed layouts](../tests/fixtures/BrowserLayouts.java), overlapping HTML
  controls follow the Java hit order while the DOM and accessible child
  lists retain the component order.
- [Layout validation](../tests/compare-awt-layout-size.sh) tracks validity
  separately from browser measurements. A component needs a peer to be
  valid. Moving a realized child invalidates its parent. Resizing the child
  also invalidates the child itself. `revalidate()` validates the subtree
  of the nearest ancestor that returns true from `isValidateRoot()`, or
  the topmost component if there is no such ancestor. On a visible display,
  validating an invalid container or calling `doLayout()` explicitly waits
  for the browser to report bounds and grid geometry. User input
  stays queued until the callback returns. Hidden and detached components
  have no browser measurements.
- [Screen locations](../tests/fixtures/BrowserSyncLayout.java) combine local
  coordinates with measured window decoration and scrolling offsets.
  `getLocationOnScreen()` returns a fresh point in viewport coordinates.
  A component that is not showing throws `IllegalComponentStateException`.
  Its accessible component returns null. During the first paint, before any
  browser measurements arrive, positions use the available Java bounds.
  [Mouse events](../tests/compare-awt-input-events.sh) preserve explicit
  screen coordinates. Short `MouseEvent` constructors derive them from a
  showing source. All three `MouseWheelEvent` constructors support integer
  rotation and the longest form preserves fractional rotation.
- `ScrollPane` displays one child in a focusable HTML region. It supports
  scrollbar policies, wheel enablement, position changes and adjustment
  listeners on both axes. The browser clips offsets to the viewport and
  reports the resulting position. Both pane axes and standalone `Scrollbar`
  controls support unit and block increments for arrow and page keys.
  Wheel and pointer scrolling use browser behavior.
  [Viewport measurements](../tests/fixtures/BrowserCards.java) include scrollbar
  thickness, insets, visible amounts and scrollable extents. Overlay scrollbars
  reserve zero pixels. `doLayout()` expands the child to at least the viewport
  size, updates both adjustment ranges and clamps the current position. Before
  layout or measurement, the browser clips pending requests. The pane owns its layout manager and adjustment
  ranges. Attempts to replace them throw `AWTError`.
  Direct drawing and custom paint callbacks use viewport coordinates and
  stay in place when the child scrolls. `printComponents()` intersects the
  caller's clip with the viewport and translates a copy of the graphics
  context to the child's current position. Scroll changes update that
  position before adjustment listeners run.
- `Choice` and `List` support adding options, querying and changing selection,
  clearing the options and handling item events. A list can allow multiple
  selections. `CheckboxGroup` uses native radio buttons. `TextArea` supports
  rows, columns, scrollbar policy, appending and text changes on commit.
  Browser sessions run `EventQueue.invokeLater` callbacks in submission order
  after startup and between input events.
- [Component event dispatch](../tests/compare-awt-input-events.sh) honors
  `enableEvents` and `disableEvents`. A registered listener also enables
  delivery. Subclasses can override `processEvent` and the typed handlers
  for component, container, hierarchy, focus, keyboard, mouse, input method,
  window, action, item, text and adjustment events. Calling the superclass
  handler delivers the event to a listener snapshot. [Browser applets](../tests/fixtures/BrowserApplet.java)
  can request mouse events through the mask alone.
- [Menu events](../tests/fixtures/BrowserMenus.java) support direct dispatch,
  event masks and overrides of `processEvent`, `processActionEvent` and
  `processItemEvent`. An unhandled action is forwarded with the parent as
  its source if the item or its immediate parent has enabled events or
  registered a listener. Item changes stay on the checkbox menu item.
  In headless mode, constructing menu items throws `HeadlessException`.
- [AWT 1.0 events](../tests/fixtures/AwtInputEventsProbe.java) support mutable
  `Event` fields, `handleEvent`, `postEvent` and `deliverEvent`. Posting to a
  parent translates the coordinates and restores them if unhandled. Delivery
  to a container descends through the child at the event position. Legacy
  callbacks receive converted mouse, key, focus, action, item and adjustment
  events before a component switches to the listener model. Menu items can
  post through their menu bar to the owning frame. A browser close button
  sends a window closing request, including `WINDOW_DESTROY` for legacy
  handlers. The window stays open until application code hides or disposes
  it. Legacy `show`, `hide`, `move`, `resize`, `reshape`, `location`, `size`
  and `bounds` are available in both headless and browser execution.
  The `setEnabled` methods on components and menu items dispatch through
  `enable(boolean)` and then `enable()` or `disable()` so overrides receive
  each call.
- `ItemSelectable.getSelectedObjects()` returns a fresh selection array.
  An empty list returns an empty string array. Unchecked boxes and checkbox
  menu items, and choices without a selection, return null.
- [AWTEventMulticaster](../tests/compare-awt-input-events.sh) combines listeners
  for all 17 AWT listener interfaces. It dispatches left to right and supports
  removal by identity, typed listener arrays and saving serializable listeners
  to an object stream. Long chains of additions are rebalanced.
- Components accept hierarchy and hierarchy bounds listeners. Adding and
  removing children sends parent changes through the affected subtree.
  Moving or resizing an ancestor notifies its descendants. Explicit
  `dispatchEvent` also accepts `HierarchyEvent`. In headless and browser
  sessions, `addNotify` and `removeNotify` update each component’s peer state
  and notify hierarchy listeners. Insertion and removal in a displayable
  container follow the same lifecycle. Visibility changes propagate to
  descendants. Browser windows keep their peers while hidden and release
  them on disposal. Components and menu items expose typed listener
  snapshots through `getListeners(Class)` for supported listener types.
- HTML buttons invoke `ActionListener` on the server. The application
  can read text field changes and checkbox state and update labels.
  Accessible names and descriptions are reflected in HTML.
- [Browser font measurements](../tests/fixtures/BrowserStyles.java) use the
  CSS font of a displayed component. HTML controls and width measurements
  apply `TextAttribute.TRACKING` before the font transform. Explicit fonts
  enable kerning and common ligatures independently through
  `TextAttribute.KERNING_ON` and `TextAttribute.LIGATURES_ON`. Both default
  to off. Multi-character widths use a hidden HTML span with the same CSS.
  Single-character widths use Canvas 2D and require `letterSpacing` for
  tracking. Browser fonts and shaping rules can differ from the server.
  When tracking and ligatures are both requested, the browser explicitly
  enables the OpenType `liga` feature so tracking applies after shaping.
  Labels, buttons and checkboxes use separate inline spans for strikethrough,
  underline and input method underline. Dots alternate every CSS pixel,
  gray alternates between two rows, and dashes cover four pixels out of
  eight. Forced colors and browsers without font ascent measurements use
  native CSS decorations, with a dotted fallback for gray. Line offsets
  can differ from Java2D. Native editors and lists share one CSS decoration
  style and prefer the input method underline when both are set.
  For `TextAttribute.FOREGROUND` and `BACKGROUND`, HTML captions accept
  `Color` values including alpha. They leave the control's colors intact.
  Native editors and lists apply the colors to the entire control.
  `SWAP_COLORS` uses the component foreground when the font omits it,
  falling back to black when neither supplies a color. Without an explicit
  font background, the server chooses black or white text using the same
  brightness threshold as `TextLayout`.
  Labels, buttons and checkboxes accept two-color `GradientPaint` for
  foreground and background. Coordinates start at the upper left of the
  caption before the font transform. Cyclic gradients reflect at both
  endpoints. Coincident endpoints use the first color. Text remains
  selectable where the control permits it. Forced colors use native text
  colors. Native editors and lists use the first gradient color.
  CSS interpolation of translucent colors and wrapped captions can differ
  from Java2D.
  `LinearGradientPaint` and `RadialGradientPaint` use SVG backgrounds
  with the Java stops, opacity, color space, cycle method and transform.
  Radial focus points are constrained inside the circle as in the software
  renderer. The text remains in HTML. The browser interpolates between
  stops and can round colors differently from the Java2D lookup table.
  Gradients with non-finite geometry or more than 65,536 stops are skipped.
  `TexturePaint` on labels, buttons and checkboxes repeats an ARGB image
  over the text or its background. The browser uses the anchor rectangle
  relative to the caption. Negative dimensions mirror the tile. Each render
  samples the current image, including changes to a subimage. Tile images
  are limited to 4096 pixels per side. Zero-size anchors and non-finite
  coordinates skip the texture. Native editors, lists and forced colors
  retain their ordinary colors.
  For transformed fonts the browser
  reports unscaled widths and line metrics in 1/64 CSS pixel units. The
  server applies the transform and superscript offset before rounding.
  Labels, button captions and checkbox text use inline HTML with the font
  matrix. The control and focus outline keep their original orientation.
  Native text editors and select options still use the base CSS font.
- A sized `Canvas` and custom subclasses of `Component` and `Container`,
  including panels and applets, can draw on server-side ARGB images.
  The browser displays each custom paint layer behind its HTML children.
  [HTML controls](../tests/fixtures/BrowserText.java) keep their native appearance
  and accept custom painting on a transparent canvas above the control. The
  canvas ignores pointer events and is hidden from assistive technology.
  Window chrome keeps its HTML presentation.
  A panel can take its initial size from browser layout measurements.
  The HTML client displays a PNG on the first paint and after reattachment.
  Repaints send the bounding rectangle of changed pixels, including alpha.
  Unchanged pixels require no image message. Each axis is limited to 4096
  pixels. Timed repaint requests wake the server display loop even without
  browser input. Pending requests for the same component share the earliest
  deadline. Multiple dirty rectangles can trigger a full paint. A resize
  or reattachment forces an immediate full paint.
  A standalone `Canvas` exposes an image role, accessible name and description.
  Background layers are hidden from assistive technology.
- [Explicit painting and printing](../tests/compare-awt-paint.sh) support
  `paintAll`, `printAll`, `paintComponents` and `printComponents` in both modes.
  Containers visit children back to front in separate lightweight and heavyweight
  passes. Each child receives a translated, clipped copy of the graphics context.
  Offscreen rendering does not reproduce the browser's native control styling.
- [Component images](../tests/fixtures/BrowserPaintWheel.java) use software
  surfaces for `createImage(width, height)` and `createVolatileImage` in the
  browser. Lightweight components delegate to their parent. Without a displayable
  peer or in headless mode the default implementation returns null. The overload
  with `ImageCapabilities` calls the two-argument method. Both modes support
  `getColorModel()` and `createImage(ImageProducer)` even before display.
- [Image updates](../tests/compare-awt-paint.sh) reach components through
  `ImageObserver`. Frame and image completion request an immediate repaint.
  Partial updates use `awt.image.incrementaldraw` and `awt.image.redrawrate`
  (defaults `true` and 100 ms). unjw reads these settings on the first
  partial update. OpenJDK reads them during component class initialization.
  Shorter `repaint` overloads dispatch to `repaint(long, int, int, int, int)`.
  Lightweight children translate repaint requests to parent coordinates and
  retain a separate dirty region for their browser layer.
- [Direct drawing](../tests/fixtures/BrowserPaintWheel.java) via
  `Component.getGraphics()` shares a writable surface between contexts on
  a sized, displayable browser canvas, panel, applet, window, scroll pane or HTML control. Each context
  has its own drawing state. The next display update sends changed pixels,
  including writes outside a pending repaint region. Resizing or detaching
  can invalidate a saved context.
  [Lightweight components](../tests/compare-awt-paint.sh) translate and
  clip graphics obtained from their parent. The default headless hierarchy
  has no screen graphics and returns null.
- [Component listeners](../tests/fixtures/BrowserComponentEvents.java) receive resize, move, show and hide notifications. Browser measurements are applied in batches. Duplicate measurements do not repeat a notification. Programmatic changes currently call listeners synchronously, including in [headless mode](../tests/compare-awt-component-events.sh).
- [Accessible contexts](../tests/compare-awt-accessible-tree.sh) query the current parent, sibling index and children. Accessible states are fresh snapshots. Buttons, labels and menu items use their current label when no accessible name was set.
- [Multiple windows](../tests/fixtures/BrowserFrames.java) keep creation order separate from stacking order. `toFront()`, `toBack()` and browser activation change the active window. `setAlwaysOnTop(true)` keeps a window above ordinary windows without taking their keyboard focus. Owned windows inherit the setting. `toBack()` clears it even while hidden. The browser toolkit supports all combinations of iconification and horizontal and vertical maximization. The headless toolkit reports no always-on-top support and throws `HeadlessException` for frame state queries. Window focus notifications use the opposite component’s enclosing window when available. `getWindows()`, `getFrames()`, `getOwnerlessWindows()` and `getOwnedWindows()` return fresh arrays. The [window registry](../tests/fixtures/BrowserWeakFrames.java) keeps displayable windows alive, even when hidden. Disposed windows may be collected when application references are dropped. A retained window can be shown again. [Headless window lists](../tests/compare-awt-focus.sh) are empty.
- [Window focus](../tests/fixtures/BrowserFocus.java) distinguishes
  `setFocusableWindowState` from the focusability of individual controls.
  A disabled focus state blocks explicit focus requests and removes controls
  from the tab order while preserving pointer actions. Plain windows need
  a default traversal component and a showing owner frame or dialog.
  `getMostRecentFocusOwner()` remembers the last control confirmed by
  the browser while it belongs to the window. With no such control, a
  focusable window asks its traversal policy for the initial component.
  The default policy falls back to the window itself.
  Hiding, disposing or disabling focus on a focused window restores
  focus to the last eligible control in its owner chain. An explicit
  request for a control in another window takes priority.
  [Showing or raising a window](../tests/fixtures/BrowserFrames.java)
  with `setVisible(true)` or `toFront()` requests focus automatically
  unless `setAutoRequestFocus(false)` was set. The server resolves the
  destination after the handler finishes so explicit requests take priority.
  Browser activation preserves the control selected by the user.
  Closing a modal dialog preserves focus on a native menu heading
  when the browser returns it there.
- [Component property listeners](../tests/compare-awt-focus.sh) support global and named registration, removal and listener snapshots. Notifications cover name, foreground, background, font, minimum, preferred and maximum sizes, component orientation, focusability, focus cycle root, traversal policy and provider, window title and the always-on-top setting. Components and menus generate names lazily with separate counters for each kind. An explicit `setName(null)` disables automatic naming.
- [Component sizing](../tests/fixtures/AwtFocusProbe.java) exposes the three size-set flags and returns copies of dimensions. Containers consult `LayoutManager2` for maximum dimensions and alignment. An explicit maximum overrides the layout manager until cleared. Browser layouts can exceed a component’s maximum when the manager allocates a larger area.
- [Focus listeners](../tests/fixtures/BrowserFocus.java) receive gain and loss events with the opposite component when both controls are known. The browser confirms focus before Java observes the new owner. A custom traversal policy can change Tab and Shift+Tab order. [Headless requests](../tests/compare-awt-focus.sh) leave the focus owner unset.
- [Traversal keys](../tests/fixtures/BrowserKeys.java) support forward, backward,
  up-cycle and down-cycle movement on key press or release. Up-cycle traversal
  focuses an eligible enclosing root. Down-cycle traversal from a root requests
  its policy's default component. The runtime copies each set, rejects conflicting
  directions and typed characters, and resolves inherited settings after reparenting.
  A null component setting restores inheritance. An empty set disables that direction.
  `Component.setFocusTraversalKeysEnabled(false)` suspends traversal on the
  individual component and leaves its key bindings intact. Tab reaches
  registered key listeners without moving focus. Re-enabling traversal
  restores the configured bindings. A nested focus cycle root belongs to
  its own cycle and its nearest ancestor's cycle. Windows always remain roots.
  `KeyboardFocusManager.getCurrentFocusCycleRoot()` exposes the current cycle.
  Managers share this state within the application. The manager making the
  change notifies listeners for `currentFocusCycleRoot`.
  [Container-order traversal](../tests/fixtures/AwtFocusProbe.java) includes the
  root itself and honors overrides of `accept` and `getFirstComponent`.
  Entering a nested cycle uses its default component in either direction.
  `setImplicitDownCycleTraversal(false)` skips this automatic descent.
  [Nested providers](../tests/fixtures/BrowserProvider.java) can return control to their parent at either end.
- [Replacing the keyboard focus manager](../tests/fixtures/BrowserKeys.java)
  routes traversal keys through the installed manager's directional methods.
  Passing null to `setCurrentKeyboardFocusManager` restores a fresh default
  manager on the next lookup. Listeners on the outgoing and incoming managers
  receive `managingFocus` changes in that order. [Property notifications](../tests/fixtures/AwtFocusProbe.java)
  also cover the default traversal policy and all four traversal key sets.
  Components report a null local set when inheriting bindings.
- [Keyboard event dispatch](../tests/fixtures/AwtInputEventsProbe.java)
  calls registered `KeyEventDispatcher` instances before component delivery
  and `KeyEventPostProcessor` instances afterward. Each stage uses its own
  snapshot in registration order. Returning true ends that stage. A dispatcher
  returning true also skips component delivery and post-processing.
  Consumed events still reach post-processors. `redispatchEvent` bypasses
  the dispatcher chain. [Browser traversal keys](../tests/fixtures/BrowserKeys.java)
  pass through these handlers when registered, including release bindings.
  For [text fields](../tests/fixtures/BrowserKeys.java) and
  [lists](../tests/fixtures/BrowserControls.java) receiving key events, Enter
  triggers an action only after the key reaches the control and remains
  unconsumed through post-processing. The action uses the key's timestamp
  and modifiers. [Text fields with only an action listener](../tests/fixtures/BrowserInput.java)
  also preserve Enter modifiers. A dispatcher can stop the action by returning true.
  Asynchronous server callbacks cannot cancel native browser text edits
  or browser shortcuts that have already taken effect.
- [Accessible text](../tests/fixtures/BrowserText.java) provides caret and selection offsets, character counts, and character, word and sentence navigation. Edits fire `ACCESSIBLE_TEXT_PROPERTY`. As in OpenJDK 25's `TextComponent`, character bounds and character attributes return null, and point lookup returns -1.
- [Accessible actions and values](../tests/fixtures/BrowserActions.java) queue button clicks and expose scrollbar values, adjustment state, checkbox state changes and list selections. A list entry has its own accessible context. [Menu actions](../tests/fixtures/BrowserMenuAccess.java) use the event queue and preserve the menu hierarchy.
- [Applet input](../tests/fixtures/BrowserApplet.java) includes focus events through `AccessibleComponent`, mouse clicks and typed characters. `showStatus` updates the page status line. The first render reconciles sizes requested in `init()` with the browser or iframe viewport.
- The [browser toolkit](../tests/fixtures/BrowserComponentEvents.java)
  reports three mouse buttons through `awt.mouse.numButtons`. The desktop
  property `awt.dynamicLayoutSupported` is true. By default, Java receives
  window bounds on pointer release. With `Toolkit.setDynamicLayout(true)`,
  `isDynamicLayoutActive()` returns true and Java also receives intermediate
  bounds while the user drags a resize handle. The browser keeps the latest
  size while awaiting a response. Canceling a drag restores the initial bounds.
- [Toolkit event listeners](../tests/fixtures/AwtInputEventsProbe.java) observe
  component and menu dispatch before local listeners run. Registering a
  listener multiple times combines the masks for queries and preserves its
  call count per event type. The filtered `getAWTEventListeners(mask)` query
  returns fresh `AWTEventListenerProxy` objects for registrations containing
  all requested bits. Removal during a callback affects subsequent dispatches.
  The [browser example](../tests/fixtures/BrowserComponentEvents.java) receives
  mouse events on a button with only an application-wide mouse subscription.
  Only events routed through AWT dispatch are observable.
- [Mouse and key listeners](../tests/compare-awt-input-events.sh) receive events from the display. Removing a listener during a callback affects subsequent dispatches. The browser supplies CSS pixel coordinates and the server timestamps input on receipt.
  The browser reports three mouse buttons. A release identifies the changed
  button through `getButton()` and the legacy mask, while `getModifiersEx()`
  reports the buttons still held down. The legacy middle and right button
  masks share bits with Alt and Meta. `MouseEvent.getMouseModifiersText`
  displays both meanings. `KeyEvent.getKeyModifiersText` uses keyboard names
  for these bits. `InputEvent.getModifiersExText` distinguishes modifiers
  and all 20 button masks. These display names are in English.
- `MouseWheelListener` receives component coordinates, extended modifiers,
  unit or block mode, integer rotation and fractional rotation. Pixel
  deltas use 100 CSS pixels per turn and accumulate across animation frames.
- Menu bars support nested menus, separators, disabled items, checkbox
  items, action commands, and adding and removing items. HTML disclosure
  controls expose the menus to the keyboard. [Menu shortcuts](../tests/fixtures/BrowserMenuBar.java)
  use Ctrl or Meta with optional Shift for letters, digits, function keys,
  navigation keys and common punctuation when the browser delivers the key.
  Controls advertise the bindings through `aria-keyshortcuts`.
  `MenuBar.shortcuts()` takes a snapshot of leaf shortcuts in menu order,
  including duplicates and disabled items. `getShortcutMenuItem` finds the
  first match and `deleteShortcut` clears all matches in nested menus.
  `KeyEvent.getKeyText` uses English key names. `MenuShortcut.toString()`
  uses Ctrl in browser mode and omits the platform modifier in headless mode.
  The toolkit reports `CTRL_MASK` and `CTRL_DOWN_MASK` for
  `getMenuShortcutKeyMask()` and `getMenuShortcutKeyMaskEx()` respectively.
  Both methods throw `HeadlessException` in headless mode.
  A component can own one popup opened by `PopupMenu.show` or a browser
  context-menu event on that component. A tear-off menu can be moved and
  reattached within the page. It stays in the same WebSocket session.
- [Window icons](../tests/fixtures/BrowserStyles.java) keep a shallow copy of
  the Java image list. `Frame.getIconImage()` returns the first image. The
  browser title bar displays a decorative HTML image using the closest
  match to 16 × 16 CSS pixels, with the first entry winning ties. An owned
  window with no display image inherits its owner's icon. Each setter
  fires an `iconImage` change with null old and new values. Images are
  sampled when assigned. Set the icon again after editing its pixels.
- [Window placement](../tests/fixtures/BrowserWindowState.java) uses the top left of
  the browser viewport as the origin. `setLocationByPlatform(true)` cascades
  windows in 24-pixel steps on their next show, wrapping after eight positions
  or when the requested size would exceed the viewport. Explicit locations,
  bounds and relative positioning cancel automatic placement. Resizing and
  packing preserve it. The first window reads `java.awt.Window.locationByPlatform`
  for the session default.
- [Window decoration](../tests/fixtures/BrowserWindowState.java) supports plain `Window` instances and undecorated frames and dialogs. `pack()` and first display make the window and attached children displayable. Hiding preserves this state until disposal. Hiding an owner hides its visible child windows and showing it restores those children. Disposal also disposes owned windows recursively. Changes to decorations on a displayable window throw `IllegalComponentStateException`. Undecorated windows accept uniform opacity through `setOpacity`. Browser rendering rounds opacity to six decimal places. Native window shapes and per-pixel translucency remain unsupported.
- Modal and modeless `Dialog` windows use the HTML dialog element. During
  modal `setVisible(true)`, the server processes input only for the dialog
  and resumes the caller after dismissal. Window listeners can handle
  opening, a close request, and disposal. Without a listener, a close
  request disposes the window. `pack()` delegates sizing to the browser.
  The browser toolkit supports `MODELESS`, `APPLICATION_MODAL` and
  `NO_EXCLUDE`. Other modality and exclusion requests fall back to
  `MODELESS` and `NO_EXCLUDE`. The headless toolkit reports no support.
  `Window.setType` accepts `NORMAL`, `UTILITY` and `POPUP` before the
  window becomes displayable. These hints do not change the HTML window
  decoration. Native window resizing remains unsupported.

- [Text fields and areas](../tests/fixtures/BrowserControls.java) synchronize editable state, selection direction and caret position in UTF-16 units. Selection changes alone do not fire `TextEvent`. Text areas support insertion, appending and range replacement.
- [Input method events](../tests/compare-awt-ime.sh) support explicit dispatch, listener registration, caret hits and committed character counts in both modes. [Browser editors](../tests/fixtures/BrowserInput.java) deliver composition updates separately from text edits. Input requests expose snapshots of selected and committed plain text and the current insertion offset. Each window or Applet shares a context with its children. Native IME selection, reconversion and screen coordinate queries throw `UnsupportedOperationException`.
- [Component styles](../tests/compare-awt-styles.sh) inherit fonts, colors, cursors and locale from the current parent. Setting a property to null restores inheritance. Accessible contexts follow locale changes and reparenting. Windows and browser-hosted applets default to the runtime locale. A detached component without a locale throws `IllegalComponentStateException` on lookup. [Visible components](../tests/fixtures/BrowserStyles.java) query the browser for text advances, ascent, descent and the 256 Latin-1 character widths.
- [Local clipboards](../tests/compare-awt-clipboard.sh) support string selection, transfer flavors, ownership changes and flavor listeners in both modes. Notifications run synchronously in headless mode. Native clipboard and selection access throw `HeadlessException` in headless mode and `UnsupportedOperationException` in browser sessions.
- [Drag and drop](../tests/fixtures/BrowserTransfer.java) supports local transfers, cancellation and external plain text drops. Local transfer objects remain on the server. External file drops and native flavor maps are unsupported.

The Rust migration still lacks native peer sizing,
complete window focus handling, full accessibility and event APIs,
and native input method control. Use `tests/compare-browser.sh --widgets` to run the interactive widget scenarios separately.

## Headless AWT

The Java SE table counts headless declarations. Browser AWT is a separate
compatibility target. The [shared AWT test](../tests/fixtures/BrowserPaintWheel.java)
uses separate CLI and Web AWT builds for gradients, HSB colors, font
selection, measurement and mixed-style text rendering, integer rectangle operations, image readiness,
image priority, reversed image regions, area copies, XOR and screen queries.

- [Display modes and buffer capabilities](../tests/compare-volatile-image.sh) are available in both modes. Image devices report a single mode based on their configuration bounds and pixel depth. Setting the mode throws `UnsupportedOperationException`. Software buffers share unaccelerated image capabilities. Applications can subclass `BufferStrategy` and supply their own drawing operations. A detached headless `Canvas` accepts a single buffer and returns null draw graphics. Multiple buffers require a display peer and raise `IllegalStateException` in headless mode.
- [Browser buffers](../tests/fixtures/BrowserBuffers.java) support software rendering on `Canvas` and `Window`. Drawing updates a single buffer directly. With two or more buffers, each `show()` copies the chain one step toward the visible surface. The browser receives the visible surface on the next display update, so repeated calls in one handler can coalesce. A resize recreates the buffers on the next `getDrawGraphics()` and sets `contentsRestored()` for that draw. Surfaces are limited to 4096 pixels per axis and 64 Mi pixels across the chain. Hardware acceleration and page flipping are unavailable.
- [Integer rectangles](../tests/compare-awt-rectangle.sh) support translation, growth, containment and unions at the limits of signed 32-bit coordinates.
- [Font creation](../tests/compare-font-collection.sh) accepts font files and streams. TrueType collections share their input bytes. The software environment exposes Java logical families and DejaVu families. Font preferences do not change this fixed catalog. Registration belongs to the current Wasm instance.
- [Line metrics](../tests/compare-font-measure.sh) returned by `Font.getLineMetrics`
  compare by measured values, including decoration metrics, superscript shift
  and italic angle. Character counts can differ between equal results. Each
  call to `getBaselineOffsets()` returns a fresh array. Underlines and
  strikethroughs use the original point size and the character transform
  relative to the baseline. Superscripts and subscripts shift the lines
  while preserving their thickness. Inline graphics use their own ascent
  and descent for decoration metrics.
- [Font object streams](../tests/compare-font-serial.sh) store the logical
  name, style, integer size, point size and serializable text attributes.
  Reading a font reopens the face on the server. Streams do not embed font
  files. The JDK comparison checks plain font bytes and reads styled fonts
  in both directions, including transforms, tracking, width, weight, posture,
  kerning and color. The [browser test](../tests/fixtures/BrowserStyles.java)
  compares text bounds before and after a round trip.
- [Font properties](../tests/compare-font-properties.sh) include decoding, style and size derivation, transforms and text attributes. `Font.getTransform()` combines the explicit matrix with `TextAttribute.WIDTH` and up to seven levels of superscript or subscript. String bounds, line metrics, glyph vectors and `TextLayout` use the derived font transform. [Mixed-style text](../tests/compare-font-styled-runs.sh) preserves width and baseline shifts for each font run. Integer advances use font hints when available. [Software text rendering](../tests/compare-graphics-text.sh) applies the transform to glyph outlines. Rotated runs in mixed-style layouts and HTML control styling do not yet apply all font transforms. [Text measurement](../tests/compare-font-measure.sh) accepts strings, character arrays and character iterators. Font fallback, localized names and transformed metrics can differ from a desktop JVM.
  `Font.getStringBounds` measures a substring independently of surrounding text.
  Fonts retain numeric `WEIGHT` and `POSTURE` values across size and transform
  changes. Deriving an explicit style resets both values. Face selection and
  browser controls use the resulting bold and italic flags.
  [Font derivation](../tests/compare-font-derive.sh) treats an identity
  transform as a reset. A reset font compares equal to its untransformed
  counterpart and has the same hash code. When an explicit scale and a
  width adjustment cancel, `isTransformed()` still returns true. As in
  OpenJDK 21 and 25, `deriveFont(int)` uses the rounded point size of a
  plain font until its attributes are initialized. After `getAttributes()`
  it preserves the fractional size, including across serialization.
  [Attribute replacement](../tests/compare-font-defaults.sh) distinguishes
  an absent key from a supplied null or invalid value. Resetting an underline,
  kerning or ligature setting clears its layout effect. The explicitly defined
  key remains in `getAttributes()` with a null value, including after an object
  stream round trip. When a map supplies `TextAttribute.FONT`, `Font.getFont`
  merges secondary attributes such as kerning and ligatures. `TextLayout`
  takes these shaping settings from the explicit font and still applies the
  run's paint and decorations.
  `Font.canDisplayUpTo` scans a character iterator from the requested position
  and leaves it at the first unsupported character or after a surrogate lookahead.
  `Font.createGlyphVector` traverses the iterator from `first()` to `DONE`.
  Direct glyph mapping uses the missing glyph for unpaired UTF-16 surrogates
  and preserves a literal U+FFFD.
  For default-ignorable Unicode characters, Java 25 targets use the invisible
  glyph. Java 21 targets consult the physical font's character map for
  `createGlyphVector`, `canDisplay` and `canDisplayUpTo`. Shaped text can
  use a space glyph with zero advance on Java 21. Its nominal width still
  affects caret stops and character bounds. Recompile existing modules to
  select the target-specific behavior.
  When given an `int[]`, `Font.createGlyphVector` retains the array for
  `getGlyphCode` and `getGlyphCodes`. Metrics, equality and rendering use
  the codes validated at construction. Out-of-range codes select the missing
  glyph, except for the invisible codes `0xFFFE` and `0xFFFF`.
  [Default glyph layout](../tests/compare-font-glyphs.sh) recomputes positions
  from the font's glyph advances, discarding manual positions and pair kerning.
  It retains per-glyph transforms and adds tracking along the font baseline.
  Tracking also applies to vectors created from an explicit array of codes.
  Visual bounds combine nonempty glyph rectangles. For transformed TrueType
  outlines, the runtime transforms the control points on a 1/64-unit grid
  before resolving implied points and curve extrema. Glyph metrics use the
  same rectangles relative to the glyph positions. Other outline formats
  use geometric bounds and can differ in rounding.
- [Visual bounds](../tests/fixtures/FontStyledRunsProbe.java) from
  `TextLayout.getBounds()` combine glyphs, backgrounds and decoration
  extents for each directional style run before rotating its rectangle.
  Both layout bounds and character bounds use the same transformed
  glyph outlines as `GlyphVector` when measuring slanted or scaled text.
  A run of spaces contributes its origin even when it has no visible ink.
  Strikethrough extends the horizontal span without adding height.
  [Inline graphics](../tests/fixtures/FontReplacementProbe.java) use their
  own bounds and baseline alignment.
- [Character bounds](../tests/fixtures/FontLayoutProbe.java) from
  `TextLayout.getBlackBoxBounds()` follow logical UTF-16 order, including
  right-to-left runs. A range can select part of a ligature, surrogate
  pair or combining sequence. Each selected unit contributes its cluster’s
  ink rectangle to a `GeneralPath`, excluding empty rectangles and text
  decorations. For clusters longer than two units, later rectangles follow
  OpenJDK 25’s repeated conversion of run-relative coordinates to extents.
- [Text decorations](../tests/fixtures/FontStyledRunsProbe.java) support strikethrough, the six underline styles and input method underlines. The renderer uses each run’s foreground paint and recomputes visual spans after justification. `TextLayout.getOutline` unions the lines with glyphs and [inline graphics](../tests/fixtures/FontReplacementProbe.java) within each decorated run. This removes internal edges at crossings. Curves cut by a line can be approximated by short straight segments. Recompile existing Wasm modules to apply the union to inline graphics. Device pixel alignment can differ under transforms or antialiasing. Dotted and dashed lines use a solid fallback when a single span would require more than 65,536 repetitions.
- [Text measurement and wrapping](../tests/compare-font-measurer.sh) use `TextMeasurer` and `LineBreakMeasurer`.
  Line fitting allows a 0.005-unit rounding tolerance for text and omits
  positive tracking after the last character on the line. Inline graphics
  use their own advance without the text tolerance.
  [Bidirectional lines](../tests/fixtures/FontDirectionProbe.java) retain
  the paragraph direction across both plain and styled ranges. When a line
  begins or ends inside an Arabic word, shaping uses the surrounding paragraph
  to select the joining forms. This also applies to a change of foreground color.
  Trailing whitespace resets to the paragraph level at each line boundary.
  Contextual numeric shaping uses the `NUMERIC_SHAPING` attribute at the
  paragraph start and the text preceding the line. Measuring a styled subrange
  preserves the shaped digits without changing the caller’s iterator text.
  Baseline offsets come from the first text font’s signed line metrics,
  including rotation and superscript displacement. A line cut from the
  paragraph retains these offsets even when its font changes.
  The supplied `BreakIterator` sees the original UTF-16 start and end indices,
  including when the paragraph is a subrange. At whitespace it chooses the
  next boundary, so a character iterator can include just one of several
  spaces. Insertions and deletions reset the cursor to the paragraph start.
  The [browser comparison](../tests/fixtures/BrowserStyles.java) checks that
  `nextOffset` leaves the cursor unchanged and `nextLayout` advances it.
  [Styled runs](../tests/compare-font-styled-runs.sh) preserve font, foreground and background changes across line breaks and subranges. Backgrounds follow each run’s visual spans, ascent and descent. `TextAttribute.SWAP_COLORS` uses the current graphics paint when the foreground is missing. With no explicit background it chooses black or white text according to the resulting background brightness. The headless and browser runtimes honor optional OpenType kerning and standard ligatures on fonts with `TextAttribute.KERNING_ON` and `TextAttribute.LIGATURES_ON` in `TextLayout`, `Font.layoutGlyphVector` and `Font.getStringBounds`. `Font.createGlyphVector` keeps the direct glyph mapping. `TextAttribute.TRACKING` adjusts the advance of each resulting glyph in ems after metrics rounding. Values outside the range from −1 through 10 are ignored. `Graphics2D.drawString` uses the same layout for fonts with these attributes. Ligatures can still split at style boundaries. [Glyph vector ranges](../tests/compare-font-glyphs.sh) use surrounding characters for contextual forms and report UTF-16 indices relative to the requested range. As observed on OpenJDK 25, Arabic joining uses this context even with `LAYOUT_NO_START_CONTEXT` or `LAYOUT_NO_LIMIT_CONTEXT` set. Complex bidirectional carets and justification can differ from OpenJDK. [Numeric shaping](../tests/compare-numeric-shaper.sh) supports contextual ranges.
- [Glyph vector equality](../tests/compare-glyph-vector.sh) compares both positions and transform matrices. OpenJDK 25.0.2 threw `ArrayIndexOutOfBoundsException` when comparing a pair of two-glyph vectors with a scale on the first glyph. The comparison uses six glyphs on both runtimes and tests the short case separately on unjw.
- [Animated images](../tests/compare-scaled-image.sh) from `MemoryImageSource`
  retain a consumer across frames. Drawing picks up partial and full updates
  through `getScaledInstance`, including updates without frame notification.
  `Image.flush()` releases the consumer and discards the cached surface.
  The next draw requests fresh pixels. Observers registered through
  `drawImage`, `prepareImage` and `checkImage` receive frame completion
  notifications in registration order. Producer callbacks can query
  dimensions and `checkImage` as soon as those values are published.
  For `MemoryImageSource`, drawing from an initial `SOMEBITS` callback leaves
  the destination unchanged. The first `FRAMEBITS` or `ALLBITS` callback
  can draw the image without restarting the producer.
  Repeated draws with the same observer
  keep one registration. Returning `false` removes it. Flushing a running
  image sends `ABORT`. The [browser test](../tests/fixtures/BrowserPaintWheel.java)
  checks that a canvas receives one repaint request per updated frame.
  The runtime holds strong observer references until removal or completion.
- [Toolkit image properties](../tests/fixtures/ScaledImageProbe.java) are available
  inside the `ImageObserver.PROPERTIES` callback. `MemoryImageSource` shares
  the caller’s table. Scaling filters copy it and add the destination size
  under `rescale`. The copy survives `flush()` until the next load.
  Unknown keys on loaded images return `Image.UndefinedProperty`. A null
  name throws `NullPointerException`. Toolkit images reject `getGraphics()`
  with `UnsupportedOperationException`.
- [Toolkit image loading](../tests/compare-awt-toolkit.sh) decodes URL and
  byte-array images synchronously on demand. Observers receive dimensions,
  scanline updates and completion for a decoded raster. A failed load reports
  `ERROR`. A subsequent preparation of the failed image reports
  `ERROR | ABORT` to its observer. `Image.flush()` discards the decoded
  pixels and clears a previous failure. Known dimensions remain available.
  The next load reopens the URL or reads the original byte-array slice again.
  The comparisons cover non-interlaced PNG data, local file URLs and
  [images from JAR resources](../tests/fixtures/ImageContentProbe.java).
  Progressive decoding and animation of encoded images are not implemented.
- [Image regions](../tests/compare-graphics-region.sh) support reversed source and destination axes and a background color. [Image operations](../tests/compare-graphics-image-ops.sh) accept transformed and rendered images. A general `RenderedImage` can require a full raster copy. [Image priority](../tests/compare-image-priority.sh) is a stored hint for the software renderer.
- [Area copies](../tests/compare-graphics-copy-area.sh) handle overlapping rectangles. [XOR mode](../tests/compare-graphics-xor.sh) operates on RGB values. Exact behavior on indexed and translucent surfaces remains unverified.
- [Multi-stop paints](../tests/compare-awt-gradient.sh) support linear and radial paint contexts, all three cycle methods, sRGB and linear RGB, transformed bounds and off-center focus. The rasterizer samples in gradient space. Pixel rounding can differ near stop boundaries. [`Graphics2D.setPaint`](../tests/compare-graphics-paint.sh) installs gradients, textures and custom paints for server-side and headless drawing. The renderer requests one raster per horizontal span and reads it from (0, 0). Custom contexts receive the image bounds as device bounds. For lines, paths, polygons and text, the image bounds also serve as approximate user bounds.
- [`FontMetrics`](../tests/compare-font-metrics.sh) uses the software font backend. String and maximum character bounds delegate to the font with the supplied graphics context. The maximum advance uses the full server-side face, including for HTML controls.
  [Object streams](../tests/compare-font-serial.sh) preserve the inherited
  `font` field of application-defined `FontMetrics` subclasses, including
  null and shared references. Metrics from `Graphics.getFontMetrics()`
  use the OpenJDK `FontDesignMetrics` stream format. Reading the stream
  restores the transform and the two boolean settings for antialiasing and
  fractional metrics. More specific hints such as LCD modes reduce to a
  boolean, as in OpenJDK. The reader measures the font again on the server.
  [Displayed HTML controls](../tests/fixtures/BrowserStyles.java) use a
  unjw-specific metrics class. Its streams retain the font and discard
  measurements cached by the original page.
- [`MediaTracker`](../tests/compare-media-tracker.sh) tracks image readiness, errors and removal by ID. A wait for pending asynchronous work from a custom provider throws `UnsupportedOperationException`.
- [`Toolkit`](../tests/compare-awt-toolkit.sh) supports image loading, caching and font queries. Image preparation is synchronous. Property lookup covers common English key names with a caller-supplied fallback.
  [Desktop properties](../tests/fixtures/AwtDesktopPropertiesProbe.java)
  support named change listeners, lazy initialization and per-toolkit caching.
  `getDesktopProperty` copies mutable `RenderingHints` on each read.
  Both modes supply the OpenJDK Linux drag autoscroll defaults of 50 ms
  for the initial delay and interval and 5 pixels for cursor hysteresis.
  Unknown properties return null. Headless dynamic layout methods throw
  `HeadlessException` and the corresponding desktop property returns null.
- [`Graphics2D.hit`](../tests/compare-graphics-shapes.sh) tests a device-space rectangle against a transformed path independently of the drawing clip. With `onStroke` enabled, it applies the current stroke in user space first. The same comparison covers `drawPolygon(Polygon)`, `fillPolygon(Polygon)` and raised and recessed rectangles drawn with `draw3DRect` and `fill3DRect`.
- [`Polygon`](../tests/compare-awt-polygon.sh) supports mutable vertex arrays, bounds, containment, intersections and transformed paths. Path iterators read the current vertices and transform on each step.
  Point and rectangle queries use the cached bounds until `invalidate()`
  is called after a direct edit to either vertex array.
  [Shape streams](../tests/compare-awt-shape-serial.sh) preserve the cached
  rectangle, shared vertex arrays and unused capacity. The comparison also
  covers `Rectangle` and the float and double implementations of
  `Rectangle2D`, `Ellipse2D` and `RoundRectangle2D`. The
  [painting test](../tests/fixtures/BrowserPaintWheel.java) restores and
  fills a polygon in both headless and browser modes.
- [`GradientPaint` and `TexturePaint`](../tests/compare-awt-paint.sh) expose paint contexts for two-color gradients and repeated image tiles. The contexts produce packed ARGB rasters. Texture sampling uses nearest neighbors regardless of interpolation hints.
- [`AlphaComposite`](../tests/compare-alpha-composite.sh) exposes all 12 Porter-Duff rules through `CompositeContext.compose`. Conversion through 8-bit ARGB can introduce rounding differences for premultiplied and custom color models. [`Graphics2D.setComposite`](../tests/compare-graphics-composite.sh) applies the same rules to shapes, text and images. `Graphics.setPaintMode()` restores `SrcOver`. `clearRect` uses the background independently of the composite. Installing a custom `Composite` throws `UnsupportedOperationException`.
- [`SystemColor`](../tests/compare-system-color.sh) exposes the 26 headless palette colors. Object streams store the palette index and restore the corresponding constant, even when several entries share the same RGB value. Native palette changes remain unsupported.
- [Color serialization](../tests/compare-color-serial.sh) preserves packed ARGB values, floating-point components, alpha and shared color spaces. The JDK comparison covers all 26 system colors and the built-in sRGB, linear RGB, gray, CIEXYZ and Photo YCC spaces. The [browser test](../tests/fixtures/BrowserStyles.java) checks color precision, palette identity and gray components after a round trip.
- [`JobAttributes`](../tests/compare-job-attributes.sh) and [`PageAttributes`](../tests/compare-page-attributes.sh) support their nested attribute constants, range and resolution validation, copying, and locale-dependent paper defaults.
- [`BasicStroke`](../tests/compare-basic-stroke.sh) constructs solid and dashed outlines. [`Graphics2D.setStroke`](../tests/compare-graphics-stroke.sh) applies these outlines and custom `Stroke` implementations in user coordinates before transformation, clipping and painting. The default stroke and zero-width strokes use the thin-line renderer. Zero-width strokes ignore dash, cap and join settings. The software stroker approximates curves and round caps with polygons. Outlines exceeding its complexity limit throw `UnsupportedOperationException`.
- [`Color.createContext`](../tests/compare-awt-contexts.sh) returns a solid ARGB paint context. Applications can supply their own `Composite`, `CompositeContext`, `PrintGraphics` and `PrintJob` implementations. This does not add a native print dialog or automatic installation of custom composites on `Graphics2D`.
- Headless execution exposes `Applet.AccessibleApplet` for type checks and reflection. Constructing an applet still raises `HeadlessException`. The browser creates the live accessible context with role `FRAME` and state `ACTIVE`. `Applet.newAudioClip` returns a silent clip.
- [Identity ICC chains](../tests/compare-color-convert-op.sh) use source-over compositing when both endpoints and every intermediate profile refer to the same object. Indexed output uses the final requested color space for an intermediate image and clips the draw to the supplied destination. [Attached rasters](../tests/compare-attached-raster.sh) use their color model and data elements for rectangular painting. Custom byte layouts whose pixel stride exceeds the size of the compatible one-pixel buffer can raise `RasterFormatException` during graphics creation.
- [JPEG decoding](../tests/compare-image-jpeg.sh) supports embedded three-channel RGB matrix profiles and ICC `A2B0` tables of type `mft1`, `mft2` and `mAB ` with Lab or XYZ connection spaces. Explicit band transfers preserve the original samples. A profile with only a forward table and no reverse matrix path is ignored. A grid exceeding its tag length raises `CMMException` through `ImageReader` and `IIOException` through `ImageIO.read` on Java 21 and 25. JPEG also supports three-channel floating-point `D2B0` (`mpet`) matrices, grids and segmented curves with XYZ or Lab output. A complete grid can be read even if the declared length exceeds the available data. Truncated grids fail. Other RGB rendering intents remain unverified.
- [CMYK and YCCK JPEGs](../tests/compare-image-jpeg-cmyk-icc.sh) retain their four original samples and expose an `ICC_ColorSpace` for paired `A2B0`/`B2A0` tables in classic (`mft1`, `mft2`) or multistage (`mAB `, `mBA `) formats with a Lab or XYZ connection space. The image and its subimages share the conversion tables. Tests allow one unit of rounding per converted 8-bit sample. Profile bytes can differ because OpenJDK reserializes the profile while unjw retains the embedded data. For [ICC v4.2 legacy tables such as Ghostscript’s ps_cmyk.icc](ISSUES_OpenJDK.md#jpeg-cmyk-lut-resave), unjw reads the validated tables directly even when OpenJDK 21 and 25 fail to reserialize them and throw `IIOException`. Unsupported CMYK profiles fall back to simple CMYK conversion.
- [ICC rendering intent](../tests/fixtures/IccIntentProbe.java) follows the conversion API. RGB conversions use perceptual intent and direct XYZ conversions use relative colorimetry. Changing the header preference alone leaves these conversions unchanged. For raster conversion, `ColorConvertOp` selects relative colorimetry for an output device as the first profile and perceptual intent for a display. The comparison covers OpenJDK 21 and 25 with all four header preferences. RGB profiles with paired lookup tables and no matrix or tone curves load as `ICC_Profile`.
- Floating-point CMYK profiles support `mpet` grids, matrices and segmented curves. Display and RGB conversion use `D2B0` and `B2D0`. Direct XYZ conversion prefers `D2B1` and `B2D1`. Each direction is selected independently. When a floating-point profile has only the perceptual pair and no integer fallback, the JPEG remains displayable. A missing transform raises `CMMException` only on the affected XYZ conversion. Malformed profile data still raises `ProfileDataException` during conversion.
- [16-bit RGB and RGBA PNGs](../tests/fixtures/ImagePngWideProbe.java) retain their unsigned-short samples through subimages, compatible raster copies and PNG band selection. The public ARGB conversion reduces each component to eight bits. [JPEG and BMP writer selection](../tests/fixtures/ImageWideWriterProbe.java) rejects unsigned 16-bit RGB and RGBA input before conversion. `ImageIO.write` returns `false` and writes no bytes. With default parameters, explicit JPEG and BMP writers throw `IIOException` and `IOException`, respectively.
- `ICC_Profile.getInstance(int)` provides metadata for the five standard color spaces. The runtime shares profile objects with their `ICC_ColorSpace` instances. The built-in gray and RGB profiles expose media white points, gamma or tone curves, and RGB matrices based on the OpenJDK 25 profiles. Other JDK distributions can ship different profiles. The four ICC_ColorSpace conversion methods reuse the Rust matrix and tone curve code. Each of the OpenJDK 21 and 25 reference runs covered 396 component values with a maximum difference of 5 unsigned 16-bit units. Identity transforms matched exactly in those runs. The bundled PhotoYCC profile uses separate mAB and lut16 pipelines. The [additional 108 components](../tests/compare-icc-color-space.sh) differed by at most 6 unsigned 16-bit units on both JDKs. The [8-bit image and raster samples](../tests/compare-photo-ycc.sh) matched exactly. Profile reads recognize the bundled binary data with the OpenJDK 21 and 25 platform signatures. Stream reads limit the declared size to 16 MiB. File operations use the Java file stream permissions. The profile reader accepts edits to supported tags on the bundled layouts. Java 25 rejects changes to built-in singletons. [Edited RGB matrices and tone curves](../tests/compare-icc-transform.sh) affect conversions through explicit `ICC_ColorSpace` instances, including component and direct color models. The Java 21 and 25 targets reproduce the reference JDKs’ `NullPointerException` when writing packed ARGB into a byte component model with a noncanonical ICC gray space. The unsigned short gray path uses the model’s linear luminance weights. [`ColorConvertOp`](../tests/compare-icc-operator.sh) snapshots the supplied RGB and gray profile matrices and curves once per filter call. It preserves the selected profile when creating the destination image and reuses the transform for each scanline. For two-profile 8-bit RGBA conversions, Rust reproduces the reference JDKs’ fixed-point alpha division and rounds the output curve before premultiplication. Rebuilt tag order and header timestamps can differ from OpenJDK.
- [Paragraph direction and justification](../tests/compare-font-direction.sh) support `TextAttribute.RUN_DIRECTION`, signed `BIDI_EMBEDDING` levels and the `JUSTIFICATION` ratio. Layout applies `NUMERIC_SHAPING` to a private copy of the text. For right-to-left paragraphs, visible advance excludes whitespace at the visual left edge. [Justification](../tests/compare-font-justify.sh) distributes spacing by font size, prioritizes Java whitespace, and excludes trailing logical whitespace. Each space allows one em of expansion or a quarter em of compression on its right before the remaining adjustment is shared across interior sides. Caret adjustments follow visual glyph order within each directional style run, including surrogate pairs and combined characters. Without adjustable spaces it uses the interior sides of BMP Han ideographs, Hangul syllables and CJK compatibility ideographs. The caret position bisects the resulting gap. Custom glyph justification priorities and script-specific limits remain incomplete.
- [Justification with inline graphics](../tests/fixtures/FontJustifyProbe.java)
  includes each replacement's advance when measuring the line. Only text
  glyphs participate in spacing adjustments. Images and shapes move with
  the preceding text and keep their own width. The original character
  determines whether the replacement counts as trailing whitespace for
  `getVisibleAdvance()` and `getJustifiedLayout()`.
- `Font.getItalicAngle()` and horizontal `TextLayout` caret endpoints use the
  vertical axis of the transformed font. The line advance includes the final
  run’s italic overhang. Adjacent runs with different slants are spaced in
  visual order using the vertical overlap of their ascent and descent ranges.
  Glyph positions and caret coordinates include the resulting gaps.
- `TextLayout.CaretPolicy` selects the strong caret from two hits using their bidirectional levels. At a bidirectional boundary, `getCaretShapes` returns the strong shape first. It calls the policy only when there are two visual carets and compares the returned hit by value. The [browser test](../tests/fixtures/BrowserStyles.java) covers both default and custom ordering. Horizontal layouts derive baseline offsets from the first text font or, for an all-graphic line, the first graphic. Each query returns a fresh array. [Visual caret navigation](../tests/compare-font-layout.sh) uses bidirectional runs for left and right movement and for `getVisualOtherHit`. Offset-based movement applies the caret policy both before and after moving. Caret movement skips the interior of a shaped cluster and preserves stops at tabs and line breaks. Rotating the baseline preserves horizontal typesetting.
- [Pixel bounds](../tests/compare-font-layout.sh) for built-in glyph vectors and simple text layouts apply the rendering context’s device transform and round each glyph origin separately. `GlyphVector.getGlyphPixelBounds` includes position and transform edits. `TextLayout.getPixelBounds` adds the integral part of the origin after measuring its components. Horizontal and vertical LCD text hints expand the bounds along the filter axis. RGB and BGR ordering share the same bounds. A space can have a filter margin and zero area in a glyph vector. A text layout omits that empty image. The [browser comparison](../tests/fixtures/BrowserStyles.java) checks the filter direction and the different translations under 2× scaling. The Java 25 comparison uses DejaVu Sans. LCD bounds do not enable subpixel color rendering. For lines with [graphic replacements](../tests/compare-font-replacement.sh), [text decorations or explicit colors](../tests/compare-font-styled-runs.sh), or a layout path, the runtime draws onto a white ARGB surface and measures nonwhite pixels. Transparent image margins and white backgrounds contribute no ink. Integer origins with the layout’s rendering context share cached bounds and return independent rectangles. Surfaces larger than 16,777,216 pixels use geometric bounds to limit temporary memory. Large strikes, decorations and bent baselines can still give approximate results.
- [Transformed baselines](../tests/compare-font-layout.sh) use the rotation and translation of each font in visual order. `TextLayout.getLayoutPath()` returns a cached path that maps advance and perpendicular offset to user coordinates and back. At a bend, `pathToPoint` uses the preceding flag to choose a segment. Hit testing, caret positions, selections, decorations and glyph placement share the same baseline. Each directional run applies the font translation separately. A component with zero advance contributes no segment. For an entirely zero-width line the first component's baseline transform maps coordinates directly. For folded baselines, `pointToPath` projects onto each transformed segment and chooses the nearest point. A distance tie favors the later segment. The [layout comparison](../tests/fixtures/FontLayoutProbe.java) covers overlapping and separated parallel runs on horizontal, vertical and oblique axes. The [browser test](../tests/fixtures/BrowserStyles.java) checks hit testing after a half turn and quarter turns with and without advance. As in OpenJDK 25, `TextLayout.isVertical()` returns false even for a rotated baseline.
- [Horizontal text selection](../tests/compare-font-layout.sh) uses visual caret order to recover UTF-16 ranges, including distinct offsets at the same horizontal position. `TextLayout.hitTestChar` takes the point’s height, run size, slant and optional horizontal bounds into account. Carets and both logical and visual highlights return independent, mutable `GeneralPath` objects with even-odd winding. Highlights follow the visual order of the two carets in each directional span. They clip slanted edges to the supplied rectangle and extend to its edges at line ends. The [browser comparison](../tests/fixtures/BrowserStyles.java) checks these operations in the server-side layout engine.
- `GraphicAttribute` supports custom subclasses, bounds, outlines and justification information. `ImageGraphicAttribute` draws an image relative to its origin. `ShapeGraphicAttribute` fills or strokes a shape, using its original bounds for layout. Drawing uses the existing `Graphics2D` shape support. [Inline graphics](../tests/compare-font-replacement.sh) use `TextAttribute.CHAR_REPLACEMENT` in a map or attributed iterator. Each replaced UTF-16 unit contributes its own advance, bounds, outline and draw callback. Text measurement and line breaking use the replacement width. The [browser drawing example](../tests/fixtures/BrowserPaintWheel.java) also checks repeated shape replacements in headless mode.
- `TransformAttribute` copies affine transforms on construction and retrieval. A null or identity transform initially compares equal to `TransformAttribute.IDENTITY`. As in the JDK, writing the attribute materializes an identity matrix on the original object, which can change its `isIdentity()` result. Reading an identity transform attribute returns `TransformAttribute.IDENTITY`. [Stream comparisons](../tests/compare-transform-serial.sh) check the serialized bytes and cross-read `AffineTransform`, `TransformAttribute`, `TextAttribute` and `AttributedCharacterIterator.Attribute` with the JDK. Attribute keys resolve to their canonical instances so lookups by identity still work.
- [`NumericShaper`](../tests/compare-numeric-shaper.sh) supports fixed digit conversion for all 37 ranges. Contextual shapers copy the supplied ranges and use the JDK's selection order for overlapping scripts. The most recent range is cached within a shaping call. [Object streams](../tests/compare-numeric-serial.sh) retain the fixed shaping range and the legacy mask. As in the JDK, writing an enum-based shaper updates `getRanges()`. Restored contextual shapers use the 19 ranges representable in the integer API. A restored fixed shaper can still produce digits such as N’Ko even when `getRangeSet()` is empty.
- `GlyphMetrics` stores horizontal or vertical advances, side bearings, glyph type and an independent copy of the supplied bounds. [Horizontal glyph vectors](../tests/compare-font-glyphs.sh) return physical glyph metrics and validate glyph indices. Per-glyph justification information is null.
- `GlyphVector` supports reading glyph codes, character indices and positions in bulk, including the final position after the last glyph. `GlyphJustificationInfo` validates and stores grow and shrink limits. The built-in layout currently applies its own spacing rules.
- `RectangularShape` exposes the frame, extrema and center. Rectangles support point and region tests, outcodes, expansion, and intersection and union with separate or shared destinations. `Rectangle2D.intersectsLine` accepts four coordinates or a `Line2D`. Built-in rectangles support cloning, equality and hashing.
- `RoundRectangle2D.Float` and `RoundRectangle2D.Double` support mutable frames and arc diameters, containment, intersection and transformed paths. Geometry calculations clamp the absolute arc diameters to the frame. The getters retain the supplied values.
- `Ellipse2D.Float` and `Ellipse2D.Double` support point and rectangle tests, bounds, cloning, cubic path segments and flattened path iteration. `FlatteningPathIterator` subdivides quadratic and cubic curves as the iterator advances, respecting the requested flatness and recursion limit.
- `Line2D.Float` and `Line2D.Double` support mutable endpoints, orientation, intersection, distance to the segment or infinite line, bounds, cloning and transformed path iteration.
- [`ConvolveOp`](../tests/compare-convolve-op.sh) supports zero-filled and unchanged edges, translated rasters and standard image layouts. It reproduces the signed 16-bit grayscale behavior observed on Linux OpenJDK 21 and 25. Accumulation uses double precision, so arbitrary fractional coefficients can round differently from native fixed-point kernels. Default byte-indexed destinations use ordered dithering, including for opaque image transfers. Cross-color-space conversion remains incomplete. Bitmask palettes expand to 32-bit ARGB even when OpenJDK would select a custom 25-bit model.
- `ByteLookupTable` and `ShortLookupTable` apply one table to all components or one table per component. A two-dimensional constructor copies the outer array and shares each row. `lookupPixel` supports in-place updates. `LookupOp` applies these tables to rasters and buffered images.
- `Kernel` stores a copy of the supplied coefficients. Standalone `DataBuffer` implementations support byte, signed and unsigned short, integer, float and double samples. They can allocate banks or wrap existing arrays with per-bank offsets. `getBankData()` copies the outer array and shares the sample arrays. Convolution filters remain unavailable.
- `SampleModel` supports scalar, pixel, region and single-band reads and writes through a supplied `DataBuffer` using integer, float or double values. The `getDataElements` and `setDataElements` overloads use byte, short or integer arrays for pixels and regions. A single-pixel packed model transfers the entire storage element even when only some bands are selected. Model equality and hashing use the public layout. Coordinates are relative to the model. For a translated raster subtract its sample model translation from the raster coordinates.
- Built-in color models can create compatible sample models and independent writable rasters. `SampleModel.createDataBuffer()` allocates independent storage with the selected layout and stride. For standard byte RGB and RGBA layouts, these factories use increasing band offsets even when the original image stores BGR or ABGR.
- `BufferedImage.getAlphaRaster()` and `ColorModel.getAlphaRaster` expose a writable view of a separate alpha band, including on subimages. Opaque and indexed images return `null` even when a palette entry is transparent. Built-in color models check the transfer type, band count and layout in `isCompatibleSampleModel`. The raster check also considers component precision or palette capacity.
- `Raster.getDataBuffer()` shares storage with the image, its subimages and translated rasters for the 13 standard `BufferedImage` types. `BufferedImage.getData()` creates an independent copy. Integer buffers expose their live `int[]`. For image-backed byte and unsigned short buffers, use `getElem` and `setElem`. Direct array access throws `UnsupportedOperationException` because the runtime packs these samples into integer cells. Custom codec layouts with reordered channels are unsupported.
- `createChild` and `createWritableChild` support rectangular views with independent origins. For standard images, pass `null` to keep the original layout or an array of band indices to select and reorder channels. Nested views share the original storage. `createSubsetSampleModel` and `createCompatibleSampleModel` preserve the selected channel order. Packed images still transfer a whole pixel through `getDataElements` and `setDataElements`. The four `createCompatibleWritableRaster` overloads allocate independent storage.
- `WritableRaster.setRect` and `BufferedImage.setData` clip sample copies to the destination. For byte-interleaved BGR and ABGR copies with unordered channels, clipping the left or top edge reduces the extent but keeps the original source origin, matching OpenJDK 25. The raster overload of `setDataElements` requires the whole source to fit. `BufferedImage.getData(Rectangle)` preserves the requested coordinates. A subimage’s no-argument `getData()` preserves its parent sample model and copies only the visible pixels. `copyData(null)` returns the same kind of independent snapshot.
- `getPixels` and `setPixels` transfer logical bands in scanline order. `getSamples` and `setSamples` transfer one band. These region operations support `int[]`, `float[]` and `double[]`. The rectangular overloads of `getDataElements` and `setDataElements` use the raster's transfer format (`byte[]`, `short[]` or `int[]`). For example, an integer ARGB image transfers one packed integer per pixel through `getDataElements` and four samples per pixel through `getPixels`.
- Default builds exclude Swing. The optional [swing feature](../crates/unjw-swing/) exposes Rust models. Java bindings cover a subset of the bounded range, selection, list, combo box, table and tree models, plus layout calculations, rectangle operations, basic button and label operations, plain text editing and undo, column selection and movement, row filtering and sorting, internal frame events, menu selection paths, and Metal and Nimbus selection. Swing painting is still pending. Other classes still require the separate Swing JAR.
- Java 9 and later expose the 30 public `java.awt.desktop` types as headless stubs.
  Event constructors and concrete methods declared by the package, including
  enum `values()` and `valueOf(String)`, throw `UnsupportedOperationException`.
  Enum constants can be referenced and applications can implement callbacks.
  The runtime does not deliver desktop events. The separate `java.awt.Desktop`
  class is outside this package. Java 8 has no `java.awt.desktop` package.
- Excluded interactive AWT packages include `java.awt.datatransfer`, `java.awt.dnd`, `java.awt.event`, `java.awt.im`, and `java.awt.im.spi`, along with windows, controls, GUI layout, keyboard and pointer control, and screen automation.
- The `Toolkit` inventory covers selected headless APIs. A type appearing in a signature or a package listed in JDK module metadata does not imply runtime support.
- `ImageIO` input, cache, and memory limits: the image adapter buffers the complete input in memory and limits decoded images to 67,108,864 pixels; `ImageIO.setCacheDirectory` and file overloads require WASI preopened directories (disabling the cache or leaving the directory unset keeps staged bytes in memory).
- `ImageIO` codec direction limits: writes opaque JPEG only and binary WBMP only; decoders falling back to RGBA8 conversion can lose palette indices, higher bit depths, and metadata.
- `ImageIO` provider ordering: the order of unconstrained providers in `ServiceRegistry` can differ from OpenJDK.
- `ImageIO` `readAsRenderedImage` and region reads: built-in codecs other than TIFF decode eagerly, and TIFF still buffers the compressed file in memory; readers retain compressed data until input replacement, reset, or disposal, and region reads other than PNG band selection and partial Adam7 reads may allocate a full intermediate raster.
- `ImageIO` recompilation requirements: older Wasm applications must be recompiled to use custom PNG/BMP palettes, 16-bit RGB/RGBA PNG and TIFF storage, TIFF auxiliary samples and BMP linear RGB profiles, and older Java 8 Wasm modules must be recompiled for explicit PNG readers to ignore RGB transparency keys.
- Incomplete `ImageIO`, image, and BMP features: other destination type requests, cross-type transfers other than 24-bit uncompressed BMP, direct construction of sample models and their `DataBuffer` operations, additional embedded color profiles, out-of-range offsets in partial reads, two-component JPEG output, TIFF writes with fewer bands, integration of TIFF metadata with file codecs, BMP write bands, and progressive reads for JPEG and GIF remain incomplete.
- When writing one GIF frame, passing the built-in reader's stream and image metadata preserves the screen geometry, palettes, frame position, timing, disposal method, transparency and text, comment and application extensions. For custom metadata implementations, the writer reads only the interlace setting.
- GIF codec: writes single-frame GIFs only, treats alpha below 255 as transparent, reduces truecolor input to at most 256 palette entries, and may alter other GIF metadata; without image metadata or an explicit progressive mode, heights 2 through 4 use sequential rows to avoid pixel loss in OpenJDK readers; on reads with a positive start pass, unjw still reads all rows whereas OpenJDK leaves them untouched.
- PNG metadata trees expose the image header, palette (`PLTE`), transparency (`tRNS`) and physical pixel dimensions (`pHYs`). Passing the reader's metadata to the PNG writer preserves the density and unit even when changing interlacing. The writer copies compatible grayscale and RGB color keys and uses the output image's palette for indexed color. It omits [incompatible color keys](ISSUES_OpenJDK.md#png-incompatible-trns) to keep the output readable. Editing via `mergeTree` remains unsupported.
- The native PNG metadata tree exposes unknown ancillary chunks in order, including repeated types and empty payloads. Editing an `UnknownChunk` user object's byte array affects subsequent writes. Re-encoding preserves chunks marked safe to copy on their original side of `IDAT`. Chunks marked unsafe to copy are omitted. OpenJDK 21 and 25 also write the latter.
- PNG metadata preserves significant bits (`sBIT`) for matching color formats and compatible sample depths. [OpenJDK can produce an unreadable PNG when the color format changes](ISSUES_OpenJDK.md#png-incompatible-sbit). The native metadata tree exposes a separate copy of the compressed ICC profile (`iCCP`) in the node's user object. The writer preserves it within the same gray or RGB family unless the metadata declares sRGB. The last suggested palette (`sPLT`) retains 8- or 16-bit RGBA samples and 16-bit frequencies.
- [PNG metadata](../tests/fixtures/ImagePngTextProbe.java) retains modification time (`tIME`), gamma (`gAMA`), chromaticities (`cHRM`) and the `sRGB` rendering intent. The PNG encoder omits gamma and chromaticity values that conflict with an explicit sRGB declaration. On Java 11 and later targets, the standard tree exposes the last valid RFC 1123 or ISO date-time under the exact keyword `Creation Time`. It preserves the local clock fields, including when the text specifies an offset. Recompile Wasm applications to expose the additional metadata nodes.
- PNG metadata preserves grayscale and RGB background values, including 16-bit samples, and indexed background values (`bKGD`). Writers retain palette frequencies (`hIST`) only when the palette order is unchanged.
- PNG readers expose `tEXt`, `iTXt` and `zTXt` in both metadata trees and preserve them when writing with reader metadata. Java 8 reads text before the first `IDAT` only. Every target release limits each compressed text payload to [256 KiB after inflation](ISSUES_OpenJDK.md#png-text-limit), including Java 21. This is a per-entry limit. The total size of a metadata tree still depends on the number and size of its entries.
- For 8-bit sRGB and XYZ component rasters, the PNG writer preserves the logical band order across subimages, padded interleaved rows and separate banks. It removes alpha premultiplication after source-band selection. Custom layouts can require a full byte array of transfer elements. Recompile existing Wasm applications for this path.
- For custom images in [linear RGB or Photo YCC](../tests/fixtures/ImageColorWriteProbe.java), PNG, BMP and JPEG writers convert pixels to sRGB via getRGB when source bands are unspecified. Explicit PNG band selection preserves raster components. Recompile existing Wasm applications to use this conversion.
- When exporting a two-sample TIFF to PNG, the second sample always supplies alpha. This includes `ExtraSamples=0`, which unjw keeps as auxiliary data while the image remains a TIFF. A zero auxiliary sample therefore becomes fully transparent in the PNG. Associated gray values are converted to straight gray at their original 8- or 16-bit depth.
- PNG writer lookup and `ImageIO.write` reject four-component CMYK without alpha. Choosing a PNG `ImageWriter` explicitly copies the raw channels as RGBA, so black (K) becomes opacity. Convert to RGB first to preserve the displayed colors.
- PNG codec: noninterlaced PNG (along with BMP, WBMP, and TIFF) ignores `setSourceProgressivePasses` ranges; selecting only the red band from RGB succeeds on Java 8 while Java 11, 17, 21, and 25 reproduce OpenJDK's `IIOException`.
- JPEG codec: four-component CMYK/YCCK JPEG input is accepted on Java 8 like OpenJDK 11 and later (unprofiled RGB access uses simple CMYK conversion); on 565/555 full-permutation band reads where a green sample exceeds 31 and moves to a five-bit slot, unjw keeps the source widths for that pixel unlike OpenJDK 25's inconsistent output for green set to 32.
- BMP codec limits and compatibility: V5 `LINK` and `MBED` signatures use default sRGB without opening linked paths. Numeric type 4 is distinct from the `MBED` signature. For direct-color BMPs containing the bundled linear RGB profile or a three-channel RGB matrix profile with XYZ connection space and `curv` or `para` tone curves, the raster retains its raw samples and the color model converts them to sRGB. The [BMP comparison](../tests/fixtures/ImageBmpRasterProbe.java) allows a difference of one per converted RGB component with exact alpha. Paired forward and reverse lookup tables are also covered for `mft1` (Lab) and `mft2` (XYZ) in the OpenJDK 21 and 25 comparisons. The BMP writer preserves sample depths only through 24 bits, emitting 24-bit BGR for opaque 32-bit RGB and BGR sources; and 52- and 56-byte header extensions and valid RLE4/RLE8 streams rejected by OpenJDK 8u514 are accepted on Java 8 like later JDKs.
- BMP read/write differences from OpenJDK: reading a 24-bit uncompressed BMP into an existing image of a different standard type converts colors to the destination format and leaves pixels outside a partial-read region unchanged (whereas OpenJDK 8, 11, 17, 21, and 25 can throw, such as `NullPointerException` on a full read into `TYPE_INT_RGB`, or misplace color components, such as incorrect colors in `TYPE_4BYTE_ABGR`); on Java 8 targets, a partial read after a full read of an indexed BMP on the same input returns the selected samples like later JDKs (whereas OpenJDK 8 can return only zero indices); and writing a subsampled view of an indexed BMP with source band `[0]` explicitly selected is accepted (whereas OpenJDK 8, 11, 17, 21, and 25 throw `IllegalArgumentException`).
- TIFF codec availability and omissions: classic TIFF is supported only on Java 11, 17, 21, and 25 profiles (not Java 8); BigTIFF, old-style JPEG blocks (compression code 6), metadata round trips, and the optional uncompressed CCITT fax extension are unsupported.
- TIFF output defaults to big-endian byte order. Set the `ByteOrder` node in `javax_imageio_tiff_stream_1.0` to `LITTLE_ENDIAN` and pass the stream metadata to `ImageWriter.write` for little-endian output.
- TIFF band selection on 8-bit RGB and RGBA and on unsigned 16-bit RGB and straight RGBA writes the selected sample count, [avoiding unreadable reduced images](ISSUES_OpenJDK.md#tiff-reduced). For two bands, the first is grayscale. The second is associated or unassociated alpha only when it came from the alpha band. Otherwise it is an unspecified extra sample and does not affect opacity in unjw. OpenJDK 25 reads the second 8-bit sample as alpha even when `ExtraSamples` is 0. The values are preserved but the displayed opacity can differ. JPEG and CCITT compression do not support this pair. [The 16-bit round-trip test](../tests/fixtures/ImageTiffWideProbe.java) covers uncompressed strips, Deflate tiles, subsampling, and translated destinations. JPEG compression does not accept 16-bit samples.
- TIFF codec restrictions and differences: `ColorMap` components are converted from 16 to 8 bits on input and scaled back by 257 on output; tile dimensions round to the nearest positive multiple of 16; single-band JPEG compression rejects 16-bit gray, binary, and indexed input with `IIOException` (reading into a 16-bit destination retains 8-bit values); explicit CCITT encoding requires a binary source and uses `WhiteIsZero`; and TIFF writes transfer the encoded byte array in one pass rather than seeking between directory entries and tag values like OpenJDK, so partial write failures can leave a different stream position and byte count.
- TIFF metadata limitations and differences: metadata trees use only the SDK class catalogue (application-defined tag set factories are not invoked, and application-defined tag sets are invisible to the bootstrap loader in OpenJDK 11–25); unjw imports `SubimageInterpretation` from the standard metadata tree as a single `LONG` in tag 254 (`ReducedResolution` (1), `SinglePage` (2), and `TransparencyMask` (4)), exposing only one interpretation at a time (`TransparencyMask` taking priority over `ReducedResolution`, then `SinglePage`), whereas OpenJDK rejects reverse conversion because `NewSubfileType` requires `LONG` and its importer uses `SHORT`; and following OpenJDK 11, 17, 21, and 25, inch-based `HorizontalPosition` and `VerticalPosition` metadata offsets are multiplied by 254 (reporting 127 mm for a 0.5-inch offset instead of 12.7 mm).

### Fonts and Java2D

- Logical font names currently map to the DejaVu families in `/usr/share/fonts/truetype/dejavu`; font discovery on other platforms, font fallback, and transformed glyph rendering are incomplete.
- Arbitrary path intersections use flattened polygonal approximations and can differ near a boundary, as does point containment close to a curve.
- Skia rasterization masks are limited to 64 megapixels per surface.
- Edge coverage, interpolation rounding, text antialiasing, and unhinted text (at individual pixels) can differ from the JDK rasterizer.
- When either dimension exceeds 512, Skia's native oval stroke can differ at the edges.

## Headless printing and sound

- Printer discovery uses `--ipp-uri` (`ipp://` or `ipps://`) to select a single destination. Omitting the option exposes no printers. Print dialogs, remote printer enumeration, and desktop printer drivers are unsupported.
- Supported print document formats are limited to a fixed set of byte-array and input-stream flavors, even when printer capabilities differ.
- AWT printing renders each page to PNG and submits pages separately; the destination must accept PNG, and a later failure can leave earlier pages queued.
- Print job listeners report completion only when the response states the job has finished; the runtime does not poll queued jobs.
- Java Sound exposes no physical playback or recording lines; opening the default MIDI receiver or a connected sequencer fails with `MidiUnavailableException`.
- Sampled audio buffers WAV, AU, and AIFF files in memory.
- General PCM conversion uses a single-precision intermediate, duplicating mono channels, averaging channels for mono output, and truncating or padding other channel layouts.
- Application-supplied audio conversion providers are unsupported.
- Sample-rate conversion supports only linear interpolation (explicit modes such as cubic and sinc are unsupported); resampled streams keep 512 source frames per block, retain at most one earlier block on `mark`, and report an unspecified frame count and zero available bytes.
- Disconnected MIDI sequencers use only an internal master clock with external synchronization disabled, and their position does not advance in real time.
- Recording incoming MIDI events and scheduling delivery to transmitters are unsupported.
- `MidiSystem.getSoundbank` buffers the whole SoundFont 2 bank in memory; other soundbank formats, 24-bit extensions, synthesis, and real-time playback are unsupported.

## JAR and WAR loading

- [Maven Shade 3.6.2 and Gradle Shadow 9.6.1](../tests/compare-uber-jar.sh) executable JARs use the ordinary JAR class path. Java 21 and 25 comparisons cover relocation, merged service descriptors, provider order and dependency resources. Entries discarded during packaging cannot be recovered by the compiler.
- Packaged Spring Boot launchers require each nested ZIP to be stored without compression in the outer archive (deflated libraries remain available only as outer archive resources), require an explicit ZIP directory entry for the application classes directory (otherwise its files are available only by their full outer archive paths), and use `classpath.idx` only for exploded deployments.
- For Spring Boot loader classes (`LaunchedClassLoader`, `JarUrlClassLoader`, `LaunchedURLClassLoader`), unjw handles resource lookup through its linked archive tables and does not implement all methods declared by those classes.
- Ordinary WARs load only files with a lowercase `.jar` suffix directly inside `WEB-INF/lib/`, and a plain `.war` uses the web layout even with `--entry`.
- Malformed headers and sections in the application manifest cause compilation to fail, as can malformed class files and unsupported runtime APIs.
- A custom system loader may [supply the launcher agent](../tests/compare-alternate-agent.sh) even when its class file is absent from the linked class path. The runtime searches the returned class for a declared `agentmain(String, Instrumentation)` before trying `agentmain(String)`. A failed invocation aborts startup. Loading new class bytes requires Wasmtime.
- `Launcher-Agent-Class` is ignored for Java 8 targets, module launches, and ordinary servlet WAR deployments.
- `Instrumentation` transformers do not receive class bytes; unjw reports no redefinition, retransformation, or native-prefix capabilities, and class or module eligibility queries do not grant them.
- `Instrumentation.getAllLoadedClasses()` and `getInitiatedClasses(loader)` retain class mirrors for the deployment's lifetime and cannot reproduce HotSpot's internal class inventory, class unloading, or every implicit resolution performed during JVM verification.
- `Instrumentation.getObjectSize()` estimates shallow size using a 12-byte instance header, 16-byte array header, 4-byte references, and 8-byte alignment; estimates for Rust-backed types, runtime-defined classes, and VM-specific layouts can differ from HotSpot.
- unjw omits the JVM's native instrumentation diagnostics and some reflection frames.
- `appendToSystemClassLoaderSearch` and `appendToBootstrapClassLoaderSearch` cannot compile new classes at runtime in native output (Wasmtime is required, with external JARs supplied via `--allow-dir`), and appending a JAR does not replace a class already resolved from the deployment or retry a failed verification.
- When a dependent class is defined from embedded linkage data because an appended bootstrap JAR changed a direct supertype, public class resource lookups still return the generated class stubs.
- With no initial bootstrap class path, `appendToBootstrapClassLoaderSearch` additions do not publish ordinary resources through the Java class loader API.
- Package and class conflicts involving bootstrap additions or nested application classes need further verification, and modifying named modules remains unsupported.
- Numeric `jdk.util.jar.version` values are clamped to the range from 8 through the selected Java target. With multi-release lookup enabled, an effective version above 8 searches down to and including `META-INF/versions/8/`. Version 8 uses base entries directly. Compiled Wasm artifacts record the supplied JAR settings at compile time, so passing properties when launching an existing Wasm cannot relink its classes.
- For `PropertiesLauncher`, an archive manifest cannot select an absolute external JAR—archive-supplied search paths stay under the launcher home, and absolute external paths must be supplied explicitly at compile time on direct runs.
- The [PropertiesLauncher wrapper](../tests/compare-boot-wrapper.sh) is selected at compile time from `loader.classLoader` or the `Loader-ClassLoader` manifest attribute. unjw tries declared constructors in order of `(ClassLoader)`, `(URL[], ClassLoader)` with an empty array, then `()`. The wrapper becomes the thread context loader before the main class lookup.
- For `PropertiesLauncher`, the target release and explicitly supplied configuration properties (`loader.home`, `loader.config.name`, `loader.config.location`, `loader.path`, `loader.main`, `loader.classLoader`, `loader.args`, and `loader.system`) are embedded at compile time as defaults in the Wasm artifact; a runtime `-D` overrides the property default without changing the linked classes, and older artifacts must be recompiled to retain these defaults.
- [PropertiesLauncher configuration](../tests/compare-boot-platform.sh) can use system properties such as `os.arch` and `java.io.tmpdir` in placeholders. Configuration selection uses the compilation host's platform defaults. Argument expansion uses the runtime host's defaults. Use explicit properties when the deployment hosts differ.
- At launch, `loader.args` checks system properties first, then the guest environment under `loader.args`, `loader_args` and `LOADER_ARGS`. The CLI inherits the host environment by default. Repeated `--allow-env` options restrict it to the listed entries, and `--allow-env ""` clears the list.
- Compiled Wasm artifacts embed local resources and compile-time launch choices (entry class, archive paths, and configuration selected via `-D` and `--allow-env`); private files and secrets must be kept out of these inputs.
- Embedded Boot resources use a virtual `/deployment` path in `jar:nested:` URLs and external dependencies use virtual `@external/` origins in the Wasm rather than the original archive path.
- For Spring Core 7.1.0, the first Wasmtime compilation can take several minutes and use several GiB of memory.

## Run an application from a binary archive

unjw always returns `null` from `System.getSecurityManager()`, including
for Java 8, 11 and 17.
Setting `java.security.policy` does not import permissions into the CLI.

- Select the system class loader with `-Djava.system.class.loader=CLASS` on the archive input. Conversion checks for a valid loader class and a constructor accepting a `ClassLoader`.
- The system loader and Boot wrapper can [define an alternate main class](../tests/compare-alternate-main.sh) under the configured binary name. The runtime shares the current thread and context loader across Wasm images and dispatches the method on the returned class. For class-path JARs and PropertiesLauncher wrappers, the loader can supply a class absent from the archive or replace a class without a main method. Module launches still require a linked entry point.
- For [Java 25 entry classes defined at runtime](../tests/compare-loader-main-hierarchy.sh), the ordinary launcher searches superclasses and interfaces. A private or non-void `main(String[])` permits a fallback to `main()`. An inherited static entry point initializes the launch class before invocation.
- For Java 25 [instance entry points](../tests/compare-inherited-main.sh), the launcher checks for an abstract class, a non-static member class and a missing or private zero-argument constructor in that order. Diagnostics name the class or interface declaring `main`, including when a custom system loader defines the launch class.
- The ordinary launcher reports initialization and constructor failures directly. It removes one reflection wrapper from constructor and main exceptions, preserving any wrapper thrown by application code. Exceptions escaping main reach the thread or default uncaught exception handler even when a runtime-defined class registered the handler in another Wasm module.
- `java.class.path`: set to the artifact path passed to `unjw run`, which is the Wasm path when running a compiled command.
- Manifest `Main-Class` requirement: JAR inputs (except explicit display entries, nested libraries, and WARs) require a manifest with a non-blank `Main-Class` before compiling or running, even when `--entry` is used or on Spring Boot JARs with only `Start-Class`.
- Launch diagnostics: launch failures for ordinary JARs report only the English messages of the selected OpenJDK profile.
- Compile-time rejection: malformed classfiles, an unsupported entry class version, unsupported runtime APIs, and platform APIs with no runtime declaration can fail compilation.
- `LinkedTransferQueue` snapshots waiter identities for traversal. Iterator removal unlinks that specific entry from the original queue and wakes a blocked producer. Concurrent additions after iterator creation are invisible to that iterator.
- `SubmissionPublisher` dispatches subscriber tasks through the configured executor. Its shared monitor can serialize callbacks across subscribers. Interrupt handling during a blocked `submit` and cancellation timing for `consume` futures have not been compared with OpenJDK.
- [`ClassFile.verify`](../tests/compare-classfile-verify.sh) accepts bytes, paths and parsed models. It checks constant pool references, duplicate interfaces and members, member names, constant value types and conflicting attributes. A parsed model can report several errors in one pass. Each attribute table tracks repeated names using the same rules as `AttributeMapper.allowMultiple()`. The model retains the order of duplicate entries. The verifier measures standard attribute payloads within their declared bounds. It checks the type of each `ConstantValue` and the local variable capacity of each `Code` attribute, including duplicates. The first occurrence supplies the decoded model for non-repeatable attributes. Later bodies can still contain undetected semantic errors, such as invalid nested references. Truncated payloads may fail during parsing. For classfile versions 51 and later it also checks method bytecode and stack maps. The API skips bridge method bodies during verification. The class loader still verifies them. The runtime caches diagnostics on the model and creates fresh Java errors on each call. Reference checks use known runtime superclasses. Custom hierarchy resolvers, unresolved external classes, legacy frame inference and some structural checks remain unsupported. Diagnostic wording differs from OpenJDK.
- `java.lang.classfile` supports reading a class from a path, hierarchy resolvers and constant pool entries. `ClassFile.withOptions` inherits settings by option kind. The last option of each kind wins. `DROP_DEBUG` suppresses local variable and generic local variable elements. `DROP_LINE_NUMBERS` suppresses line elements independently. Both preserve raw code attributes. Other generation policies remain incomplete. See [the comparison cases](../tests/compare-lang-runtime.sh).
- Malformed classfile resources: when defects prevent a valid virtual declaration, the exposed resource contains at most the first eight header bytes, so defining that shortened resource can report truncation even when loading the original class reports a more specific error.
- Directory symbolic links: when scanning manifest `Class-Path` directories (and Spring Boot `loader.path`), the compiler skips symbolic links with broken targets, targets outside the class path root, or links back to an ancestor.
- AOT native code cache (Linux): running an archive directly still converts it to Wasm, and runtime-generated Wasm modules are still regenerated to compute the lookup key before reusing cached `.cwasm` files; the cache directory must be kept private and outside guest mounts. All processes writing as the same OS user must be trusted. Never modify a published file in place, even after unlinking it. Existing entries are never overwritten. Ownership and permission checks cannot authenticate the producer.

<a id="native-access"></a>
### Optional native access

Standard builds exclude the native loader and call bridge. Applications can still use
guest memory segments and catch `UnsatisfiedLinkError` for unresolved JNI methods.
Build with `tools/low-load cargo build --locked --bin unjw --features native-access`
on Linux or WSL to enable the [Rust bridge](../crates/unjw-native-access/). The feature
uses libffi and the platform loader. It requires no JDK at run time. Use matching
builds for archive conversion, execution and native packaging.

**Use this build only with trusted applications, Wasm, libraries and search paths.**
Library initialization and native functions execute with the permissions of the host
process. The Java and Wasm resource controls do not constrain native code. An incorrect
ABI, an unsupported JNI callback or a faulty library can crash or corrupt the process.

* Java 25 direct calls use the caller's module for restricted methods and the declaring
  module for JNI binding. Select modules with `--enable-native-access` or the executable
  JAR manifest. `--illegal-native-access=warn` is the default, `allow` suppresses warnings
  and `deny` throws `IllegalCallerException`. Pass these switches when converting the JAR
  or running it directly. There is no additional unjw library allowlist. A missing
  JNI symbol still raises `UnsatisfiedLinkError` under `deny`. Caller checks are
  verified for direct and reflective library loads from archived and dynamically
  defined classes in unnamed modules. Indirect method handles and changes to
  a child layer's permissions do not have full caller tracking. Warning text omits the code source URL.
* `System.load` accepts an absolute path. `System.loadLibrary` maps a name using
  `-Djava.library.path=...` or the platform loader. The corresponding `Runtime`
  methods use the same implementation. The defining class loader's `findLibrary`
  can supply an absolute path. A null result selects the normal search path.
  JNI registration and `loaderLookup()` are scoped to the defining loader.
  Successful JNI registrations receive `JNI_OnUnload` when the runtime observes
  collection of that loader or releases the remaining registrations at shutdown.
  An independent FFM lookup keeps the library loaded until its own arena is cleaned up.
* FFM supports `libraryLookup`, `loaderLookup`, the platform default lookup and
  bound and unbound downcalls. Arguments and results use naturally aligned primitive
  layouts in native order or a void result. Symbol segments carry opaque identifiers.
  Their arenas are checked at call time. Scalar downcalls accept `critical`
  and `firstVariadicArg` (verified on Linux with Java 25). Variadic calls require
  at least one named parameter and promoted variadic arguments (int, long or
  double). On Unix, `captureCallState("errno")` takes a writable, int-aligned
  segment of at least four bytes after the optional symbol argument. Heap
  storage requires `critical(true)`. An empty capture request fails at handle
  creation and a read-only destination fails before the native call, both
  with `IllegalArgumentException` (see [OpenJDK 25 differences](ISSUES_OpenJDK.md#ffm-capture-state)).
  Pointer arguments and results, aggregates and upcall stubs are unsupported.
* JNI supports static and instance methods with primitive arguments and primitive
  or void results, including overloaded native names. The interface provides
  `JNI_OnLoad`, `GetEnv`, `GetJavaVM`, `GetVersion`, local receiver and class identity
  operations and checks for an empty exception state. Local references have
  independent lifetimes. `GetEnv` returns `JNI_EDETACHED` and a null environment
  on native threads outside JNI entry frames. Explicit attachment is unsupported.
  `EnsureLocalCapacity`, `PushLocalFrame` and
  `PopLocalFrame` support explicit capacity requests up to 65,536. An allocation
  failure returns an error without setting a pending Java exception.
  The table includes slots
  through JNI 24. Unimplemented functions, including `IsVirtualThread` and
  `GetStringUTFLengthAsLong`, are null. Run
  `python3 tools/audit-jni.py "$JAVA_HOME/include/jni.h"` to list missing functions. Object parameters, Java callbacks, `RegisterNatives` and JNA are unsupported.
  Use [the comparison fixture](../tests/fixtures/native-calls.c) as a working subset.

On a test host with a C compiler and OpenJDK 25, run
`tools/low-load --test cli bash tests/compare-native-calls.sh` after building the
feature. After a standard build, add `--disabled` to check that the same native
library remains unavailable even with `--enable-native-access=ALL-UNNAMED`.

### Wasm scripts

Only immutable numeric globals from the import module `bindings` are
accepted. Each name is read from the evaluation context, with engine
bindings taking priority over global bindings. Use `Integer`, `Long`,
`Float` and `Double` for `i32`, `i64`, `f32` and `f64` respectively.
A function returns `null`, one boxed value or an `Object[]` in result order.
Missing functions throw `NoSuchMethodException`. Compilation, linking
and execution failures throw `ScriptException` with a cause.

Scripts have no WASI or host function imports. Each instance has up to
16 MiB of linear memory, one table of up to 16,384 entries and 10 million
Wasmtime fuel units shared by startup and all calls. Source and binary
modules are limited to 1 MiB each. These limits do not cover compiler
memory or the combined size of all instances.

### Strings and streams

- `System.in`: servlet deployments without a standard input see EOF; the raw input descriptor reports zero available bytes and reads on demand, so availability estimates count only already-buffered bytes.
- Standard file descriptors: closing a descriptor affects only the guest, and standard streams are non-seekable even when the host redirects them to a regular file.
- `ObjectInputStream`: application-defined serialization hooks are in progress.
- `ObjectInputFilter`: changes through `System.setProperty` do not affect the startup `jdk.serialFilterFactory` value, and filter checks do not provide full JDK filtering for untrusted streams.

### ZIP and JAR processing

- Duplicate signed class entries: compilation rejects a modified earlier copy when binding duplicate classes, even if the selected copy still matches the signed digest.
- `.class` resource lookups: return virtual class files without method bodies.

### Character encodings

- unjw intentionally excludes the X11-only `x-COMPOUND_TEXT` charset and its aliases. For Java 8, `Charset.availableCharsets()` lists 170 entries compared with 171 on the tested Linux OpenJDK 8. The tested Java 11, 17, 21 and 25 releases each list 173 in both implementations.
- `x-JISAutoDetect`: the Windows choice of `windows-31j` is unverified on Windows.
- Binary path: framework startup, dynamic class definition, and the rest of the Java standard library are in progress.
- Java 21 preview string templates support custom `Processor` implementations and `Processor.of`. The sealed `Processor.Linkage` interface permits only `FormatProcessor`. Direct calls to `FormatProcessor.linkage` use the formatter conversions supported by the runtime.
- Lambda diagnostics: hidden class identifiers in diagnostics are local to the compiled image and can repeat across attempts.
- Serializable lambdas (`altMetafactory`): the capturing class must be available to the linker, and captured objects must have supported serialization layouts.
- `ConstantBootstraps.primitiveClass`: does not reproduce an OpenJDK 25.0.2 initialization cycle failure in `PrimitiveClassDescImpl` on a cold call.
- [`MethodType.fromMethodDescriptorString()`](../tests/fixtures/MethodTypeDescriptorProbe.java) distinguishes malformed descriptors, unknown primitive tags and invalid argument or return types. Java 25 reports a signature error for arrays of `void` and arrays exceeding 255 dimensions. Java 21 throws `IllegalArgumentException` without a detail message in those cases. The descriptor comparison covers OpenJDK 21 and 25. The [factory comparison](../tests/fixtures/MethodTypeFactoryProbe.java) also checks slot counts and validation order on OpenJDK 25.
- Interned `MethodType` signatures: entries shared across Wasm images (keyed by class mirror identity) stay live for the lifetime of the store.
- `CONSTANT_MethodHandle` bootstrap arguments: full runtime lookup and method handle adaptation remain in progress.
- `ArrayList` sorting: uses a stable WasmGC merge sort; OpenJDK's precise comparison sequence and the array state after a comparator throws remain in progress.
- `PriorityQueue`: serialization remains in progress.
- `TreeSet`: AVL balancing can lead to different split points and comparison callback order from OpenJDK's red-black tree; serialization remains in progress.
- `Vector`: sublists and some bulk operations remain in progress.
- `EnumMap`: collection serialization remains in progress.
- During cooperative execution, `ConcurrentHashMap` remapping callbacks allow reads and updates by other threads with different hash values. Writers with a matching hash wait and retry, and `clear` waits for all callbacks. A recursive write from the callback itself can throw `IllegalStateException` even for another key. These checks do not establish multi-CPU synchronization.
- `ConcurrentHashMap`: threshold-based `forEach`, `search`, and `reduce` traverse the table in a single task for every threshold; parallel bulk operations remain in progress. Serialization emits the standard compatibility segments only when writing the stream.
- Parallel streams (`Collection.stream()`, `parallelStream()`, and `DoubleStream`): parallel and multithreaded terminal execution remain in progress.
- Splitting finite ordered streams with unknown output sizes (such as filtered arrays, and ordered `takeWhile`/`dropWhile` on Java 11+ targets): unjw buffers retained values before splitting, using memory proportional to the number of retained elements; resulting splits have exact sizes and may differ from OpenJDK in split position and the `SUBSIZED` characteristic.
- Stream gatherers (Java 25 profile): parallel streams use a single gatherer state and the stream engine does not yet partition gatherer work across threads; buffered emissions from an integrator or finisher call can delay short-circuit cancellation until the current callback returns.
- `Gatherers.mapConcurrent`: workers share the cooperative scheduler, so blocking operations can overlap, but CPU-bound mappers do not run on separate host cores.
- `Collectors.partitioningBy`: internal view and iterator class names and some exception messages can differ from OpenJDK.
- `ReferenceQueue`: blocking removal and phantom references remain in progress.

### Threads and synchronization

- `ProcessHandle`: recorded start instants are approximate, handle exit waiters poll at 10 ms intervals, and host accounts, CPU usage, and grandchildren remain pending.
- Embedded Java commands can launch host executables by default. Use `--allow-process ""` for denial or repeat `--allow-process NAME=ABSOLUTE_PATH` to select commands. See [process permissions](../README.md#configure-the-runtime).
- `ProcessBuilder` file redirects on Linux resolve paths through guest mounts.
- `Process` character streams (`inputReader`, `errorReader`, `outputWriter`): no-argument methods use the guest's native UTF-8 encoding even if `native.encoding` is later modified.
- Timed `Process.waitFor`: polls `Process.exitValue()` and sleeps between attempts.
- `SecurityManager.getClassContext`: resolves captured guest frames through the system class loader; custom class loader identity is not preserved.
- `NullPointerException`: JVM-generated diagnostic messages for implicit null dereferences may differ from OpenJDK.
- `Math` and `StrictMath`: selected operations use Rust `libm` and `Math.log10` uses the host implementation; transcendental results may differ from OpenJDK in the last bit.
- Java 25 [ScopedValue keys](../tests/compare-scoped-keys.sh) use OpenJDK's hash sequence and `java.lang.ScopedValue.cacheSize` settings. Each Java thread lazily caches bindings in two candidate slots per key. unjw prefers an empty primary slot and otherwise replaces the secondary slot. Entering and leaving a scope invalidates affected slots, including on exceptional exit. [Invalid integer text](../tests/fixtures/ScopedValueInitProbe.java) causes an initial `ExceptionInInitializerError` and subsequent `NoClassDefFoundError` with the saved cause. Recompile archives that share thread or scoped value objects with runtime-defined classes to use the updated layouts.
- [Thread-local callbacks](../tests/fixtures/CrossImageThreadLocalProbe.java) retain their defining Wasm module when a different module reads the value, initializes a supplied key, or copies an inheritable value at thread construction. Recompile archives to include the original module grants for these callbacks.
- The archive and dynamically defined classes [share the thread queue](../tests/compare-cross-image-thread.sh) within a Wasmtime store. A thread can run a task and uncaught exception handler created in another Wasm module. When a reflective callback joins a child, the scheduler runs ready threads inside that callback until the wait ends. Nested Rust callbacks must return in stack order, so waits that depend on resuming an outer callback first can still stall. Recompile existing archives to use the shared scheduler.
- Platform threads run cooperatively. x86_64 Linux and macOS use Wasm stack switching by default. Windows and ARM64 use nested callbacks, which can block an older waiter behind a newer one. A prototype can resume independent workers at direct, untimed `CountDownLatch.await()` calls in simple, unsynchronized `run()` methods of final direct `Thread` subclasses. It does not yet save arbitrary locals or nested Java frames. Thread scheduling during Servlet invocations and concurrent host I/O remains in progress.
- `ManagementFactory.getOperatingSystemMXBean()`: extended metrics (memory/swap sizes, process CPU time, sampled CPU loads) are only exposed on Linux; additional management beans and JMX server operations remain in progress.
- Memory and GC MXBeans: automatic threshold and GC completion notification events remain unimplemented.
- Platform MXBeans: the Java 8 profile exposes `ThreadMXBean` depth overloads through JMX without adding them to the public Java 8 interface, descriptors use thread and OS interface names reflecting unjw extensions, and memory pool thresholds remain writable in metadata on pools without threshold support (access raises `RuntimeMBeanException` with an `UnsupportedOperationException` cause).

<a id="allocation-decisions"></a>

- `compile --lifetime-report FILE`: omits legacy subroutine expansion, library-internal allocations, and runtime-generated classes; covers only `new`, `newarray`, and `anewarray` instructions seen after earlier bytecode rewrites; rejects conflicting output paths; reports allocation-site counts rather than execution frequencies; and sets `max_live_objects` to `null` when the bound is unknown (excluding objects referenced by fields).
- `ForkJoinPool`: uses a shared guest executor queue where `pollTask()` can claim the oldest submission from another worker or external thread when no local task remains and does not reproduce the JDK's randomized worker selection under contention; quiescence (`isQuiescent`, `awaitQuiescence`, `ForkJoinTask.helpQuiesce`) runs on the cooperative scheduler with timing under heavy contention and delayed execution unverified.
- `ForkJoinTask.getSurplusQueuedTaskCount`: estimates surplus using the active worker count and can vary under contention.
- `CompletableFuture` deadlines (`orTimeout`, `completeOnTimeout`) and `delayedExecutor`: Java callbacks run when the owning store processes event-loop events, so a long operation without a polling point can delay delivery.
- `StructuredTaskScope` (Java 21 preview): workers run on the cooperative scheduler.
- `Phaser`: uses a shared monitor with cooperative scheduling.
- `Exchanger`: uses a single exchange slot under cooperative scheduling and has no multi-slot arena.
- Write-lock and synchronizer conditions: run on the cooperative scheduler.
- `AtomicMarkableReference` and `AtomicStampedReference`: updates run without a scheduling point on the cooperative execution lane.
- `AtomicBoolean`: reads and updates its WasmGC field without a scheduling point within the owning WasmGC store.
- `AtomicInteger`, `AtomicLong`, `AtomicIntegerArray`, `AtomicLongArray`, `LongAdder`, and `DoubleAdder`: operate within the owning WasmGC store.
- `AtomicIntegerFieldUpdater`, `AtomicLongFieldUpdater`, and `AtomicReferenceFieldUpdater`: rely on cooperative scheduling and do not establish atomicity between parallel host threads.
- `IntStream`: the `IntStream` pipeline remains in progress.
- `StreamSupport.intStream` and `StreamSupport.doubleStream`: retain the parallel flag, but traversal currently runs sequentially.
- Large primitive `Arrays.sort` and `Arrays.parallelSort` calls can use the shared compute pool for `short`, `char`, `int`, `long`, `float` and `double`. Reference and byte arrays remain sequential. `unjw run --max-cpus 1` disables compute helpers.
- Recompiled standalone `int[]` loops can use the same pool for independent addition, subtraction and multiplication. Single-input loops can also use the pool when the output at each index depends only on the input at that index through addition, subtraction, multiplication and left shifts. After inlining, the other operands must be constants or integer parameters that remain unchanged throughout the loop. Recognized `int` sums of these elements can use read-only partitions and wrapping partial sums, including counted and enhanced `for` loops. This reassociation does not apply to floating-point sums. Recognized square `double[]` matrix accumulations split disjoint output rows, preserving the order of operations within each element. The caller alone accesses the Wasmtime store. Loops requiring the Java thread scheduler retain their previous execution path.
- `Arrays.parallelSetAll` and `Arrays.parallelPrefix`: use a single sequential partition until guest callbacks can execute simultaneously on multiple CPUs; callback scheduling, floating-point rounding, and partial writes on failure can differ from a multi-worker JDK run.
- `Scanner`: file access uses WASI preopens; `toString()` falls back to the locale's default diagnostic symbols for numbering systems other than locale defaults or explicit `latn`, `arab`, `arabext`, `deva`, and `thai` and can report a different position after buffer compaction on large inputs; and `tokens()`/`findAll()` stream parallel split sizes and internal implementation class names may differ from OpenJDK.
- Regex streams (`Pattern.splitAsStream`, `Matcher.results()`): parallel modification timing remains unverified.
- `Externalizable`, `ObjectInput`, `ObjectOutput`, `DataInput`, and `DataOutput`: Java object-stream formats remain in progress.
- [Named JAR connection headers](../tests/compare-jar-headers.sh) report the outer archive's content length and MIME type independently of the selected entry. Embedded lengths describe the virtual archive containing class stubs, so they can differ from the original JAR size. The synthetic deployment root uses `deployment.jar` for MIME lookup. The CLI snapshots the modification time of the input archive and file-based manifest dependencies at compilation. Identical JARs with distinct URLs keep their own timestamps. Mounted file URLs read metadata through the guest filesystem. `Last-Modified` uses GMT with whole-second precision and is absent for unknown or zero timestamps. Recompile existing Wasm files to include this metadata.
- [WAR command launches](../tests/compare-war-command.sh) use `wasm --command` or `run --command` on the archive. The default WAR target is still a Servlet deployment. [Spring Boot launcher comparisons](../tests/compare-boot.sh) exercise manifest dependencies, parent and child class loaders, package access and method handles with both direct archive execution and standalone Wasm. The built-in Boot loader retains the original nest membership for private helper access. The [connection comparison](../tests/compare-boot-child-loader.sh) with `--cache` checks Boot 4.2.0 on Java 25. Each loader reuses connections for equal nested JAR URLs. Clearing or closing the loader releases idle JARs and keeps borrowed files open until the last borrower closes them. `clearCache()` also invalidates shared JarURLConnection entries for both `jar:file:` and `jar:nested:` within the runtime store. Previously returned files remain open. Closing an old file leaves its replacement cached. Loader `close()` alone preserves the shared cache.
- [Spring Boot nested resource headers](../tests/compare-boot-headers.sh) use lowercase keys and report the deployment timestamp in milliseconds through `getLastModified()`. Stored nested libraries retain their original length. The classes-directory ZIP length includes compressed member sizes, relative names, local and central extra fields, comments and data descriptors. Tests cover stored entries, streamed DEFLATE entries and small files with forced ZIP64 local headers. Large ZIP64 archives and external loader paths remain unverified. The WAR probe runs the manifest start class with `--command`.
- Embedded resources and class path directories: embedded archive resources use `jar:unjw:` URLs, and embedded class path directories retain synthetic deployment addresses.
- Embedded `.class` resources: use a declaration-only representation (whereas `new JarFile(path)` exposes on-disk contents); embedded JAR virtual class entries report the size and CRC of those declaration bytes and use the ZIP stored method.
- JAR connection percent-escape decoding: existing Wasm artifacts must be recompiled to use the profile-specific exception mapping for truncated escapes.
- Dynamic class loader callbacks: older Wasm artifacts must be recompiled to export the loader callbacks required for dynamically defined classes to call `URL.openStream()`, `URL.openConnection()`, or `URLConnection.getInputStream()`.
- Manifest `Class-Path` expansion: the compiler recognizes only built-in URL protocols, embeds only local files, and does not invoke application URL handler providers during compilation; entries with an unknown protocol or a `jar:` URL missing `!/` are excluded along with their outgoing links, and for a malformed launch JAR compilation reports an invalid manifest `Class-Path`.
- Mounted `file:` directory URLs (`URLClassLoader`): require a WASI mount for guest directory lookups and require recompiling the application to include the lookup path.
- `Instrumentation`: Attaching agents to a running application, live class redefinition and retransformation are outside the supported scope. Apply [offline instrumentation](../tests/compare-agent-offline.sh) before Wasm conversion and include any required runtime library. JaCoCo 0.8.16 can write its execution data at shutdown when the destination directory is writable by the guest. The packaged launcher agent runs in the guest before `main`.
- `FileNameMap` (`content.types.user.table`): reads from the WASI guest filesystem; missing or unmounted files leave the built-in mappings in place.
- `java.applet.AudioClip` content handler: does not decode the entire stream or play audio; `play()`, `loop()`, and `stop()` are no-ops on the headless runtime.
- JAR packing during compilation: rewritten root ZIPs and each nested ZIP's inflated input and rewritten output spill to temporary files in the system temporary directory above 4 MiB (requiring adequate temporary space), and individual classes, indexed dependency inputs, and contiguous resource requests can still require whole-member buffers.
- Packaged resources and classes: packaging does not provide code confidentiality (embedded tables for late linkage and fresh class definitions can reproduce implementation bytes in memory).
- Embedded class-containing libraries: represented as virtual archives, so their physical ZIP layout and whole-file digest can change.
- Archived `.java` entries: excluded from the resource index.
- `ClassLoader.findLibrary` cannot enable native loading in a standard build. See [optional native access](#native-access).

### Class loading and modules

- `ClassLoader.defineClass`: existing compiled archives must be recompiled to pick up the revised null/range exception order.
- [Hierarchy access checks](../tests/compare-module-hierarchy.sh) for named application modules in the boot layer honor runtime reads and exports when linking public superclasses and superinterfaces. A failed `Class.forName` can be retried after a grant. A previously failed class literal retains its linkage error. [Class-path applications](../tests/compare-unnamed-hierarchy.sh) use the defining loader’s unnamed module. Runtime definitions check readability before exports. Tests cover a named `Lookup.defineClass` retry after `addReads` and a qualified `addExports` grant to one of two independent class loaders. Comparisons normalize the numeric module identity in linkage messages.
- In a standard build, `--enable-native-access` and the `Enable-Native-Access` manifest attribute only affect Java module metadata. The [optional native-access build](#native-access) enables scalar JNI and FFM calls.
- [Reusing a loader across child layers](../tests/compare-layer-reuse.sh) checks for duplicate module names and packages, including packages already used by classes in the loader’s unnamed module. Classes defined later through that loader inherit the registered module for their package. Recompile existing applications to use the new loader layout.
- [Custom ModuleReader class loading](../tests/compare-layer-reader.sh) works for local packages in one-loader and many-loader child layers. The loader caches the reader or an open failure, retries individual read failures and releases buffers after class definition. The Java 21 and 25 comparisons include reflective invocation before and after qualified opens.
- [Child layer resources](../tests/compare-layer-resources.sh) use the same reader as class loading. Module-scoped lookups through `Class` and `Module` respect qualified opens. Java 21 and 25 comparisons cover relative names, absolute names, class resources, missing entries and IO failures. Layer loaders search local modules before the parent. A package resource requires an unconditional open for loader-wide lookup unless it is a class or directory. For names outside owned packages, enumeration searches every local module. The order among local modules is unspecified.
- [Module loader delegation](../tests/compare-layer-peers.sh) follows readable modules in the same layer and parent layers. The Java 21 and 25 comparisons cover qualified exports, automatic modules, cross-loader inheritance and static calls. Opening a package alone does not add a delegation route. Module-specific `Class.forName` searches only the requested module.
- [Boot layer conflicts](../tests/compare-layer-boot.sh) are checked by loader identity. Reusing the system loader rejects duplicate names and packages from resolved application modules, including concealed packages in dependency JARs. Java 21 and 25 comparisons cover a retry after rejection and reuse of names on a different loader.
- [Child layer native access](../tests/compare-native-access.sh) tracks `Controller.enableNativeAccess` on each target module. The Java 25 comparison uses a caller with native access enabled and checks the flag from both archived and dynamically defined classes. The standard build does not issue native access warnings. Recompile archives to use the updated module layout.
- [Runtime module paths](../tests/compare-layer-path.sh) support `ModuleFinder.of(Path...)` on the guest filesystem. Paths can name modular JARs, automatic JARs, exploded modules or directories of modules. Automatic modules can derive a version from the filename and a main class from the manifest. Each lookup scans path elements on demand and respects `--allow-dir`. The reader indexes names at discovery and opens files through their URLs, so applications must keep these external files accessible at runtime. Custom filesystem providers and updates to a directory after discovery are outside this implementation.
- Discovering runtime-defined service providers remains in progress.
- Built-in `java.*` packages (Java 8 profile): `Package` implementation vendor and version identify the unjw profile.
- Resolved module references: report a `unjw:` URI as the location for embedded archives (and `jrt:` for system modules).
- `ModuleReader`: serves declaration-only virtual `.class` files (system modules expose virtual `.class` entries for registered Rust runtime types and generated `module-info.class`); non-class system resources and general URL handlers remain in progress.
- Reflective argument validation: when multiple arguments are invalid, unjw checks them in declaration order, whereas OpenJDK can report a different conversion failure first.
- Special lookup on runtime-defined classes remains in progress.
- Annotations on system modules, annotations on packages defined by runtime-loaded classes, and declaration and parameter annotations on runtime-defined classes remain in progress.
- Generic signature coverage for built-in runtime APIs and runtime-defined classes remains in progress.
- Annotation formatting: the order of default-valued members with colliding hashes can differ from OpenJDK.

## Compile a static method from a binary archive

- `--entry` / CLI entry: selects a `public static` method by name and JVM descriptor and exposes only primitive parameters and results.
- Binary entry execution: runs on a single guest thread.
- `Unsafe.throwIllegalAccessError`: stack trace line numbers follow OpenJDK 21.0.2 and 25.0.2 and may vary across OpenJDK updates.
- `Character` names: use compressed OpenJDK 25 name data filtered by the selected release's assigned code points, so historical name changes can differ.
- [String.split and Pattern.split](../tests/fixtures/RegexSplitUtf16Probe.java) distinguish unpaired UTF-16 surrogates from U+FFFD and report invalid patterns with `PatternSyntaxException`.
- `Pattern` and `Matcher`: canonical equivalence, parts of Java's Unicode property vocabulary, regex streams, and function-based replacements remain in progress.
- `String` case conversion and word boundaries: dictionary segmentation and locale-provider overrides remain in progress.
- `Locale`: custom locale providers are unsupported; unlisted `tz` extension types fall back to the localized key and raw type, and `Locale.getAvailableLocales()` enumeration order can differ between runs.
- Time-zone offsets: resolved at specific instants using Jiff and can differ from a reference JDK when time-zone rules change between database releases.
- `TimeZone.getDisplayName`: bundled names cover 25 locale tags per release and fall back to English after script, region, and language lookup misses.
- `SimpleTimeZone`: the hash algorithm follows the reference JDK builds used (including the maintenance update in the Java 17 build) and may differ on other patch levels.
- `SplittableRandom`: `rngs` delegates to `splits`, so spliterator characteristics may differ.
- `RandomGenerator` / `RandomGeneratorFactory`: other generator defaults and factories are still incomplete.
- `Class.getEnclosingMethod()` / `Class.getEnclosingConstructor()`: runtime-defined enclosing classes currently expose their primitive-signature static methods through this lookup.
- Dynamic `Proxy` factory calls: for non-literal interface lists, the linker retains single-interface application candidates, and standalone images without the runtime factory retain platform candidates at compile time rather than creating them on demand.
- `Field.hashCode()`: all target profiles follow OpenJDK 25 (XOR of the runtime declaring class name hash and field name hash, including for proxies created in another Wasm instance).
- Dynamic `Proxy` cached `Method` fields: all profiles reject reflective writes with `IllegalAccessException`, including after `setAccessible(true)`. OpenJDK 8 and 11 allow replacing the method passed to the invocation handler. unjw follows OpenJDK 17 and later.
- `CachedRowSet.setKeyColumns` checks each column against the available metadata. An invalid index raises `SQLException` and preserves the preceding keys. [OpenJDK 8–25 can leave a partial array](ISSUES_OpenJDK.md#rowset-partial-key).
- `XMLEncoder`: custom persistence delegates, explicit statement output, alternate encodings, and error recovery are incomplete; XML formatting and identifiers can differ from OpenJDK.
- `EventHandler`: ambiguous overloads and exception details can differ from OpenJDK.
- `PropertyEditorManager`: AWT-specific editors remain pending.
- `FeatureDescriptor` / `PropertyDescriptor`: Java 8 uses the later accessor-selection and update behavior for covariant setters and rejected or cleared accessors.
- `Introspector` explicit event descriptors: generic type substitution remains pending.
- `SimpleBeanInfo.loadImage`: decodes synchronously through `ImageIO`; asynchronous toolkit notifications for broken images are unsupported.
- Annotation reflection: retrieval of annotation instances for classes defined at run time is in progress.
- `Class.forName` / dynamic loading: loading new classfile definitions into a running Wasm deployment remains in progress.
- Implicit `NullPointerException` messages: field and array paths show up to five levels, and choices between independent loads at forward branches omit the ambiguous expression name.
- Virtual thread initialization failures: the saved cause message identifies the carrier, which the cooperative scheduler models as a single carrier named `ForkJoinPool-1-worker-1`.
- `StackWalker`: snapshots the stack eagerly, resolves declaring classes through the system loader, can omit method descriptors and bytecode positions on generated platform frames, and can differ from OpenJDK in hidden and reflection frame visibility.
- Stack trace platform frames: source locations come from reference builds and can vary across JDK updates; the Java 17 reference image lacks debug information for `Class`, so its Java frames show `Unknown Source`.
- Stack traces and exception diagnostics: frames in Rust runtime methods, dynamic class definition, and additional generated exception messages require further support.

## Link existing Wasm artifacts

- Passing multiple Wasm modules (`--module`): providers must be listed before their consumers.

## WASI HTTP

### Servlets from binary WARs

- `HttpServletRequest.upgrade()`: raw connection ownership requires the core Wasm deployment rather than a WASI HTTP 0.2 Component.
- Single context per deployment: unjw serves only one context per deployment.
- `--context-path` restrictions: requires a decoded UTF-8 path without a trailing slash (use `/` for the root context), rejects empty segments, `.`, `..`, control characters, backslashes, and `%`, `?`, `#`, `;`, and requires recompiling older artifacts to expose the configured path to `ServletContext` during initialization.
- Legacy `javax` WAR context-path differences from Tomcat 9: for context paths with non-ASCII characters and spaces, unjw follows Tomcat 11 rather than Tomcat 9—the include context attribute retains the encoded path, and URL rewriting adds the session ID to local links.
- Virtual server name: fixed to `unjw/localhost`.
- Servlet HTTP/2 server push is out of scope. Requests and HTTP request wrappers return `null` from `newPushBuilder()`. The Java HTTP client can still receive server pushes.

### JSP compilation

- **Build-time compilation**: Only a subset of JSP is translated at build time; updating a page requires rebuilding the WAR, `ServletContext.addJspFile(name, path)` does not trigger JSP translation, and `jsp_precompile` is treated as an ordinary query parameter that never suppresses rendering or requests recompilation.
- **JSP declarations, scriptlets, and tag files**: Java declarations, recursive tag file expansion, and scripting inside tag files or tag bodies are unsupported; scriptlets are listed as unsupported overall (when present, intervening EL expressions and JSP actions separate Java scriptlet blocks), and EL, JSP buffering, and the Pages API have partial coverage.
- **Static includes**: Limited to 64 nested files and 16 MiB of expanded input per page.
- **TLD resolution and tag translation** — The translator resolves libraries and functions locally without fetching TLD URIs. It applies the standard `ScriptFreeTLV` and `PermittedTaglibsTLV` checks at build time. It does not execute arbitrary Java validators. In JSP documents it recognizes JSP elements by namespace URI, including aliases that Jasper 11.0.27 missed in [three test cases](../tests/compare-jsp-tlv.py). `JspIdConsumer.setJspId` uses a `unjw`-specific identifier format.
- **`PageContext` and `pageContext` EL object**: Java `PageContext` support remains incomplete; only selected Servlet properties are resolved through `pageContext`, and the EL `pageContext` resolver attribute has a page-local identity with no Jasper methods.
- **`PageContext.getELContext()`**: Standalone applications supplying their own `PageContext` do not yet receive the live maps used by `ImplicitObjectELResolver`, strict lookup uses an English exception message, and on generated pages `getFunctionMapper()` resolves unknown names to `null` initially before becoming `null` after a regular inline EL expression is evaluated.

<a id="jsp-runtime-factory"></a>

- **JSP runtime factory and runtime EL**. Standalone archives start without a default `JspFactory`. The built-in `ELProcessor` parses expressions at runtime. `ExpressionFactory` supports value and method expressions. `ExpressionFactory.newInstance()` checks service registrations, the guest's `java.home/lib/el.properties`, and the `jakarta.el.ExpressionFactory` system property before falling back to the built-in implementation. The JSP application context still returns the built-in factory. See [the EL comparison cases](../tests/compare-el.sh).
- **`sessionScope` on sessionless pages**: Writing a non-null attribute through `sessionScope` on a sessionless page obtains an HTTP session without making the session visible to the page.
- **Buffering and dispatch inside tag bodies**: Inside buffered tag bodies (`c:set`, `c:out`), `jsp:include` and `jsp:forward` are rejected. In a captured JSTL body, `jsp:include` output goes to the captured value even with `flush="true"`, `jsp:forward` exits the entire page, and `jsp:forward` inside a discarded tag body remains unsupported.
- **Dispatch actions**: `jsp:param` elements in dispatch actions require a static `name`, and without an explicit request charset (defaulting to ISO-8859-1) the dispatcher may reject non-UTF-8 escapes when the destination reads the parameters.
- **`jsp:element` and `jsp:param`**: Dynamic `jsp:element` names are re-evaluated for the closing tag (so changes made by the body are visible), dynamic elements do not automatically escape attribute values, an explicit empty body produces separate start and end tags, and named attributes on `jsp:param` remain unsupported.
- **`jsp:useBean` and action attributes**: Dynamic `beanName` resolution on `jsp:useBean` is unsupported, and static variable (`var`) and scope names are still required on JSTL and JSP actions.
- **JSPX markup and `jsp:output`**: Only static portions of attribute values in literal result elements are XML-escaped, XML nesting inside the wrapper is limited to 128 levels, and `jsp:output` DOCTYPE attributes emit output strings without loading the referenced DTD.
- **EL literals, arithmetic, comparisons, and coercion**: EL integer literals and integral comparisons use signed 64-bit integers (unless either comparison operand is floating point), decimal remainder uses `double` arithmetic, `Character` operands convert through a signed `short`, a `null` left operand of `<` or `>` skips evaluation of the right operand, `BigDecimal` equality includes scale while ordering compares numeric values, and custom `BeanInfo`, enum and application object conversions, and full EL coercion remain incomplete.
- **EL dynamic properties and nesting**: Dynamic property lookups on arbitrary objects without a compile-time known class (from `jsp:useBean` or a literal scope-qualified bean) remain unsupported, candidate accessors are limited to the declared bean class and its superclasses, conditional bean property selection requires literal names for both alternatives, implicit `cookie` lookups use a fixed list of Servlet accessors, and EL nesting is limited to 64 levels.
- **Wasm size and startup**: Dynamic property lookup combined with a larger tag library can substantially increase linked Wasm size and cold startup time.
- **JSTL tags and functions**: Only a subset of `jakarta.tags.core` and `jakarta.tags.functions` (and their legacy equivalents) is supported in JSP and JSPX compilation. [JSTL length](../tests/fixtures/functions.jsp) preserves argument types, including values from nested functions. Numbers and booleans cause an `ELException` with a `JspTagException` cause. `fn:join` accepts null and the empty string as empty input. Invalid array arguments and invalid `fn:substring` indices preserve the nested EL conversion error.
- **JSTL validators and diagnostics**: `PermittedTaglibsTLV` and `ScriptFreeTLV` use the runtime StAX reader rather than SAX so malformed XML diagnostics can differ from the reference implementation; invalid locale names can also produce different diagnostics, and `fmt` date/number parsing failures and invalid dynamic types and styles select English or Japanese diagnostics from the default language independently of the parsing locale.
- **`c:catch` and `jstl-url`**: `c:catch` does not yet reproduce every Jasper exception wrapper or message, and `jstl-url` raises `IllegalArgumentException` on invalid explicit context paths.
- **`c:import` (local static files)**: On repeated imports of the same static file, Tomcat 11.0.27 can send the final body directly to the page even with `var` set, whereas `unjw` stores the text in the scoped variable.
- **JSTL iteration (`c:forEach`, `c:forTokens`)**: A single deferred `items` expression is evaluated when the loop starts. A declared `var` is bound through the EL variable mapper. See the [deferred loop cases](../tests/fixtures/deferredLoop.jsp) for nested bindings and cleanup. Support for complex deferred references is limited. Negative dynamic `begin` or `end` and nonpositive `step` values raise `JspTagException` as covered by the [iteration cases](../tests/fixtures/iteration.jsp).
- **JSTL SQL** — The [transaction](../tests/fixtures/sqlTransaction.jsp) and [data source](../tests/fixtures/sqlSource.jsp) comparisons cover dynamic isolation levels, JDBC URLs, and comma-delimited connection settings after a failed JNDI lookup. An application-provided `InitialContextFactory` can supply a named `DataSource` under `java:comp/env`. The tests cover successful lookup, a null binding, and a wrong type at either lookup step. [Deployment-defined data sources](PLAN.md#managed-data-source) use the application's public no-argument constructor and explicit setter values on first lookup or injection. XML takes precedence over a same-name annotation. A `resource-ref` can inject a same-name DataSource without a `lookup-name`. An explicit `res-type` for this case must be `javax.sql.DataSource`. Names are local to the WAR, including `java:global`. XA, pool settings, explicit transactional participation and isolation settings are rejected. Credentials supplied in definitions remain in the distributed Wasm.
- **JSTL XML**: For `x:forEach step="2"`, `unjw` visits the first and third nodes as specified by Jakarta Tags, whereas Tags 3.0.1 on Tomcat visits the second and third. The [XML filter comparison](../tests/fixtures/xmlFilter.jsp) covers a custom SAX filter and a null filter in both core Wasm and WASI HTTP.
- **`fmt:requestEncoding`**: Calls after reading parameters are ineffective per the Servlet contract, whereas Tomcat 11.0.27 changes the reported encoding name after form parsing while retaining decoded values; unsupported encodings raise the Servlet exception directly without a JSP exception wrapper.
- **JSTL Functions (`fn:*`)**: General EL coercion and invalid argument exceptions remain incomplete, and calls are limited to 64 expression levels including the leaf argument.
- **Built-in Servlet server and connections**: Accepts cleartext HTTP only, and on persistent connections unjw closes the connection immediately after a short fixed-length response body instead of keeping it open (unlike Tomcat 11).
- **Default error pages and async listener failure**: Default HTML error page formatting differs from Tomcat, and request attribute listener failure handling differs from Tomcat 9.0.118 on idle requests with an unhandled asynchronous error, where Tomcat 9.0.118 closes the connection.
- **`HttpServletRequest` headers and locales**: The Wasmtime server exposes header names in lowercase. For `getLocale()` / `getLocales()`, older WAR images importing `servlet-request-locales` must be recompiled to change their fixed locale limit, `Accept-Language` scripts such as `Hant` are stored as legacy variants by default, and the `org.apache.tomcat.util.http.parser.StandardAcceptLanguageParser` flag to use `Locale.forLanguageTag` is read once at deployment startup.
- **`Locale.LanguageRange.parse` and ISO tables**: `LanguageRange.parse` reads keys and input ranges through collection snapshots (so custom collections distinguishing iteration from `toArray()` can observe a different access pattern), built-in alias tables track OpenJDK 8u472-b08, 11.0.29+7, 17.0.17+10, 21.0.2+13, and 25.0.2 (so other patch levels may differ), ISO tables use fixed-width data from OpenJDK 25 (with `AN`/`ANT` added for Java 8), and `Locale.IsoCountryCode` uses a single enum class so reflection on constant-specific subclasses differs from OpenJDK.
- **Servlet form parsing and dispatch queries**: URL-encoded parameter parsing accepts up to 1,000 parameters and 2 MiB of form data; dispatch query parsing encodes literal characters in the target query using the request charset before decoding percent escapes, whereas with no charset set Tomcat 11 uses ISO-8859-1 for encoding and UTF-8 for decoding (where a literal `é` can fail while `%C3%A9` succeeds).
- **Multipart upload locations**: A relative multipart location selects an existing directory beneath `ServletContext.TEMPDIR`, and an absolute guest location requires a matching WASI preopen.
- **Servlet lifecycle and dispatchers**. For `addServlet` with a supplied instance, `@PreDestroy` callbacks run only for declaring classes whose lifecycle metadata the container already processed for a managed instance. Path-based dispatcher lookup returns `null` during servlet startup and shutdown. Named lookup is available during startup.
- **Programmatically registered context listeners**. unjw applies Servlet 6 read access to every descriptor version, including `javax.servlet` applications. Listeners can read the effective major and minor versions, class loader, session timeout, default and effective session tracking modes, JSP configuration descriptor, and request and response character encodings. Tomcat 9 and 10.0 reject these nine queries. unjw still rejects servlet and filter registration queries, session cookie configuration access, and restricted registration and configuration changes with `UnsupportedOperationException`.
- **Embedded WAR resources, static files, and recompilation**: WAR `WEB-INF/classes` and library `META-INF/resources/` expose virtual class declarations (including a digest identifying the linked implementation) across `ServletContext` and class loader lookups, `ServletContext.getRealPath()` returns `null` for embedded files, MIME lookup checks `web.xml` mappings, the target OpenJDK extension table and [Web fallbacks](../src/wasm/archive_runtime/web/mime_types.rs) in that order. Static file content types are stored at compile time. The Web fallbacks do not affect `URLConnection`. Timestamp-only `If-Range` requests always receive the full file instead of a partial response (because ZIP timestamps can be reused across deployments), and older compiled WAR artifacts must be recompiled for missing-static-resource filter routing, asynchronous/error default-servlet redispatch, empty-path dispatcher `IllegalArgumentException` checks, and updated static-file content types.
- **Distributable sessions (`<distributable/>`)**: `java.io.Serializable` is checked only on the outer `HttpSession` attribute object; the descriptor alone enables neither external storage nor cross-server replication.
- <a id="jakarta-nosql"></a>**Jakarta NoSQL 1.0**. Java 17 and later include the API. Package an external provider as a CDI bean, producer or extension. Ordinary CDI resolution applies to `@Inject Template`, including qualifiers. The provider supplies database configuration, mapping, converters, query execution and any optional capabilities such as TTL. The [API checks](../tests/compare-nosql-api.sh) compare all 29 public types, mapping metadata and query calls against the official 1.0.0 JAR on Java 17, 21 and 25 settings. [CDI checks](../tests/compare-servlet-nosql.sh) cover qualified producers, duplicate API packaging, missing beans and ambiguity. The [Eclipse JNoSQL Redis 1.1.15 WAR](../tests/compare-session-jnosql.sh) converts to Wasm. The AOT startup probe passed ClassGraph scanning and CDI registration and reached HTTP listening. Its first session request returned HTTP 500 with no database configured. [Servlet initialization](../tests/compare-servlet-pool.sh) can start and reuse workers under the cooperative scheduler. With an application-provided `BucketManager` and a JSON-B implementation, session writes and restoration across two server processes succeeded on Redis 7.0.15. The official TCK remains unverified. Using the API alone does not enable session persistence.
- <a id="http-session-storage"></a>**HTTP session storage**. Only `--session-store nosql:NAMESPACE[:BEAN]` enables the internal adapter. Rust generates the CDI injection target and entity declarations, and emits the adapter methods directly as Wasm. A trusted provider must expose a CDI `Template` with insert, update, find and delete support. Use a separate namespace per deployment and one active server per session. The adapter synchronously stores strings and boxed primitives on session creation, attribute changes, timeout changes and ID rotation. Unsupported attributes are skipped with a warning. CDI `@SessionScoped` beans are recreated after restart and are never restored from the external store. Read-only requests refresh timestamps on the existing record at request completion. A failed mutation throws, evicts the local copy and suppresses further saves for that request. The next request reloads the stored state. A transport error can leave the outcome of the last write unknown. On a subsequent request it checks the saved inactivity interval including downtime. If the saved timestamp is ahead of the server clock, restoration returns HTTP 500 without issuing a session cookie, overwriting the record or deleting it. A retry after the clock catches up uses the normal expiry check. The provider may still expire the key independently. It never restores container credentials or roles. Application-defined authentication attributes are ordinary data. The provider controls data retention and access. unjw rejects and deletes expired records on lookup, including records without a Redis TTL. The provider is responsible for extending the TTL on writes and for automatic removal while servers are offline. Jakarta NoSQL 1.0 `Template.update` has no duration parameter, so unjw does not impose an insert-only TTL that could expire an active session. Multiple servers sharing a namespace require external routing that pins each session to one server even after ID rotation. Stop the previous owner before switching because a late write can overwrite a newer session. Tests cover restart recovery and two concurrent Servlet servers with separate, pinned sessions in one namespace on a single Redis instance. Redis Cluster remains unverified. Declaring `<distributable/>` enables attribute checks without enabling replication or failover. Custom attribute converters, session passivation callbacks and distributed locking are outside this implementation. The [Redis integration test](../tests/compare-session-store.sh) uses a test-only CDI provider with Redis 7.0.15. In the test, connection refusal during restore returns HTTP 500 without issuing another session cookie. A malformed attribute length invalidates the whole stored record. A rejected write before response commitment returns HTTP 500. Rotation and explicit invalidation delete the old record first. If deletion fails, the operation throws and the adapter skips saving the replacement. The old ID may remain usable. If deletion succeeds and saving the new ID fails, the session can be lost. The runtime does not bundle a Redis client. The [Eclipse JNoSQL integration test](../tests/compare-session-jnosql.sh) uses `--redis` to exercise a separate Redis instance with the external driver, Yasson and Parsson. Redis Cluster, provider-managed expiry and automatic failover are outside this test.
- **`@RunAs`**: Provides `ServletRegistration.getRunAsRole()` metadata only; it does not switch the identity used for downstream calls.
- **`ByteBuffer`, `VarHandle`, and `byteBufferViewVarHandle()`**: Native memory mapping for `ByteBuffer` remains in progress, and `alignmentOffset` and `alignedSlice` use virtual base addresses in WasmGC so offsets for large alignment units can differ from a native allocation. For `VarHandle` field/array-element operations and `MethodHandles.byteBufferViewVarHandle()`, the cooperative scheduler runs comparisons, conditional writes, and read-modify-write operations without switching guest threads, weak comparison variants use the same strong operation, and atomic updates across processes mapping the same file are not guaranteed.

### Jakarta XML Binding

- Arbitrary scalar wrappers and nil elements that retain attributes on a non-null bean remain open.
- SAX sources with a custom XML reader remain unsupported.
- Prefix preferences in `@XmlSchema.xmlns` remain unsupported.
- `JAXBSource` and `JAXBResult` buffer XML in memory; prefixes can change, and prefix mappings used only in `QName` values are not preserved.
- DOM binders track only root associations on unmarshal; nested associations and automatic provider discovery remain incomplete.
- Schema generation can fall back to `xs:anyType` for cross-namespace references.
- MTOM / Activation: the runtime provides only object-backed `DataHandler` access and byte-array streams for JAXB rather than a full Activation service; the application owns MIME transport and content ID resolution.
- Raw and wildcard collections, sets, accessor pairs split across classes, schema validation, and automatic SwA reference binding remain incomplete or open.

### Jakarta Validation

- [Inherited XML constraints](../tests/fixtures/ValidationMappingInheritanceProbe.java) follow the declaring type’s mapping when validating an override through a parent or child method. Tested cases include suppressing parent annotations and selecting return constraints independently on an interface and its implementation. [Three-level overrides](../tests/fixtures/ValidationMappingChainProbe.java) use a separate condition for each declaration, including annotation suppression on methods omitted from XML. [XML validator replacements](../tests/fixtures/ValidationMappingOverrideChainProbe.java) apply to the factory independently of the selected declarations in the override chain. After `ignoreXmlConfiguration()`, a factory can [re-register individual linked validator definitions](../tests/fixtures/ValidationMappingDefinitionProbe.java). Additional XML may supply a linked validator definition alone or together with bean declarations. Each annotation supports up to 255 linked combinations of validator list and inclusion policy. Each factory selects one of them or uses the original validators. Registering a second definition for the same annotation in an active factory is rejected, even if both lists match. Omitted definitions use the original validators. Composed constraints select their validators independently. For method annotations, the factory’s validator selection also determines whether an implicit constraint applies to all parameters together or to the return value. Declaration checks follow the active method mapping and its annotation policy. The descriptor tree exposed to message interpolators and violations uses the same selections as validation. For built-in `@Size`, `getConstraintValidatorClasses()` returns an empty list because unjw evaluates the constraint in Rust. Hibernate Validator lists its own implementation classes. XML replacements expose the configured Java validator classes.
- [Legacy XML descriptors](../tests/fixtures/ValidationMappingLegacyProbe.java) use the JBoss namespace for version 1.0 (no version attribute) and 1.1. Both `validation.xml` and constraint mappings check the namespace and version together, following [Jakarta Validation 3.1, chapter 9](https://jakarta.ee/specifications/bean-validation/3.1/jakarta-validation-spec-3.1). The JCP namespace requires 2.0 and the Jakarta namespace requires 3.0 or 3.1. This covers the descriptor format only. Constraint classes still use their linked names, including `jakarta.validation.constraints`.
- [Runtime integer and boolean attributes](../tests/fixtures/ValidationMappingScalarsProbe.java) and [`byte`, `short`, `char`, `long` and `String` attributes](../tests/fixtures/ValidationMappingTextProbe.java) can vary per factory for application constraints. Supply scalar values in an XML template using an `element` with direct text or a single `value` child. Omitted attributes keep their Java defaults. The `message` member is handled separately. [Floating-point members](../tests/fixtures/ValidationMappingFloatingProbe.java) use the same Java parser as the source compiler, including hexadecimal forms, type suffixes and signed zero. The same values feed validator initialization, descriptors and message interpolation. The runtime still accepts older Wasm layouts. Regenerate the module to use this feature.
- [Runtime XML array members](../tests/fixtures/ValidationMappingArraysProbe.java) support all eight primitive types, strings and application enums on direct constraints. Repeated `value` children retain their order and duplicates. Each factory selects its own length. An empty `element` supplies an empty array. A single `<value/>` supplies one empty string for a string array. Hibernate Validator 9.1.6.Final fails with `ClassCastException` when its XML reader casts a primitive array to `Object[]`. unjw accepts the XML as specified in [Jakarta Validation 3.1 §§9.1.2–9.1.3](https://jakarta.ee/specifications/bean-validation/3.1/jakarta-validation-spec-3.1). The Java 21 and 25 comparisons use [equivalent Java annotations](../tests/fixtures/ValidationMappingArraysReference.java) as the reference.
- [Nested XML annotations](../tests/fixtures/ValidationMappingNestedProbe.java) on application constraints use the annotation return types linked at conversion. The factory reads each `annotation` child in order, applies declared defaults to missing members and exposes the resulting values through validator initialization and descriptor metadata. Java 21 and 25 comparisons cover two levels of nesting and reuse of factories with different values. Hibernate Validator 9.1.6.Final fails the primitive array cast inside nested annotations, exposes a mutable array through the annotation getter and throws `IllegalArgumentException` for a missing required nested member. Separate checks verify that unjw accepts the primitive array, returns a copy and reports the missing member as `ValidationException`. Message parameters render both individual annotations and arrays. [Overriding methods](../tests/fixtures/ValidationMappingNestedOverrideProbe.java) compare nested parameter constraints by value, including array contents.
- [Class-valued XML members](../tests/fixtures/ValidationMappingClassesProbe.java) on direct application constraints use binary names as in [Jakarta Validation 3.1 §9.1.3](https://jakarta.ee/specifications/bean-validation/3.1/jakarta-validation-spec-3.1). Unqualified names use the mapping's default package. A factory resolves the selected names through the guest class loader without initializing the classes. Unavailable classes cause `ValidationException` during factory creation. Repeated names share their encoded text while `Class[]` retains the original order and duplicates.
- [Composed XML constraints](../tests/fixtures/ValidationMappingOverridesProbe.java) forward each runtime value to the immediate child selected by `@OverridesAttribute`, including forwarding through successive application constraints. Supported standard targets include `Min.value`, `Max.value`, [both limits of Size and Digits](../tests/fixtures/ValidationMappingLimitsProbe.java), the [expression and flags](../tests/fixtures/ValidationMappingPatternOverridesProbe.java) of `Pattern` and `Email`, and the [value and inclusivity](../tests/fixtures/ValidationMappingDecimalsProbe.java) of `DecimalMin` and `DecimalMax`. [Message overrides](../tests/fixtures/ValidationMappingMessageOverrideProbe.java) pass the original template to validators, descriptors and violations. Interpolation uses the factory's locale and selected attributes. [Forwarded templates](../tests/fixtures/ValidationMappingMessagePolicyProbe.java) known at conversion use the existing expression compiler. For a new template supplied at runtime, unjw substitutes constraint attributes and `${validatedValue}`. Other expressions such as `${validatedValue + 7}` remain literal even when Hibernate Validator would evaluate them. Subsequent substitutions still run. Explicit delegation to the default interpolator retains dynamic EL support. A repeated constraint is selected by `constraintIndex`. Members without an override retain their declared values. Compiled patterns are cached by descriptor within a factory so different flags on a shared expression remain independent. Hibernate Validator 9.1.6.Final treats an empty XML element for a flag array as omitted. The comparison declares an empty default for this case. Other combinations still require linked alternatives. Rebuild the Wasm module to use these runtime overrides.
- [Multiple application enum members](../tests/fixtures/ValidationMappingEnumsProbe.java) can vary independently within the same direct constraint. Each member accepts only the names declared by its own enum type. The linker records those names per member and avoids generating the Cartesian product. [Sibling constraints on the same member](../tests/fixtures/ValidationMappingSiblingProbe.java) also vary independently. For constraints that require [finite expansion](../tests/fixtures/ValidationMappingFiniteProbe.java), such as composed constraints, only one variable boolean or enum per constraint can use that fallback. Under [Jakarta Validation 3.1 §9.1.3](https://jakarta.ee/specifications/bean-validation/3.1/jakarta-validation-spec-3.1), unjw rejects an unknown enum name with `ValidationException` at factory creation. Hibernate Validator 9.1.6.Final propagates `IllegalArgumentException` in this case. The `inclusive` attribute of `DecimalMin` and `DecimalMax` follows `Boolean.parseBoolean` when present. Omission retains the default of true.
- [Runtime validator selection](../tests/fixtures/ValidationMappingValidatorChoiceProbe.java) supports one variable validator class per XML `constraint-definition`. Each definition can independently retain or replace the annotation's validators. When both class names vary, the linker pairs each discoverable validator with the annotation in its `ConstraintValidator` type arguments, including inherited arguments. The factory applies the definitions in the registered XML.
- [Runtime constraint mappings](../tests/fixtures/ValidationStreamProbe.java) are parsed when the built-in provider builds a factory, including delegation back from another provider. Each factory can [select individual bean declarations](../tests/fixtures/ValidationMappingSelectionProbe.java) after `ignoreXmlConfiguration()` or add declarations for other beans. The linker considers XML literals and classpath XML path constants in classes referencing `addMapping` and in classes declaring directly referenced methods returning `InputStream` or `ByteArrayInputStream`. [XML assembled at runtime](../tests/fixtures/ValidationMappingTemplateProbe.java) can also be linked from a javac concatenation recipe or a format string with simple `%s` and `%d` placeholders. A bean or constraint name can vary among string or class constants in the template's class. When the owner and constraint are known, a field, getter or method name can come from runtime input alone. The linker considers declared instance members and excludes synthetic members. If method names or parameter types vary, all unknown positions in a single method or constructor must match one declared signature. [Several members in the same mapping](../tests/fixtures/ValidationMappingMembersProbe.java) can vary independently. The linker stores candidates per declaration. Each factory validates the complete XML supplied to it. [Constraint names](../tests/fixtures/ValidationMappingConstraintSlotsProbe.java) may vary across members and across parameters of one method. For multiple parameters the template must use the same name format and the candidate annotation must fit each position. The candidate set is limited to names discoverable at link time. For built-in constraints with runtime bounds, a dynamic element name paired with a dynamic value can use the same slots as a literal name. The factory checks the supplied keys when parsing the XML. This also works when a helper receives the owner and constraint at the same call site. Multiple numeric arguments for `@Size`, `@Digits`, `@Min` and `@Max` may vary independently. These additional mappings stay inactive until registered. For [multiple names in a javac concatenation or format string](../tests/fixtures/ValidationMappingCallProbe.java), the linker can follow string and class literals passed together to a helper in the same class or a directly referenced stream supplier. It recognizes direct parameter loads and `Class.getName()`, including primitive and array parameter types. [Class lookup](../tests/fixtures/ValidationMappingConstantProbe.java) also works with traceable names passed to `Class.forName` and `ClassLoader.loadClass`, including the thread context loader. Runtime class loading and `asSubclass` checks still run. For `String.format` and `String.formatted`, the argument array must be initialized at the call site. Supported conversions are `%s`, `%d` and `%%`, plus `%b` for `include-existing-validators` and scalar element values. Literal text and XML elements passed between tags in the same helper call are also candidates after the complete document is parsed. Names from independent calls are not combined. The linker cannot infer arbitrary bean or constraint names or XML assembled from unrelated fragments. Comments and document boundaries may differ. A registration can omit individual fields, [getters, methods and constructors](../tests/fixtures/ValidationMappingExecutableSelectionProbe.java) or select [another linked declaration](../tests/fixtures/ValidationMappingVariantsProbe.java) for the same member, including different constraint attributes. Omitted members inherit the bean’s annotation policy, including type-use constraints. Getter and field declarations sharing a property name are independent. A linked document may add a getter, method or constructor to a previously mapped bean. Executable selection includes the parameter types. A field, getter, method or constructor supports up to 255 linked XML choices. Each executable signature selects its own parameter and return declarations. [Cross-parameter constraints](../tests/fixtures/ValidationMappingMethodsProbe.java) can be selected individually within that declaration. A factory can select or omit [class-level constraints](../tests/fixtures/ValidationMappingCustomProbe.java) independently of fields and methods when the annotation policy and group sequence agree. Identical repeated constraints in the supplied XML count once at each site. Distinct messages, groups or attribute values remain distinct. A factory can supply [new min and max values](../tests/fixtures/ValidationMappingRuntimeSizeProbe.java) for each built-in `@Size` or [integer and fraction limits for `@Digits`](../tests/fixtures/ValidationMappingDigitsProbe.java) on a field, getter, individual executable parameter or return value, including [nested container elements and repeated constraints](../tests/fixtures/ValidationMappingNestedSizeProbe.java). [Any linked alternative](../tests/fixtures/ValidationMappingVariantsProbe.java) may serve as the template. Each digit limit must be nonnegative. Each built-in [`@Min` or `@Max` limit](../tests/fixtures/ValidationMappingRuntimeLongProbe.java) can vary over the full signed Java `long` range. Recompile older Wasm modules to enable variable long limits. Older Wasm modules require linked values for constraints with replacement validators. New modules pass the factory-specific attributes of the eight supported built-in constraints to replacement validators during initialization. Java 21 and 25 comparisons covered [field and return value bounds](../tests/fixtures/ValidationMappingValidatorBoundsProbe.java) and [the other seven constraints](../tests/fixtures/ValidationMappingValidatorValuesProbe.java). Other constraints, groups and messages must match that alternative. A field and getter with the same name have independent bounds. [Partial registration](../tests/fixtures/ValidationMappingSubsetProbe.java) can retain a nonempty subset in any order at a field, getter, executable parameter, return value or container element. One declaration can [combine constraints from distinct linked mappings](../tests/fixtures/ValidationMappingCombinedProbe.java) for the same member when the annotation policy, container layout, cascading, group conversions and presence of cross-parameter declarations agree. Repetitions are limited to the largest count in any one candidate. Registering two streams for the same bean remains invalid. Omitted constraints are excluded from validation and descriptor queries. Container structure, cascading and group conversions must match the linked alternative. Omitting a member removes its mapping. An empty member with the inherited annotation policy and no nested declarations has the same effect. Validation, message interpolation and constraint descriptors read the same factory-specific bounds. Invalid mappings, duplicate beans and other unlinked declarations or attribute values raise `ValidationException`. Newly generated modules distinguish an unavailable bean from an unavailable member or executable signature in the exception message. Caller streams stay open. Arbitrary provider-specific properties are not interpreted.
- In a [WAR](../tests/compare-servlet-validation-spi.sh), the default resolver discovers providers registered in `META-INF/services/jakarta.validation.spi.ValidationProvider` inside `WEB-INF/lib/*.jar`. When `byProvider` uses an application resolver, the requested type must match a provider returned by that resolver. A class present only on the classpath does not satisfy that lookup.
- [Provider discovery](../tests/compare-validation-spi.sh) supports an explicit resolver and service registration. [Provider selection](../tests/fixtures/ValidationXmlProviderProbe.java) honors an explicit `byProvider` choice first, then the `default-provider` in `validation.xml`, then the first provider from the resolver. XML selects the first assignable instance in the current resolver list at factory creation. An [unavailable provider](../tests/fixtures/ValidationXmlMissingProviderProbe.java) causes `ValidationException` unless XML is ignored or an explicit provider takes precedence. Provider classes must be available at Wasm conversion time.
- [Mixed group sequences](../tests/fixtures/ValidationMixedGroupsProbe.java) stop each sequence at its first failing group. Where Hibernate Validator 9.1.6.Final varies with iteration order, the comparison uses [fixed expectations](../tests/fixtures/ValidationMixedGroupsProbe.expected).
- `META-INF/validation.xml`: read from a single UTF-8 descriptor at link time; parsing checks supported structure and values without full XSD validation, and missing-class error messages omit the reference JVM's loader identity.
- [Message formatting](../tests/fixtures/ValidationFormatProbe.java) supports a literal format or a string constraint attribute as the first argument of `formatter.format`. The built-in interpolator uses the selected factory's XML override when present. The Java 21 and 25 comparisons cover custom defaults, explicit attribute values and switching between factories.
- [Nested formatting](../tests/fixtures/ValidationNestedFormatProbe.java) uses an independent output buffer for each call. [Jakarta Validation 3.1 §6.3.1.3](https://jakarta.ee/specifications/bean-validation/3.1/jakarta-validation-spec-3.1) requires the behavior of [Formatter.format](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/Formatter.html#format(java.lang.String,java.lang.Object...)) and the interpolation locale. It does not specify buffer sharing across nested calls. Formatting 12 with `[%04d]` inside `outer=%s` gives `outer=[0012]` in unjw and `[0012]outer=[0012]` in Hibernate Validator 9.1.6.Final. Two calls concatenated with `+=` in the same expression likewise produce `item07` in unjw and `itemitem07` in that provider. An [evaluation error](../tests/fixtures/ValidationExpressionRecoveryProbe.java) leaves the entire `${…}` expression unchanged, including whitespace, and skips its remaining operands. Evaluation continues with the next expression.
- [Covariant return types](../tests/fixtures/ValidationCovariantProbe.java) use the concrete method for the property and return descriptors. The comparison passed on Java 21 and 25. [Validator selection](../tests/fixtures/ValidationDeclaredValidatorProbe.java) uses the type where each parameter or return constraint was declared. For example, when an unbounded `T` becomes `String`, a constraint inherited from `T` selects the `Object` validator. When an override repeats a return constraint, both declarations are evaluated. Identical violations appear only once. The comparison passed on Java 21 and 25, including implicit interface groups.
- [Inherited forwarding bridges](../tests/fixtures/ValidationForwardProbe.java) expose one constrained method under both the erased and concrete signatures. Hibernate Validator 9.1.6.Final can report different element types for the same validation rules depending on declaration order. unjw uses the concrete target for both lookups and merges return constraints only for the subclass implementing the generic interface.
- [XML getter constraints](../tests/fixtures/ValidationMappingProbe.java) apply to the value supplied to `validateReturnValue`. Hibernate Validator 9.1.6.Final can invoke the getter on the return value and throw `IllegalArgumentException`. unjw never invokes the getter during this call. [XML validator extensions](../tests/fixtures/ValidationMappingExtendProbe.java) retain existing validators by default. The most specific applicable validator is selected using the declared type.
- [Single-property validation](../tests/fixtures/ValidationTraversalProbe.java) skips unrelated properties. Neither `validateProperty` nor `validateValue` cascades through `@Valid`. [Cross-parameter constraints](../tests/fixtures/ValidationTargetProbe.java) and return-value constraints choose their validators independently even when both use the same annotation and Java type.
- [Standard container extractors](../tests/fixtures/ValidationStandardExtractorProbe.java) remain available when an application extractor is unregistered or applies only to another subtype. Nested lists can mix ordinary elements and subclasses that use their own extractor. Generic inheritance through SDK classes uses the target Java release's reflection signatures.
- [Container-level constraints](../tests/fixtures/ValidationUnwrapSelectionProbe.java) use the active validator's extractor registrations. Implicit unwrapping checks `@UnwrapByDefault` on the selected implementation. A more specific manual extractor can therefore suppress automatic unwrapping inherited from a parent container. Explicit `Unwrap` requires a unique most specific extractor. `Skip` keeps validation on the container.
- [Inherited collection types](../tests/fixtures/ValidationStandardExtractorProbe.java) can bind the extracted element through a non-generic intermediate class. For a Map subtype with reversed type parameters, placing `@Valid` on the map selects its values as described in [Jakarta Validation 3.1 example 5.2](https://jakarta.ee/specifications/bean-validation/3.1/jakarta-validation-spec-3.1). Hibernate Validator 9.1.6.Final reports HV000219 for this subtype with a custom key extractor. Placing `@Valid` directly on the value argument avoids the ambiguity.
- [Generic container unwrapping](../tests/fixtures/ValidationGenericUnwrapProbe.java) selects validators from the declared element type, including empty optionals and the type argument marked by a custom extractor. For inherited custom extractors, unjw maps type parameters through declared superclasses and interfaces at link time. Violation paths use the declared subtype’s parameter names. [Cascaded validation](../tests/fixtures/ValidationCascadeExtractorProbe.java) supports inherited extractors on declared subtypes. [Runtime selection](../tests/fixtures/ValidationRuntimeExtractorProbe.java) checks the actual container type and active validator registrations for cascades. Ordinary type-use constraints use the declared type. If no registered extractor can handle the actual container for a cascaded type argument, unjw raises `ConstraintDeclarationException` as specified in [Jakarta Validation 3.1 §5.7.5.3](https://jakarta.ee/specifications/bean-validation/3.1/jakarta-validation-spec-3.1). Hibernate Validator 9.1.6.Final can throw a plain `ValidationException` instead. With only the subtype extractor registered, the probe's legacy container-level `@Valid` and dual annotation cases currently validate the subtype's contents once in unjw and skip them in Hibernate Validator. Pass `trace` to reproduce these differences. A raw container without a generic signature still falls back to the extractor's declared type or `Object`.
- [Multiple bounds on container elements](../tests/fixtures/ValidationMappingMultipleBoundsProbe.java) contribute to validator selection even when metadata reports only the leftmost bound. For `List<@GenericChoice V>` with `V extends Comparable<V> & CharSequence`, both `Comparable<?>` and `CharSequence` validators apply. Neither is more specific. unjw raises `UnexpectedTypeException` under [Jakarta Validation 3.1 §5.7.4](https://jakarta.ee/specifications/bean-validation/3.1/jakarta-validation-spec-3.1). Hibernate Validator 9.1.6.Final selects the `CharSequence` validator. Both implementations report ambiguity for `Serializable` and `CharSequence`.
- Constraint descriptors and factory callbacks: built-in constraints use direct Rust checks rather than invoking `ConstraintValidatorFactory` and return an empty validator class list, whereas Hibernate Validator 9.1.6.Final calls the factory for its internal `@NotNull` and `@Min` validators.
- [Parallel interfaces](../tests/fixtures/ValidationParallelReturnProbe.java) contribute return constraints to a single method on their common subtype. Generic substitution remains limited to simple `javac` bridges. Without a bridge, the declaring class's erased types and type-variable upper bounds are retained.
- Literal validation expressions are compiled at link time. [Replacement templates](../tests/fixtures/ValidationDynamicPathProbe.java) support arithmetic, conditionals and property reads through beans, maps, lists and arrays. Application method calls are disabled. [Message bundle expansion](../tests/fixtures/ValidationMessagesProbe.java) distinguishes escaped braces from pairs of backslashes. Unbalanced braces preserve the original template before substitution. Nested EL parsing remains incomplete.
- Message EL expressions: arithmetic on values whose numeric type is unknown at link time is limited; integer remainder (`%`, `mod`) by zero preserves the expression text while floating-point zero produces `NaN`, and a null root, missing getter, formatting failure, or unknown expression leaves the expression text intact.
- [Constraint attributes](../tests/fixtures/ValidationPrimitiveAttributeProbe.java) retain their primitive types for EL formatting. The default interpolator uses the interpolation locale for `formatter.format`, including in replacement templates. [Dynamic expressions](../tests/fixtures/ValidationDynamicElProbe.java) can read properties. Explicit application method calls remain disabled, including inside format arguments.
- Message bundles and delegation: changing the default locale between factory creations does not retain a previous region; dynamic templates and replacement templates passed to the default interpolator use dynamic substitution rather than compiled expressions, application-created interpolation contexts support bundle lookup only, and built-in constraint messages use English fallbacks.
- [CDI executable validation](../tests/fixtures/ServletValidationMethodProbe.java) covers inherited interface default methods, including calls through an intermediate interface. Class overrides and more specific interface defaults take precedence. `ConstraintViolationException` messages use the standard unjw violation summary and omit the argument values and bean representation included by Hibernate Validator's CDI extension.

### Dependency injection and CDI

- CDI Lite and `beans.xml` discovery: CDI Full is not enabled, `all` discovery mode in `beans.xml` is rejected, and `<alternatives>` entries in `beans.xml` are ignored by default. Compiling with `--cdi-xml-alternatives` enables archive-local `<alternatives>` selection, but XML-only alternatives have no numeric priority and all matching alternatives require priorities for priority-based disambiguation. Without `beans.xml`, CDI is detected only from context, stereotype, or alternative annotations; other deployments retain standalone Jakarta Inject resolution.
- CDI validation, scopes, and lifecycle: CDI validation does not yet cover all scope, proxyability, and passivation constraints, and full CDI scope and lifecycle management remain open.
- Session and conversation state: beans live in memory within a single deployment; persisting, restoring, and replicating session state across processes remain open.
- Generic injection and `Provider<T>`: raw providers, unresolved type variables, and a wildcard directly inside `Provider<?>` remain unsupported.
- `@Decorator` decoration: injection through a concrete class and automatic subclass generation for abstract decorators remain unsupported.
- Dependent producer-method arguments: for a request product declared by an application-scoped bean, unjw releases dependent arguments with the product at request completion (unlike Weld SE 6.0.3.Final, which did not release the argument at request completion).
- Failed creation cleanup: when a constructor, initializer, or producer fails, unjw releases dependencies created for that attempt, continues cleanup if a destruction callback throws, and propagates the original creation exception (unlike Weld SE 6.0.3.Final, which retained dependencies after failed lookups).
- `PassivationCapable` IDs and serialized CDI metadata/proxies: `PassivationCapable` bean IDs and serialized representations of CDI client proxies and self-injected `Bean<T>`, `BeanManager`, `BeanContainer`, and `getInjectableReference` metadata are specific to unjw and reconnect or restore only within the same deployment (unknown IDs or archive selections raise `InvalidObjectException`, cached lookups and dependent instances stay with the runtime, and automatic session persistence and restoration across deployments remain unsupported).
- Observer transaction phases: transaction phases on observer descriptors are metadata only; the runtime does not schedule callbacks or transactions against a transaction manager.
- `BeanManager.getBeans(Type, ...)` and `getReference`: wildcard type-argument matching applies only to linked bean descriptors from reflective signatures; wildcards on custom beans and runtime-only signatures still require an exact match.
- `BeanManager.createAnnotatedType`: requires linked classfile metadata; runtime-only platform classes, array types, and dynamically defined classes without linked metadata are unsupported. Missing field types fail when the affected annotated view is requested, raising `TypeNotPresentException` for a missing generic argument or `NoClassDefFoundError` for a missing erased field type (both with a `ClassNotFoundException` cause), rather than Weld's `ResourceLoadingException`.
- `BeanManager.createBean`: passivation and decorator support for programmatically created beans are not established (only dependent beans and application-supplied factories are covered).
- `BeanManager.getInjectionTargetFactory` and `Unmanaged`: target configuration and interceptor chains on injection targets remain incomplete, and application-provided annotated views use their own member sets without linked superclass-to-subclass hierarchy ordering.
- `BeanManager.createInjectionPoint` and `getInjectableReference`: resolving a decorator delegate or requesting the `InjectionPoint` metadata bean itself remains unsupported; for `Instance<T>`, `Provider<T>`, and `Event<T>`, dynamically supplied parameterized signatures absent from linked declarations, unresolved type variables, and top-level wildcard payloads are also unsupported.
- `BeanManager.getStereotypeDefinition` and `getInterceptorBindingDefinition` return only direct meta-annotations; nested stereotypes and bindings remain unexpanded.
- Circular creation and the remaining manager SPI methods are incomplete.
- `Bean.getInjectionPoints()`: the injector omits overridden initializers from the reported injection points.
- `Interceptor.intercept` and `@AroundConstruct`: checked exceptions propagate directly from `Interceptor.intercept` without Weld's vendor-specific exception wrapper, and primitive argument replacement in `@AroundConstruct` callbacks currently requires the corresponding wrapper type.
- Portable extensions and CDI extension lifecycle: the WAR injector does not run the full CDI extension lifecycle. When an `Extension` service descriptor contains repeated provider lines, unjw creates separate instances and `BeanManager.getExtension` returns the last one (Weld 6.0.3 selected different instances as the provider set changed).
- Portable extension lifecycle observers: `addDefinitionError` and `addDeploymentProblem` retain only the first reported problem until the phase ends.
- `BeforeBeanDiscovery.addScope`: for injection and bean metadata, the WAR linker tracks class and flag constants only through local variables, constant integer branches, and statically bound helper calls in the observer class, stopping at unresolved branches, loops, or protected regions; registrations determined only at runtime affect manager queries alone. In an `annotated` archive, the registered marker alone does not trigger discovery (a bean-defining annotation such as a stereotype is required).
- [Portable bean registration](../tests/compare-servlet-cdi-bean-registration.sh) supports conditional `AfterBeanDiscovery.addBean()` chains with `read(AnnotatedType)`, `beanClass`, `alternative(true)`, a runtime integer priority and a literal application, request or dependent scope. The observer chooses at startup among class literals linked from its code. It may skip registration. Loading arbitrary class names, custom creation callbacks and general configurator chains remain unsupported. In servlet deployments, `CDI.current()` uses the deployment manager when no explicit or service-loaded CDI provider is available.
- Portable extensions can register `AnnotatedType` instances with IDs during `BeforeBeanDiscovery` and `AfterTypeDiscovery`. Observers receive `ProcessSyntheticAnnotatedType` with the registering extension. During `AfterBeanDiscovery`, a null lookup ID selects the container-discovered type. [The extension probe](../tests/compare-servlet-cdi-extension-phases.sh) covers lookup and enumeration. `addAnnotatedType` alone does not yet add injectable beans or support the `Class` configurator overload.
- `ProcessAnnotatedType`: because the deployment graph is linked before startup, vetoing, replacing, and configuring annotated types remain unsupported; nested generic arguments are not distinguished when preselecting observers, and `@WithAnnotations` checks only one level of archive-defined meta-annotations.
- `ProcessInjectionTarget.setInjectionTarget` and `ProcessProducer`: the linker still resolves dependencies from the original declaration, so changing `Bean.getInjectionPoints()` alone does not rewire dependencies.
- Invalid class metadata fails at link time, even when missing or ambiguous direct dependencies are deferred to startup for declarations covered by portable injection point observers.
- `ProcessBeanAttributes<T>`: attribute replacement, attribute configuration, and bean vetoes remain unsupported.
- Bean registration notifications (`ProcessBean<T>`, `ProcessManagedBean<T>`, `ProcessProducerMethod`, `ProcessProducerField`) cover only ordinary WAR beans; synthetic beans, session beans, and invoker configuration remain outside this path.
- Build-compatible extensions (`@Discovery` / `MetaAnnotations`): custom contexts, configuration inspection, annotation removal, and annotation instances as configuration arguments are unsupported.
- Build-compatible extensions (`@Enhancement`): enhanced producer, observer, and disposer registration on inherited members and full language model navigation remain unsupported.
- Build-compatible extension execution: callbacks execute during compilation in a temporary Wasm module with bounded fuel, memory, and output; calls requiring application host services or WASI trap during compilation.
- Build-compatible extension `Messages.error(Exception)` reports the exception message and does not render source locations for overloads with an annotation target, bean, or observer.
- Build-time CDI extension metadata: binding member values, qualifier and type argument collections, and `InvokerFactory` parameters remain unsupported.
- `BeanInfo.isSynthetic()`: returns `true` for generated beans, whereas Weld 6.0.3 returns `false`.
- Synthetic bean creation and disposal: language-model builder arguments, stereotypes, and array, enum, annotation, and invoker parameters remain unsupported.

### Jakarta namespace compatibility

- Legacy Java EE (`javax.*`) references resolve to `jakarta.*` equivalents by default; disabling this with `--disable-javax-to-jakarta` requires the original API classes to be available.
- Namespace translation alone cannot supply removed methods or unimplemented APIs.
- Ordinary string literals, Java SE packages (such as `javax.annotation.processing`, `javax.crypto`, `javax.net.ssl`, `javax.transaction.xa`, and `javax.xml.parsers`), and unrelated types in mixed packages keep their original spelling.
- Deployment-classpath-inferred aliases never override a packaged legacy (`javax.*`) class or a Java SE package.
- Remapped classes report their `jakarta.*` binary name.
- For `Package.getPackage`, `ClassLoader.getPackage`, `ClassLoader.getDefinedPackage`, `Module.isExported`, and `Module.isOpen`, only unambiguous package names accept the legacy spelling; returned `Package` objects keep their `jakarta.*` name, and package lists contain no extra alias entries.
- On the module path, module names themselves are unchanged, and qualified module access (`exports` and `opens`) still uses the original target module names.
- When resolving `META-INF/services/` files or classloader resources across `javax/` and `jakarta/`, the exact path wins if both exist, and reading the resource returns its original bytes.
- In `ObjectInputStream` deserialization, string values keep their original spelling, normal serialization compatibility checks still apply, and classes moving between namespaces must preserve their original `serialVersionUID` explicitly because the default value depends on the binary name.

### Servlet lifecycle callbacks

- Cookie string output: follows Tomcat 11 and omits the cookie value and attributes included by the standalone Servlet 6.1.0 API jar.
- Servlet cookie lifetime follows the Jakarta Servlet 6.1.0 API and GlassFish 8.0.0. A negative value passed to `setMaxAge` or `setAttribute("Max-Age", ...)` removes the attribute and `getMaxAge()` returns `-1`. Zero retains the attribute for immediate expiration. Tomcat 11.0.27 retains negative values in the attribute map.
- Inbound TLS requests client certificates only with `CLIENT-CERT` and `--tls-client-ca`. The dedicated CA store verifies the chain. A SHA-256 fingerprint in the realm binds the leaf to a user and roles. An anonymous or unmapped client receives HTTP 403 on protected paths. Authentication belongs to the TLS connection. HTTP headers and session cookies do not replace a certificate. TLS session resumption is disabled for this mode to revalidate certificates on each connection.
- TLS request attributes (`jakarta.servlet.request.*` and mapped `javax.servlet.request.*` attributes): only supplied by the native TLS listener; WASI HTTP deployments without a unjw runtime host remain in progress, and WARs must be recompiled to expose these properties.
- Jakarta EE resource injection: in progress (`createListener` instantiates classes with a public zero-argument constructor).
- `AsyncContext.getRequest()` and `getResponse()`: immediately after explicit `complete()`, follows Tomcat 11.0.27 and still allows access.
- `HttpServletRequest.upgrade()` / `WebConnection`: blocking I/O calls hold the shared Wasmtime store until they return (only readiness waits release it), and raw connection handoff in external WASI HTTP components is in progress.

### HTTP clients

- [HTTP redirects](../tests/compare-http-redirect-views.sh) follow the updated OpenJDK behavior for all supported `HttpClient` profiles. Cross-origin redirects drop `Authorization`, `Cookie`, `Origin`, `Referer` and `Host` from the redirected request. OpenJDK 21.0.2 retained the first four headers in the request history in our comparison. Use a patched reference such as 21.0.13.1 for the Java 21 test. A caller-supplied `Proxy-Authorization` remains visible in the Java request history but is excluded from direct requests to the origin.

- **WASI HTTP component timeouts**: Unlike the archive runtime, the separate WASI HTTP component host defaults each unspecified transport timeout to 600 seconds.
- **Header size limits**: Setting `jdk.http.maxHeaderSize` to a nonpositive value disables only the Java size check; the underlying transport still enforces its own buffer and field-count limits.
- HTTPS URLs expose `HttpsURLConnection` and report the TLS session from the final HTTP response. The transport accepts the built-in JSSE socket factory with native managers. Custom socket factories are unsupported. Hostname checks use the transport's HTTPS policy and do not invoke an application `HostnameVerifier`.
- [Request header capacity](../tests/compare-http-header-capacity.sh) depends on the native transport. When no space remains for another distinct application header name, `HttpURLConnection` rejects the write with `IllegalArgumentException`. Existing values remain readable and writable. The runtime reserves space for transport-generated fields. Repeated values for one name do not consume additional name slots.
- [HTTP stream interruption](../tests/compare-http-subscriber-interrupt.sh) uses Flow for synchronous and asynchronous `BodyHandlers.ofInputStream()`, `BodySubscribers.ofInputStream()` and `ofLines()`. When interrupted while waiting for the next buffer list, Java 11 and 17 clear the flag and resume reading. Java 11 also inherits the zero result of `InputStream.available()` and acquires a buffer before checking the destination range. Java 21 and 25 cancel the subscription, restore the flag and throw `IOException` caused by `InterruptedException`. A subsequent read on a cancelled direct HTTP/1.1 stream reports the byte count or chunk parser state. [HTTP/2 stream interruption](../tests/fixtures/Http2StreamInterruptProbe.java) leaves the connection reusable in all four profiles. Java 11 and 17 consume the remaining data. Java 21 and 25 reset the stream with CANCEL. Only Java 25 reports the stream ID on the next read. Comparisons cover HTTP/1.1, h2c and HTTP/2 over TLS.
- **Async callback execution**: `HttpClient` and `CompletableFuture` Java callbacks execute in the owning WasmGC store—processed as the runtime handles completions during waits, at compiled loop entries, or during Servlet maintenance—without parallel Java execution.
- **WebSocket (`wss://`) error replies**: For unexpected continuations (`1002`) and malformed text (`1007`), unjw gives the TLS writer up to one second to flush the error reply before delivering `onError` to the listener, whereas OpenJDK sometimes disconnects before its error reply reaches the peer.
- **Host OpenSSL adapter (`SocketImpl` / TLS)**: Requires native TCP transport; TLS `available()` samples OpenSSL's `SSL_pending` after a read, so it counts only decrypted application bytes and does not initiate a handshake or wait on the network.
- **TLS handler failures**: Native diagnostic text and deeper certificate validation causes may differ from OpenJDK.
- **Application-defined `DatagramSocketImpl`**: Filtering queued packets after connect and full custom multicast behavior remain incomplete.
- **Explicit socket proxies (`Socket` proxy constructor)**: Java `Authenticator` callbacks and HTTP proxy authentication are pending; socket-level SOCKS authentication uses the guest username and an empty password. Data arriving alongside an HTTP `CONNECT` response remains available to the input stream, whereas OpenJDK 25 timed out reading this case on Linux.
- **`URL.openConnection(Proxy)`**: HTTP Digest proxy authentication remains unsupported.
- **SOCKS4 and SOCKS5 null-password fallback username**: Uses the guest `user.name`, which defaults to `unjw` (overridable with `-Duser.name`) and never reads the host account.
- **Java 25 `jdk.includeInExceptions`**: Java 25 applications must be recompiled to enable the HTTP request validation check.
- **`HttpClient.Builder.proxy()`**: Desktop proxy discovery remains in progress.
- **Legacy time zone names** — `HttpCookie` parses legacy expiry dates in US English and uses the current default time zone to resolve ambiguous labels such as CST and IST after checking GMT. `SimpleDateFormat` checks its calendar first. Fallback matching outside those preferred zones still has limited coverage for non-English names.
- [Cookie ordering](../tests/fixtures/HttpCookieMergeProbe.java) follows the target release. Java 8 and 11 compare paths only for cookies with the same name. The runtime reproduces OpenJDK's run merging and can throw `IllegalArgumentException` when the comparator violates its contract. Java 17 and later order cookies by descending path length and then by creation time.
- **HTTP/1.1 case variants of `HEAD`** preserve the method spelling and yield an empty body. If the transport expects unread body bytes for a method such as `HeAd`, unjw closes that connection and may reuse fewer connections than OpenJDK.
- **`HttpClient` HTTP/1.1 case-variant methods such as `connect`**: unjw omits the zero content length on empty requests and keeps HTTP framing on nonempty bodies so the receiver can identify the end of the request, whereas tested OpenJDK versions omitted the length even for a fixed-size body.
- **HTTP/1.1 framing**: unjw enforces HTTP/1.1 framing when later JDKs tolerate malformed delimiters or trailers.
- **HTTP/2 receive windows (`jdk.httpclient.windowsize`, `jdk.httpclient.connectionWindowSize`)**: When both windows are smaller than required (the connection window must cover the stream window and at least 65,535 bytes), unjw follows the fallback observed on OpenJDK 17 and 25, whereas some builds of OpenJDK 11 and 21 differ.
- **HTTP/2 server push (`jdk.httpclient.enablepush`, `jdk.httpclient.maxstreams`)**: The Java 21 target follows OpenJDK 21.0.2 (enabling push by default and using 100 streams when the configured limit is absent or below 1); later updates may differ.
- **WASI HTTP 0.2 outgoing requests**: Plain HTTP through a forward proxy stays on HTTP/1.1, and the standard component interface exposes neither a protocol version selector nor Java push callbacks.
- **Pathless HTTP/2 `OPTIONS` requests with a query**: unjw rejects them locally with a protocol error that never reaches the server, whereas OpenJDK sends the query after `*` for the server to reject, and error messages can differ.
- **HTTP/2 `:authority` header**: unjw excludes URI user information on every supported `HttpClient` release, whereas OpenJDK 11.0.30 sends it on Java 11.
- **File-based HTTP body publishers and handlers (`BodyPublishers.ofFile`, `BodyHandlers.ofFile`, `BodySubscribers.ofFile`, `BodyHandlers.ofFileDownload`)**: Paths and destination directories must reside on a WASI preopen; custom filesystem providers for `BodyHandlers.ofFileDownload` are in progress.

## JSON Processing and XML in binary archives

- Some JSON-P provider override paths remain in progress.
- By default, `javax.json` references resolve to `jakarta.json` (unless `--disable-javax-to-jakarta` is used); with this mapping enabled, `javax.json.provider` and `javax.json.JsonConfig.keyStrategy` act as fallbacks when the corresponding `jakarta.json` setting is absent.
- `DocumentBuilderFactory`: stores the legacy JAXP `schemaLanguage` attribute, but full DTD validation and schema selection via this attribute remain open (only `setSchema` provides local XSD validation).
- Schema-based attribute defaults and types (outside the validated DOM root path) and the remaining JAXP factories and configuration remain in progress.
- Missing required attributes emit one validation callback per attribute per element in `DocumentBuilder`, `Validator`, and `ValidatorHandler` (including the Java 11 profile), intentionally avoiding OpenJDK 11's duplicate callback.
- Schema validation (`DocumentBuilder`, `Validator`, `ValidatorHandler`): diagnostic wording, diagnostic count per violation, callback timing, locations (which entity expansion can affect), and exception causes may differ from OpenJDK; `Validator.validate` and `ValidatorHandler` buffer input (`ValidatorHandler` retains the event tree until document completion) and deliver SAX and StAX output after validation.
- `DocumentBuilder` and SAX do not open external system IDs or trigger host fetches automatically when `EntityResolver`/`EntityResolver2` is absent or returns `null`, leaving external subsets unloaded; in SAX, external entity character callbacks may also differ from OpenJDK.
- Entity expansion is bounded by fixed runtime limits of 64 nested references, 64,000 references, and 16 MiB of cumulative replacement text (applied across internal and external subsets for general and parameter entities, and per internal subset for default/fixed attribute expansion shared by DOM, synchronous LS, and validating SAX CDATA attributes, which also rejects external references without fetching them); resolver-supplied character and byte streams share a 16 MiB per-parse limit (counting character input as UTF-16).
- `DocumentBuilder` expands entity content before building the DOM tree, so resolver callbacks may run before `fastxml` reports an earlier document syntax error.
- During DOM copy `UserDataHandler` callbacks, editing a nonempty shared child list and subsequent mutations of children whose owner changed while still linked to the source remain unverified.
- `DOMImplementationRegistry`: does not discover providers from the system property or service descriptors.
- `DOMImplementationLS`: local file access uses the filesystem mounts; decoding can read ahead, so the exact number of bytes consumed can differ from OpenJDK; close failures retain the Java exception directly while OpenJDK wraps them in an internal Xerces exception; HTTP PUT serialization sets PUT without reading the response; and full schema validation is incomplete.
- `Validator.validate` (`DOMResult`): for an explicit `xs:ID` attribute, returns an ID attribute for both a fresh result and a separate destination document (ID lookup succeeds in the fresh result and fails in the separate destination document), whereas OpenJDK 8, 11, 17, 21, and 25 raise `NOT_FOUND_ERR` in both cases.
- `Validator.validate` (`XMLEventReader`): on a nested element, advances the event reader to the next sibling where tested OpenJDK versions (8, 11, 17, 21, 25) threw `SAXException`.
- For XSD references, unjw consults `LSResourceResolver` first. Automatic retrieval requires both JAXP external schema access and guest permissions. Remote JARs are excluded. The `EntityResolver2` adapter does not retrieve missing DTDs. Entity limits remain in force.
- unjw accepts valid [DOM ID output and StAX subtrees](ISSUES_OpenJDK.md#validation-dom-stax) that the tested OpenJDK releases reject.
- `SchemaFactory` provider selection: named provider selection uses the build-time class set; a custom class loader cannot load a new implementation at runtime.
- SAX: XML Schema validation configured directly on the SAX parser and diagnostic localization remain incomplete; `fastxml` checks namespace well-formedness in both namespace modes.
- EBCDIC XML encoding (`CP037`, `CP500`, `CP1047`): support is local to XML byte input in SAX and StAX.
- StAX (`XMLInputFactory` / `XMLStreamReader`): byte offsets, relative system ID resolution, DTD and entity events, and additional factory properties are in progress.
- StAX (`StreamSource`): a system ID alone is insufficient; input must be backed by bytes or characters.
- StAX (`XMLEventReader`): `XMLReporter` and `XMLResolver` settings are retained on the reader, but parser warnings and external entities do not invoke them yet.
- StAX (`XMLOutputFactory`): creating stream or event writers from a `StreamResult` with a system ID alone is unsupported (requires a `Writer` or `OutputStream`); automatic namespace repair, namespace context lookup, and translation of underlying write failures to `XMLStreamException` remain incomplete.
- XSLT (`TransformerFactory`): file access uses guest mounts and the factory's external stylesheet policy; mounted JAR and HTTP resource reads are subject to JAXP and runtime permissions; remote JARs remain disabled even when JAXP allows HTTP; and some complex match patterns remain in progress.

## Cryptography and TLS in binary archives

- On macOS, caller-managed TLS records (`SSLEngine` and TLS layered on an existing Java socket) allow TLS 1.2 only. A TLS 1.3-only handshake fails with `SSLHandshakeException`. Direct Network.framework connections can negotiate TLS 1.3.
- Clients with endpoint verification can use Schannel on Windows and Secure Transport on macOS for caller-managed records. A built-in trust manager with explicit anchors supplies a snapshot at SSLContext initialization. Empty stores reject the handshake. Windows requires the validated chain to end at a supplied anchor, so an alternate path terminating at another root is rejected. The jdkCA condition applies only to platform trust. Custom Java callbacks and client identities remain on the JSSE callback path. A native TLS 1.2 session that requires key exchange checks must provide the ECDHE group and handshake signature. A resumed session without that message, or a direct Network.framework connection without those details, can be rejected by Java policy. TLS 1.3 does not use this message.
- Direct HTTPS and secure WebSocket connections with default trust or explicit built-in trust anchors can request TLS 1.3 exclusively through Schannel or Network.framework. Connection reuse requires the same trust snapshot. For custom anchors, Network.framework checks the original hostname even when connecting to a preselected IP address. HTTP CONNECT tunnels use the existing socket, so the macOS TLS 1.2 limit applies. On macOS, a negotiated cipher outside an explicit suite list aborts the request before any HTTP data is sent. Network.framework manages TCP buffer sizes and enforces the requested source address. The OS verifies the peer before Java algorithm restrictions are checked. Java certificate objects are created on demand.
- During migration the Java host still links OpenSSL on Windows and macOS. Custom managers, explicit cipher configurations and server handshakes can still use it. A failed native handshake is never retried through OpenSSL.
- Built-in `MessageDigest`, XML digests, HMAC and random bytes use Windows BCrypt, macOS CommonCrypto or Linux OpenSSL. Available algorithms depend on the OS provider. For example, the macOS implementation supports SHA-224 and SHA-256 but does not expose SHA-512/224 or SHA-3. An unavailable built-in digest results in `NoSuchAlgorithmException`. Applications can still explicitly select a custom provider. The full CLI still needs OpenSSL for other operations.
- PBKDF2 in SecretKeyFactory and Kerberos uses the same OS provider as HMAC. Windows and macOS use native AES ECB and CBC with shared Java padding checks. CTR, CFB, CFB8 and OFB use BCrypt on Windows and CommonCrypto on macOS. Windows AES-GCM accepts a 12-byte IV and tags from 12 through 16 bytes. macOS AES-GCM uses CryptoKit with a 128-bit tag and an IV of at least 12 bytes. Other parameter sizes are rejected during initialization. Both encryption and decryption buffer updates until `doFinal`, so the entire message and associated data must fit in memory. Authentication failures never return tentative plaintext.
- On Windows and macOS, built-in Java signatures use the OS for RSA, RSA-PSS and ECDSA. macOS also uses CryptoKit for Ed25519 and its EdDSA alias. Windows EdDSA and both platforms’ DSA, Ed448 and SHA-3 signatures report `NoSuchAlgorithmException`. XML signatures use the same OS providers and reject DSA. This limitation applies to the built-in implementations.
- On Windows and macOS, PKCS#12 uses OS digests and HMAC for integrity and PBES2 with PBKDF2 and AES-CBC for encrypted contents. The writer uses AES-256 and HMAC-SHA256. Legacy RC2 and triple-DES bags cannot be decrypted on these platforms. Loading with a null password skips MAC verification and encrypted certificate contents. An empty password is still checked. See the [OpenJDK exchange test](../tests/native-pkcs12.py).
- Servlet listeners on Windows and macOS require the exact DER certificate of a preinstalled server identity. They reject `--tls-key`. Only the explicit `--tls-client-ca` bundle authorizes client certificates. Without a certificate, public routes remain accessible. An untrusted certificate terminates the connection.
- The read-only `UNJW-Signing` keystore requires a standalone Java command with an explicit `--signing-key ALIAS=CERTIFICATE.der` for each identity. It exposes only the selected leaf certificates and opaque signing keys. Use null passwords for load and retrieval. Windows uses the current user's MY store and NCrypt. macOS uses Keychain. Configuration files cannot grant access. The store is disabled on Linux, in web deployments and when no identities are selected.

- Built-in `Sasl`: limited to `EXTERNAL`, `PLAIN`, and `CRAM-MD5` on clients and `CRAM-MD5` on servers; `jdk.sasl.disabledMechanisms` is read only on the first call to the built-in factories or factory enumeration and must be set beforehand.
- JGSS input: only initial context token header framing is checked (`DEFECTIVE_TOKEN` / `BAD_MECH`); a recognized header does not establish a security context, and credential acquisition, authenticated exchange, and message protection remain unimplemented.
- Kerberos keytabs: only a subset of Kerberos configuration (`[libdefaults]` settings `default_keytab_name` and `allow_weak_crypto`, explicit file paths, and `user.home/krb5.keytab`) is supported. Explicit configuration and keytab paths always resolve within WASI guest mounts. When no explicit configuration or guest `java.home` configuration is present, a guest mount covering `/etc/krb5.conf` takes precedence. Unix hosts supply that one system file only when the path is unmapped. This does not expose host keytabs or configuration includes.
- `KeyTab.getKeys`: retains no key cache and reads the current file on each call; if reading or parsing fails, it returns an empty result even after a prior successful read, intentionally differing from the Java 25 fallback recommendation (updates must be installed by atomically replacing the file).
- OpenSSL build requirement: building the CLI requires development headers and libraries for OpenSSL 1.1.1 or later.
- `javax.crypto.Cipher` and `SecretKeyFactory`: built-in cipher support is limited to AES (ECB and CBC with `NoPadding` or `PKCS5Padding`; CTR, CFB, CFB8, OFB, and GCM with `NoPadding`) and explicitly constructed `NullCipher`; application providers can supply additional `CipherSpi` implementations. Built-in `SecretKeyFactory` support (DES, DESede, PBE, PBKDF2) does not imply cipher support.
- `EncryptedPrivateKeyInfo` handles numeric algorithm identifiers. Each base-128 subidentifier, including the combined first two arcs, must fit a signed 32-bit integer. The [OID comparison](../tests/fixtures/EncryptedOidProbe.java) covers multi-byte subidentifiers and malformed DER.
- `KeyPairGenerator` and `KeyFactory` use the built-in OpenSSL algorithms by default. Select a guest service explicitly with a provider object or a registered provider name. Automatic failover between providers is incomplete.
- `KeyStore.Builder` accepts an initialized store or a file on a WASI guest mount. File factories recognize JKS and PKCS#12. Builders load on first use and cache the store or the failure. PKCS#12 persistence of secret-key entries remains unavailable.
- Application providers can implement `AlgorithmParametersSpi` and `AlgorithmParameterGeneratorSpi`. The built-in SUN DSA and SunJCE Diffie-Hellman services use OpenSSL for parameter generation and DER encoding. Other parameter generators require an application provider.
- DH and DSA parameter generation and DSA key generation use OpenSSL randomness even when the caller supplies a `SecureRandom`. OpenSSL chooses the seed length independently of `DSAGenParameterSpec.getSeedLength()`. The DSA key generator checks caller-supplied domains with OpenSSL before use. Platform provider policies may restrict which sizes and domains are accepted.
- X.509 certificate selection includes public key encodings, algorithm OIDs, extended key usage, private key validity and policies. Subject alternative names, name constraints and path-to-name checks remain incomplete.
- Application PKIX checkers run from issuer to target after OpenSSL validation. An application checker cannot override a critical extension rejected by OpenSSL. The revocation checker API is incomplete.
- `KeyAgreement` selects a provider at lookup time. SunJCE implements two-party DH. SunEC implements ECDH and, from Java 11, XDH, X25519 and X448. ECDH uses CNG on Windows and Security on macOS. Windows DH uses BCrypt for key agreement and key pair generation up to 4096 bits. The OS chooses the private exponent length and random source. Explicit exponent lengths and caller-supplied random sources for key generation are unsupported. CryptoKit handles X25519 on macOS. The built-in provider omits XDH on Windows, finite-field DH generation and agreement on macOS, and X448 on both platforms. The Windows and macOS built-ins reject DSA key-pair generation and fresh DH or DSA domain generation at lookup with `NoSuchAlgorithmException`. Key factories and encoded algorithm parameters remain available. Linux uses platform OpenSSL. They accept the parameters supplied by the keys. Explicit parameter overrides, intermediate DH phases and deferred selection by key are unsupported. The string overload of `generateSecret` supports `TlsPremasterSecret` and, on Java 25, `Generic`.
- JSSE handshake listeners: run synchronously in the guest.
- [Platform SPI lookup](../tests/fixtures/JsseBuiltinSelectionProbe.java) supports PKCS12 key stores and the SunJSSE SunX509 and NewSunX509 key manager factories, PKIX trust manager factory and TLS context. Each `Provider.Service.newInstance(null)` creates a separate engine.
- Native `KeyManagerFactory` requires a key store and password. NewSunX509 accepts one password-protected builder via `KeyStoreBuilderParameters`. Loading multiple stores and selecting a different password for each alias remain unsupported.
- The native TLS context accepts `null` and the default `new SecureRandom()`. OpenSSL supplies the handshake randomness. A custom random provider requires a compatible JSSE provider.
- The [bundled algorithm restrictions](../src/runtime_cli/archive/language/security/defaults.rs) share defaults across releases. On Java 8 and 11 the named curve list is resolved when constraints are evaluated. Property reads preserve the original include clause.
- `jdk.tls.disabledAlgorithms` uses OpenJDK 25 wildcard matching for all Java targets. Patterns start with `TLS_` and match the entire cipher suite name. Only `*` is special. Literal fragments are case sensitive. In [the handshake probe](../tests/compare-tls-disabled.sh), `TLS_AES_*` blocks both TLS 1.3 AES suites even on the Java 21 target. OpenJDK 21.0.2 ignored this pattern. Explicit protocol and cipher selections remain subject to these limits. Unsupported TLS restrictions fail the handshake. Full JDK security files can contain such restrictions.
- For `jdk.certpath.disabledAlgorithms`, `jdkCA` applies to paths anchored in the default OS trust store. Explicitly supplied anchors are excluded. The same root can therefore yield different results depending on how it was selected. See [certificate policy tests](../tests/compare-certificate-limits.sh).
- `jdk.jar.disabledAlgorithms` can remove signers from a compiled class's code source and from entries read via `JarFile` or `JarInputStream`. The compiler keeps authenticated algorithm identifiers, key sizes and recognized EC curve identifiers alongside the certificate chains. Each signer is evaluated independently. If all are disabled the entry is unsigned. A change to the restrictions affects newly verified archives and leaves previously created protection domains intact. Regenerate older Wasm files to include this evidence. Restrictions can only narrow the set of signers accepted at conversion. They cannot restore signatures discarded by the compiler. See [signed JAR tests](../tests/compare-jar-limits.sh).
- For signed JARs, unjw applies the [RFC 3161](https://www.rfc-editor.org/rfc/rfc3161.html) timestamp to `denyAfter` only when its SHA-256, SHA-384 or SHA-512 imprint matches the signature and the runtime OS trust store accepts the timestamp authority. On Windows and macOS, a timestamp requires one signer with the critical time-stamping EKU, SHA-256/384/512 signed attributes and a signer-only ESS identifier. Additional ESS chain or issuer constraints are unsupported. Missing, future or unverified tokens and older Wasm metadata use the current UTC date. See [OpenJDK](https://github.com/openjdk/jdk/blob/jdk-25-ga/src/java.base/share/conf/security/java.security#L565-L576).
- <a id="tls-trust"></a>`SSLContext`: built-in client and server engines support only TLS 1.2 and 1.3; enabled and supported cipher suites reflect the platform OpenSSL provider, and default trust verification (`SSLContext.getDefault()`, `getInstance("Default")`, or a `null` trust manager array) uses the host's trust configuration. unjw ships no CA bundle.
  - Windows uses the current user's certificate chain engine and SSL policy, including inherited machine roots. macOS uses Security.framework with the SSL policy for the peer's role. Both restrict network retrieval during chain building. OpenSSL checks the approved path and applies the configured endpoint checks. An OS rejection ends verification.
  - Linux and other hosts use OpenSSL's default CA file and directory. Windows and macOS ignore `SSL_CERT_FILE` and `SSL_CERT_DIR` when selecting the default trust store. Explicit application trust managers and trust anchors take precedence.
  - `getAcceptedIssuers()` lists Windows ROOT certificates, macOS anchor certificates or loaded OpenSSL certificates. This list need not reflect every local policy decision. unjw does not automatically load a host JDK's `cacerts`.
- `HttpClient` `SSLParameters`: omits the signature scheme and named group arrays.
- `AlgorithmConstraints` callbacks in compiled archives: older Wasm artifacts must be recompiled to export and enable the constraint callbacks for `HttpClient` and TLS key/certificate checks.
- `AlgorithmConstraints` for TLS: signature key type checks pass `null`; certificate signatures other than RSASSA-PSS pass `null` parameters; hybrid key shares are outside the `SSLEngine` ephemeral key share check; and TLS 1.2 DHE clients compare the peer's modulus and generator against allowed groups before publishing a new session, which can reject a peer that OpenJDK accepts when advertised parameters are filtered while all public keys are allowed.
- `AlgorithmConstraints` on constrained `SSLSocket` (TLS 1.2 sockets and TLS client connections) and `HttpClient`: the key check runs after OpenSSL finishes negotiation and before publishing the session or sending application data, so the remote peer may observe a completed handshake followed by a closed connection.
- `CertPathTrustManagerParameters` PKIX builder: candidate path search stops after 100,000 search steps, and callback counts and candidate ordering can differ from OpenJDK.
- TLS 1.2 server certificate signature check: an unjw server rejects a handshake where an OpenJDK 21 or 25 client offers only RSA-PSS SHA-256 against a self-signed `SHA384withRSA` certificate. The OpenJDK client sends the same one-element list in both `signature_algorithms` and `signature_algorithms_cert`. [OpenSSL 3.0.13](https://github.com/openssl/openssl/blob/openssl-3.0.13/ssl/t1_lib.c#L2921-L2937) checks the certificate signature against the second list even with a single self-signed certificate. The handshake succeeds when the client also lists `rsa_pkcs1_sha384` or when the same RSA key is certified with RSA-PSS SHA-256. unjw retains OpenSSL’s certificate selection. The OpenJDK SunX509 server accepts both OpenJDK and unjw clients in the original case. [The loopback test](../tests/compare-tls-records.sh) with `--certificate-signatures` also checks that all three combinations reject disjoint handshake signature schemes.
- `SNIHostName.createSNIMatcher`: uses the shared Java pattern engine for case-insensitive whole-name matching, including internationalized names. Legacy modules without a target release use Java 25 character tables.
- `getHandshakeSession()` during TLS 1.2 ALPN selection: OpenSSL runs the TLS 1.2 ALPN callback earlier in the handshake than OpenJDK, so the cipher suite remains unset until OpenSSL selects one if several suites are possible at that point.
- `CertPathValidator` (`PKIX`): network revocation retrieval and indirect and delta CRLs are in progress.
- `X509ExtendedKeyManager` / `X509KeyManager`: opaque provider keys are in progress.
- `Socket.bind`: a null bind address currently selects the IPv4 wildcard, and explicit binds require a matching peer address family.
- `SSLSocketFactory`: nested TLS and adapters for custom socket transports are in progress.
- TLS maximum packet size (`HttpClient`, `SSLEngine`, `SSLSocket`): a nonzero limit reserves 85 bytes for record overhead before cipher negotiation and clamps the plaintext fragment to 512–16,384 bytes; very small limits are best effort, and record boundaries can differ from OpenJDK.
- DTLS is not implemented (the `SSLParameters` retransmission preference applies only to DTLS).
- `Security` providers: the built-in provider set is smaller than OpenJDK's, and native engines do not all consult the deployment's provider list when choosing a default implementation.
- Native XML signing and `XMLSignatureFactory`: arbitrary XML object marshaling and custom URI dereferencer dispatch are not yet supported; creating a parameter object does not guarantee execution-time support for the transform or signature, and external references, additional transforms, and custom XML structures in `KeyInfo` are in progress.
- `BigInteger` and the unscaled value of `BigDecimal` share the Rust `num_bigint::BigInt` representation. Key components and certificate serial numbers are converted at the OpenSSL provider boundary.
- For prime generation at 100 bits or more, unjw uses independent Miller–Rabin rounds in place of OpenJDK’s additional Lucas test. These rounds use host entropy without advancing the caller’s Java `Random`. The independent test also applies to `isProbablePrime` for positive certainty and to `nextProbablePrime`, with 64 rounds up to 2048 bits and 128 above that size for candidates requiring probabilistic testing. Results can differ from OpenJDK.
- `BigInteger.parallelMultiply` (Java 21 and 25) uses the same Rust multiplication as `multiply` without scheduling additional tasks.
- JNDI / LDAP: there is no built-in LDAP network client or StartTLS provider, full directory continuation support remains pending, and naming provider lookup remains in progress.

## JDBC

- Complete database access is in progress.

### Disconnected row sets

- For schema, catalog, table and column names, the writer checks [driver keywords](https://docs.oracle.com/en/java/javase/26/docs/api/java.sql/java/sql/DatabaseMetaData.html#getSQLKeywords()) and SQL:2003 reserved words case-insensitively. It quotes matching names with the JDBC identifier delimiter and preserves the supplied spelling. Specify the exact stored case for reserved identifiers. Quoted and unquoted names may refer to different objects. Unsupported quoting or invalid identifiers fail before preparing the statement.

- `SyncResolver.setResolvedValue(int, Object)` accepts a non-null local or database value for an outstanding column of a uniquely matched update or delete conflict. The final choice triggers an immediate parameterized UPDATE. The column-name overload raises `SQLException`. For insert conflicts, `getConflictValue` returns `null` for each valid column index or name, even for a duplicate key. The database checks the full key during INSERT. No preliminary table scan or second lookup is made. Insert conflicts and missing or ambiguous rows have no writable snapshot.
- OpenJDK 25 uses a key lookup and ignores the affected row count during resolution. unjw compares every captured database column, including nulls, in the UPDATE itself. A count other than one triggers rollback and `SQLException`. The final choice stays pending. Fetch a fresh snapshot if the row changed. A driver that counts only changed rows can also report zero for a no-op.
- Resolution on a borrowed connection in manual commit mode requires a JDBC savepoint. Failure to create one stops the write. Success leaves the caller in charge of committing. A failed update rolls back to that savepoint. With auto-commit enabled, resolution uses a short transaction and avoids re-enabling auto-commit after a failed rollback. [H2 and HSQLDB regression test](../tests/check-rowset-jdbc.sh).
- `WebRowSet` XML: stages documents in memory, rejects DTDs, and does not load remote schemas.
- `WebRowSet` XML reader: resolves classes using the bootstrap loader and rejects application-only classes with `SQLException`.
- Disconnected row set connection lookup: JNDI data sources are unsupported.

## Preferences

- `Preferences` paths resolve inside WASI mounts; when the corresponding home property is absent, relative paths resolve under a mounted guest working directory, and without an accessible location the tree stays in memory.
- `Preferences` XML import uses the standard DTD locally and rejects custom DTDs and internal subsets.
- `Preferences` XML parse errors do not reproduce the JDK parser's detailed messages or source positions.

## Files in WASI mounts

- `java.io.File` and default `java.nio.file` operations use Unix-style guest paths (with relative paths defaulting to `/`) and are confined to preopened WASI directories; `File.getCanonicalPath()` and `getCanonicalFile()` resolve guest paths and throw `IOException` if a symlink escapes a preopened directory.
- At startup `java.home` defaults to the user's configuration directory, normally `~/.config/unjw` on Linux. An absolute `XDG_CONFIG_HOME` takes precedence. macOS uses `~/Library/Application Support/unjw` and Windows uses `%APPDATA%\unjw`. The property can reveal the host account path. With no usable base directory the default is unset. An explicit `-Djava.home` takes precedence. This grants no additional filesystem access and leaves the default Preferences storage location unchanged. Bundled properties are internal defaults and do not appear as files.
- `FileSystem.getFileStores()` exposes one store per distinct WASI preopen mount and is empty when no directories are preopened.
- Default-provider permission and capacity queries, `Path.toRealPath`, `Files.getFileStore`, `Files.getOwner`/`setOwner`, `PosixFileAttributes`/`PosixFileAttributeView`, `DosFileAttributeView`, `UserDefinedFileAttributeView`, `Files.move`, and `Files.copy` are limited to Linux hosts within WASI preopens; `DosFileAttributeView` requires host filesystem support for `user.DOSATTRIB` extended attributes, and `Files.setOwner` requires write access to the preopen and host OS permission.
- On Linux, the default provider returns `null` for `AclFileAttributeView` and the file store reports no ACL support; ACL views require a custom provider.
- `WatchService` and `Path.register` use inotify on Linux and periodic directory snapshots elsewhere. Both use WASI preopens. Polling can miss changes between scans and edits that preserve the modification timestamp. Windows uses a two-second interval. Other polling hosts default to ten seconds on profiles 8 and 11 and two seconds on later profiles. Profiles through 17 honor sensitivity hints on those hosts. Empty Java waits yield in 1 ms intervals. On profile 25 only newly compiled Wasm reads `jdk.nio.file.WatchService.maxEventsPerPoll` on first key registration, while previously compiled Wasm retains the default limit of `512` events before reporting `OVERFLOW`.
- [FileSystem.getPathMatcher()](../src/runtime_cli/archive/filesystem/matcher.rs) uses the shared Java pattern engine for `regex:` and translates `glob:` separately before matching.
- The read-only JRT provider (Java 11+) resolves paths only against the application's virtual resource table (`/modules/...`, even on Java 11) without searching the host JDK or loading another runtime image from `java.home`; virtual resources have no host image timestamps or compressed image entries (timestamps use the Unix epoch, `compressedSize` is `0`, and file keys use canonical virtual names).
- `FileSystem.getUserPrincipalLookupService()`, `Files.getOwner`, and POSIX group resolution do not query the host account database; named principals (unlike numeric IDs and `OWNER@`, `GROUP@`, `EVERYONE@`) resolve only from the guest's `/etc/passwd` and `/etc/group` within WASI mounts, falling back to numeric IDs when unmapped, and previously compiled Wasm using the original owner and group imports lacks the `file-principal-set` distinction between unmapped IDs and permission errors.
- ZipFS uses the archive directory for scratch space. Both output streams and writable seekable channels move to disk above 10 MiB per entry. Set `useTempFile=true` to use disk from the start. Unlike OpenJDK's memory-backed seekable channels, large seekable writes also require temporary storage. unjw unlinks the scratch file before writing entry data. Sealing a large entry can require space for both uncompressed and compressed contents. A denied scratch operation fails the write.
- ZipFS honors `accessMode=readOnly` and `accessMode=readWrite` on the Java 25 profile. A read-only mount cannot request creation. Older profiles ignore this option. The Java 8 profile accepts `READ` with `WRITE` or `APPEND` as later versions do.
- With `enablePosixFileAttributes`, ZipFS stores owner and group changes in memory until the mount closes. Updating both keeps the directory listing intact, including [a directory with one child](ISSUES_OpenJDK.md#zip-principal-listing). Neither operation changes the host file's owner or group.
- ZipFS accepts local ZIP and JAR files under WASI directory permissions. Remote JARs remain unsupported. New archives require exclusive creation. Updating an existing archive on close requires room for a temporary file and permission to replace the original in its directory. Multi-release views remain read-only. On the Java 8 profile, unjw omits the diagnostic stack trace for invalid `encoding` options, permits seeking on entry channels and uses the newer URI round trip for archive paths containing spaces.
- `Files.probeContentType` accesses the guest's `user.home/.mime.types` only through WASI preopens; on Linux Java 8 targets, optional `libgio-2.0.so.0` probing applies only to existing regular files under WASI preopens, passes only the basename and up to 16 KiB of data, and depends on the installed MIME database (falling back to extension tables if unavailable).
- `Class.getProtectionDomain()` / `CodeSource`: application classes use logical `unjw:` locations; timestamp authority processing, code source URL stream handlers, and Java permission policies remain in progress.
- `java.security.Provider`: discovery of built-in providers and registration through legacy property strings remain in progress.
- `Calendar.Builder` (Buddhist and Japanese calendars): historical era boundaries, era-specific field limits, and arithmetic still need work.
- `Calendar` subclasses and built-in instances: factory-created built-in instances keep field and flag arrays in native storage; reflective access to that storage and subclasses that replace the arrays with `null` or change their length remain unverified.
- `Calendar.getDisplayName` and `getDisplayNames`: the concrete map class and iteration order can differ from OpenJDK.
- `Year`, `YearMonth`, and `MonthDay`: support for custom formatters and temporal queries remains incomplete.
- `ZoneId.getDisplayName`: bundled name tables cover 25 locale tags per release using generic names for six text styles; missing languages fall back to English, and offsets and zones without a matching name use the ID.
- `ZoneRules`: `getStandardOffset`, `getDaylightSavings`, and `isDaylightSavings` estimate the standard offset from nearby seasonal transitions in TZif data, so historical changes to the base offset can differ from OpenJDK.
- Time-zone database and custom zone providers: bundled time-zone database revisions may differ from the installed JDK; provider registration is explicit, while service discovery and some custom-zone conversions remain open.
- `HijrahDate` / `HijrahChronology`: separately configured variants are unsupported; only the default Umm al-Qura calendar (AH 1300–1600) is supported.
- `DateTimeFormatter`: long time-zone names remain incomplete; partial-date `DateTimeException` field-name order can differ from OpenJDK's map iteration order; and `parse` with application-defined `Chronology` providers uses the JDK 21 cause message when parsing text fields across all target JDK profiles.
- `ConstantDescs` and boxed constant descriptor values: bootstrap method handles, dynamic `null` and boolean constants, and boxed types requiring dynamic constant descriptors (other than `int`, `long`, `float`, `double`, and `String`) remain unsupported.
- Class-File API (`CodeBuilder`): class generation and modification remain in progress.

## Java compiler APIs

- `JavacTask`: `analyze()`, `getElements()` and `getTypes()` expose the declaration model. Method bodies are compiled during generation. Tree APIs and task listeners are outside this subset.
- `JavacTask.generate()`, `CompilationTask.call()` and `JavaCompiler.run` can write JNI headers for native methods and `java.lang.annotation.Native` fields. Use a writable preopened directory for `-h` or `StandardLocation.NATIVE_HEADER_OUTPUT`. Headers use constants declared in the class. Inherited constants and custom file manager header streams are not covered.
- Annotation processing: archive conversion never starts annotation processors; automatic compiler rounds and all diagnostic warnings are not covered, and integration of language model objects into annotation processing remains in progress.
- `JavaCompiler.run` and `JavaCompiler.getTask`: dependency JARs (`run`) and classfile output require WASI preopened directories (unless `getTask` uses a supplied file manager's class output streams); input lookup through custom file managers, annotation processing, and full language and platform API coverage are in progress.
- `StandardJavaFileManager`: limited to supported `Path` objects and WASI preopened directories; `SYSTEM_MODULES` (`jrt:` URIs on Java 11+) serves module descriptors and virtual classfiles only for registered runtime classes.
- Standard types and platform metadata: full generic signatures, standard API coverage in Rust runtime declarations, and complete platform type metadata are in progress.
- Named module compilation (Java 11+): multiple source modules in one task are in progress (only a single named module per task is compiled).
- Repeatable annotations: unjw reports a compile error when a single repeatable annotation is used alongside multiple explicit annotations of its container (as required by the JLS), whereas OpenJDK 25.0.2 accepted this combination.
- Type-use annotations: reflection through `AnnotatedType` is in progress.
- Intersection-type casts: serialization and deserialization of lambdas and method references cast to an intersection are in progress.
- `var` local declarations (Java 11+): type inference covers only supported standalone initializers in blocks and basic `for` loops; generic inference is in progress.
- Definite assignment: tracking across exception handlers is limited to supported exception handlers.
- Conditional operator (`? :`): full intersection-type inference and functional-interface specificity are in progress.
- Compound assignments: compound assignments to type variables are in progress.
- Generics: full checking of type argument bounds and capture conversion is in progress; for generic method and constructor calls, anonymous class creation, inference across interdependent arguments, and full least upper bounds also remain in progress.
- Method references and functional expressions: generic abstract methods and full overload specificity remain in progress.
- Lambda expressions: full definite assignment and overload inference remain in progress.
- Compact source files: implicit classes get file-derived binary names and can only be looked up by binary name.
- Member and inner classes: parameterized enclosing types remain in progress.
- Type-name resolution: automatic modules, full type checking, and annotation processing remain in progress.
- Field binding: expression attribution and constant folding remain in progress.
- Method binding: generic inference and target typing of poly expressions remain in progress.
- Constructor binding: complete constructor body validation remains in progress.
- Exception checking: coverage of platform method declarations and generic exception inference is in progress.
- Records: propagation of record-component annotations remains in progress.
- Pattern matching and switch exhaustiveness: generic hierarchy exhaustiveness remains in progress.
- Blocking channel and `Files` adapter interruption: cross-thread interruption covers cooperative guest waits only.
- `File.list`, `File.listFiles`, `FileOutputStream`, and `PrintStream` (`String` and `File` constructors): restricted to the WASI directory capabilities of the store.

## Formatting and localization

- `Formatter` supports [date and time conversions](../tests/compare-formatter-dates.sh) with `Date` and epoch milliseconds (`long`), including the default logging `SimpleFormatter` format. `Calendar` and `TemporalAccessor` arguments remain unsupported.
- `java.locale.providers`: provider priorities after `CLDR`, parent-locale lookup, and combined available-locale lists remain in progress.
- `Collator`: custom rule strings and element iterators remain in progress.
- `java.util.logging` file handlers append and rotate within WASI preopened directories.
  `LogManager` reads an explicit `java.util.logging.config.file` first. Otherwise it
  looks under the guest's `java.home` for `lib/logging.properties` on Java 8 or
  `conf/logging.properties` on later versions. An absent override selects the
  built-in settings. An empty file replaces them. Invalid logger levels are ignored
  without OpenJDK’s diagnostic on standard error. Custom log managers and some
  configuration properties remain unsupported.
- Command-line argument parsing (Java 21 and 25 tool launcher): argument files expand through WASI preopened directories.
- `ResourceBundle` reloading: the embedded archive retains the contents selected at compile time.
- `ResourceBundleControlProvider` (Java 8): loading Java 8 installed extensions remains unsupported.
- `ResourceBundle` cache: concurrent or recursive candidate construction runs under the cooperative scheduler; concurrent publication across multiple CPUs remains unverified.
- `ResourceBundle` does not ship JDK-internal bundles, including those accessible
  from the class path in OpenJDK 8. For Java 11 and later, the [internal bundle
  comparison](../tests/compare-internal-bundles.sh) covers failed lookups of eight
  families, including the release-specific cause and negative cache behavior.
- `Properties`: the separate object-stream format is in progress.
- `Map.of`, `Map.ofEntries`, and `Map.copyOf`: Java object serialization is in progress.
- Array identity hashes: can collide for arrays of the same length.

## jdk.unsupported

- `com.sun.nio.file`: Only Windows accepts recursive `FILE_TREE` registration in newly compiled archives. Directory scans skip traversal through child symlinks.
- `sun.misc.Signal` uses Linux guest signal numbers. A standalone Unix command can receive `USR1` and `USR2` after explicit registration. The OS handler records pending signals and the cooperative scheduler starts a guest daemon for each delivery. Multiple pending instances of the same signal may coalesce. While registered, the scheduler polls for pending signals every 256 loop checks and on scheduler turns. Parking is limited to 20 ms per wait. A blocking host operation can delay delivery. `Signal.raise` stays inside the guest. HTTP server deployments and other signal names do not change host signal dispositions.
- Registration fails for `QUIT`, `ILL`, `FPE`, `KILL`, `SEGV` and `STOP`. The guest permits `USR1` even on the Java 8 target, following OpenJDK 11 and later. The [registration and delivery probe](../tests/compare-host-signal.sh) covers Linux x86-64. The [Servlet probe](../tests/compare-servlet-signal.sh) checks that both caught and ignored signal masks remain unchanged.
- `Unsafe` layout and memory model: layout constants describe a 64-bit guest with compressed references; non-aligned numeric views use little-endian byte offsets into primitive array storage; instance and static field offsets are opaque tokens scoped to the singleton; fences rely on cooperative guest scheduling. The [ordering probe](../tests/fixtures/UnsafeOrderingProbe.java) checks two-way publication through ordered stores and volatile reads. It does not establish ordering across physical CPUs.
- `Unsafe.shouldBeInitialized` (Java 8, 11, 17, 21): only tracks guest initialization state for linked application classes and returns `false` for primitives, arrays, and runtime types without guest initialization state.
- `Unsafe` off-heap memory (`allocateMemory`, `reallocateMemory`, `freeMemory`): operates on WasmGC byte arrays limited to signed 32-bit lengths, checks guest addresses against live allocations before use, does not expose host pointers, and does not treat mapped regions or direct buffers outside the arena registry as general-purpose `Unsafe` addresses.
- `Unsafe.invokeCleaner`: when detaching an owning direct buffer, outstanding views retain their storage until collection and immediate OS unmapping is not guaranteed.
- `Unsafe.allocateInstance`: availability for runtime-defined and platform classes depends on linked metadata (missing class indices follow the instantiation failure path).
- `sun.reflect.ReflectionFactory.newConstructorForSerialization`: only supports linked application classes; runtime-defined classes and platform classes beyond `Object` are outside this path.
- `sun.reflect.ReflectionFactory.defaultReadObjectForSerialization` and `defaultWriteObjectForSerialization` (Java 25 target): do not cover runtime-defined or platform classes.
