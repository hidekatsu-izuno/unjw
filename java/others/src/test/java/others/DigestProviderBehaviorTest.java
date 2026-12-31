// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.nio.ByteBuffer;
import java.security.*;
import java.security.spec.AlgorithmParameterSpec;
import java.util.*;
import javax.crypto.*;
import javax.crypto.spec.SecretKeySpec;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;
import static others.ProviderEngine.types;

class DigestProviderBehaviorTest {
    private static final byte[] ABC = {97, 98, 99};

    private static void feed(ProviderEngine<?> engine) throws Exception {
        engine.call("engineUpdate", types(byte.class), ABC[0]);
        engine.call("engineUpdate", types(byte[].class, int.class, int.class), ABC, 1, 1);
        var input = ByteBuffer.allocateDirect(5);
        input.put(new byte[]{1, 2, 99, 3, 4}).position(2).limit(3);
        engine.call("engineUpdate", types(ByteBuffer.class), input);
        assertEquals(3, input.position());
        assertEquals(3, input.limit());
        engine.call("engineUpdate", types(ByteBuffer.class), input);
        assertFalse(input.hasRemaining());
    }

    @Test void digestCopiesRetainThePrefixAndFinishIndependently() throws Exception {
        var reference = MessageDigest.getInstance("SHA-256");
        var engine = new ProviderEngine<>(MessageDigestSpi.class, reference.getProvider(), "SHA-256");
        assertEquals(32, engine.call("engineGetDigestLength"));
        feed(engine);
        var copy = (MessageDigestSpi) engine.instance.clone();
        assertNotSame(engine.instance, copy);
        var expected = HexFormat.of().parseHex("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assertArrayEquals(expected, (byte[]) engine.call("engineDigest"));
        assertArrayEquals(reference.digest(), (byte[]) engine.call("engineDigest"));
        var fork = new ProviderEngine<>(MessageDigestSpi.class, copy);
        feed(fork);
        reference.update(ABC);
        assertArrayEquals(reference.digest(ABC), (byte[]) fork.call("engineDigest"));
        feed(engine);
        engine.call("engineReset");
        feed(engine);
        byte[] target = new byte[34];
        var output = types(byte[].class, int.class, int.class);
        assertThrows(DigestException.class, () -> engine.call("engineDigest", output, target, 1, 31));
        assertEquals(32, engine.call("engineDigest", output, target, 1, 32));
        assertEquals(0, target[0]);
        assertEquals(0, target[33]);
        assertArrayEquals(expected, Arrays.copyOfRange(target, 1, 33));
    }

    @Test void digestStreamSwitchesAlgorithmsAtTheCurrentPosition() throws Exception {
        var first = MessageDigest.getInstance("SHA-256");
        var next = MessageDigest.getInstance("SHA-512");
        try (var input = new DigestInputStream(new ByteArrayInputStream(ABC), first)) {
            assertEquals(97, input.read());
            input.setMessageDigest(next);
            assertSame(next, input.getMessageDigest());
            assertArrayEquals(new byte[]{98, 99}, input.readAllBytes());
        }
        assertArrayEquals(MessageDigest.getInstance("SHA-256").digest(new byte[]{97}), first.digest());
        assertArrayEquals(MessageDigest.getInstance("SHA-512").digest(new byte[]{98, 99}), next.digest());
    }

    @Test void macCloningAndResetPreserveTheKeyAndSeparateTheBufferedInput() throws Exception {
        var mac = Mac.getInstance("HmacSHA256");
        var key = new SecretKeySpec(new byte[32], "HmacSHA256");
        mac.init(key, null);
        var engine = new ProviderEngine<>(MacSpi.class, mac.getProvider(), mac.getAlgorithm());
        engine.call("engineInit", types(Key.class, AlgorithmParameterSpec.class), key, null);
        assertEquals(mac.getMacLength(), engine.call("engineGetMacLength"));
        feed(engine);
        var fork = new ProviderEngine<>(MacSpi.class, (MacSpi) engine.instance.clone());
        engine.call("engineReset");
        assertArrayEquals(mac.doFinal(), (byte[]) engine.call("engineDoFinal"));
        mac.update(ABC);
        mac.reset();
        mac.update(ABC);
        byte[] result = new byte[mac.getMacLength() + 2];
        assertThrows(ShortBufferException.class, () -> mac.doFinal(result, 3));
        mac.doFinal(result, 1);
        assertArrayEquals(Arrays.copyOfRange(result, 1, result.length - 1), (byte[]) fork.call("engineDoFinal"));
        assertArrayEquals(mac.doFinal(ABC), Arrays.copyOfRange(result, 1, result.length - 1));
    }
}
