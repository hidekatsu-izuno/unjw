// SPDX-License-Identifier: Apache-2.0

package others;

import java.io.*;
import java.math.BigInteger;
import java.net.URI;
import java.security.CodeSigner;
import java.security.InvalidAlgorithmParameterException;
import java.security.KeyPairGenerator;
import java.security.KeyStore;
import java.security.PublicKey;
import java.security.Timestamp;
import java.security.cert.*;
import java.util.*;
import javax.security.auth.x500.X500Principal;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class CertificateProviderTest {
    private static final X500Principal CA = new X500Principal("CN=Test CA");

    @Test
    void emptyPathRoundTripsThroughTheInstalledProvider() throws Exception {
        var provider = CertificateFactory.getInstance("X.509").getProvider();
        var factory = CertificateFactory.getInstance("X.509", provider);
        var service = provider.getService("CertificateFactory", "X.509");
        var spi = (CertificateFactorySpi) service.newInstance(null);
        CertPath path = factory.generateCertPath(List.of());
        assertTrue(path.getEncodings().hasNext());
        assertTrue(spi.engineGetCertPathEncodings().hasNext());
        assertEquals(path, spi.engineGenerateCertPath(List.of()));
        assertEquals(path, spi.engineGenerateCertPath(new ByteArrayInputStream(path.getEncoded())));
        for (String format : List.of("PkiPath", "PKCS7")) {
            byte[] encoded = path.getEncoded(format);
            assertTrue(encoded.length > 0);
            assertEquals(path, spi.engineGenerateCertPath(new ByteArrayInputStream(encoded), format));
        }
        assertThrows(CertificateEncodingException.class, () -> path.getEncoded("unknown"));
        assertTrue(path.toString().contains("X.509"));
        byte[] malformed = {1, 2, 3};
        assertThrows(CertificateException.class, () -> factory.generateCertificates(new ByteArrayInputStream(malformed)));
        assertThrows(CRLException.class, () -> factory.generateCRLs(new ByteArrayInputStream(malformed)));
        assertThrows(CertificateException.class, () -> spi.engineGenerateCertificate(new ByteArrayInputStream(malformed)));
        assertThrows(CertificateException.class, () -> spi.engineGenerateCertificates(new ByteArrayInputStream(malformed)));
        assertThrows(CRLException.class, () -> spi.engineGenerateCRL(new ByteArrayInputStream(malformed)));
        assertThrows(CRLException.class, () -> spi.engineGenerateCRLs(new ByteArrayInputStream(malformed)));
    }

    @Test
    void timestampAndSignerCopyDatesAndCompareByValue() throws Exception {
        var path = CertificateFactory.getInstance("X.509").generateCertPath(List.of());
        var date = new Date(42);
        var timestamp = new Timestamp(date, path);
        date.setTime(0);
        timestamp.getTimestamp().setTime(100);
        assertEquals(42, timestamp.getTimestamp().getTime());
        assertSame(path, timestamp.getSignerCertPath());
        var duplicate = new Timestamp(new Date(42), path);
        assertTrue(timestamp.equals(duplicate));
        assertEquals(timestamp.hashCode(), duplicate.hashCode());
        assertFalse(timestamp.toString().isBlank());
        var signer = new CodeSigner(path, timestamp);
        var copy = new CodeSigner(path, duplicate);
        assertTrue(signer.equals(copy));
        assertEquals(signer.hashCode(), copy.hashCode());
        assertFalse(signer.equals(new CodeSigner(path, null)));
    }

    @Test
    void revocationDetailsAreImmutable() {
        var date = new Date(3000);
        var revoked = new CertificateRevokedException(date, CRLReason.SUPERSEDED, CA, Map.of());
        date.setTime(0);
        revoked.getRevocationDate().setTime(0);
        assertEquals(3000, revoked.getRevocationDate().getTime());
        assertEquals(CRLReason.SUPERSEDED, revoked.getRevocationReason());
        assertEquals(CA, revoked.getAuthorityName());
        assertNull(revoked.getInvalidityDate());
        assertTrue(revoked.getExtensions().isEmpty());
        assertTrue(revoked.getMessage().contains("SUPERSEDED"));
        assertThrows(NullPointerException.class,
                () -> new CertificateRevokedException(null, CRLReason.UNSPECIFIED, CA, Map.of()));
    }

    @Test
    void pathProvidersExposeTheSameAlgorithmByNameAndInstance() throws Exception {
        var provider = CertPathValidator.getInstance("PKIX").getProvider();
        var named = CertPathValidator.getInstance("PKIX", provider.getName());
        var selected = CertPathValidator.getInstance("PKIX", provider);
        assertEquals("PKIX", selected.getAlgorithm());
        assertSame(named.getProvider(), selected.getProvider());
        assertSame(provider, CertPathBuilder.getInstance("PKIX", provider).getProvider());
        var build = (CertPathBuilderSpi) provider.getService("CertPathBuilder", "PKIX").newInstance(null);
        assertThrows(InvalidAlgorithmParameterException.class, () -> build.engineBuild(null));
        var validate = (CertPathValidatorSpi) provider.getService("CertPathValidator", "PKIX").newInstance(null);
        var path = CertificateFactory.getInstance("X.509").generateCertPath(List.of());
        assertThrows(InvalidAlgorithmParameterException.class, () -> validate.engineValidate(path, null));
    }

    @Test
    void trustSettingsAreDefensivelyCopied() throws Exception {
        PublicKey key = KeyPairGenerator.getInstance("Ed25519").generateKeyPair().getPublic();
        TrustAnchor anchor = new TrustAnchor(CA, key, null);
        assertEquals(CA, anchor.getCA());
        assertEquals(CA.getName(), anchor.getCAName());
        assertSame(key, anchor.getCAPublicKey());
        assertNull(anchor.getTrustedCert());
        assertNull(anchor.getNameConstraints());
        assertTrue(anchor.toString().contains("Test CA"));
        var options = new PKIXParameters(Set.of(anchor));
        assertThrows(InvalidAlgorithmParameterException.class, () -> options.setTrustAnchors(Set.of()));
        Set<String> policies = new HashSet<>(Set.of("1.2.3"));
        options.setInitialPolicies(policies);
        policies.clear();
        assertEquals(Set.of("1.2.3"), options.getInitialPolicies());
        options.setExplicitPolicyRequired(true);
        options.setPolicyMappingInhibited(true);
        options.setAnyPolicyInhibited(true);
        options.setPolicyQualifiersRejected(false);
        options.setSigProvider("sample");
        options.setDate(new Date(42));
        assertTrue(options.isExplicitPolicyRequired());
        assertTrue(options.isPolicyMappingInhibited());
        assertTrue(options.isAnyPolicyInhibited());
        assertFalse(options.getPolicyQualifiersRejected());
        assertEquals("sample", options.getSigProvider());
        assertTrue(options.toString().contains("1.2.3"));
        CertPathParameters params = options;
        PKIXParameters copy = (PKIXParameters) params.clone();
        options.setDate(null);
        assertEquals(new Date(42), copy.getDate());
        var result = new PKIXCertPathValidatorResult(anchor, null, key);
        assertNull(result.getPolicyTree());
        assertNotSame(result, result.clone());
        assertTrue(result.toString().contains("Test CA"));
        CertPathValidatorResult view = result;
        assertNotSame(result, view.clone());
        CertPath path = CertificateFactory.getInstance("X.509").generateCertPath(List.of());
        PKIXCertPathBuilderResult built = new PKIXCertPathBuilderResult(path, anchor, null, key);
        CertPathBuilderResult builder = built;
        assertSame(path, builder.getCertPath());
        assertNotSame(builder, builder.clone());
        assertTrue(built.toString().contains("X.509"));
        KeyStore empty = KeyStore.getInstance("PKCS12");
        empty.load(null, null);
        assertThrows(InvalidAlgorithmParameterException.class, () -> new PKIXParameters(empty));
    }

    @Test
    void inMemoryStoreAndSelectorsDoNotMatchAbsentItems() throws Exception {
        var options = new CollectionCertStoreParameters(List.of());
        var store = CertStore.getInstance("Collection", options);
        CertStoreParameters params = options;
        assertNotSame(options, params.clone());
        assertTrue(options.toString().contains("Collection"));
        var service = store.getProvider().getService("CertStore", "Collection");
        var spi = (CertStoreSpi) service.newInstance(options);
        CertSelector certificate = new X509CertSelector();
        assertFalse(certificate.match(null));
        assertNotSame(certificate, certificate.clone());
        assertTrue(spi.engineGetCertificates(certificate).isEmpty());
        X509CRLSelector selector = new X509CRLSelector();
        selector.setIssuers(Set.of(CA));
        selector.addIssuerName(CA.getEncoded());
        selector.setMinCRLNumber(BigInteger.ONE);
        selector.setMaxCRLNumber(BigInteger.TEN);
        selector.setCertificateChecking(null);
        assertNull(selector.getCertificateChecking());
        assertEquals(BigInteger.ONE, selector.getMinCRL());
        assertEquals(BigInteger.TEN, selector.getMaxCRL());
        assertIterableEquals(List.of(CA), selector.getIssuers());
        assertTrue(selector.toString().contains("maxCRLNumber: 10"));
        CRLSelector revocation = selector;
        assertFalse(revocation.match(null));
        assertNotSame(selector, revocation.clone());
        assertTrue(spi.engineGetCRLs(selector).isEmpty());
        assertTrue(new LDAPCertStoreParameters("example.org").toString().contains("example.org"));
        assertTrue(new URICertStoreParameters(URI.create("https://example.org/")).toString().contains("example.org"));
    }
}
