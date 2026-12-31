// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.net.*;
import java.nio.ByteBuffer;
import java.security.*;
import java.security.cert.Certificate;
import java.security.cert.CertificateException;
import java.security.cert.X509Certificate;
import java.util.*;
import javax.net.*;
import javax.net.ssl.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class TlsProviderTest {
    static class LocalKeyManagerFactorySpi extends KeyManagerFactorySpi {
        final KeyManagerFactory delegate;
        LocalKeyManagerFactorySpi(KeyManagerFactory delegate) { super(); this.delegate = delegate; }
        protected void engineInit(KeyStore ks, char[] password)
                throws KeyStoreException, NoSuchAlgorithmException, UnrecoverableKeyException {
            delegate.init(ks, password);
        }
        protected void engineInit(ManagerFactoryParameters spec) throws InvalidAlgorithmParameterException {
            delegate.init(spec);
        }
        protected KeyManager[] engineGetKeyManagers() { return delegate.getKeyManagers(); }
    }

    static class LocalKeyManagerFactory extends KeyManagerFactory {
        LocalKeyManagerFactory(KeyManagerFactory target) {
            super(new LocalKeyManagerFactorySpi(target), target.getProvider(), target.getAlgorithm());
        }
    }

    static class LocalTrustManagerFactorySpi extends TrustManagerFactorySpi {
        final TrustManagerFactory delegate;
        LocalTrustManagerFactorySpi(TrustManagerFactory delegate) { super(); this.delegate = delegate; }
        protected void engineInit(KeyStore ks) throws KeyStoreException { delegate.init(ks); }
        protected void engineInit(ManagerFactoryParameters spec) throws InvalidAlgorithmParameterException {
            delegate.init(spec);
        }
        protected TrustManager[] engineGetTrustManagers() { return delegate.getTrustManagers(); }
    }

    static class LocalTrustManagerFactory extends TrustManagerFactory {
        LocalTrustManagerFactory(TrustManagerFactory target) {
            super(new LocalTrustManagerFactorySpi(target), target.getProvider(), target.getAlgorithm());
        }
    }

    static class LocalSSLContextSpi extends SSLContextSpi {
        final SSLContext delegate;
        LocalSSLContextSpi(SSLContext delegate) { super(); this.delegate = delegate; }
        protected void engineInit(KeyManager[] km, TrustManager[] tm, SecureRandom sr)
                throws KeyManagementException {
            delegate.init(km, tm, sr);
        }
        protected SSLSocketFactory engineGetSocketFactory() { return delegate.getSocketFactory(); }
        protected SSLServerSocketFactory engineGetServerSocketFactory() {
            return delegate.getServerSocketFactory();
        }
        protected SSLEngine engineCreateSSLEngine() { return delegate.createSSLEngine(); }
        protected SSLEngine engineCreateSSLEngine(String host, int port) {
            return delegate.createSSLEngine(host, port);
        }
        protected SSLSessionContext engineGetServerSessionContext() {
            return delegate.getServerSessionContext();
        }
        protected SSLSessionContext engineGetClientSessionContext() {
            return delegate.getClientSessionContext();
        }
    }

    static class LocalSSLContext extends SSLContext {
        LocalSSLContext(SSLContext target) {
            super(new LocalSSLContextSpi(target), target.getProvider(), target.getProtocol());
        }
    }

    static class Keys extends X509ExtendedKeyManager {
        final X509ExtendedKeyManager delegate;
        Keys(X509ExtendedKeyManager delegate) { super(); this.delegate = delegate; }
        public String[] getClientAliases(String keyType, Principal[] issuers) {
            return delegate.getClientAliases(keyType, issuers);
        }
        public String chooseClientAlias(String[] keyType, Principal[] issuers, Socket socket) {
            return delegate.chooseClientAlias(keyType, issuers, socket);
        }
        public String[] getServerAliases(String keyType, Principal[] issuers) {
            return delegate.getServerAliases(keyType, issuers);
        }
        public String chooseServerAlias(String keyType, Principal[] issuers, Socket socket) {
            return delegate.chooseServerAlias(keyType, issuers, socket);
        }
        public X509Certificate[] getCertificateChain(String alias) {
            return delegate.getCertificateChain(alias);
        }
        public PrivateKey getPrivateKey(String alias) { return delegate.getPrivateKey(alias); }
    }

    static class Trust extends X509ExtendedTrustManager {
        final X509ExtendedTrustManager delegate;
        Trust(X509ExtendedTrustManager delegate) { super(); this.delegate = delegate; }
        public void checkClientTrusted(X509Certificate[] chain, String authType, Socket socket)
                throws CertificateException {
            delegate.checkClientTrusted(chain, authType, socket);
        }
        public void checkServerTrusted(X509Certificate[] chain, String authType, Socket socket)
                throws CertificateException {
            delegate.checkServerTrusted(chain, authType, socket);
        }
        public void checkClientTrusted(X509Certificate[] chain, String authType, SSLEngine engine)
                throws CertificateException {
            delegate.checkClientTrusted(chain, authType, engine);
        }
        public void checkServerTrusted(X509Certificate[] chain, String authType, SSLEngine engine)
                throws CertificateException {
            delegate.checkServerTrusted(chain, authType, engine);
        }
        public void checkClientTrusted(X509Certificate[] chain, String authType) throws CertificateException {
            delegate.checkClientTrusted(chain, authType);
        }
        public void checkServerTrusted(X509Certificate[] chain, String authType) throws CertificateException {
            delegate.checkServerTrusted(chain, authType);
        }
        public X509Certificate[] getAcceptedIssuers() { return delegate.getAcceptedIssuers(); }
    }

    static class Session extends ExtendedSSLSession {
        final ExtendedSSLSession delegate;
        Session(ExtendedSSLSession delegate) { super(); this.delegate = delegate; }
        public String[] getLocalSupportedSignatureAlgorithms() {
            return delegate.getLocalSupportedSignatureAlgorithms();
        }
        public String[] getPeerSupportedSignatureAlgorithms() {
            return delegate.getPeerSupportedSignatureAlgorithms();
        }
        public byte[] getId() { return delegate.getId(); }
        public SSLSessionContext getSessionContext() { return delegate.getSessionContext(); }
        public long getCreationTime() { return delegate.getCreationTime(); }
        public long getLastAccessedTime() { return delegate.getLastAccessedTime(); }
        public void invalidate() { delegate.invalidate(); }
        public boolean isValid() { return delegate.isValid(); }
        public void putValue(String name, Object value) { delegate.putValue(name, value); }
        public Object getValue(String name) { return delegate.getValue(name); }
        public void removeValue(String name) { delegate.removeValue(name); }
        public String[] getValueNames() { return delegate.getValueNames(); }
        public Certificate[] getPeerCertificates() throws SSLPeerUnverifiedException {
            return delegate.getPeerCertificates();
        }
        public Certificate[] getLocalCertificates() { return delegate.getLocalCertificates(); }
        public Principal getPeerPrincipal() throws SSLPeerUnverifiedException {
            return delegate.getPeerPrincipal();
        }
        public Principal getLocalPrincipal() { return delegate.getLocalPrincipal(); }
        public String getCipherSuite() { return delegate.getCipherSuite(); }
        public String getProtocol() { return delegate.getProtocol(); }
        public String getPeerHost() { return delegate.getPeerHost(); }
        public int getPeerPort() { return delegate.getPeerPort(); }
        public int getPacketBufferSize() { return delegate.getPacketBufferSize(); }
        public int getApplicationBufferSize() { return delegate.getApplicationBufferSize(); }
    }

    static class Engine extends SSLEngine {
        final SSLEngine delegate;
        Engine(SSLEngine delegate) { super(); this.delegate = delegate; }
        public SSLEngineResult wrap(ByteBuffer[] srcs, int offset, int length, ByteBuffer dst) throws SSLException {
            return delegate.wrap(srcs, offset, length, dst);
        }
        public SSLEngineResult unwrap(ByteBuffer src, ByteBuffer[] dsts, int offset, int length)
                throws SSLException {
            return delegate.unwrap(src, dsts, offset, length);
        }
        public Runnable getDelegatedTask() { return delegate.getDelegatedTask(); }
        public void closeInbound() throws SSLException { delegate.closeInbound(); }
        public boolean isInboundDone() { return delegate.isInboundDone(); }
        public void closeOutbound() { delegate.closeOutbound(); }
        public boolean isOutboundDone() { return delegate.isOutboundDone(); }
        public String[] getSupportedCipherSuites() { return delegate.getSupportedCipherSuites(); }
        public String[] getEnabledCipherSuites() { return delegate.getEnabledCipherSuites(); }
        public void setEnabledCipherSuites(String[] suites) { delegate.setEnabledCipherSuites(suites); }
        public String[] getSupportedProtocols() { return delegate.getSupportedProtocols(); }
        public String[] getEnabledProtocols() { return delegate.getEnabledProtocols(); }
        public void setEnabledProtocols(String[] protocols) { delegate.setEnabledProtocols(protocols); }
        public SSLSession getSession() { return delegate.getSession(); }
        public void beginHandshake() throws SSLException { delegate.beginHandshake(); }
        public SSLEngineResult.HandshakeStatus getHandshakeStatus() { return delegate.getHandshakeStatus(); }
        public void setUseClientMode(boolean mode) { delegate.setUseClientMode(mode); }
        public boolean getUseClientMode() { return delegate.getUseClientMode(); }
        public void setNeedClientAuth(boolean need) { delegate.setNeedClientAuth(need); }
        public boolean getNeedClientAuth() { return delegate.getNeedClientAuth(); }
        public void setWantClientAuth(boolean want) { delegate.setWantClientAuth(want); }
        public boolean getWantClientAuth() { return delegate.getWantClientAuth(); }
        public void setEnableSessionCreation(boolean flag) { delegate.setEnableSessionCreation(flag); }
        public boolean getEnableSessionCreation() { return delegate.getEnableSessionCreation(); }
        Engine(SSLContext context, String host, int port) {
            super(host, port);
            delegate = context.createSSLEngine(host, port);
        }
    }

    @Test void emptyKeyStoresCannotSupplyAliasesOrTrustAnchors() throws Exception {
        var store = KeyStore.getInstance("PKCS12");
        store.load(null, null);
        var keys = new LocalKeyManagerFactory(KeyManagerFactory.getInstance("SunX509"));
        assertThrows(IllegalStateException.class, keys::getKeyManagers);
        keys.init(store, null);
        var key = new Keys((X509ExtendedKeyManager) keys.getKeyManagers()[0]);
        assertNull(key.chooseServerAlias("EC", null, null));
        assertNull(key.chooseEngineServerAlias("EC", null, null));
        var trust = new LocalTrustManagerFactory(TrustManagerFactory.getInstance("PKIX"));
        trust.init(store);
        var manager = new Trust((X509ExtendedTrustManager) trust.getTrustManagers()[0]);
        assertEquals(0, manager.getAcceptedIssuers().length);
        assertThrows(IllegalArgumentException.class, () -> manager.checkServerTrusted(new X509Certificate[0], "EC"));
        var tls = new LocalSSLContext(SSLContext.getInstance("TLS"));
        assertThrows(IllegalStateException.class, tls::getSocketFactory);
        tls.init(new KeyManager[]{key}, new TrustManager[]{manager}, null);
        assertEquals("localhost", tls.createSSLEngine("localhost", 443).getPeerHost());
        assertNotSame(tls.getServerSessionContext(), tls.getClientSessionContext());
        assertTrue(tls.getSupportedSSLParameters().getProtocols().length > 0);
        assertTrue(tls.getDefaultSSLParameters().getCipherSuites().length > 0);
    }

    @Test void defaultEngineOperationsUseTheDelegateAndPreservePeerHints() throws Exception {
        var context = SSLContext.getDefault();
        var anonymous = new Engine(context.createSSLEngine());
        assertNull(anonymous.getPeerHost());
        assertEquals(-1, anonymous.getPeerPort());
        var engine = new Engine(context, "localhost", 443);
        assertEquals("localhost", engine.getPeerHost());
        assertEquals(443, engine.getPeerPort());
        engine.setUseClientMode(true);
        var before = new Session((ExtendedSSLSession) engine.getSession());
        assertFalse(before.isValid());
        assertThrows(SSLPeerUnverifiedException.class, before::getPeerCertificates);
        assertThrows(UnsupportedOperationException.class, () -> before.exportKeyingMaterialData("test", null, 8));
        engine.beginHandshake();
        var output = ByteBuffer.allocate(engine.getSession().getPacketBufferSize());
        var result = engine.wrap(ByteBuffer.allocate(0), output);
        assertEquals(SSLEngineResult.Status.OK, result.getStatus());
        assertTrue(result.bytesProduced() > 0);
        assertEquals(output.position(), result.bytesProduced());
        engine.closeOutbound();
    }
}
