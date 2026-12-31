// SPDX-License-Identifier: Apache-2.0
package others;

import java.nio.ByteBuffer;
import java.security.*;
import java.security.spec.AlgorithmParameterSpec;
import java.util.Arrays;
import javax.crypto.*;
import javax.crypto.spec.GCMParameterSpec;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;
import static others.ProviderEngine.types;

class CipherProviderBehaviorTest {
    private final SecureRandom random = new SecureRandom();
    private final byte[] message = "multiple blocks in a single record".getBytes(java.nio.charset.StandardCharsets.UTF_8);
    private static final String GCM = "AES/GCM/NoPadding";
    private static final Class<?>[] INIT = types(int.class, Key.class, SecureRandom.class);
    private static final Class<?>[] WITH_SPEC = types(int.class, Key.class, AlgorithmParameterSpec.class, SecureRandom.class);
    private static final Class<?>[] WITH_PARAMS = types(int.class, Key.class, AlgorithmParameters.class, SecureRandom.class);
    private static final Class<?>[] SLICE = types(byte[].class, int.class, int.class);
    private static final Class<?>[] INTO = types(byte[].class, int.class, int.class, byte[].class, int.class);
    private static final Class<?>[] BUFFERS = types(ByteBuffer.class, ByteBuffer.class);

    private static SecretKey key() throws Exception {
        var generator = KeyGenerator.getInstance("AES");
        generator.init(128);
        return InvocationEvidence.observed(SecretKey.class, generator.generateKey());
    }

    private static ProviderEngine<CipherSpi> engine(String algorithm) throws Exception {
        return new ProviderEngine<>(CipherSpi.class, Cipher.getInstance(algorithm).getProvider(), algorithm);
    }

    @Test void arrayOffsetsAndParameterEncodingSurviveProviderRoundTrip() throws Exception {
        var key = key();
        var writer = engine("AES");
        writer.call("engineSetMode", types(String.class), "CBC");
        writer.call("engineSetPadding", types(String.class), "PKCS5Padding");
        writer.call("engineInit", INIT, Cipher.ENCRYPT_MODE, key, random);
        assertEquals(16, writer.call("engineGetBlockSize"));
        assertEquals(128, writer.call("engineGetKeySize", types(Key.class), key));
        var params = (AlgorithmParameters) writer.call("engineGetParameters");
        var iv = (byte[]) writer.call("engineGetIV");
        assertArrayEquals(params.getParameterSpec(javax.crypto.spec.IvParameterSpec.class).getIV(), iv);
        int size = (int) writer.call("engineGetOutputSize", types(int.class), message.length);
        assertEquals(48, size);
        byte[] output = new byte[size + 2];
        int count = (int) writer.call("engineUpdate", INTO, message, 0, 16, output, 1);
        count += (int) writer.call("engineDoFinal", INTO, message, 16, message.length - 16, output, count + 1);
        assertEquals(size, count);
        assertEquals(0, output[0]);
        assertEquals(0, output[size + 1]);

        var reader = Cipher.getInstance("AES/CBC/PKCS5Padding");
        reader.init(Cipher.DECRYPT_MODE, key, params, random);
        var plain = new byte[size];
        int first = reader.update(output, 1, 32, plain);
        assertEquals(16, first);
        var last = new byte[32];
        int tail = reader.doFinal(output, 33, 16, last);
        System.arraycopy(last, 0, plain, first, tail);
        assertArrayEquals(message, Arrays.copyOf(plain, first + tail));
        var second = engine("AES");
        second.call("engineSetMode", types(String.class), "CBC");
        second.call("engineSetPadding", types(String.class), "PKCS5Padding");
        second.call("engineInit", WITH_PARAMS, Cipher.DECRYPT_MODE, key, params, random);
        assertArrayEquals(Arrays.copyOf(message, first), (byte[]) second.call("engineUpdate", SLICE, output, 1, 32));
        assertArrayEquals(Arrays.copyOfRange(message, first, message.length),
                (byte[]) second.call("engineDoFinal", SLICE, output, 33, 16));
    }

    @Test void authenticatedRecordKeepsHeaderAndPayloadSeparateAcrossDirectBuffers() throws Exception {
        var key = key();
        var encoder = engine(GCM);
        byte[] nonce = new byte[12];
        random.nextBytes(nonce);
        var spec = new GCMParameterSpec(128, nonce);
        encoder.call("engineInit", WITH_SPEC, Cipher.ENCRYPT_MODE, key, spec, random);
        byte[] header = {1, 2, 3, 4};
        encoder.call("engineUpdateAAD", SLICE, header, 0, 2);
        var remaining = ByteBuffer.wrap(header, 2, 2).asReadOnlyBuffer();
        encoder.call("engineUpdateAAD", types(ByteBuffer.class), remaining);
        assertFalse(remaining.hasRemaining());
        var destination = ByteBuffer.allocateDirect(message.length + 16);
        var prefix = ByteBuffer.wrap(message, 0, 16);
        int initial = (int) encoder.call("engineUpdate", BUFFERS, prefix, destination);
        assertEquals(initial, destination.position());
        assertFalse(prefix.hasRemaining());
        var suffix = ByteBuffer.wrap(message, 16, message.length - 16);
        int written = (int) encoder.call("engineDoFinal", BUFFERS, suffix, destination);
        assertEquals(message.length + 16, initial + written);
        assertFalse(destination.hasRemaining());
        var decoder = Cipher.getInstance(GCM);
        decoder.init(Cipher.DECRYPT_MODE, key, spec, random);
        assertTrue(decoder.toString().contains(GCM));
        var aad = ByteBuffer.wrap(header);
        decoder.updateAAD(aad);
        assertFalse(aad.hasRemaining());
        var output = ByteBuffer.allocate(message.length);
        destination.flip();
        assertEquals(0, decoder.update(destination, output));
        assertEquals(0, output.position());
        assertEquals(message.length, decoder.doFinal(ByteBuffer.allocate(0), output));
        assertArrayEquals(message, output.array());
    }

    @Test void providerAndFacadeCanUnwrapEachOthersGeneratedKeys() throws Exception {
        var wrappingKey = key();
        var value = key();
        var engine = engine("AES/KW/NoPadding");
        engine.call("engineInit", INIT, Cipher.WRAP_MODE, wrappingKey, random);
        byte[] wrapped = (byte[]) engine.call("engineWrap", types(Key.class), value);
        assertEquals(value.getEncoded().length + 8, wrapped.length);
        var cipher = Cipher.getInstance("AES/KW/NoPadding");
        cipher.init(Cipher.UNWRAP_MODE, wrappingKey, random);
        assertEquals(value, cipher.unwrap(wrapped, "AES", Cipher.SECRET_KEY));
        cipher.init(Cipher.WRAP_MODE, wrappingKey, random);
        engine.call("engineInit", INIT, Cipher.UNWRAP_MODE, wrappingKey, random);
        assertEquals(value, engine.call("engineUnwrap", types(byte[].class, String.class, int.class),
                cipher.wrap(value), "AES", Cipher.SECRET_KEY));
    }

    @Test void splitUpdatesWithEncodedParametersMatchOneShotDecryption() throws Exception {
        var key = key();
        var cipher = Cipher.getInstance("AES/CBC/PKCS5Padding");
        cipher.init(Cipher.ENCRYPT_MODE, key, random);
        var params = cipher.getParameters();
        var first = cipher.update(message, 0, 16);
        var second = cipher.doFinal(message, 16, message.length - 16);
        var combined = ByteBuffer.allocate(first.length + second.length).put(first).put(second);
        cipher.init(Cipher.DECRYPT_MODE, key, params);
        assertArrayEquals(message, cipher.doFinal(combined.array()));
    }
}
