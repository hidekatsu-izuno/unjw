// SPDX-License-Identifier: Apache-2.0

package others;

import java.math.BigInteger;
import java.security.cert.X509CertSelector;
import java.util.*;
import java.util.function.BiFunction;
import javax.net.ssl.*;
import javax.security.auth.x500.X500Principal;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class TransportSettingsTest {
    @SuppressWarnings("deprecation")
    @Test
    void selectorCopiesNamesDatesAndUsageFlags() throws Exception {
        var selector = new X509CertSelector();
        assertNull(selector.getAuthorityKeyIdentifier());
        assertNull(selector.getSubjectPublicKey());
        assertTrue(selector.getMatchAllSubjectAltNames());
        selector.setSerialNumber(BigInteger.TEN);
        assertEquals(BigInteger.TEN, selector.getSerialNumber());
        var issuer = new X500Principal("CN=Issuer");
        var subject = new X500Principal("CN=Subject");
        selector.setIssuer(issuer);
        selector.setSubject(subject);
        assertEquals(issuer, selector.getIssuer());
        assertEquals(subject, selector.getSubject());
        selector.setIssuer("CN=Issuer");
        selector.setSubject("CN=Subject");
        assertEquals("CN=Issuer", selector.getIssuerAsString());
        assertEquals("CN=Subject", selector.getSubjectAsString());
        byte[] encoded = issuer.getEncoded();
        selector.setIssuer(encoded);
        selector.setSubject(subject.getEncoded());
        encoded[0] = 0;
        assertArrayEquals(issuer.getEncoded(), selector.getIssuerAsBytes());
        assertArrayEquals(subject.getEncoded(), selector.getSubjectAsBytes());
        Date check = new Date(1000);
        selector.setCertificateValid(check);
        check.setTime(0);
        assertEquals(1000, selector.getCertificateValid().getTime());
        boolean[] usage = {true, false, true};
        selector.setKeyUsage(usage);
        usage[0] = false;
        assertArrayEquals(new boolean[]{true, false, true}, selector.getKeyUsage());
        assertTrue(selector.toString().contains("CN=Issuer"));
    }

    @Test
    void serverNamesAreCopiedAndCannotRepeatAType() {
        SSLParameters params = new SSLParameters();
        SNIHostName host = new SNIHostName("example.org");
        var list = new ArrayList<SNIServerName>(List.of(host));
        params.setServerNames(list);
        list.clear();
        assertEquals(List.of(host), params.getServerNames());
        assertThrows(UnsupportedOperationException.class, () -> params.getServerNames().clear());
        assertThrows(IllegalArgumentException.class, () -> params.setServerNames(List.of(host, host)));
        var matcher = SNIHostName.createSNIMatcher("example[.]org");
        params.setSNIMatchers(List.of(matcher));
        assertEquals(1, params.getSNIMatchers().size());
        assertTrue(params.getSNIMatchers().iterator().next().matches(host));
        assertThrows(IllegalArgumentException.class, () -> params.setSNIMatchers(List.of(matcher, matcher)));
    }

    @Test
    void engineSettingsAreAvailableBeforeOpeningATransport() throws Exception {
        SSLEngine engine = SSLContext.getDefault().createSSLEngine("example.org", 443);
        assertEquals("example.org", engine.getPeerHost());
        assertEquals(443, engine.getPeerPort());
        assertTrue(engine.getSupportedProtocols().length > 0);
        assertTrue(engine.getSupportedCipherSuites().length > 0);
        engine.setUseClientMode(false);
        assertFalse(engine.getUseClientMode());
        engine.setNeedClientAuth(true);
        assertTrue(engine.getNeedClientAuth());
        assertFalse(engine.getWantClientAuth());
        engine.setWantClientAuth(true);
        assertFalse(engine.getNeedClientAuth());
        assertTrue(engine.getWantClientAuth());
        assertNull(engine.getHandshakeSession());
        assertNull(engine.getHandshakeApplicationProtocol());
        assertNull(engine.getApplicationProtocol());
        BiFunction<SSLEngine, List<String>, String> selector = (peer, protocols) -> protocols.getFirst();
        engine.setHandshakeApplicationProtocolSelector(selector);
        assertSame(selector, engine.getHandshakeApplicationProtocolSelector());
        SSLSession session = engine.getSession();
        assertFalse(session.isValid());
        assertNull(session.getLocalPrincipal());
        assertNull(session.getLocalCertificates());
        assertTrue(session.getPacketBufferSize() > 0);
        assertTrue(session.getApplicationBufferSize() > 0);
        Object value = new Object();
        session.putValue("key", value);
        assertSame(value, session.getValue("key"));
        assertTrue(Arrays.asList(session.getValueNames()).contains("key"));
        session.removeValue("key");
        assertNull(session.getValue("key"));
        engine.closeInbound();
        engine.closeOutbound();
        assertTrue(engine.isInboundDone());
        assertTrue(engine.isOutboundDone());
    }
}
