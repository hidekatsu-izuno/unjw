<!-- SPDX-License-Identifier: Apache-2.0 -->
# Supplemental JUnit 5 tests

The tests in this Maven module are original work under the [Apache License 2.0](LICENSE).
Run them with JDK 25 from the repository root.

```sh
tools/low-load mvn -f java/pom.xml -pl others test
tools/low-load mvn -f java/pom.xml -pl others test -Dtest=JdbcReadTest,JdbcMutationTest
```

## Focused regression checks

Run the transition and failure cases on JDK 25 with these commands. The
comparison scripts also require a current `target/debug/unjw`.

```sh
tools/low-load mvn -f java/pom.xml -pl others test -Dtest=CompletionStageTransitionTest,JdbcFailureStateTest,CompilerAnnotationBehaviorTest,CompilerHeaderStateTest
tools/low-load bash tests/compare-compiler-task-managers.sh
tools/low-load bash tests/check-rowset-jdbc.sh 25
tools/low-load bash tests/compare-servlet.sh --async-timeout
```

The completion tests control when queued callbacks run and allow either
publisher to win a concurrent completion. The JDBC tests check exception
chains and update counts. The row set comparison uses H2 and HSQLDB to
verify that a failed resolution rolls back to the caller's savepoint before
attempting release. The servlet comparison observes the response and
listener sequence for both completion and redispatch from `onTimeout`.

## What runs by default

The behavior tests check results, state transitions, exceptions and callbacks.
AppletHostTest and DisplaySurfaceTest use a display in a child VM. On Linux,
install Xvfb and xauth for /usr/bin/xvfb-run, or provide a working display.
DesktopTextTest isolates global font preferences in a headless child VM.
DesktopProbe opens java.awt.font and java.awt.color only in child VMs to
exercise protected hooks. Print tests use a preview or in-memory PostScript.
The sound tests use PCM frames, control messages and metadata without playback.
RmiCallTest binds its default export to loopback in a child VM. The instrumentation
test starts its own JVM with a temporary observation agent, retransforms a fixture
without changing its bytes, and checks a read edge and the native access flag
on an empty module. It calls no native library.
DomAdapterTest supplies DOM mouse and loading events through test adapters.
The JDK handles propagation of the underlying event and synchronous XML parsing.
The adapters report pointer data and character counts from AWT and the input reader.
GssLifecycleTest and JaasLifecycleTest use isolated VMs for Kerberos and login
configuration. They use synthetic subjects, local callbacks and no KDC or
external login service. OpenJDK 25 throws NullPointerException for getSrcName
and export before the GSS mechanism exists. The test documents that behavior
separately from the NO_CONTEXT result of the message operations. SaslProviderTest
uses the JDK DIGEST-MD5 provider only to verify pre-negotiation rejection.
CertificateLifecycleTest builds ephemeral certificates and checks issuer names,
policy trees and the revocation reason with a local CRL. The certificate and
TLS adapters exercise inherited behavior using JDK providers. The channel
tests need loopback and a local file system supporting file locks.
ConsoleStreamTest uses a child JDK 25 VM with the jdk.internal.le console
provider and redirected test data. LocalSocketBehaviorTest requires loopback
and ephemeral ports. It sends no datagrams. LocalChannelTransportTest sends
data over loopback and requires IPv4 multicast source filtering on loopback.
FileTraversalBehaviorTest uses the JDK ZIP filesystem provider.
DirectorySearchTest uses the JDK in-memory directory with a test-only export
of java.naming/com.sun.jndi.toolkit.dir. LDAP controls and referrals use local
fixtures with no remote directory. The StartTLS test checks failure before
a connection is attached.
RowSetProviderLifecycleTest confines SyncFactory settings and access to the
JDK XML rowset providers to a child VM. ShardedConnectionTest implements JDBC
builders in the fixture and routes connections to independent H2 databases.
H2 ignores abort and rejects statement listener registration. JdbcEventDispatchTest
checks both behaviors and explicitly forwards the observed statement outcomes.
JmxConnectorLifecycleTest and RmiIdentityTest use ephemeral RMI endpoints
with socket factories bound to loopback. LocalJmxConnectionTest uses the JDK
stub with an in-process transport. SegmentAccessTest calls a Java method via
a native linker stub scoped to a confined arena. JDK 25 may print a restricted
native access warning when the linker is used.
For example, the JDBC tests create in-memory H2 databases, the compression
tests decode data with and without a matching dictionary, and the JDK compiler
tests analyze a small source unit in memory. The file tests use a temporary
directory on a filesystem supporting hard links, symbolic links, directory-relative
operations via SecureDirectoryStream and file change notifications.

Jakarta tests use the API and providers bundled with GlassFish Embedded 8.0.0.
CdiSeContainerTest adds the matching Weld SE 6.0.4.Final bootstrap provider
in test scope for standalone CDI discovery and lifecycle tests.
REST client tests intercept requests before transport. RestDispatchTest sends
requests directly to the Jersey application handler and checks the response
body, cancellation state and retry headers without opening a port.
SocketSessionTest captures Tyrus WebSocket frames with an in-memory writer.
Servlet and naming tests cover delegation with test doubles and also exercise
GlassFish StandardSession, NamingContext and a temporary FileDirContext.
TransactionCompletionTest uses the GlassFish local transaction manager.
Its CDI context uses the transaction registry to retain bean instances across
suspension and destroy them on completion. CdiSessionBeanTest supplies Weld
with a local EJB descriptor and a test business object to exercise session
bean discovery and interface resolution.
These cases run without deploying an application or contacting a remote server.

Some assertions record provider-specific behavior. H2 ignores the JDBC
read-only hint. GlassFish FileDirContext ignores attribute changes, and a
duplicate NamingContext binding raises a plain NamingException. On JDK 25,
cloning ModelMBeanInfoSupport shares attribute metadata, and removing a
relation leaves the registered RelationSupport management flag set. A cloned
SerialRef returns the stored Ref object while the original dereferences it.
HttpBodyFlowTest checks the asynchronous failure of a WebSocket upgrade
with a zero timeout before transport.

CdiDeployment starts a private Weld container for each extension test. The
tests exercise dependency injection, qualified event delivery, disposal and
lookup by generated names. In GlassFish 8.0.0, BeanAttributesConfigurator
registers a TypeLiteral but returns null from addType. CdiPortableExtensionTest
uses a separate call and checks that lookup by the generic type succeeds.
CdiRoutingTest reproduces a Weld failure when building enum arrays by name.
The translator returns Enum[] and reading the concrete enum array fails.
A companion case checks the successful conversion of a typed array.

CdiAnnotationValueTest constructs the Weld translator's internal annotation
builder directly for cases that do not require a BeanManager. One test records
a provider defect observed in GlassFish 8.0.0. Passing an AnnotationInfo array
loses its component type and an attempt to read the nested array raises a
DefinitionException caused by a ClassCastException. A passing reproduction
confirms this problem is present. The independent typed-array case checks a
successful round trip. Revisit the reproduction when updating Weld.

ConstantValueTest checks 3,543 public constant and enum values against
[constants.tsv](src/test/resources/others/constants.tsv).
It reads the values through reflection to avoid compiler inlining. Count these
cases separately from method behavior.

SynthesizerStateTest uses the JDK 25 software synthesizer and reads samples
in memory without opening a speaker or writing audio files. The others
Surefire configuration exports java.desktop/com.sun.media.sound to access
openStream. The test expects a default soundbank with the first two programs.

SoftwareMixerTest uses the same export for a memory-backed mixer. It records
three JDK 25 implementation details. Removing a line listener adds another
registration, a positive loop start is rejected, and drain returns while data
remains buffered. The test limits the drain call to two seconds. A separate
capture fixture supplies PCM bytes to AudioInputStream without a microphone.

ScriptExecutionTest runs small inline programs with Nashorn 15.7, the same
test dependency used by the openjdk module. It checks engine registration,
compiled script bindings, output and Java interface adapters.

CompilerRoundTest runs annotation processing through the final round and
checks generated sources in a temporary directory. CompilerFileManagerTest
supplies --add-modules as a Javadoc option and verifies addModules rejects
changes after execution. Calling addModules before execution produced an
internal "ignored flag" assertion with the JDK 25.0.2 Javadoc implementation
during development. Successful pre-execution use of that method is unverified.

CertificateLifecycleTest uses the current JDK's keytool to create a fresh
PKCS12 store and two revocation lists in a JUnit temporary directory. TLS
connections use only the loopback interface and a test-specific trust store.
The provider tests use the implementations bundled with OpenJDK 25. The
Surefire test JVM opens java.security, javax.crypto and javax.net.ssl so
ProviderEngine can invoke protected methods declared on the public SPI types.
With -Dothers.audit=true, successful calls are recorded by JVM descriptor.
JaasLifecycleTest registers a configuration provider only in a temporary
child VM. No system provider or trust store configuration files are changed.
ProviderParameterTest exercises the legacy DSA parameter validation in a
separate VM. ImplicitConstructorTest checks the superclass invocation in the
bytecode of a running enum or record constructor and verifies the resulting
state. The Java compiler tests emit temporary class files and a native header
without compiling or loading native code.

TaskDispatchTest uses the test JVM's java.util.concurrent opening to
check the bit widths returned by ThreadLocalRandom.next. TimeProviderTest
registers zone rules in a child JVM. LocalResolverTest loads an in-memory
resolver in a child JVM with its own service registration. LoggingConfigurationTest also uses
a child JVM with a temporary log directory and a loopback socket.

PrintEnumBehaviorTest checks the numeric encoding and serialization of print
attributes. The test JVM opens javax.print.attribute.standard for protected
members of final and sealed classes. BeanServiceHierarchyTest opens
java.beans.beancontext in the test JVM to verify provider replacement in
the registry. With -Dothers.audit=true the tests write
the signatures of completed reflective calls to the Surefire XML report.
See the [audit instructions](../../tools/api-audit/README.md) for regeneration.

StreamPrintServiceTest and PrintBookTest use a PostScript stream in memory.
A local test adapter combines linked MultiDoc pages into a Book and sends it
to the JDK Pageable provider. No job goes to a physical printer. CDI tests
also cover observer replacement and veto, producer configuration, alternative
selection and rejection of invalid deployments. In GlassFish 8 the session
cookie comment remains available through both getComment and getAttribute.

SocketDeploymentTest exercises the Tyrus deployment registry without a
servlet transport. RestBootstrapTest installs a temporary RuntimeDelegate
for the duration of an isolated test and routes requests to an in-memory
Jersey ApplicationHandler. RestDispatchTest delivers timeout and disconnect
events directly to avoid timing dependencies. BindingAnnotations records
the annotation objects returned to the GlassFish JAXB model builder.
The binding tests verify the corresponding XML, attachments and Java values.

## Isolated tests on unjw

By default, isolated tests start the Java launcher from `java.home`.
For a Wasm test runner, compile each child as an executable JAR with the
entry point below and its test dependencies. Convert it with
`tools/low-load target/debug/unjw wasm --java-version 25 --with-aot-cache`
and specify the same private cache directory for compilation and execution.

| Test | Child main class |
| --- | --- |
| CertificateLifecycleTest | `others.CertificatePeer` |
| TimeProviderTest | `others.TimeProviderTest$Rules` |
| LocalResolverTest | `others.LocalResolverTest` |
| LoggingConfigurationTest | `others.LoggingConfigurationTest` |
| RowSetProviderLifecycleTest | `others.RowSetProviderLifecycleTest$Probe` |
| JaasLifecycleTest | `others.JaasLifecycleTest` |

CertificateLifecycleTest normally runs both endpoints in the same JVM. Set
`-Dothers.unjw.image.others.CertificatePeer=/absolute/path/to/peer.wasm` to
run only the loopback listener in a second unjw process. The parent still
runs all client assertions. Allow loopback connections to 127.0.0.1, map
the guest `java.home/bin/keytool` to the JDK tool, and pass
`--add-opens java.base/javax.net.ssl=ALL-UNNAMED` as in the Maven test run.

For LocalResolverTest, include `META-INF/services/java.net.spi.InetAddressResolverProvider`
containing `others.LocalResolverTest$Provider` in the child JAR. The child
class path is fixed when the image is built.
For RowSetProviderLifecycleTest, pass
`--add-exports java.sql.rowset/com.sun.rowset.internal=ALL-UNNAMED` to
`unjw wasm` to match the Java launcher's access to the XML reader and writer.

Grant the parent `--allow-process "unjw=$PWD/target/debug/unjw"`, mount its
temporary directory at the same absolute path on the host and guest, and set
`java.io.tmpdir` to that path. Set `-Dothers.unjw.image.<child-main-class>`
to the absolute path of each child Wasm file and `-Dothers.unjw.cache` to
the private cache directory. Quote class names containing a dollar sign.
The child sees its own temporary directory as the working directory.
Only the logging test requests loopback sockets.

CertificateLifecycleTest uses the host JDK's `keytool` for its fixtures.
Map only that executable with `--allow-process` using the guest's
`java.home/bin/keytool` as the command name. Mount the temporary directory
at the same absolute path for the guest and the host tool. When testing
isolated Java children with a host JDK, use the same path convention and
launch the parent from an absolute JAR path. AWT children need access to
a display (for example, run the parent under `xvfb-run -a` and pass
`DISPLAY` and `XAUTHORITY` with `--allow-env`). The RMI child needs local
socket access. Record the child runtime alongside results.

The live agent test requires JVM retransformation, which is outside the
[unjw instrumentation scope](../../docs/COMPATIBILITY.md). To check agent
packaging with an unjw parent and an OpenJDK child, launch the test JAR
by absolute path with `unjw run --java-version 25`. The child inherits the
launcher's class path, so it needs the original JAR. Map the guest's
`java.home/bin/java` to the host JDK 25 launcher with `--allow-process`.
Report this mixed run separately.

The source annotation test uses `JavacTask.analyze()` to inspect source-only
annotations before `generate()` writes the class and JNI header. Give the
guest a writable temporary directory for both `CLASS_OUTPUT` and
`NATIVE_HEADER_OUTPUT`. The test then loads the emitted class, checks its
behavior and verifies that source-only annotations are absent at runtime.

## Test design references

These cases use original fixtures and assertions informed by Apache-2.0 tests.
The upstream sources are not bundled.

* KerberosValueTest checks copies of addresses and encoded data, expired tickets
  and destruction. See Harmony’s
  [KerberosTicketTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/auth/src/test/java/common/org/apache/harmony/auth/tests/javax/security/auth/kerberos/KerberosTicketTest.java)
  and [KerberosKeyTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/auth/src/test/java/common/org/apache/harmony/auth/tests/javax/security/auth/kerberos/KerberosKeyTest.java).
* JaasLifecycleTest follows initialization, commit, abort and logout across the
  LoginContext constructor variants. See Harmony’s
  [LoginContextTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/auth/src/test/java/common/org/apache/harmony/auth/tests/javax/security/auth/login/LoginContextTest.java).
* ShapeBoundsTest and CurveSubdivisionTest exercise bounds and split points.
  See Harmony’s [Arc2DTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/awt/src/test/impl/boot/java/awt/geom/Arc2DTest.java)
  and [CubicCurve2DTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/awt/src/test/impl/boot/java/awt/geom/CubicCurve2DTest.java).
* DesktopTextTest checks caret positions, measurements and layout copies.
  OpenJDK 25 compares the cloned layout by identity, so the copy checks compare
  measurable results. See Harmony’s [TextLayoutTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/awt/src/test/impl/boot/java/awt/font/TextLayoutTest.java)
  and [TextMeasurerTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/awt/src/test/impl/boot/java/awt/font/TextMeasurerTest.java).
* RasterLayoutTest checks tile access and pixel storage. See Harmony’s
  [BufferedImageTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/awt/src/test/impl/boot/java/awt/image/BufferedImageTest.java).
* SoundFileProviderTest imports PCM data as a soundbank and checks instrument
  patches and typed resources. See Harmony’s
  [InstrumentTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/sound/src/test/java/org/apache/harmony/sound/tests/javax/sound/midi/InstrumentTest.java)
  and [SoundbankResourceTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/sound/src/test/java/org/apache/harmony/sound/tests/javax/sound/midi/SoundbankResourceTest.java).
* SocketDeploymentTest checks registration of annotated and programmatic
  endpoints and streamed messages. See Tomcat’s
  [TestWsServerContainer](https://github.com/apache/tomcat/blob/main/test/org/apache/tomcat/websocket/server/TestWsServerContainer.java)
  and [TestWsRemoteEndpoint](https://github.com/apache/tomcat/blob/main/test/org/apache/tomcat/websocket/TestWsRemoteEndpoint.java).
* JspTagBehaviorTest checks nested page scopes and EL resolution using
  scenarios from Tomcat’s [TestJspContextWrapper](https://github.com/apache/tomcat/blob/main/test/org/apache/jasper/runtime/TestJspContextWrapper.java).
* ExpressionBindingsTest checks context keys, function mapping and method
  arguments. See Tomcat’s [TestELContext](https://github.com/apache/tomcat/blob/main/test/jakarta/el/TestELContext.java),
  [TestValueExpressionImpl](https://github.com/apache/tomcat/blob/main/test/org/apache/el/TestValueExpressionImpl.java) and
  [TestMethodExpressionImpl](https://github.com/apache/tomcat/blob/main/test/org/apache/el/TestMethodExpressionImpl.java).
* LocaleProviderTest and FormatExtensionTest check text boundaries, clone
  independence and field positions. See Harmony’s [BreakIteratorTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/text/src/test/java/org/apache/harmony/text/tests/java/text/BreakIteratorTest.java),
  [CollatorTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/text/src/test/java/org/apache/harmony/text/tests/java/text/CollatorTest.java),
  [DateFormatTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/text/src/test/java/org/apache/harmony/text/tests/java/text/DateFormatTest.java) and
  [NumberFormatTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/text/src/test/java/org/apache/harmony/text/tests/java/text/NumberFormatTest.java).
* TimeProviderTest checks offset changes across a date boundary using scenarios
  from Harmony’s [CalendarTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/luni/src/test/api/common/org/apache/harmony/luni/tests/java/util/CalendarTest.java) and
  [TimeZoneTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/luni/src/test/api/common/org/apache/harmony/luni/tests/java/util/TimeZoneTest.java).
* JarStreamTest covers manifest association and stream closure. See Harmony’s
  [JarFileTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/archive/src/test/java/org/apache/harmony/archive/tests/java/util/jar/JarFileTest.java),
  [JarInputStreamTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/archive/src/test/java/org/apache/harmony/archive/tests/java/util/jar/JarInputStreamTest.java) and
  [DeflaterOutputStreamTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/archive/src/test/java/org/apache/harmony/archive/tests/java/util/zip/DeflaterOutputStreamTest.java).
* LoggingConfigurationTest checks handler configuration, buffering and close
  behavior. See Harmony’s [ConsoleHandlerTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/logging/src/test/java/org/apache/harmony/logging/tests/java/util/logging/ConsoleHandlerTest.java) and
  [MemoryHandlerTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/logging/src/test/java/org/apache/harmony/logging/tests/java/util/logging/MemoryHandlerTest.java).
* SqlStructuredValueTest checks typed SQL mappings and changes to references.
  See Apache Harmony’s [SQLInputImplTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/sql/src/test/java/org/apache/harmony/sql/tests/javax/sql/rowset/serial/SQLInputImplTest.java),
  [SerialRefTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/sql/src/test/java/org/apache/harmony/sql/tests/javax/sql/rowset/serial/SerialRefTest.java)
  and [SerialStructTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/sql/src/test/java/org/apache/harmony/sql/tests/javax/sql/rowset/serial/SerialStructTest.java).
* RowSetProviderLifecycleTest and JdbcEventDispatchTest check logger replacement
  and driver deregistration. See Harmony’s [SyncFactoryTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/sql/src/test/java/org/apache/harmony/sql/tests/javax/sql/rowset/spi/SyncFactoryTest.java)
  and [DriverManagerTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/sql/src/test/java/org/apache/harmony/sql/tests/java/sql/DriverManagerTest.java).
* DirectorySearchTest and DirectoryEventsTest check name equality, attribute
  projections and delivery to listeners. See Harmony’s
  [CompositeNameTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/jndi/src/test/java/org/apache/harmony/jndi/tests/javax/naming/CompositeNameTest.java),
  [BasicAttributesTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/jndi/src/test/java/org/apache/harmony/jndi/tests/javax/naming/directory/BasicAttributesTest.java),
  [SearchResultTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/jndi/src/test/java/org/apache/harmony/jndi/tests/javax/naming/directory/SearchResultTest.java)
  and [NamingEventTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/jndi/src/test/java/org/apache/harmony/jndi/tests/javax/naming/event/NamingEventTest.java).
* LdapDispatchBehaviorTest uses scenarios from Harmony’s
  [InitialLdapContextTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/jndi/src/test/java/org/apache/harmony/jndi/tests/javax/naming/ldap/InitialLdapContextTest.java)
  and [ControlFactoryTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/jndi/src/test/java/org/apache/harmony/jndi/tests/javax/naming/ldap/ControlFactoryTest.java).
* RmiIdentityTest checks endpoint identity and serialization of VM identifiers.
  See Apache Harmony’s [RemoteObjectTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/rmi/src/test/api/java/org/apache/harmony/rmi/server/RemoteObjectTest.java)
  and [VMIDTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/rmi/src/test/api/java/org/apache/harmony/rmi/tests/java/rmi/dgc/VMIDTest.java).
* CharsetLifecycleTest checks coder construction and resumption after output
  overflow or unmappable input. See Apache Harmony’s
  [CharsetDecoderTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/nio_char/src/test/java/org/apache/harmony/nio_char/tests/java/nio/charset/CharsetDecoderTest.java)
  and [CharsetEncoderTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/nio_char/src/test/java/org/apache/harmony/nio_char/tests/java/nio/charset/CharsetEncoderTest.java).
* PipeProviderTest checks mode changes, cancellation and selector closure.
  LocalChannelTransportTest covers datagram buffer positions and lock ranges.
  See Harmony’s [PipeTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/nio/src/test/java/common/org/apache/harmony/nio/tests/java/nio/channels/PipeTest.java),
  [AbstractSelectableChannelTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/nio/src/test/java/common/org/apache/harmony/nio/tests/java/nio/channels/spi/AbstractSelectableChannelTest.java),
  [DatagramChannelTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/nio/src/test/java/common/org/apache/harmony/nio/tests/java/nio/channels/DatagramChannelTest.java)
  and [FileLockTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/nio/src/test/java/common/org/apache/harmony/nio/tests/java/nio/channels/FileLockTest.java).
* ResourceFallbackTest checks inherited keys and locale fallback. ChangeNotificationTest
  checks the changed flag during observer delivery. See Harmony’s
  [ResourceBundleTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/luni/src/test/api/common/org/apache/harmony/luni/tests/java/util/ResourceBundleTest.java),
  [ListResourceBundleTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/luni/src/test/api/common/org/apache/harmony/luni/tests/java/util/ListResourceBundleTest.java)
  and [ObservableTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/luni/src/test/api/common/org/apache/harmony/luni/tests/java/util/ObservableTest.java).
* StreamOverrideTest and LoaderIsolationTest cover serialization hooks and class
  definition with distinct loaders and protection domains. See Harmony’s
  [ObjectOutputStreamTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/luni/src/test/api/common/org/apache/harmony/luni/tests/java/io/ObjectOutputStreamTest.java)
  and [ClassLoaderTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/luni/src/test/api/common/org/apache/harmony/luni/tests/java/lang/ClassLoaderTest.java).
* LocalSocketBehaviorTest checks UDP buffer sizing and invalid socket options.
  See Harmony’s [DatagramSocketTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/luni/src/test/api/common/org/apache/harmony/luni/tests/java/net/DatagramSocketTest.java).
* ValidationExecutableTest and ValidationNodeTest exercise method validation,
  collection element paths and custom validator creation. See Apache BVal’s
  [MethodValidatorImplTest](https://github.com/apache/bval/blob/master/bval-jsr/src/test/java/org/apache/bval/jsr/extensions/MethodValidatorImplTest.java),
  [CollectionValidationTest](https://github.com/apache/bval/blob/master/bval-jsr/src/test/java/org/apache/bval/jsr/groups/CollectionValidationTest.java)
  and [CustomConstraintValidatorFactoryTest](https://github.com/apache/bval/blob/master/bval-jsr/src/test/java/org/apache/bval/jsr/CustomConstraintValidatorFactoryTest.java).
* PermissionBehaviorTest covers static domains and collections of permissions.
  See Harmony’s [ProtectionDomainTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/security/src/test/api/java/org/apache/harmony/security/tests/java/security/ProtectionDomainTest.java).
* DigestProviderBehaviorTest and CipherProviderBehaviorTest exercise buffer
  boundaries, independent copies and interoperability between the public API
  and its provider. See Apache Harmony’s
  [MessageDigestSpiTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/security/src/test/api/java/org/apache/harmony/security/tests/java/security/MessageDigestSpiTest.java),
  [MacSpiTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/crypto/src/test/api/java.injected/javax/crypto/MacSpiTest.java)
  and [CipherSpiTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/crypto/src/test/api/java.injected/javax/crypto/CipherSpiTest.java).
  The revocation list comparisons draw on
  [X509CRLTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/security/src/test/api/java/org/apache/harmony/security/tests/java/security/cert/X509CRLTest.java).
* XmlSignatureBehaviorTest covers signed DOM elements, cached references and
  key selection with the JDK provider. See Apache Santuario’s
  [XMLSignatureTest](https://github.com/apache/santuario-xml-security-java/blob/main/src/test/java/org/apache/xml/security/test/javax/xml/crypto/dsig/XMLSignatureTest.java),
  [ReferenceTest](https://github.com/apache/santuario-xml-security-java/blob/main/src/test/java/org/apache/xml/security/test/javax/xml/crypto/dsig/ReferenceTest.java)
  and [KeySelectorTest](https://github.com/apache/santuario-xml-security-java/blob/main/src/test/java/org/apache/xml/security/test/javax/xml/crypto/KeySelectorTest.java).
* BeanPersistenceTest and BeanIntrospectionTest exercise owner-bound expressions,
  updates to encoded objects and fallback introspection. See Harmony’s
  [XMLEncoderTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/beans/src/test/java/org/apache/harmony/beans/tests/java/beans/XMLEncoderTest.java),
  [DefaultPersistenceDelegateTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/beans/src/test/java/org/apache/harmony/beans/tests/java/beans/DefaultPersistenceDelegateTest.java)
  and [SimpleBeanInfoTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/beans/src/test/java/org/apache/harmony/beans/tests/java/beans/SimpleBeanInfoTest.java).
* ServletEventDeliveryTest exercises request events and GlassFish asynchronous
  listener dispatch. ServletSessionBehaviorTest checks the previous attribute
  value and session ID reported to listeners. See Apache Tomcat’s
  [TestAsyncContextImpl](https://github.com/apache/tomcat/blob/main/test/org/apache/catalina/core/TestAsyncContextImpl.java),
  [TestStandardContext](https://github.com/apache/tomcat/blob/main/test/org/apache/catalina/core/TestStandardContext.java)
  and [TestStandardSession](https://github.com/apache/tomcat/blob/main/test/org/apache/catalina/session/TestStandardSession.java).
  The tests invoke the GlassFish dispatch queue without a network listener.
  StandardSession returns a null accessor, so the accessor callback uses a
  test implementation backed by that session. ServletUpgradeTest uses an
  in-memory connection with explicit read and write notifications.
* ServletContainerBehaviorTest exercises invalid registration names and
  session cookie configuration. See Tomcat’s [TestApplicationContext](https://github.com/apache/tomcat/blob/main/test/org/apache/catalina/core/TestApplicationContext.java)
  and [TestApplicationSessionCookieConfig](https://github.com/apache/tomcat/blob/main/test/org/apache/catalina/core/TestApplicationSessionCookieConfig.java).
* PrintBookTest checks replacement beyond the end of a book. See Harmony’s
  [BookTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/awt/src/test/impl/boot/java/awt/print/BookTest.java).
  StreamPrintServiceTest checks strict attribute validation using an
  unsupported priority. See Harmony’s [GetUnsupportedAttributesTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/print/src/test/api/java/common/javax/print/GetUnsupportedAttributesTest.java).
* PrintStateBehaviorTest covers changing severity, duplicate reasons and
  printable dimensions. See Harmony’s [PrinterStateReasonsTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/print/src/test/api/java/common/javax/print/attribute/standard/PrinterStateReasonsTest.java),
  [JobStateReasonsTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/print/src/test/api/java/common/javax/print/attribute/standard/JobStateReasonsTest.java)
  and [MediaPrintableAreaTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/print/src/test/api/java/common/javax/print/attribute/standard/MediaPrintableAreaTest.java).
* SoftwareMixerTest and SampledControlTest exercise device selection,
  event delivery and effect identity. See
  Harmony’s [MixerTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/sound/src/test/java/org/apache/harmony/sound/tests/javax/sound/sampled/MixerTest.java), [MixerProviderTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/sound/src/test/java/org/apache/harmony/sound/tests/javax/sound/sampled/spi/MixerProviderTest.java),
  [LineEventTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/sound/src/test/java/org/apache/harmony/sound/tests/javax/sound/sampled/LineEventTest.java) and [ReverbTypeTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/sound/src/test/java/org/apache/harmony/sound/tests/javax/sound/sampled/ReverbTypeTest.java).
* PreferencesTreeTest compares cached children with an in-memory store.
  See Harmony’s [AbstractPreferencesTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/prefs/src/test/java/org/apache/harmony/prefs/tests/java/util/prefs/AbstractPreferencesTest.java)
  and [PreferencesFactoryTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/prefs/src/test/java/org/apache/harmony/prefs/tests/java/util/prefs/PreferencesFactoryTest.java).
* MidiPacketTest checks payload lengths, cloning and device identity. See
  Harmony’s [ShortMessageTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/sound/src/test/java/org/apache/harmony/sound/tests/javax/sound/midi/ShortMessageTest.java),
  [SysexMessageTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/sound/src/test/java/org/apache/harmony/sound/tests/javax/sound/midi/SysexMessageTest.java)
  and [MidiDeviceProviderTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/sound/src/test/java/org/apache/harmony/sound/tests/javax/sound/midi/spi/MidiDeviceProviderTest.java).
* BeanMembershipTest checks proxy membership, child serialization and GUI
  permissions. See Harmony’s [BeanContextSupportTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/beans/src/test/java/org/apache/harmony/beans/tests/java/beans/beancontext/BeanContextSupportTest.java).
* BeanServiceHierarchyTest covers child removal, delegated services and
  serialization using scenarios from Harmony’s [BeanContextServicesSupportTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/beans/src/test/java/org/apache/harmony/beans/tests/java/beans/beancontext/BeanContextServicesSupportTest.java).
* TokenSyntaxTest changes numeric parsing mid-stream and replays a pushed-back token.
  See Apache Harmony's [StreamTokenizerTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/luni/src/test/api/common/org/apache/harmony/luni/tests/java/io/StreamTokenizerTest.java).
* AccessibleChangeTest scenarios draw on Harmony’s [AccessibleRelationSetTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/accessibility/src/test/api/java/common/javax/accessibility/AccessibleRelationSetTest.java)
  and [AccessibleContextTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/accessibility/src/test/api/java/common/javax/accessibility/AccessibleContextTest.java).
* ImageProviderRegistryTest combines format ownership with selective removal.
  See Harmony's [ImageReaderSpiTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/imageio/src/test/java/javax/imageio/spi/ImageReaderSpiTest.java)
  and [ServiceRegistryTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/imageio/src/test/java/javax/imageio/spi/ServiceRegistryTest.java).
  Byte order and array transfers draw on [ImageInputStreamImplTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/imageio/src/test/java/javax/imageio/stream/ImageInputStreamImplTest.java)
  and [ImageOutputStreamImplTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/imageio/src/test/java/javax/imageio/stream/ImageOutputStreamImplTest.java).
* SocketImplementationTest and DatagramImplementationTest use local test
  implementations that delegate transport to ephemeral TCP and UDP loopback
  sockets. See Harmony's [SocketImplTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/luni/src/test/api/common/org/apache/harmony/luni/tests/java/net/SocketImplTest.java)
  and [DatagramSocketImplTest](https://github.com/apache/harmony/blob/trunk/classlib/modules/luni/src/test/api/common/org/apache/harmony/luni/tests/java/net/DatagramSocketImplTest.java).
  On JDK 25 the default datagram connect throws SocketException and disconnect
  wraps a SocketException in UncheckedIOException.
* ServletLifecycleTest exercises TRACE with repeated public headers and
  private values using request and response wrappers. See Apache Tomcat's
  [TestHttpServlet](https://github.com/apache/tomcat/blob/main/test/jakarta/servlet/http/TestHttpServlet.java).

## Finding remaining work

The [supplemental evidence archive](../../docs/api-audit/others.zip) contains
one UTF-8 tab-separated row per ID from gaps.tsv in the
[original API audit](../../docs/api-audit/README.md). Join on id. The level
column retains the original assessment. Filter it to none and indirect to
select the 16,140 declarations without direct use in the original tests.

The additional_evidence column records one example from this module per ID.
Method and field references use the declaring type, member name and JVM
descriptor resolved by javac. A member-reference associates a type with a
reference to one of its members. A value-check identifies a runtime constant
check when there is no direct field reference. Pending means the scan found
none of these. The file and line columns locate the example under
[src/test/java/others](src/test/java/others). The context column distinguishes
references inside assertions from other uses, including setup and helpers.
A runtime-invocation identifies a reflective call or callback in a passing test.
For protected SPI callbacks, InvocationEvidence.callback reads the caller's
bytecode at its live stack frame, verifies the invoked method name and descriptor
against the callback and records the owner from the constant pool.
A runtime-field identifies a field read reflectively in a passing behavior
test. For example, JspTagBehaviorTest compares positions and source expressions
on final JSTL classes with the elements actually read or updated.
A runtime-instance identifies a successful type assertion on a value returned
by an API in a passing test. This captures marker interfaces separately from
member references. A runtime-type identifies a Class token checked against
a result from a validation descriptor or the JAXB binding model during a
passing behavioral test. Class literals alone are excluded. A source reference alone cannot establish execution or full behavioral coverage.
