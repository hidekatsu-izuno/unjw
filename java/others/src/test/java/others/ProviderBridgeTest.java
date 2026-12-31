// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.security.*;
import java.security.spec.*;
import java.util.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings("deprecation")
public class ProviderBridgeTest {
    static class Pairs extends KeyPairGeneratorSpi {
        final KeyPairGenerator delegate;
        Pairs(KeyPairGenerator delegate) { super(); this.delegate = delegate; }
        public void initialize(int keysize, SecureRandom random) { delegate.initialize(keysize, random); }
        public KeyPair generateKeyPair() { return delegate.generateKeyPair(); }
    }

    static class KeyCodec extends KeyFactorySpi {
        final KeyFactory delegate;
        KeyCodec(KeyFactory delegate) { super(); this.delegate = delegate; }
        protected PublicKey engineGeneratePublic(KeySpec keySpec) throws InvalidKeySpecException {
            return delegate.generatePublic(keySpec);
        }
        protected PrivateKey engineGeneratePrivate(KeySpec keySpec) throws InvalidKeySpecException {
            return delegate.generatePrivate(keySpec);
        }
        protected <T extends KeySpec> T engineGetKeySpec(Key key, Class<T> keySpec) throws InvalidKeySpecException {
            return delegate.getKeySpec(key, keySpec);
        }
        protected Key engineTranslateKey(Key key) throws InvalidKeyException {
            return delegate.translateKey(key);
        }
    }

    static class RandomSource extends SecureRandomSpi {
        final SecureRandom delegate;
        RandomSource(SecureRandom delegate) { super(); this.delegate = delegate; }
        protected void engineSetSeed(byte[] seed) { delegate.setSeed(seed); }
        protected void engineNextBytes(byte[] bytes) { delegate.nextBytes(bytes); }
        protected byte[] engineGenerateSeed(int numBytes) { return delegate.generateSeed(numBytes); }
    }

    static class Encoding extends AlgorithmParametersSpi {
        final AlgorithmParameters delegate;
        Encoding(AlgorithmParameters delegate) { super(); this.delegate = delegate; }
        protected void engineInit(AlgorithmParameterSpec paramSpec) throws InvalidParameterSpecException {
            delegate.init(paramSpec);
        }
        protected void engineInit(byte[] params) throws IOException { delegate.init(params); }
        protected void engineInit(byte[] params, String format) throws IOException {
            delegate.init(params, format);
        }
        protected <T extends AlgorithmParameterSpec> T engineGetParameterSpec(Class<T> paramSpec)
                throws InvalidParameterSpecException {
            return delegate.getParameterSpec(paramSpec);
        }
        protected byte[] engineGetEncoded() throws IOException { return delegate.getEncoded(); }
        protected byte[] engineGetEncoded(String format) throws IOException {
            return delegate.getEncoded(format);
        }
        protected String engineToString() { return delegate.toString(); }
    }

    public static class Digest extends MessageDigestSpi {
        final MessageDigest delegate;
        Digest(MessageDigest delegate) { super(); this.delegate = delegate; }
        protected void engineUpdate(byte input) { delegate.update(input); }
        protected void engineUpdate(byte[] input, int offset, int len) { delegate.update(input, offset, len); }
        protected byte[] engineDigest() { return delegate.digest(); }
        protected void engineReset() { delegate.reset(); }
        public Digest() throws GeneralSecurityException { this(MessageDigest.getInstance("SHA-256")); }
    }

    public static class Signing extends SignatureSpi {
        final Signature delegate;
        Signing(Signature delegate) { super(); this.delegate = delegate; }
        protected void engineInitVerify(PublicKey publicKey) throws InvalidKeyException {
            delegate.initVerify(publicKey);
        }
        protected void engineInitSign(PrivateKey privateKey) throws InvalidKeyException {
            delegate.initSign(privateKey);
        }
        protected void engineUpdate(byte b) throws SignatureException { delegate.update(b); }
        protected void engineUpdate(byte[] b, int off, int len) throws SignatureException {
            delegate.update(b, off, len);
        }
        protected byte[] engineSign() throws SignatureException { return delegate.sign(); }
        protected boolean engineVerify(byte[] sigBytes) throws SignatureException {
            return delegate.verify(sigBytes);
        }
        public Signing() throws GeneralSecurityException { this(Signature.getInstance("RSASSA-PSS")); }
        protected void engineSetParameter(String param, Object value) {
            InvocationEvidence.callback();
            if (!param.equals("spec")) throw new InvalidParameterException(param);
            try { delegate.setParameter((PSSParameterSpec) value); }
            catch (InvalidAlgorithmParameterException ex) { throw new InvalidParameterException(ex); }
        }
        protected Object engineGetParameter(String param) {
            InvocationEvidence.callback();
            if (!param.equals("spec")) throw new InvalidParameterException(param);
            return delegate.getParameters();
        }
    }

    static class Generator extends KeyPairGenerator {
        final Pairs pairs;
        Generator(Pairs pairs) { super("EC"); this.pairs = pairs; }
        public void initialize(int size, SecureRandom source) { pairs.initialize(size, source); }
        public KeyPair generateKeyPair() { return pairs.generateKeyPair(); }
    }

    static class Codec extends KeyFactory {
        Codec(KeyFactory provider) { super(new KeyCodec(provider), provider.getProvider(), provider.getAlgorithm()); }
    }

    static class RandomBits extends SecureRandom {
        RandomBits(SecureRandom source) { super(new RandomSource(source), source.getProvider()); }
        int bits(int count) { return super.next(count); }
    }

    static class Parameters extends AlgorithmParameters {
        Parameters(AlgorithmParameters provider) {
            super(new Encoding(provider), provider.getProvider(), provider.getAlgorithm());
        }
    }

    private Provider provider() {
        var provider = new Provider("Tests", "1", "local provider") {};
        provider.put("MessageDigest.Fixture", Digest.class.getName());
        provider.put("Signature.Fixture", Signing.class.getName());
        return provider;
    }

    @Test void delegatedKeysReconstructTheSamePublicEncoding() throws Exception {
        var random = new RandomBits(new SecureRandom());
        for (int bits : List.of(1, 7, 8, 9, 17, 31)) {
            long value = random.bits(bits);
            assertTrue(value >= 0 && value < (1L << bits));
        }
        var pairs = new Generator(new Pairs(KeyPairGenerator.getInstance("EC")));
        pairs.initialize(256, random);
        var pair = pairs.genKeyPair();
        var factory = new Codec(KeyFactory.getInstance(pairs.getAlgorithm()));
        var encoding = factory.getKeySpec(pair.getPublic(), X509EncodedKeySpec.class);
        assertEquals(pair.getPublic(), factory.generatePublic(encoding));
        assertEquals(pair.getPrivate(), factory.translateKey(pair.getPrivate()));
        var parameters = new Parameters(AlgorithmParameters.getInstance("EC"));
        parameters.init(new ECGenParameterSpec("secp256r1"));
        var decoded = AlgorithmParameters.getInstance("EC");
        decoded.init(parameters.getEncoded());
        assertEquals(256, decoded.getParameterSpec(ECParameterSpec.class).getCurve().getField().getFieldSize());
    }

    @Test void digestConsumesTheSelectedWindowAndResetsAfterFinalization() throws Exception {
        var digest = MessageDigest.getInstance("Fixture", provider());
        var reference = MessageDigest.getInstance("SHA-256");
        digest.update((byte) 4);
        digest.update(new byte[]{3, 5, 6, 7}, 1, 2);
        assertArrayEquals(reference.digest(new byte[]{4, 5, 6}), digest.digest());
        assertArrayEquals(reference.digest(), digest.digest());
    }

    @Test void legacySignatureParameterAccessForwardsToTheTypedProvider() throws Exception {
        SignatureSpi spi = new Signing();
        assertThrows(CloneNotSupportedException.class, spi::clone);
        Signature signature = Signature.getInstance("Fixture", provider());
        var spec = new PSSParameterSpec("SHA-256", "MGF1", MGF1ParameterSpec.SHA256, 32, 1);
        signature.setParameter("spec", spec);
        var actual = (AlgorithmParameters) signature.getParameter("spec");
        assertEquals(32, actual.getParameterSpec(PSSParameterSpec.class).getSaltLength());
        assertThrows(InvalidParameterException.class, () -> signature.getParameter("missing"));
        var pair = KeyPairGenerator.getInstance("RSA").generateKeyPair();
        signature.initSign(pair.getPrivate());
        signature.update((byte) 2);
        var verifier = Signature.getInstance("RSASSA-PSS");
        verifier.setParameter(spec);
        verifier.initVerify(pair.getPublic());
        verifier.update((byte) 2);
        assertTrue(verifier.verify(signature.sign()));
    }
}
