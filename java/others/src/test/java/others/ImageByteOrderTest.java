// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.nio.ByteOrder;
import javax.imageio.stream.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class ImageByteOrderTest {
    private static class Input extends ImageInputStreamImpl {
        final ByteArrayInputStream source;
        Input(byte[] bytes) {
            super();
            source = new ByteArrayInputStream(bytes);
        }
        public int read() throws IOException {
            checkClosed();
            bitOffset = 0;
            int b = source.read();
            if (b >= 0) streamPos++;
            return b;
        }
        public int read(byte[] dest, int offset, int length) throws IOException {
            checkClosed();
            bitOffset = 0;
            int n = source.read(dest, offset, length);
            if (n > 0) streamPos += n;
            return n;
        }
        void checkPrefix() throws IOException {
            assertSame(ByteOrder.BIG_ENDIAN, byteOrder);
            assertEquals(0x1234, readUnsignedShort());
            flush();
            assertEquals(2, flushedPos);
            assertThrows(IndexOutOfBoundsException.class, () -> seek(1));
            setByteOrder(ByteOrder.LITTLE_ENDIAN);
            assertSame(ByteOrder.LITTLE_ENDIAN, byteOrder);
        }
    }

    private static class Output extends ImageOutputStreamImpl {
        final ByteArrayOutputStream buffer = new ByteArrayOutputStream();
        Output() { super(); }
        public void write(int value) throws IOException {
            checkClosed();
            buffer.write(value);
            streamPos++;
        }
        public void write(byte[] bytes, int off, int len) throws IOException {
            checkClosed();
            buffer.write(bytes, off, len);
            streamPos += len;
        }
        public int read() { throw new UnsupportedOperationException(); }
        public int read(byte[] dest, int off, int len) { throw new UnsupportedOperationException(); }
    }

    @Test void littleEndianPayloadFollowsBigEndianHeaderAcrossFlushBoundary() throws IOException {
        try (var out = new Output()) {
            out.writeShort(0x1234);
            out.setByteOrder(ByteOrder.LITTLE_ENDIAN);
            out.writeShorts(new short[]{0, 0x1234, -2, 0}, 1, 2);
            out.writeInt(0x87654321);
            assertEquals(10, out.getStreamPosition());
            var data = out.buffer.toByteArray();
            assertArrayEquals(new byte[]{18, 52, 52, 18, -2, -1, 33, 67, 101, -121}, data);
            try (var in = new Input(data)) {
                in.checkPrefix();
                short[] values = {7, 8, 9, 10};
                in.readFully(values, 1, 2);
                assertArrayEquals(new short[]{7, 0x1234, -2, 10}, values);
                assertEquals(0x87654321, in.readInt());
                assertThrows(EOFException.class, in::readShort);
                assertEquals(10, in.getStreamPosition());
            }
        }
    }
}
