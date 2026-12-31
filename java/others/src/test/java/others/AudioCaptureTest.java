// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.lang.reflect.Proxy;
import java.util.*;
import javax.sound.sampled.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class AudioCaptureTest {
    private static final AudioFormat PCM = new AudioFormat(8000, 16, 1, true, false);
    private final List<String> calls = new ArrayList<>();
    private TargetDataLine capture(byte[] data) {
        var input = new ByteArrayInputStream(data);
        return (TargetDataLine) Proxy.newProxyInstance(getClass().getClassLoader(),
                new Class<?>[]{TargetDataLine.class}, (proxy, method, args) -> switch (method.getName()) {
                    case "open" -> {
                        assertTrue(PCM.matches((AudioFormat) args[0]));
                        calls.add("open " + args.length);
                        yield null;
                    }
                    case "read" -> input.read((byte[]) args[0], (int) args[1], (int) args[2]);
                    case "available" -> input.available();
                    case "getFormat" -> PCM;
                    case "isActive", "isRunning" -> true;
                    case "stop", "flush", "close" -> { calls.add(method.getName()); yield null; }
                    default -> throw new AssertionError(method);
                });
    }

    @Test void captureStreamReadsWholeFramesAndReleasesTheActiveLine() throws Exception {
        TargetDataLine line = capture(new byte[]{10, 11, 12, 13, 14, 15});
        line.open(PCM, 64);
        try (var stream = new AudioInputStream(line)) {
            assertSame(PCM, stream.getFormat());
            assertEquals(AudioSystem.NOT_SPECIFIED, stream.getFrameLength());
            assertEquals(6, stream.available());
            assertThrows(IOException.class, stream::read);
            var data = new byte[6];
            assertEquals(4, stream.read(data, 1, 5));
            assertArrayEquals(new byte[]{0, 10, 11, 12, 13, 0}, data);
            assertEquals(2, stream.available());
            assertEquals(2, line.read(data, 0, 2));
            assertEquals(14, data[0]);
            assertEquals(15, data[1]);
        }
        assertEquals(List.of("open 2", "flush", "stop", "close"), calls);
    }

    @Test void defaultBufferCaptureReportsEndOfInputAfterTheLastFrame() throws Exception {
        TargetDataLine line = capture(new byte[]{1, 2});
        line.open(PCM);
        try (var stream = new AudioInputStream(line)) {
            assertArrayEquals(new byte[]{1, 2}, stream.readNBytes(2));
            assertEquals(-1, stream.read(new byte[2]));
        }
        assertEquals("open 1", calls.getFirst());
    }

    private static class Descriptor extends AudioFileFormat {
        Descriptor(int frames) { super(Type.WAVE, 44 + frames * PCM.getFrameSize(), PCM, frames); }
    }

    @Test void fileSizeIncludesHeaderAndLookupUsesEncodingName() {
        var header = new Descriptor(80);
        assertEquals(204, header.getByteLength());
        assertEquals(80, header.getFrameLength());
        var key = new AudioFormat.Encoding("PCM_SIGNED");
        var encoding = header.getFormat().getEncoding();
        assertEquals(encoding.hashCode(), key.hashCode());
        assertEquals(80, Map.of(encoding, header.getFrameLength()).get(key));
    }

    @Test void wildcardPermissionsCoverOnlyMatchingAudioOperations() {
        var group = new AudioPermission("device.*");
        var operation = new AudioPermission("device.capture", null);
        assertTrue(group.implies(operation));
        assertFalse(operation.implies(group));
        assertFalse(group.implies(new AudioPermission("record")));
        assertThrows(IllegalArgumentException.class, () -> new AudioPermission(""));
    }
}
