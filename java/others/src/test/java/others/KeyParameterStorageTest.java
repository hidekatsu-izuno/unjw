// SPDX-License-Identifier: Apache-2.0

package others;

import java.math.BigInteger;
import java.security.spec.*;
import java.security.interfaces.RSAMultiPrimePrivateCrtKey;
import java.security.interfaces.RSAPrivateKey;
import java.security.interfaces.RSAPublicKey;
import javax.crypto.spec.*;
import org.junit.jupiter.api.Test;
import static java.math.BigInteger.*;
import static org.junit.jupiter.api.Assertions.*;

class KeyParameterStorageTest {
    // These distinct marker values test parameter ordering only.
    private final BigInteger a = valueOf(3);
    private final BigInteger b = valueOf(4);
    private final BigInteger c = valueOf(5);
    private final BigInteger d = valueOf(6);
    private final BigInteger e = valueOf(7);
    private final BigInteger f = valueOf(8);

    @Test
    void privateAndPublicSpecsKeepDistinctValues() {
        var privateDsa = new DSAPrivateKeySpec(a, b, c, d);
        var publicDsa = new DSAPublicKeySpec(e, b, c, d);
        assertEquals(a, privateDsa.getX());
        assertEquals(b, privateDsa.getP());
        assertEquals(c, privateDsa.getQ());
        assertEquals(d, privateDsa.getG());
        assertEquals(e, publicDsa.getY());
        assertEquals(b, publicDsa.getP());
        assertEquals(c, publicDsa.getQ());
        assertEquals(d, publicDsa.getG());
        var privateDh = new DHPrivateKeySpec(a, b, c);
        var publicDh = new DHPublicKeySpec(d, b, c);
        assertEquals(a, privateDh.getX());
        assertEquals(c, privateDh.getG());
        assertEquals(d, publicDh.getY());
        assertEquals(b, publicDh.getP());
        var lengths = new DSAGenParameterSpec(2048, 256, 256);
        assertEquals(2048, lengths.getPrimePLength());
        assertEquals(256, lengths.getSubprimeQLength());
        assertThrows(IllegalArgumentException.class, () -> new DSAGenParameterSpec(2048, 256, 128));
    }

    @Test
    void encodedSpecsCopyBothInputAndReturnedBuffers() {
        byte[] source = {1, 2, 3};
        var privateSpec = new PKCS8EncodedKeySpec(source, "RSA");
        var publicSpec = new X509EncodedKeySpec(source);
        source[0] = 9;
        assertEquals("PKCS#8", privateSpec.getFormat());
        assertEquals("X.509", publicSpec.getFormat());
        assertEquals("RSA", privateSpec.getAlgorithm());
        class Sample extends EncodedKeySpec {
            Sample(byte[] data) { super(data); }
            Sample(byte[] data, String algorithm) { super(data, algorithm); }
            public String getFormat() { return "SAMPLE"; }
        }
        EncodedKeySpec spec = new Sample(publicSpec.getEncoded(), "RSA");
        assertEquals("SAMPLE", spec.getFormat());
        spec.getEncoded()[1] = 0;
        assertArrayEquals(new byte[]{1, 2, 3}, spec.getEncoded());
        assertNull(new Sample(source).getAlgorithm());
        assertThrows(IllegalArgumentException.class, () -> new Sample(source, ""));
    }

    @Test
    void namedSpecsRetainPointAndParameterIdentity() {
        var named = new NamedParameterSpec("Ed25519");
        var point = new EdECPoint(true, e);
        var pub = new EdECPublicKeySpec(named, point);
        assertSame(named, pub.getParams());
        assertSame(point, pub.getPoint());
        assertTrue(new EdDSAParameterSpec(true).isPrehash());
        var x = new XECPublicKeySpec(NamedParameterSpec.X25519, f);
        assertEquals(f, x.getU());
        assertSame(NamedParameterSpec.X25519, x.getParams());
        var priv = new XECPrivateKeySpec(x.getParams(), new byte[32]);
        assertSame(NamedParameterSpec.X25519, priv.getParams());
        var field = new ECFieldF2m(163);
        assertEquals(163, field.getFieldSize());
        assertEquals(163, field.getM());
        var prime = new ECFieldFp(valueOf(17));
        assertEquals(5, prime.getFieldSize());
        var p = new ECPoint(b, c);
        assertTrue(p.equals(new ECPoint(b, c)));
        assertEquals(p.hashCode(), new ECPoint(b, c).hashCode());
        assertFalse(p.equals(ECPoint.POINT_INFINITY));
        var params = new ECParameterSpec(new EllipticCurve(prime, ONE, TWO), p, TEN, 1);
        var publicSpec = new ECPublicKeySpec(p, params);
        var privateSpec = new ECPrivateKeySpec(f, params);
        assertSame(p, publicSpec.getW());
        assertSame(params, publicSpec.getParams());
        assertEquals(f, privateSpec.getS());
        assertSame(params, privateSpec.getParams());
        assertThrows(IllegalArgumentException.class, () -> new ECPublicKeySpec(ECPoint.POINT_INFINITY, params));
    }

    @Test
    void optionalRsaParametersArePreserved() {
        var options = new PSSParameterSpec(32);
        var generation = new RSAKeyGenParameterSpec(2048, RSAKeyGenParameterSpec.F4);
        assertEquals(RSAKeyGenParameterSpec.F4, generation.getPublicExponent());
        assertNull(new RSAPublicKeySpec(a, b).getParams());
        assertNull(new RSAPrivateKeySpec(a, c).getParams());
        var publicSpec = new RSAPublicKeySpec(a, b, options);
        assertSame(options, publicSpec.getParams());
        assertEquals(a, publicSpec.getModulus());
        assertEquals(b, publicSpec.getPublicExponent());
        assertSame(options, new RSAPrivateKeySpec(a, c, options).getParams());
        for (var spec : new RSAPrivateCrtKeySpec[]{
                new RSAPrivateCrtKeySpec(ONE, TWO, a, b, c, d, e, f),
                new RSAPrivateCrtKeySpec(ONE, TWO, a, b, c, d, e, f, options)}) {
            assertEquals(TWO, spec.getPublicExponent());
            assertEquals(b, spec.getPrimeP());
            assertEquals(c, spec.getPrimeQ());
            assertEquals(d, spec.getPrimeExponentP());
            assertEquals(e, spec.getPrimeExponentQ());
            assertEquals(f, spec.getCrtCoefficient());
        }
        var extra = new RSAOtherPrimeInfo(TEN, b, c);
        assertEquals(b, extra.getExponent());
        assertEquals(c, extra.getCrtCoefficient());
        var multi = new RSAMultiPrimePrivateCrtKeySpec(ONE, TWO, a, b, c, d, e, f,
                new RSAOtherPrimeInfo[]{extra}, options);
        assertEquals(b, multi.getPrimeP());
        assertEquals(c, multi.getPrimeQ());
        assertEquals(d, multi.getPrimeExponentP());
        assertEquals(e, multi.getPrimeExponentQ());
        assertEquals(f, multi.getCrtCoefficient());
        assertSame(options, multi.getParams());
    }

    @Test
    void initializationVectorsAreIsolatedFromMutation() {
        byte[] nonce = new byte[12];
        nonce[0] = 7;
        var gcm = new GCMParameterSpec(128, nonce);
        nonce[0] = 0;
        gcm.getIV()[0] = 1;
        assertEquals(7, gcm.getIV()[0]);
        assertEquals(128, gcm.getTLen());
        var wrapper = new PBEParameterSpec(new byte[16], 1000, gcm);
        assertSame(gcm, wrapper.getParameterSpec());
        var key = new SecretKeySpec(new byte[16], "AES");
        assertEquals("AES", key.getAlgorithm());
        assertEquals("RAW", key.getFormat());
        assertThrows(java.security.InvalidKeyException.class, () -> new DESKeySpec(new byte[7]));
    }

    // A metadata-only view over the ordering markers above. It cannot export or sign.
    record Components(RSAMultiPrimePrivateCrtKeySpec spec) implements RSAMultiPrimePrivateCrtKey {
        public String getAlgorithm() { return "RSA"; }
        public String getFormat() { return null; }
        public byte[] getEncoded() { return null; }
        public BigInteger getModulus() { return spec.getModulus(); }
        public BigInteger getPublicExponent() { return spec.getPublicExponent(); }
        public BigInteger getPrivateExponent() { return spec.getPrivateExponent(); }
        public BigInteger getPrimeP() { return spec.getPrimeP(); }
        public BigInteger getPrimeQ() { return spec.getPrimeQ(); }
        public BigInteger getPrimeExponentP() { return spec.getPrimeExponentP(); }
        public BigInteger getPrimeExponentQ() { return spec.getPrimeExponentQ(); }
        public BigInteger getCrtCoefficient() { return spec.getCrtCoefficient(); }
        public RSAOtherPrimeInfo[] getOtherPrimeInfo() { return spec.getOtherPrimeInfo(); }
        public AlgorithmParameterSpec getParams() { return spec.getParams(); }
    }

    @Test void componentViewRetainsOrderingAndCopiesAdditionalMetadata() {
        var extra = new RSAOtherPrimeInfo(TEN, b, c);
        var options = new PSSParameterSpec(32);
        var spec = new RSAMultiPrimePrivateCrtKeySpec(ONE, TWO, a, b, c, d, e, f,
                new RSAOtherPrimeInfo[]{extra}, options);
        RSAMultiPrimePrivateCrtKey key = new Components(spec);
        var view = (RSAPrivateKey) key;
        assertSame(options, view.getParams());
        assertEquals(TWO, key.getPublicExponent());
        assertEquals(b, key.getPrimeP());
        assertEquals(c, key.getPrimeQ());
        assertEquals(d, key.getPrimeExponentP());
        assertEquals(e, key.getPrimeExponentQ());
        assertEquals(f, key.getCrtCoefficient());
        key.getOtherPrimeInfo()[0] = null;
        assertSame(extra, key.getOtherPrimeInfo()[0]);
    }

    @Test void providerPublicKeyRetainsTheConfiguredSignatureParameters() throws Exception {
        var spec = new PSSParameterSpec("SHA-256", "MGF1", MGF1ParameterSpec.SHA256, 32, 1);
        var generator = java.security.KeyPairGenerator.getInstance("RSASSA-PSS");
        generator.initialize(new RSAKeyGenParameterSpec(2048, RSAKeyGenParameterSpec.F4, spec));
        RSAPublicKey key = (RSAPublicKey) generator.generateKeyPair().getPublic();
        var parameters = assertInstanceOf(PSSParameterSpec.class, key.getParams());
        assertEquals("SHA-256", parameters.getDigestAlgorithm());
        assertEquals(32, parameters.getSaltLength());
    }
}
