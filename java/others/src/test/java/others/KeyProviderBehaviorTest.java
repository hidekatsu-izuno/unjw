// SPDX-License-Identifier: Apache-2.0
package others;

import java.security.*;
import java.security.spec.*;
import java.util.Arrays;
import javax.crypto.*;
import javax.crypto.spec.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;
import static others.InvocationEvidence.observed;
import static others.ProviderEngine.types;

class KeyProviderBehaviorTest {
    private final SecureRandom random = new SecureRandom();

    @Test void standardEncapsulatorAndProviderDecapsulatorAgreeInBothDirections() throws Exception {
        var keys = KeyPairGenerator.getInstance("X25519").generateKeyPair();
        var kem = KEM.getInstance("DHKEM");
        var receiver = kem.newDecapsulator(keys.getPrivate(), null);
        var provider = Security.getProvider(receiver.providerName());
        var service = provider.getService("KEM", kem.getAlgorithm());
        var spi = (KEMSpi) service.newInstance(null);
        var writer = spi.engineNewEncapsulator(keys.getPublic(), null, random);
        var reader = spi.engineNewDecapsulator(keys.getPrivate(), null);
        assertEquals(receiver.secretSize(), writer.engineSecretSize());
        assertEquals(receiver.secretSize(), reader.engineSecretSize());
        assertEquals(receiver.encapsulationSize(), reader.engineEncapsulationSize());
        assertEquals(reader.engineEncapsulationSize(), writer.engineEncapsulationSize());
        var outbound = writer.engineEncapsulate(0, 16, "AES");
        assertEquals(16, outbound.key().getEncoded().length);
        assertEquals(outbound.key(), receiver.decapsulate(outbound.encapsulation(), 0, 16, "AES"));
        var sender = kem.newEncapsulator(keys.getPublic(), null, random);
        var inbound = sender.encapsulate(0, 16, "AES");
        assertEquals(inbound.key(), reader.engineDecapsulate(inbound.encapsulation(), 0, 16, "AES"));
        assertEquals(sender.secretSize(), kem.newEncapsulator(keys.getPublic(), random).secretSize());
    }

    @Test void derivedKeyAndDataAgreeWithThePublicKdfForTheSameContext() throws Exception {
        var kdf = KDF.getInstance("HKDF-SHA256");
        var engine = new ProviderEngine<>(KDFSpi.class, Security.getProvider(kdf.getProviderName()), kdf.getAlgorithm());
        var source = KeyGenerator.getInstance("HmacSHA256").generateKey();
        var spec = HKDFParameterSpec.ofExtract().addIKM(source).addSalt(random.generateSeed(32))
                .thenExpand(new byte[]{1, 2, 3}, 16);
        assertEquals(kdf.getParameters(), engine.call("engineGetParameters"));
        var expected = kdf.deriveData(spec);
        assertEquals(16, expected.length);
        var derived = (SecretKey) engine.call("engineDeriveKey", types(String.class, AlgorithmParameterSpec.class),
                "AES", spec);
        assertEquals("AES", derived.getAlgorithm());
        assertArrayEquals(expected, derived.getEncoded());
        assertArrayEquals(kdf.deriveKey("AES", spec).getEncoded(),
                (byte[]) engine.call("engineDeriveData", types(AlgorithmParameterSpec.class), spec));
    }

    private static class Agreement extends KeyAgreement {
        Agreement(KeyAgreementSpi engine, Provider provider) { super(engine, provider, "ECDH"); }
    }

    @Test void agreementCanBeReusedAfterEachCompleteExchange() throws Exception {
        var generator = KeyPairGenerator.getInstance("EC");
        generator.initialize(new ECGenParameterSpec("secp256r1"));
        var local = generator.generateKeyPair();
        var peer = generator.generateKeyPair();
        var provider = KeyAgreement.getInstance("ECDH").getProvider();
        var engine = new ProviderEngine<>(KeyAgreementSpi.class, provider, "ECDH");
        KeyAgreement agreement = new Agreement(engine.instance, provider);
        var reference = KeyAgreement.getInstance("ECDH");
        reference.init(peer.getPrivate());
        reference.doPhase(local.getPublic(), true);
        var expected = reference.generateSecret();
        engine.call("engineInit", types(Key.class, SecureRandom.class), local.getPrivate(), random);
        var phase = types(Key.class, boolean.class);
        assertNull(engine.call("engineDoPhase", phase, peer.getPublic(), true));
        assertArrayEquals(expected, (byte[]) engine.call("engineGenerateSecret"));
        assertThrows(IllegalStateException.class, agreement::generateSecret);
        engine.call("engineInit", types(Key.class, AlgorithmParameterSpec.class, SecureRandom.class),
                local.getPrivate(), null, random);
        assertNull(agreement.doPhase(peer.getPublic(), true));
        byte[] buffer = new byte[expected.length + 2];
        Arrays.fill(buffer, (byte) 5);
        assertEquals(expected.length, engine.call("engineGenerateSecret", types(byte[].class, int.class), buffer, 1));
        assertEquals(5, buffer[0]);
        assertEquals(5, buffer[buffer.length - 1]);
        assertArrayEquals(expected, Arrays.copyOfRange(buffer, 1, buffer.length - 1));
        agreement.doPhase(peer.getPublic(), true);
        var secret = (SecretKey) engine.call("engineGenerateSecret", types(String.class), "TlsPremasterSecret");
        assertArrayEquals(expected, secret.getEncoded());
    }

    private static class Generator extends KeyGenerator {
        Generator(KeyGeneratorSpi engine, Provider provider) { super(engine, provider, "AES"); }
    }

    @Test void keyGeneratorReinitializationChangesTheNextKeySize() throws Exception {
        var provider = KeyGenerator.getInstance("AES").getProvider();
        var engine = new ProviderEngine<>(KeyGeneratorSpi.class, provider, "AES");
        var generator = new Generator(engine.instance, provider);
        engine.call("engineInit", types(SecureRandom.class), random);
        assertEquals("AES", generator.generateKey().getAlgorithm());
        engine.call("engineInit", types(int.class, SecureRandom.class), 256, random);
        var value = (SecretKey) engine.call("engineGenerateKey");
        assertEquals(32, value.getEncoded().length);
        generator.init(128, random);
        assertEquals(16, generator.generateKey().getEncoded().length);
        assertThrows(InvalidAlgorithmParameterException.class, () -> generator.init(new IvParameterSpec(new byte[16]), random));
    }

    @Test void secretKeyFactoryReconstructsAndTranslatesAKeyFromItsSpec() throws Exception {
        var factory = SecretKeyFactory.getInstance("PBKDF2WithHmacSHA256");
        var engine = new ProviderEngine<>(SecretKeyFactorySpi.class, factory.getProvider(), factory.getAlgorithm());
        var input = new PBEKeySpec("fixture only".toCharArray(), random.generateSeed(16), 1000, 128);
        try {
            var key = (SecretKey) engine.call("engineGenerateSecret", types(KeySpec.class), input);
            var restored = (PBEKeySpec) engine.call("engineGetKeySpec", types(SecretKey.class, Class.class),
                    key, PBEKeySpec.class);
            try {
                assertEquals(input.getIterationCount(), restored.getIterationCount());
                assertArrayEquals(input.getSalt(), restored.getSalt());
                assertEquals(key, factory.generateSecret(restored));
                assertEquals(key, engine.call("engineTranslateKey", types(SecretKey.class), key));
            } finally {
                restored.clearPassword();
            }
        } finally {
            input.clearPassword();
        }
    }

    private static class Parameters extends AlgorithmParameters {
        Parameters(AlgorithmParametersSpi spi, Provider provider) { super(spi, provider, "GCM"); }
    }

    @Test void parameterEncodingsRestoreIvAndTagLengthAcrossFreshInstances() throws Exception {
        var provider = AlgorithmParameters.getInstance("GCM").getProvider();
        var original = new ProviderEngine<>(AlgorithmParametersSpi.class, provider, "GCM");
        var spec = new GCMParameterSpec(128, random.generateSeed(12));
        original.call("engineInit", types(AlgorithmParameterSpec.class), spec);
        byte[] bytes = (byte[]) original.call("engineGetEncoded");
        assertArrayEquals(bytes, (byte[]) original.call("engineGetEncoded", types(String.class), "ASN.1"));
        assertFalse(((String) original.call("engineToString")).isBlank());
        var decoded = new ProviderEngine<>(AlgorithmParametersSpi.class, provider, "GCM");
        decoded.call("engineInit", types(byte[].class), bytes);
        var copy = (GCMParameterSpec) decoded.call("engineGetParameterSpec", types(Class.class), GCMParameterSpec.class);
        assertArrayEquals(spec.getIV(), copy.getIV());
        assertEquals(128, copy.getTLen());
        var formatted = new ProviderEngine<>(AlgorithmParametersSpi.class, provider, "GCM");
        formatted.call("engineInit", types(byte[].class, String.class), bytes, "ASN.1");
        assertArrayEquals(bytes, (byte[]) formatted.call("engineGetEncoded"));
        var facade = new Parameters(new ProviderEngine<>(AlgorithmParametersSpi.class, provider, "GCM").instance, provider);
        facade.init(bytes);
        var actual = observed(AlgorithmParameterSpec.class, facade.getParameterSpec(GCMParameterSpec.class));
        assertArrayEquals(spec.getIV(), ((GCMParameterSpec) actual).getIV());
        assertThrows(java.io.IOException.class, () -> facade.init(bytes));
    }

    @Test void drbgParametersAndOutputSizesSurviveExplicitReseeding() throws Exception {
        var source = SecureRandom.getInstance("DRBG");
        var engine = new ProviderEngine<>(SecureRandomSpi.class, source.getProvider(), source.getAlgorithm());
        var parameters = observed(SecureRandomParameters.class, engine.call("engineGetParameters"));
        var settings = assertInstanceOf(DrbgParameters.Instantiation.class, parameters);
        assertTrue(settings.getStrength() >= 128);
        assertTrue(engine.instance.toString().contains(Integer.toString(settings.getStrength())));
        var seed = (byte[]) engine.call("engineGenerateSeed", types(int.class), 32);
        assertEquals(32, seed.length);
        engine.call("engineSetSeed", types(byte[].class), seed);
        byte[] output = new byte[32];
        engine.call("engineNextBytes", types(byte[].class), output);
        var prior = output.clone();
        engine.call("engineReseed", types(SecureRandomParameters.class), DrbgParameters.reseed(false, new byte[]{1}));
        engine.call("engineNextBytes", types(byte[].class, SecureRandomParameters.class),
                output, DrbgParameters.nextBytes(128, false, new byte[]{2}));
        assertFalse(Arrays.equals(prior, output));
    }
}
