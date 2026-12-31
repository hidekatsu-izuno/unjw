// SPDX-License-Identifier: Apache-2.0
package others;

import java.nio.ByteBuffer;
import java.security.*;
import java.security.spec.*;
import java.util.Arrays;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;
import static others.InvocationEvidence.observed;
import static others.ProviderEngine.types;

class SignatureProviderBehaviorTest {
    private static final byte[] DATA = {10, 20, 30, 40, 50};

    private static void feed(ProviderEngine<SignatureSpi> engine) throws Exception {
        engine.call("engineUpdate", types(byte.class), DATA[0]);
        engine.call("engineUpdate", types(byte[].class, int.class, int.class), DATA, 1, 2);
        var tail = ByteBuffer.wrap(DATA, 3, 2).asReadOnlyBuffer();
        engine.call("engineUpdate", types(ByteBuffer.class), tail);
        assertFalse(tail.hasRemaining());
    }

    @Test void paddedOutputAndSlicedInputInteroperateWithThePublicVerifier() throws Exception {
        var pair = KeyPairGenerator.getInstance("Ed25519").generateKeyPair();
        var facade = Signature.getInstance("Ed25519");
        var engine = new ProviderEngine<>(SignatureSpi.class, facade.getProvider(), facade.getAlgorithm());
        engine.call("engineInitSign", types(PrivateKey.class), pair.getPrivate());
        feed(engine);
        var signature = (byte[]) engine.call("engineSign");
        facade.initVerify(pair.getPublic());
        facade.update(DATA);
        assertTrue(facade.verify(signature));
        engine.call("engineInitSign", types(PrivateKey.class, SecureRandom.class), pair.getPrivate(), new SecureRandom());
        feed(engine);
        var buffer = new byte[signature.length + 4];
        Arrays.fill(buffer, (byte) 17);
        var slice = types(byte[].class, int.class, int.class);
        assertEquals(signature.length, engine.call("engineSign", slice, buffer, 2, signature.length));
        assertEquals(17, buffer[1]);
        assertEquals(17, buffer[buffer.length - 2]);
        engine.call("engineInitVerify", types(PublicKey.class), pair.getPublic());
        feed(engine);
        assertEquals(true, engine.call("engineVerify", slice, buffer, 2, signature.length));
        feed(engine);
        assertEquals(true, engine.call("engineVerify", types(byte[].class), signature));
        engine.call("engineUpdate", types(byte.class), (byte) 0);
        assertEquals(false, engine.call("engineVerify", types(byte[].class), signature));
    }

    @Test void signatureParametersRoundTripThroughTheActiveProvider() throws Exception {
        var facade = Signature.getInstance("RSASSA-PSS");
        var engine = new ProviderEngine<>(SignatureSpi.class, facade.getProvider(), facade.getAlgorithm());
        var spec = new PSSParameterSpec("SHA-256", "MGF1", MGF1ParameterSpec.SHA256, 32, 1);
        engine.call("engineSetParameter", types(AlgorithmParameterSpec.class), spec);
        var parameters = (AlgorithmParameters) engine.call("engineGetParameters");
        var copy = parameters.getParameterSpec(PSSParameterSpec.class);
        assertEquals(spec.getDigestAlgorithm(), copy.getDigestAlgorithm());
        assertEquals(spec.getSaltLength(), copy.getSaltLength());
        assertEquals("SHA-256", ((MGF1ParameterSpec) copy.getMGFParameters()).getDigestAlgorithm());
    }

    private static class Factory extends KeyFactory {
        Factory(KeyFactorySpi spi, Provider provider) { super(spi, provider, "EC"); }
    }

    @Test void providerKeyFactoryConvertsBothStandardEncodingsAndSignsWithTheRebuiltKey() throws Exception {
        var generator = KeyPairGenerator.getInstance("EC");
        var random = new SecureRandom();
        generator.initialize(256, random);
        assertEquals("EC", generator.getAlgorithm());
        var provider = generator.getProvider();
        var keygen = (KeyPairGeneratorSpi) provider.getService("KeyPairGenerator", "EC").newInstance(null);
        keygen.initialize(256, random);
        assertEquals("EC", keygen.generateKeyPair().getPublic().getAlgorithm());
        keygen.initialize(new ECGenParameterSpec("secp256r1"), random);
        var pair = keygen.generateKeyPair();
        var engine = new ProviderEngine<>(KeyFactorySpi.class, provider, "EC");
        KeyFactory factory = new Factory(engine.instance, provider);
        assertEquals("EC", factory.getAlgorithm());
        var publicSpec = observed(KeySpec.class, factory.getKeySpec(pair.getPublic(), X509EncodedKeySpec.class));
        var privateSpec = (PKCS8EncodedKeySpec) engine.call("engineGetKeySpec",
                types(Key.class, Class.class), pair.getPrivate(), PKCS8EncodedKeySpec.class);
        var publicKey = (PublicKey) engine.call("engineGeneratePublic", types(KeySpec.class), publicSpec);
        var privateKey = (PrivateKey) engine.call("engineGeneratePrivate", types(KeySpec.class), privateSpec);
        assertEquals(pair.getPublic(), publicKey);
        assertEquals(pair.getPrivate(), engine.call("engineTranslateKey", types(Key.class), privateKey));
        var signature = Signature.getInstance("SHA256withECDSA");
        signature.initSign(privateKey);
        signature.update(DATA);
        var signed = signature.sign();
        signature.initVerify(publicKey);
        signature.update(DATA);
        assertTrue(signature.verify(signed));
    }

    @SuppressWarnings("deprecation")
    private static class RoutedSignature extends Signature {
        private final Signature delegate;
        RoutedSignature() throws NoSuchAlgorithmException {
            super("Ed25519");
            delegate = Signature.getInstance(getAlgorithm());
        }
        void checkNew() { assertEquals(UNINITIALIZED, state); }
        void checkSigning() { assertEquals(SIGN, state); }
        void checkVerifying() { assertEquals(VERIFY, state); }
        protected void engineInitVerify(PublicKey key) throws InvalidKeyException { delegate.initVerify(key); }
        protected void engineInitSign(PrivateKey key) throws InvalidKeyException { delegate.initSign(key); }
        protected void engineUpdate(byte b) throws SignatureException { delegate.update(b); }
        protected void engineUpdate(byte[] b, int start, int length) throws SignatureException {
            delegate.update(b, start, length);
        }
        protected byte[] engineSign() throws SignatureException { return delegate.sign(); }
        protected boolean engineVerify(byte[] data) throws SignatureException { return delegate.verify(data); }
        protected void engineSetParameter(String name, Object value) { throw new InvalidParameterException(name); }
        protected Object engineGetParameter(String name) { throw new InvalidParameterException(name); }
    }

    @Test void signatureStateRejectsOperationsFromTheOppositeMode() throws Exception {
        var pair = KeyPairGenerator.getInstance("Ed25519").generateKeyPair();
        var signature = new RoutedSignature();
        signature.checkNew();
        assertThrows(SignatureException.class, () -> signature.update(DATA));
        assertThrows(CloneNotSupportedException.class, signature::clone);
        signature.initSign(pair.getPrivate());
        signature.checkSigning();
        assertThrows(SignatureException.class, () -> signature.verify(new byte[64]));
        signature.update(DATA);
        var signed = signature.sign();
        signature.checkSigning();
        signature.initVerify(pair.getPublic());
        signature.checkVerifying();
        assertThrows(SignatureException.class, signature::sign);
        signature.update(DATA);
        assertTrue(signature.verify(signed));
        signature.checkVerifying();
    }
}
