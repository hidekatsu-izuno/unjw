// SPDX-License-Identifier: Apache-2.0
package others;

import java.security.*;
import java.security.spec.*;
import javax.crypto.*;
import javax.crypto.spec.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class JceProviderBridgeTest {
    static class Generator extends KeyGeneratorSpi {
        final KeyGenerator delegate;
        Generator(KeyGenerator delegate) { super(); this.delegate = delegate; }
        protected void engineInit(SecureRandom random) { delegate.init(random); }
        protected void engineInit(AlgorithmParameterSpec params, SecureRandom random)
                throws InvalidAlgorithmParameterException {
            InvocationEvidence.callback();
            delegate.init(params, random);
        }
        protected void engineInit(int keysize, SecureRandom random) { delegate.init(keysize, random); }
        protected SecretKey engineGenerateKey() { return delegate.generateKey(); }
    }

    static class LocalKeyGenerator extends KeyGenerator {
        LocalKeyGenerator(KeyGenerator delegate) {
            super(new Generator(delegate), delegate.getProvider(), delegate.getAlgorithm());
        }
    }

    static class Authentication extends MacSpi {
        final Mac delegate;
        Authentication(Mac delegate) { super(); this.delegate = delegate; }
        protected int engineGetMacLength() { return delegate.getMacLength(); }
        protected void engineInit(Key key, AlgorithmParameterSpec params)
                throws InvalidKeyException, InvalidAlgorithmParameterException {
            delegate.init(key, params);
        }
        protected void engineUpdate(byte input) { delegate.update(input); }
        protected void engineUpdate(byte[] input, int offset, int len) { delegate.update(input, offset, len); }
        protected byte[] engineDoFinal() { return delegate.doFinal(); }
        protected void engineReset() { delegate.reset(); }
    }

    static class LocalMac extends Mac {
        LocalMac(Mac delegate) {
            super(new Authentication(delegate), delegate.getProvider(), delegate.getAlgorithm());
        }
    }

    static class Keys extends SecretKeyFactorySpi {
        final SecretKeyFactory delegate;
        Keys(SecretKeyFactory delegate) { super(); this.delegate = delegate; }
        protected SecretKey engineGenerateSecret(KeySpec keySpec) throws InvalidKeySpecException {
            return delegate.generateSecret(keySpec);
        }
        protected KeySpec engineGetKeySpec(SecretKey key, Class<?> keySpec) throws InvalidKeySpecException {
            return delegate.getKeySpec(key, keySpec);
        }
        protected SecretKey engineTranslateKey(SecretKey key) throws InvalidKeyException {
            return delegate.translateKey(key);
        }
    }

    static class LocalSecretKeyFactory extends SecretKeyFactory {
        LocalSecretKeyFactory(SecretKeyFactory delegate) {
            super(new Keys(delegate), delegate.getProvider(), delegate.getAlgorithm());
        }
    }

    static class Exchange extends KeyAgreementSpi {
        final KeyAgreement delegate;
        Exchange(KeyAgreement delegate) { super(); this.delegate = delegate; }
        protected void engineInit(Key key, SecureRandom random) throws InvalidKeyException {
            delegate.init(key, random);
        }
        protected void engineInit(Key key, AlgorithmParameterSpec params, SecureRandom random)
                throws InvalidKeyException, InvalidAlgorithmParameterException {
            delegate.init(key, params, random);
        }
        protected Key engineDoPhase(Key key, boolean lastPhase) throws InvalidKeyException, IllegalStateException {
            return delegate.doPhase(key, lastPhase);
        }
        protected byte[] engineGenerateSecret() throws IllegalStateException {
            return delegate.generateSecret();
        }
        protected int engineGenerateSecret(byte[] sharedSecret, int offset)
                throws IllegalStateException, ShortBufferException {
            return delegate.generateSecret(sharedSecret, offset);
        }
        protected SecretKey engineGenerateSecret(String algorithm)
                throws IllegalStateException, NoSuchAlgorithmException, InvalidKeyException {
            return delegate.generateSecret(algorithm);
        }
    }

    static class LocalKeyAgreement extends KeyAgreement {
        LocalKeyAgreement(KeyAgreement delegate) {
            super(new Exchange(delegate), delegate.getProvider(), delegate.getAlgorithm());
        }
    }

    static class Encryption extends CipherSpi {
        final Cipher delegate;
        Encryption(Cipher delegate) { super(); this.delegate = delegate; }
        protected int engineGetBlockSize() { return delegate.getBlockSize(); }
        protected int engineGetOutputSize(int inputLen) { return delegate.getOutputSize(inputLen); }
        protected byte[] engineGetIV() { return delegate.getIV(); }
        protected AlgorithmParameters engineGetParameters() { return delegate.getParameters(); }
        protected void engineInit(int opmode, Key key, SecureRandom random) throws InvalidKeyException {
            delegate.init(opmode, key, random);
        }
        protected void engineInit(int opmode, Key key, AlgorithmParameterSpec params, SecureRandom random)
                throws InvalidKeyException, InvalidAlgorithmParameterException {
            delegate.init(opmode, key, params, random);
        }
        protected void engineInit(int opmode, Key key, AlgorithmParameters params, SecureRandom random)
                throws InvalidKeyException, InvalidAlgorithmParameterException {
            delegate.init(opmode, key, params, random);
        }
        protected byte[] engineUpdate(byte[] input, int inputOffset, int inputLen) {
            return delegate.update(input, inputOffset, inputLen);
        }
        protected int engineUpdate(byte[] input, int inputOffset, int inputLen, byte[] output, int outputOffset)
                throws ShortBufferException {
            return delegate.update(input, inputOffset, inputLen, output, outputOffset);
        }
        protected byte[] engineDoFinal(byte[] input, int inputOffset, int inputLen)
                throws IllegalBlockSizeException, BadPaddingException {
            return delegate.doFinal(input, inputOffset, inputLen);
        }
        protected int engineDoFinal(byte[] input, int inputOffset, int inputLen, byte[] output, int outputOffset)
                throws ShortBufferException, IllegalBlockSizeException, BadPaddingException {
            return delegate.doFinal(input, inputOffset, inputLen, output, outputOffset);
        }
        protected void engineSetMode(String mode) throws NoSuchAlgorithmException {
            if (!mode.equalsIgnoreCase("GCM")) throw new NoSuchAlgorithmException(mode);
        }
        protected void engineSetPadding(String padding) throws NoSuchPaddingException {
            if (!padding.equalsIgnoreCase("NoPadding")) throw new NoSuchPaddingException(padding);
        }
    }

    static class LocalCipher extends Cipher {
        LocalCipher(Cipher delegate) {
            super(new Encryption(delegate), delegate.getProvider(), delegate.getAlgorithm());
        }
    }

    @Test void generatedKeyAndProviderParametersInteroperateWithStandardDecryption() throws Exception {
        var generator = new LocalKeyGenerator(KeyGenerator.getInstance("AES"));
        var random = new SecureRandom();
        assertThrows(InvalidAlgorithmParameterException.class,
                () -> generator.init(new IvParameterSpec(new byte[16]), random));
        generator.init(128, random);
        var key = generator.generateKey();
        var cipher = new LocalCipher(Cipher.getInstance("AES/GCM/NoPadding"));
        cipher.init(Cipher.ENCRYPT_MODE, key);
        byte[] input = {5, 9, 3};
        var output = cipher.doFinal(input);
        assertEquals(input.length + 16, output.length);
        var reader = Cipher.getInstance(cipher.getAlgorithm());
        reader.init(Cipher.DECRYPT_MODE, key, cipher.getParameters());
        assertArrayEquals(input, reader.doFinal(output));
    }

    @Test void macResetRestoresTheInitializedState() throws Exception {
        var key = KeyGenerator.getInstance("HmacSHA256").generateKey();
        var reference = Mac.getInstance("HmacSHA256");
        reference.init(key);
        var test = new LocalMac(Mac.getInstance("HmacSHA256"));
        test.init(key);
        test.update((byte) 1);
        test.reset();
        test.update((byte) 2);
        test.update(new byte[]{3, 4});
        assertArrayEquals(reference.doFinal(new byte[]{2, 3, 4}), test.doFinal());
        assertArrayEquals(reference.doFinal(), test.doFinal());
    }

    @Test void factoryConvertsGeneratedMaterialUsingTheProviderSpecification() throws Exception {
        var base = SecretKeyFactory.getInstance("PBKDF2WithHmacSHA256");
        var factory = new LocalSecretKeyFactory(base);
        var spec = new PBEKeySpec("sample".toCharArray(), new byte[16], 1000, 128);
        try {
            var key = factory.generateSecret(spec);
            assertEquals(16, key.getEncoded().length);
            assertEquals(key, factory.translateKey(key));
            var copy = (PBEKeySpec) factory.getKeySpec(key, PBEKeySpec.class);
            try {
                assertEquals(spec.getIterationCount(), copy.getIterationCount());
                assertEquals(key, base.generateSecret(copy));
            } finally { copy.clearPassword(); }
        } finally { spec.clearPassword(); }
    }

    @Test void agreementRequiresAPhaseBeforeReturningAResult() throws Exception {
        var pairs = KeyPairGenerator.getInstance("X25519");
        var first = pairs.generateKeyPair();
        var second = pairs.generateKeyPair();
        var client = new LocalKeyAgreement(KeyAgreement.getInstance("X25519"));
        var server = KeyAgreement.getInstance("X25519");
        client.init(first.getPrivate());
        assertThrows(IllegalStateException.class, client::generateSecret);
        server.init(second.getPrivate());
        assertNull(client.doPhase(second.getPublic(), true));
        assertNull(server.doPhase(first.getPublic(), true));
        assertArrayEquals(server.generateSecret(), client.generateSecret());
    }

    static class Label extends PSource {
        Label(String algorithm) { super(algorithm); }
    }

    @Test void sourceLabelIsRetainedByTheParameterSpec() {
        var label = new Label("fixture");
        var spec = new OAEPParameterSpec("SHA-256", "MGF1", MGF1ParameterSpec.SHA256, label);
        assertSame(label, spec.getPSource());
        assertEquals("fixture", spec.getPSource().getAlgorithm());
        assertThrows(NullPointerException.class, () -> new Label(null));
    }
}
