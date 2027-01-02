// SPDX-License-Identifier: Apache-2.0
package others;

import com.sun.net.httpserver.HttpsConfigurator;
import com.sun.net.httpserver.HttpsServer;
import java.io.*;
import java.math.BigInteger;
import java.net.*;
import java.nio.ByteBuffer;
import java.nio.file.*;
import java.security.*;
import java.security.cert.*;
import java.security.cert.Certificate;
import java.util.*;
import java.util.concurrent.*;
import javax.net.ssl.*;
import javax.security.auth.x500.X500Principal;
import javax.security.auth.x500.X500PrivateCredential;
import jakarta.security.auth.message.callback.PrivateKeyCallback;
import jakarta.security.auth.message.callback.SecretKeyCallback;
import org.junit.jupiter.api.*;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;
import static others.InvocationEvidence.observed;
import static others.ProviderEngine.types;

class CertificateLifecycleTest {
    @TempDir static Path directory;
    private static final String ALIAS = "fixture";
    static final String PASSWORD = "ephemeral-test";
    private static final X500Principal OWNER = new X500Principal("CN=localhost");
    private static KeyStore store;
    private static X509Certificate cert;
    private static X509CRL crl;

    private static void keytool(String... arguments) throws Exception {
        var executable = System.getProperty("os.name").startsWith("Windows") ? "keytool.exe" : "keytool";
        var command = new ArrayList<String>();
        command.add(Path.of(System.getProperty("java.home"), "bin", executable).toString());
        command.addAll(List.of(arguments));
        command.addAll(List.of("-alias", ALIAS, "-storetype", "PKCS12", "-keystore", "test.p12",
                "-storepass", PASSWORD));
        var output = directory.resolve("keytool.log");
        var process = new ProcessBuilder(command).directory(directory.toFile()).redirectErrorStream(true)
                .redirectOutput(output.toFile()).start();
        try {
            assertTrue(process.waitFor(30, TimeUnit.SECONDS), "keytool timed out");
            assertEquals(0, process.exitValue(), Files.readString(output));
        } finally {
            if (process.isAlive()) process.destroyForcibly();
        }
    }

    @BeforeAll static void generateLocalIdentityAndRevocationList() throws Exception {
        keytool("-genkeypair", "-dname", OWNER.getName(), "-keyalg", "EC", "-groupname", "secp256r1",
                "-sigalg", "SHA256withECDSA", "-validity", "30", "-startdate", "-1d",
                "-ext", "SAN=ip:127.0.0.1,dns:localhost", "-ext", "BC:critical=ca:true",
                "-ext", "KU:critical=digitalSignature,keyCertSign,cRLSign",
                // CertificatePolicies containing a single policy OID 1.2.3.4.
                "-ext", "2.5.29.32=3007300506032a0304");
        store = KeyStore.getInstance(directory.resolve("test.p12").toFile(), PASSWORD.toCharArray());
        cert = (X509Certificate) store.getCertificate(ALIAS);
        keytool("-gencrl", "-id", cert.getSerialNumber() + ":4", "-file", "test.crl", "-sigalg", "SHA256withECDSA");
        try (var input = Files.newInputStream(directory.resolve("test.crl"))) {
            crl = (X509CRL) CertificateFactory.getInstance("X.509").generateCRL(input);
        }
    }

    @Test void certificateValidityIncludesBothEndpoints() throws Exception {
        cert.checkValidity();
        cert.checkValidity(cert.getNotBefore());
        cert.checkValidity(cert.getNotAfter());
        assertThrows(CertificateNotYetValidException.class,
                () -> cert.checkValidity(new Date(cert.getNotBefore().getTime() - 1)));
        assertThrows(CertificateExpiredException.class,
                () -> cert.checkValidity(new Date(cert.getNotAfter().getTime() + 1)));
        assertEquals(3, cert.getVersion());
        assertEquals(OWNER, cert.getIssuerX500Principal());
        assertEquals(Integer.MAX_VALUE, cert.getBasicConstraints());
        var usage = cert.getKeyUsage();
        assertTrue(usage[0] && usage[5] && usage[6]);
        assertFalse(usage[2]);
        usage[0] = false;
        assertTrue(cert.getKeyUsage()[0]);
        Certificate signed = cert;
        signed.verify(cert.getPublicKey());
        assertEquals("1.2.840.10045.4.3.2", cert.getSigAlgOID());
        var verifier = Signature.getInstance(cert.getSigAlgName());
        verifier.initVerify(signed);
        assertTrue(verifier.toString().contains(cert.getSigAlgName()));
        verifier.update(cert.getTBSCertificate());
        assertTrue(verifier.verify(cert.getSignature()));
    }

    @SuppressWarnings("deprecation")
    @Test void revocationListRoundTripsAndIdentifiesTheSameEntryBySerialOrCertificate() throws Exception {
        var factory = CertificateFactory.getInstance("X.509");
        var encoded = crl.getEncoded();
        var copy = (X509CRL) factory.generateCRL(new ByteArrayInputStream(encoded));
        // Providers may intern parsed CRLs. Compare bytes and the actual revocation decision.
        encoded[0] ^= 1;
        assertArrayEquals(crl.getEncoded(), copy.getEncoded());
        assertFalse(Arrays.equals(encoded, copy.getEncoded()));
        keytool("-gencrl", "-id", cert.getSerialNumber().add(BigInteger.ONE) + ":4", "-file", "other.crl",
                "-sigalg", "SHA256withECDSA");
        try (var input = Files.newInputStream(directory.resolve("other.crl"))) {
            var other = (X509CRL) factory.generateCRL(input);
            assertFalse(crl.equals(other));
            assertFalse(other.isRevoked(cert));
            assertNull(other.getRevokedCertificate(cert));
            assertFalse(crl.getRevokedCertificate(cert).equals(other.getRevokedCertificates().iterator().next()));
        }
        assertTrue(copy.equals(crl));
        assertEquals(crl.hashCode(), copy.hashCode());
        assertEquals(OWNER, copy.getIssuerX500Principal());
        assertEquals(OWNER.getName(), copy.getIssuerDN().getName());
        var signature = Signature.getInstance(copy.getSigAlgName());
        var provider = signature.getProvider();
        copy.verify(cert.getPublicKey(), provider);
        crl.verify(cert.getPublicKey(), provider.getName());
        signature.initVerify(cert.getPublicKey());
        signature.update(copy.getTBSCertList());
        assertTrue(signature.verify(copy.getSignature()));
        assertNull(copy.getSigAlgParams());
        CRL list = copy;
        assertTrue(list.isRevoked(cert));
        assertTrue(list.toString().contains("localhost"));
        var entry = crl.getRevokedCertificate(cert);
        assertEquals(cert.getSerialNumber(), entry.getSerialNumber());
        var duplicate = copy.getRevokedCertificate(entry.getSerialNumber());
        assertTrue(entry.equals(duplicate));
        assertEquals(entry.hashCode(), duplicate.hashCode());
        assertArrayEquals(entry.getEncoded(), duplicate.getEncoded());
        assertNull(entry.getCertificateIssuer());
        assertTrue(entry.hasExtensions());
        assertEquals(CRLReason.SUPERSEDED, entry.getRevocationReason());
        assertFalse(entry.toString().isBlank());
        assertNull(copy.getRevokedCertificate(entry.getSerialNumber().add(BigInteger.ONE)));
    }

    @Test void trustEntryAndKeyEntryHaveDifferentProtectionRequirements() throws Exception {
        var service = store.getProvider().getService("KeyStore", "PKCS12");
        var trust = (KeyStoreSpi) service.newInstance(null);
        trust.engineLoad(null, null);
        assertNull(trust.engineGetCertificateAlias(cert));
        trust.engineSetCertificateEntry("anchor", cert);
        assertEquals("anchor", trust.engineGetCertificateAlias(cert));
        var anchor = (KeyStore.TrustedCertificateEntry) trust.engineGetEntry("anchor", null);
        assertTrue(anchor.toString().contains("localhost"));
        var builder = KeyStore.Builder.newInstance(store, new KeyStore.PasswordProtection(PASSWORD.toCharArray()));
        assertSame(store, builder.getKeyStore());
        var protection = observed(KeyStore.ProtectionParameter.class, builder.getProtectionParameter(ALIAS));
        var key = (KeyStore.PrivateKeyEntry) store.getEntry(ALIAS, protection);
        assertEquals(cert, key.getCertificate());
        assertTrue(key.toString().contains("localhost"));
        var signer = new CodeSigner(CertificateFactory.getInstance("X.509").generateCertPath(List.of(cert)), null);
        assertTrue(signer.toString().contains("localhost"));
        var source = new CodeSource(directory.toUri().toURL(), new CodeSigner[]{signer});
        assertTrue(source.toString().contains("localhost"));
    }

    private static KeyStore anchors() throws Exception {
        var trust = KeyStore.getInstance("PKCS12");
        trust.load(null, null);
        trust.setCertificateEntry("anchor", cert);
        return trust;
    }

    @Test void aliasSelectionRespectsRequestedKeyTypeAndIssuer() throws Exception {
        var keys = KeyManagerFactory.getInstance("SunX509");
        var engine = new ProviderEngine<>(KeyManagerFactorySpi.class, keys.getProvider(), keys.getAlgorithm());
        engine.call("engineInit", types(KeyStore.class, char[].class), store, PASSWORD.toCharArray());
        var managers = (KeyManager[]) engine.call("engineGetKeyManagers");
        var key = (X509ExtendedKeyManager) observed(KeyManager.class, managers[0]);
        X509KeyManager manager = key;
        var issuers = new Principal[]{OWNER};
        var types = new String[]{"EC"};
        assertArrayEquals(new String[]{ALIAS}, manager.getClientAliases("EC", issuers));
        assertArrayEquals(new String[]{ALIAS}, manager.getServerAliases("EC", issuers));
        assertNull(manager.getClientAliases("RSA", issuers));
        assertNull(manager.getServerAliases("EC", new Principal[]{new X500Principal("CN=other")}));
        assertEquals(ALIAS, manager.chooseClientAlias(types, issuers, null));
        assertEquals(ALIAS, manager.chooseServerAlias("EC", issuers, null));
        assertEquals(ALIAS, key.chooseEngineClientAlias(types, issuers, null));
        assertEquals(ALIAS, key.chooseEngineServerAlias("EC", issuers, null));
        assertArrayEquals(new X509Certificate[]{cert}, manager.getCertificateChain(ALIAS));
        var stored = store.getKey(ALIAS, PASSWORD.toCharArray());
        var selected = manager.getPrivateKey(ALIAS);
        assertEquals(stored, selected);
        assertEquals(selected, stored);
        assertEquals(stored.hashCode(), selected.hashCode());
        assertNotEquals(stored, cert.getPublicKey());
        assertNull(manager.getPrivateKey("missing"));
    }

    @Test void builderAndPkixParametersInitializeTheCorrespondingManagers() throws Exception {
        var builder = KeyStore.Builder.newInstance(store, new KeyStore.PasswordProtection(PASSWORD.toCharArray()));
        var parameters = new KeyStoreBuilderParameters(builder);
        var keys = KeyManagerFactory.getInstance("NewSunX509");
        var km = new ProviderEngine<>(KeyManagerFactorySpi.class, keys.getProvider(), keys.getAlgorithm());
        var init = types(ManagerFactoryParameters.class);
        km.call("engineInit", init, observed(ManagerFactoryParameters.class, parameters));
        var key = (X509KeyManager) ((KeyManager[]) km.call("engineGetKeyManagers"))[0];
        var alias = key.chooseServerAlias("EC", null, null);
        assertEquals(cert, key.getCertificateChain(alias)[0]);

        var trust = TrustManagerFactory.getInstance("PKIX");
        var tm = new ProviderEngine<>(TrustManagerFactorySpi.class, trust.getProvider(), trust.getAlgorithm());
        var options = new PKIXBuilderParameters(anchors(), new X509CertSelector());
        assertTrue(options.toString().contains("localhost"));
        tm.call("engineInit", init, new CertPathTrustManagerParameters(options));
        var manager = (X509ExtendedTrustManager) observed(TrustManager.class,
                ((TrustManager[]) tm.call("engineGetTrustManagers"))[0]);
        assertArrayEquals(new X509Certificate[]{cert}, manager.getAcceptedIssuers());
        var chain = new X509Certificate[]{cert};
        manager.checkClientTrusted(chain, "EC", (Socket) null);
        manager.checkServerTrusted(chain, "EC", (Socket) null);
        manager.checkClientTrusted(chain, "EC", (SSLEngine) null);
        assertThrows(IllegalArgumentException.class, () -> manager.checkServerTrusted(chain, "", (Socket) null));
    }

    private static SSLContext context() throws Exception {
        var keys = KeyManagerFactory.getInstance("SunX509");
        keys.init(store, PASSWORD.toCharArray());
        var trust = TrustManagerFactory.getInstance("PKIX");
        trust.init(anchors());
        var tls = SSLContext.getInstance("TLS");
        tls.init(keys.getKeyManagers(), trust.getTrustManagers(), new SecureRandom());
        return tls;
    }

    @Test void tlsProviderCreatesIndependentEnginesSharingTheSessionCache() throws Exception {
        var trust = TrustManagerFactory.getInstance("PKIX");
        var tm = new ProviderEngine<>(TrustManagerFactorySpi.class, trust.getProvider(), trust.getAlgorithm());
        tm.call("engineInit", types(KeyStore.class), anchors());
        var managers = (TrustManager[]) tm.call("engineGetTrustManagers");
        var engine = new ProviderEngine<>(SSLContextSpi.class, SSLContext.getInstance("TLS").getProvider(), "TLS");
        engine.call("engineInit", types(KeyManager[].class, TrustManager[].class, SecureRandom.class),
                null, managers, new SecureRandom());
        var first = (SSLEngine) engine.call("engineCreateSSLEngine");
        var second = (SSLEngine) engine.call("engineCreateSSLEngine", types(String.class, int.class), "localhost", 443);
        assertNull(first.getPeerHost());
        assertEquals("localhost", second.getPeerHost());
        assertEquals(443, second.getPeerPort());
        var client = (SSLSessionContext) engine.call("engineGetClientSessionContext");
        var server = (SSLSessionContext) engine.call("engineGetServerSessionContext");
        assertNotSame(client, server);
        client.setSessionCacheSize(13);
        assertEquals(13, ((SSLSessionContext) engine.call("engineGetClientSessionContext")).getSessionCacheSize());
        var socket = (SSLSocketFactory) engine.call("engineGetSocketFactory");
        var listener = (SSLServerSocketFactory) engine.call("engineGetServerSocketFactory");
        assertTrue(socket.getDefaultCipherSuites().length > 0);
        assertTrue(listener.getDefaultCipherSuites().length > 0);
        first.setUseClientMode(false);
        var result = first.unwrap(ByteBuffer.allocate(0), new ByteBuffer[]{ByteBuffer.allocate(1),
                ByteBuffer.allocate(first.getSession().getApplicationBufferSize())}, 1, 1);
        assertEquals(SSLEngineResult.Status.BUFFER_UNDERFLOW, result.getStatus());
        assertEquals(0, result.bytesProduced());
        var sequence = new SSLEngineResult(result.getStatus(), result.getHandshakeStatus(), 0, 0, 12L);
        assertEquals(12L, sequence.sequenceNumber());
    }

    @Test void httpsValidatesTheLoopbackAddressAndReportsThePresentedChain() throws Exception {
        var tls = context();
        if (withPeer("https", port -> {
            checkHttps(tls, port);
            return null;
        })) return;
        var server = HttpsServer.create(new InetSocketAddress("127.0.0.1", 0), 0);
        server.setHttpsConfigurator(new HttpsConfigurator(tls));
        server.createContext("/health", exchange -> {
            try (exchange) {
                exchange.sendResponseHeaders(200, 2);
                exchange.getResponseBody().write(new byte[]{79, 75});
            }
        });
        server.start();
        try {
            checkHttps(tls, server.getAddress().getPort());
        } finally {
            server.stop(0);
        }
    }

    private static void checkHttps(SSLContext tls, int port) throws Exception {
        var url = URI.create("https://127.0.0.1:" + port + "/health").toURL();
        var connection = (HttpsURLConnection) url.openConnection(Proxy.NO_PROXY);
        connection.setSSLSocketFactory(tls.getSocketFactory());
        connection.setConnectTimeout(5000);
        connection.setReadTimeout(5000);
        try {
            assertEquals(200, connection.getResponseCode());
            assertArrayEquals(new Certificate[]{cert}, connection.getServerCertificates());
            assertNull(connection.getLocalCertificates());
            assertEquals(connection.getSSLSession().orElseThrow().getCipherSuite(), connection.getCipherSuite());
            try (var input = connection.getInputStream()) {
                assertArrayEquals(new byte[]{79, 75}, input.readAllBytes());
            }
        } finally {
            connection.disconnect();
        }
    }

    private interface Client {
        String run(int port) throws Exception;
    }

    private static boolean withPeer(String mode, Client client) throws Exception {
        var builder = IsolatedProbe.image(CertificatePeer.class, directory, true);
        if (builder == null) return false;
        builder.command().add(mode);
        var port = directory.resolve(mode + ".port");
        var log = directory.resolve(mode + ".log");
        var process = builder.redirectErrorStream(true).redirectOutput(log.toFile()).start();
        try {
            for (int i = 0; i < 1800 && process.isAlive(); i++) {
                if (Files.exists(port) && Files.readString(port).endsWith("\n")) {
                    String protocol = client.run(Integer.parseInt(Files.readString(port).trim()));
                    assertTrue(process.waitFor(15, TimeUnit.SECONDS));
                    assertEquals(0, process.exitValue(), Files.readString(log));
                    if (protocol != null) assertEquals(protocol, Files.readString(directory.resolve(mode + ".protocol")));
                    return true;
                }
                Thread.sleep(100);
            }
            throw new AssertionError("TLS peer failed to start " + Files.readString(log));
        } finally {
            if (process.isAlive()) process.destroyForcibly();
        }
    }

    @Test void sessionValuesNotifyReplacedBindingsBeforeRemoval() throws Exception {
        var engine = context().createSSLEngine();
        SSLSession session = engine.getSession();
        var events = new ArrayList<String>();
        class Binding implements SSLSessionBindingListener {
            final String value;
            Binding(String value) { this.value = value; }
            public void valueBound(SSLSessionBindingEvent event) {
                InvocationEvidence.callback();
                assertSame(session, event.getSession());
                events.add("+" + value + ":" + event.getName());
            }
            public void valueUnbound(SSLSessionBindingEvent event) {
                InvocationEvidence.callback();
                assertSame(session, event.getSession());
                events.add("-" + value + ":" + event.getName());
            }
        }
        var first = new Binding("old");
        var second = new Binding("new");
        session.putValue("tag", first);
        session.putValue("tag", second);
        assertSame(second, session.getValue("tag"));
        session.removeValue("tag");
        assertEquals(List.of("+old:tag", "-old:tag", "+new:tag", "-new:tag"), events);
        assertNull(session.getValue("tag"));
    }

    @Test @SuppressWarnings("removal")
    void layeredSocketReportsTheHandshakeIdentityAndNegotiatedSession() throws Exception {
        var tls = context();
        var loopback = InetAddress.getByName("127.0.0.1");
        var sockets = tls.getSocketFactory();
        assertInstanceOf(SSLServerSocketFactory.class, SSLServerSocketFactory.getDefault());
        if (withPeer("tls", port -> checkSocket(sockets, loopback, port))) return;
        try (var listener = tls.getServerSocketFactory().createServerSocket(0, 1, loopback);
             var executor = Executors.newVirtualThreadPerTaskExecutor()) {
            listener.setSoTimeout(5000);
            var reply = executor.submit(() -> {
                try (var accepted = (SSLSocket) listener.accept()) {
                    accepted.setSoTimeout(5000);
                    int number = accepted.getInputStream().read();
                    accepted.getOutputStream().write(number + 1);
                    return accepted.getSession().getProtocol();
                }
            });
            String protocol = checkSocket(sockets, loopback, listener.getLocalPort());
            assertEquals(protocol, reply.get(5, TimeUnit.SECONDS));
        }
    }

    @SuppressWarnings("removal")
    private static String checkSocket(SSLSocketFactory sockets, InetAddress loopback, int port) throws Exception {
        try (var tcp = new Socket(loopback, port);
             var client = (SSLSocket) sockets.createSocket(tcp, "localhost", port, true)) {
            client.setSoTimeout(5000);
            var parameters = client.getSSLParameters();
            parameters.setEndpointIdentificationAlgorithm("HTTPS");
            parameters.setServerNames(List.of(new SNIHostName("localhost")));
            client.setSSLParameters(parameters);
            var handshake = new CompletableFuture<HandshakeCompletedEvent>();
            HandshakeCompletedListener receiver = handshake::complete;
            HandshakeCompletedListener capture = event -> receiver.handshakeCompleted(event);
            client.addHandshakeCompletedListener(capture);
            client.startHandshake();
            var event = handshake.get(5, TimeUnit.SECONDS);
            assertSame(client, event.getSocket());
            var session = (ExtendedSSLSession) event.getSession();
            assertEquals(OWNER, session.getPeerPrincipal());
            assertThrows(IllegalArgumentException.class,
                    () -> session.exportKeyingMaterialData("fixture", null, 0));
            assertThrows(IllegalArgumentException.class,
                    () -> session.exportKeyingMaterialKey("", "fixture", null, 32));
            assertEquals(List.of(new SNIHostName("localhost")), session.getRequestedServerNames());
            assertTrue(session.getLocalSupportedSignatureAlgorithms().length > 0);
            assertNotNull(session.getPeerSupportedSignatureAlgorithms());
            assertTrue(session.getStatusResponses().isEmpty());
            assertThrows(UnsupportedOperationException.class, event::getPeerCertificateChain);
            SSLSession legacy = session;
            assertThrows(UnsupportedOperationException.class, legacy::getPeerCertificateChain);
            client.getOutputStream().write(18);
            assertEquals(19, client.getInputStream().read());
            return session.getProtocol();
        }
    }

    @Test void distinguishedNamesRoundTripAndCredentialDestructionDropsOnlyLocalReferences() throws Exception {
        var encoded = cert.getSubjectX500Principal().getEncoded();
        var name = new X500Principal(encoded);
        encoded[0] = 0;
        assertEquals(OWNER, name);
        assertEquals(OWNER.hashCode(), name.hashCode());
        assertEquals("cn=localhost", name.getName(X500Principal.CANONICAL));
        assertEquals("CN=localhost", name.toString());
        assertThrows(IllegalArgumentException.class, () -> name.getName("unknown"));
        var key = (PrivateKey) store.getKey(ALIAS, PASSWORD.toCharArray());
        var anonymous = new X500PrivateCredential(cert, key);
        var named = new X500PrivateCredential(cert, key, ALIAS);
        assertNull(anonymous.getAlias());
        assertEquals(ALIAS, named.getAlias());
        assertSame(cert, named.getCertificate());
        assertSame(key, named.getPrivateKey());
        named.destroy();
        assertTrue(named.isDestroyed());
        assertNull(named.getPrivateKey());
        assertNull(named.getCertificate());
        assertNull(named.getAlias());
        assertFalse(anonymous.isDestroyed());
        assertSame(key, anonymous.getPrivateKey());
        anonymous.destroy();
    }

    private static PKIXParameters pathOptions() throws Exception {
        var anchor = new TrustAnchor(OWNER, cert.getPublicKey(), null);
        var options = new PKIXParameters(Set.of(anchor));
        options.setRevocationEnabled(false);
        options.setInitialPolicies(Set.of("1.2.3.4"));
        options.setExplicitPolicyRequired(true);
        return options;
    }

    @Test void policyTreeContainsTheRequiredLeafAndRejectsUnrelatedPolicies() throws Exception {
        var path = CertificateFactory.getInstance("X.509").generateCertPath(List.of(cert));
        var validator = CertPathValidator.getInstance("PKIX");
        var options = pathOptions();
        var result = (PKIXCertPathValidatorResult) validator.validate(path, options);
        PolicyNode root = result.getPolicyTree();
        assertNull(root.getParent());
        assertEquals(0, root.getDepth());
        assertEquals("2.5.29.32.0", root.getValidPolicy());
        var children = root.getChildren();
        PolicyNode leaf = children.next();
        assertSame(root, leaf.getParent());
        assertFalse(children.hasNext());
        assertEquals(1, leaf.getDepth());
        assertEquals("1.2.3.4", leaf.getValidPolicy());
        assertTrue(leaf.getExpectedPolicies().contains(leaf.getValidPolicy()));
        assertFalse(leaf.isCritical());
        assertTrue(leaf.getPolicyQualifiers().isEmpty());
        options.setInitialPolicies(Set.of("1.2.3.5"));
        var error = assertThrows(CertPathValidatorException.class, () -> validator.validate(path, options));
        var reason = observed(CertPathValidatorException.Reason.class, error.getReason());
        assertEquals(PKIXReason.INVALID_POLICY, reason);
    }

    @Test void localRevocationListSuppliesTheReasonExtension() throws Exception {
        var path = CertificateFactory.getInstance("X.509").generateCertPath(List.of(cert));
        var validator = CertPathValidator.getInstance("PKIX");
        var options = pathOptions();
        var checker = (PKIXRevocationChecker) validator.getRevocationChecker();
        checker.setOcspResponderCert(cert);
        assertSame(cert, checker.getOcspResponderCert());
        checker.setOptions(Set.of(PKIXRevocationChecker.Option.PREFER_CRLS, PKIXRevocationChecker.Option.NO_FALLBACK));
        options.addCertPathChecker(checker);
        options.addCertStore(CertStore.getInstance("Collection", new CollectionCertStoreParameters(List.of(crl))));
        var error = assertThrows(CertPathValidatorException.class, () -> validator.validate(path, options));
        assertEquals(CertPathValidatorException.BasicReason.REVOKED, error.getReason());
        var revoked = assertInstanceOf(CertificateRevokedException.class, error.getCause());
        assertEquals(CRLReason.SUPERSEDED, revoked.getRevocationReason());
        java.security.cert.Extension reason = revoked.getExtensions().get("2.5.29.21");
        assertEquals("2.5.29.21", reason.getId());
        assertFalse(reason.isCritical());
        assertArrayEquals(new byte[]{10, 1, 4}, reason.getValue());
        var bytes = new ByteArrayOutputStream();
        reason.encode(bytes);
        assertArrayEquals(new byte[]{48, 10, 6, 3, 85, 29, 21, 4, 3, 10, 1, 4}, bytes.toByteArray());
    }

    @Test @SuppressWarnings("removal")
    void historicalCertificateViewsUseZeroBasedVersionsAndVerifyTheSameEncoding() throws Exception {
        javax.security.cert.X509Certificate view = new CertificateAdapters.Historical(cert);
        view.checkValidity();
        view.checkValidity(view.getNotBefore());
        view.checkValidity(view.getNotAfter());
        assertThrows(javax.security.cert.CertificateExpiredException.class,
                () -> view.checkValidity(new Date(view.getNotAfter().getTime() + 1)));
        assertThrows(javax.security.cert.CertificateNotYetValidException.class,
                () -> view.checkValidity(new Date(view.getNotBefore().getTime() - 1)));
        assertEquals(2, view.getVersion());
        assertEquals(cert.getSerialNumber(), view.getSerialNumber());
        assertEquals(OWNER, new X500Principal(view.getIssuerDN().getName()));
        assertEquals(OWNER, new X500Principal(view.getSubjectDN().getName()));
        assertEquals(cert.getSigAlgName(), view.getSigAlgName());
        assertEquals(cert.getSigAlgOID(), view.getSigAlgOID());
        assertArrayEquals(cert.getSigAlgParams(), view.getSigAlgParams());
        javax.security.cert.Certificate encoded = new CertificateAdapters.Encoded(view);
        assertEquals(view, encoded);
        assertEquals(view.hashCode(), encoded.hashCode());
        assertEquals(cert.getPublicKey(), encoded.getPublicKey());
        assertArrayEquals(cert.getEncoded(), encoded.getEncoded());
        assertTrue(encoded.toString().contains("localhost"));
        encoded.verify(encoded.getPublicKey());
        encoded.verify(encoded.getPublicKey(), Signature.getInstance(view.getSigAlgName()).getProvider().getName());
    }

    @Test @SuppressWarnings("removal")
    void streamDecodeOnlyReplacesAnIdentityAfterACompleteCertificate() throws Exception {
        java.security.Certificate sender = new CertificateAdapters.Exchange(cert);
        var bytes = new ByteArrayOutputStream();
        sender.encode(bytes);
        java.security.Certificate receiver = new CertificateAdapters.Exchange(null);
        receiver.decode(new ByteArrayInputStream(bytes.toByteArray()));
        assertEquals("X.509", receiver.getFormat());
        assertEquals(OWNER, receiver.getPrincipal());
        assertEquals(OWNER, receiver.getGuarantor());
        assertEquals(OWNER.getName(), receiver.toString(false));
        assertTrue(receiver.toString(true).contains(cert.getSigAlgName()));
        assertThrows(IOException.class, () -> receiver.decode(InputStream.nullInputStream()));
        assertEquals(cert.getPublicKey(), receiver.getPublicKey());
    }

    @Test void inheritedRevocationLookupAndPathSerializationReconstructTheCertificate() throws Exception {
        var leaf = new CertificateAdapters.Leaf(cert);
        assertEquals(OWNER, leaf.getIssuerX500Principal());
        assertEquals(OWNER, leaf.getSubjectX500Principal());
        var list = new CertificateAdapters.ListView(crl);
        assertEquals(OWNER, list.getIssuerX500Principal());
        var record = new CertificateAdapters.RecordView(list.getRevokedCertificate(leaf));
        assertEquals(CRLReason.SUPERSEDED, record.getRevocationReason());
        assertEquals(crl.getRevokedCertificate(cert), record);
        var path = CertificateFactory.getInstance("X.509").generateCertPath(List.of(leaf));
        var buffer = new ByteArrayOutputStream();
        try (var out = new ObjectOutputStream(buffer)) {
            out.writeObject(new CertificateAdapters.PathView(path));
        }
        try (var in = new ObjectInputStream(new ByteArrayInputStream(buffer.toByteArray()))) {
            var restored = assertInstanceOf(CertPath.class, in.readObject());
            assertEquals(path, restored);
            assertEquals(List.of(cert), restored.getCertificates());
            assertFalse(restored instanceof CertificateAdapters.PathView);
        }
    }

    @Test void providerBridgesParseSelectBuildAndValidateALocalPath() throws Exception {
        CertificateFactory factory = new CertificateAdapters.LocalCertificateFactory(CertificateFactory.getInstance("X.509"));
        assertEquals(cert, factory.generateCertificate(new ByteArrayInputStream(cert.getEncoded())));
        assertEquals(crl, factory.generateCRL(new ByteArrayInputStream(crl.getEncoded())));
        var source = new CollectionCertStoreParameters(List.of(cert, crl));
        CertStore repository = new CertificateAdapters.LocalCertStore(CertStore.getInstance("Collection", source));
        var target = new X509CertSelector();
        target.setCertificate(cert);
        assertEquals(List.of(cert), List.copyOf(repository.getCertificates(target)));
        assertEquals(List.of(crl), List.copyOf(repository.getCRLs(null)));
        target.setSerialNumber(cert.getSerialNumber().add(BigInteger.ONE));
        assertTrue(repository.getCertificates(target).isEmpty());
        target.setSerialNumber(null);
        CertPathBuilder builder = new CertificateAdapters.LocalCertPathBuilder(CertPathBuilder.getInstance("PKIX"));
        var options = new PKIXBuilderParameters(Set.of(new TrustAnchor(cert, null)), target);
        options.setRevocationEnabled(false);
        options.addCertStore(repository);
        var built = (PKIXCertPathBuilderResult) builder.build(options);
        assertEquals(cert, built.getTrustAnchor().getTrustedCert());
        assertTrue(built.getCertPath().getCertificates().isEmpty());
        CertPathValidator validator = new CertificateAdapters.LocalCertPathValidator(CertPathValidator.getInstance("PKIX"));
        var result = (PKIXCertPathValidatorResult) validator.validate(built.getCertPath(), options);
        assertEquals(cert.getPublicKey(), result.getPublicKey());
    }

    @Test void checkersConsumeOnlyHandledExtensionsAndRejectRevokedEntries() throws Exception {
        PKIXCertPathChecker usage = new CertificateAdapters.Usage();
        assertEquals(Set.of("2.5.29.15"), usage.getSupportedExtensions());
        var unresolved = new HashSet<>(Set.of("2.5.29.15", "other"));
        usage.check(cert, unresolved);
        assertEquals(Set.of("other"), unresolved);
        assertNotSame(usage, usage.clone());
        usage.check(cert);
        PKIXCertPathChecker revocation = new CertificateAdapters.LocalRevocations(crl);
        CertPathChecker checker = revocation;
        assertFalse(checker.isForwardCheckingSupported());
        assertThrows(CertPathValidatorException.class, () -> checker.init(true));
        checker.init(false);
        var failure = assertThrows(CertPathValidatorException.class, () -> revocation.check(cert));
        assertEquals("local revocation", failure.getMessage());
    }

    @Test void qualifierEncodingIsDefensivelyCopied() throws Exception {
        // id-qt-cps followed by an IA5String URL.
        byte[] bytes = HexFormat.of().parseHex("301506082b060105050702011609687474703a2f2f612f");
        var qualifier = new PolicyQualifierInfo(bytes);
        assertEquals("1.3.6.1.5.5.7.2.1", qualifier.getPolicyQualifierId());
        bytes[0] = 0;
        qualifier.getEncoded()[0] = 0;
        assertEquals(48, qualifier.getEncoded()[0]);
        assertTrue(qualifier.toString().contains(qualifier.getPolicyQualifierId()));
        assertThrows(IOException.class, () -> new PolicyQualifierInfo(bytes));
    }

    @Test void callbackDispatchDistinguishesPrivateAndSecretKeyAliases() throws Exception {
        var privateRequest = new PrivateKeyCallback(new PrivateKeyCallback.AliasRequest(ALIAS));
        var secretRequest = new SecretKeyCallback(new SecretKeyCallback.AliasRequest("session"));
        var symmetric = javax.crypto.KeyGenerator.getInstance("AES").generateKey();
        assertNull(privateRequest.getKey());
        assertNull(secretRequest.getKey());
        var requests = List.of(privateRequest, secretRequest);
        for (var callback : requests) {
            if (callback instanceof PrivateKeyCallback selected) {
                var request = observed(PrivateKeyCallback.Request.class, selected.getRequest());
                var alias = assertInstanceOf(PrivateKeyCallback.AliasRequest.class, request).getAlias();
                var key = (PrivateKey) store.getKey(alias, PASSWORD.toCharArray());
                selected.setKey(key, store.getCertificateChain(alias));
            } else if (callback instanceof SecretKeyCallback selected) {
                var request = observed(SecretKeyCallback.Request.class, selected.getRequest());
                var alias = assertInstanceOf(SecretKeyCallback.AliasRequest.class, request).getAlias();
                selected.setKey(Map.of("session", symmetric).get(alias));
            }
        }
        assertSame(symmetric, secretRequest.getKey());
        assertEquals("EC", privateRequest.getKey().getAlgorithm());
        assertArrayEquals(new Certificate[]{cert}, privateRequest.getChain());
    }
}
