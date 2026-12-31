// SPDX-License-Identifier: Apache-2.0
package others;

import java.nio.*;
import java.nio.charset.*;
import java.nio.charset.spi.CharsetProvider;
import java.util.*;
import org.junit.jupiter.api.Test;
import static java.nio.charset.CodingErrorAction.*;
import static org.junit.jupiter.api.Assertions.*;

class CharsetLifecycleTest {
    private static class Provider extends CharsetProvider {
        private final Charset charset = StandardCharsets.US_ASCII;
        Provider() { super(); }
        public Iterator<Charset> charsets() { return List.of(charset).iterator(); }
        public Charset charsetForName(String name) {
            return charset.name().equalsIgnoreCase(name) || charset.aliases().contains(name) ? charset : null;
        }
    }

    @Test void providerResolvesAliasesToTheEnumeratedCharset() {
        CharsetProvider provider = new Provider();
        var values = provider.charsets();
        var ascii = values.next();
        assertFalse(values.hasNext());
        assertSame(ascii, provider.charsetForName("us-ascii"));
        assertSame(ascii, provider.charsetForName("ASCII"));
        assertNull(provider.charsetForName("UTF-8"));
        assertEquals(ascii.name().hashCode(), ascii.hashCode());
    }

    // Reserve 0xff for malformed input and 0x80..0xfe for unmappable symbols.
    static class Decoder extends CharsetDecoder {
        final List<String> events = new ArrayList<>();
        Decoder(float average) { super(StandardCharsets.US_ASCII, average, 1); }
        protected CoderResult decodeLoop(ByteBuffer in, CharBuffer out) {
            InvocationEvidence.callback();
            while (in.hasRemaining()) {
                int value = Byte.toUnsignedInt(in.get(in.position()));
                if (value == 255) return CoderResult.malformedForLength(1);
                if (value > 127) return CoderResult.unmappableForLength(1);
                if (!out.hasRemaining()) return CoderResult.OVERFLOW;
                out.put((char) in.get());
            }
            return CoderResult.UNDERFLOW;
        }
        protected void implReplaceWith(String text) {
            super.implReplaceWith(text);
            if (events != null) events.add(text);
        }
        protected void implOnMalformedInput(CodingErrorAction action) {
            super.implOnMalformedInput(action);
            events.add("malformed:" + action.toString());
        }
        protected void implOnUnmappableCharacter(CodingErrorAction action) {
            super.implOnUnmappableCharacter(action);
            events.add("unmappable:" + action.toString());
        }
        protected CoderResult implFlush(CharBuffer buffer) {
            events.add("flush");
            return super.implFlush(buffer);
        }
        protected void implReset() {
            events.add("reset");
            super.implReset();
        }
    }

    static class Encoder extends CharsetEncoder {
        final List<String> events = new ArrayList<>();
        Encoder(float average) { super(StandardCharsets.US_ASCII, average, 1); }
        protected CoderResult encodeLoop(CharBuffer in, ByteBuffer out) {
            InvocationEvidence.callback();
            while (in.hasRemaining()) {
                char symbol = in.get(in.position());
                if (Character.isLowSurrogate(symbol)) return CoderResult.malformedForLength(1);
                if (symbol > 127) return CoderResult.unmappableForLength(1);
                if (!out.hasRemaining()) return CoderResult.OVERFLOW;
                out.put((byte) in.get());
            }
            return CoderResult.UNDERFLOW;
        }
        protected void implReplaceWith(byte[] bytes) {
            super.implReplaceWith(bytes);
            if (events != null) events.add(new String(bytes, StandardCharsets.US_ASCII));
        }
        protected void implOnMalformedInput(CodingErrorAction action) {
            super.implOnMalformedInput(action);
            events.add("malformed:" + action);
        }
        protected void implOnUnmappableCharacter(CodingErrorAction action) {
            super.implOnUnmappableCharacter(action);
            events.add("unmappable:" + action);
        }
        protected CoderResult implFlush(ByteBuffer buffer) {
            events.add("flush");
            return super.implFlush(buffer);
        }
        protected void implReset() {
            events.add("reset");
            super.implReset();
        }
    }

    @Test void replacementAfterOverflowConsumesTheMalformedByteOnce() {
        assertThrows(IllegalArgumentException.class, () -> new Decoder(1.1f));
        var decoder = new Decoder(1);
        decoder.replaceWith("!").onMalformedInput(REPLACE).onUnmappableCharacter(IGNORE);
        var input = ByteBuffer.wrap(new byte[]{65, -1, -2, 66});
        var head = CharBuffer.allocate(1);
        assertEquals(CoderResult.OVERFLOW, decoder.decode(input, head, false));
        assertEquals("A", head.flip().toString());
        assertEquals(1, input.position());
        var tail = CharBuffer.allocate(2);
        assertEquals(CoderResult.UNDERFLOW, decoder.decode(input, tail, true));
        assertEquals(CoderResult.UNDERFLOW, decoder.flush(tail));
        assertEquals("!B", tail.flip().toString());
        assertFalse(input.hasRemaining());
        decoder.reset();
        assertEquals(List.of("!", "malformed:REPLACE", "unmappable:IGNORE", "flush", "reset"), decoder.events);
    }

    @Test void resumeAfterUnmappableCharacterAndResetAfterFlush() {
        assertThrows(IllegalArgumentException.class, () -> new Encoder(1.1f));
        var encoder = new Encoder(1);
        var input = CharBuffer.wrap("Aé\udc00B");
        var output = ByteBuffer.allocate(3);
        assertTrue(encoder.encode(input, output, false).isUnmappable());
        assertEquals(1, input.position());
        encoder.replaceWith(new byte[]{35}).onMalformedInput(IGNORE).onUnmappableCharacter(REPLACE);
        assertEquals(CoderResult.UNDERFLOW, encoder.encode(input, output, true));
        assertEquals(CoderResult.UNDERFLOW, encoder.flush(output));
        assertArrayEquals(new byte[]{65, 35, 66}, output.array());
        assertThrows(IllegalStateException.class, () -> encoder.encode(input, output, false));
        encoder.reset();
        assertEquals(List.of("#", "malformed:IGNORE", "unmappable:REPLACE", "flush", "reset"), encoder.events);
    }
}
