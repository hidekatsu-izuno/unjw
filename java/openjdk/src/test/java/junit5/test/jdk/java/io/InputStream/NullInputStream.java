/*
 * Copyright (c) 2018, 2021, Oracle and/or its affiliates. All rights reserved.
 * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.
 *
 * This code is free software; you can redistribute it and/or modify it
 * under the terms of the GNU General Public License version 2 only, as
 * published by the Free Software Foundation.
 *
 * This code is distributed in the hope that it will be useful, but WITHOUT
 * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or
 * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License
 * version 2 for more details (a copy is included in the LICENSE file that
 * accompanied this code).
 *
 * You should have received a copy of the GNU General Public License version
 * 2 along with this work; if not, write to the Free Software Foundation,
 * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.
 *
 * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA
 * or visit www.oracle.com if you need additional information or have any
 * questions.
 */





import org.junit.jupiter.api.Assertions;
import openjdk.ValueAssertions;
import java.io.ByteArrayOutputStream;
import java.io.EOFException;
import java.io.IOException;
import java.io.InputStream;


/*
 * @test
 * @bug 4358774 6516099 8139206
 * @run testng NullInputStream
 * @summary Check for expected behavior of InputStream.nullInputStream().
 */
@org.junit.jupiter.api.TestInstance(org.junit.jupiter.api.TestInstance.Lifecycle.PER_CLASS)
public class NullInputStream {
    private static InputStream openStream;
    private static InputStream closedStream;

    @org.junit.jupiter.api.BeforeAll
    public static void setup() {
        openStream = InputStream.nullInputStream();
        closedStream = InputStream.nullInputStream();
        try {
           closedStream.close();
        } catch (IOException e) {
            Assertions.fail("Unexpected IOException");
        }
    }

    @org.junit.jupiter.api.AfterAll
    public static void closeStream() {
        try {
            openStream.close();
        } catch (IOException e) {
            Assertions.fail("Unexpected IOException");
        }
    }

    @org.junit.jupiter.api.Test
    public  void testOpen() {
        Assertions.assertNotNull(openStream, "InputStream.nullInputStream() returned null");
    }

    @org.junit.jupiter.api.Test
    public  void testAvailable() {
        try {
            ValueAssertions.assertValueEquals(0, openStream.available(), "available() != 0");
        } catch (IOException ioe) {
            Assertions.fail("Unexpected IOException");
        }
    }

    @org.junit.jupiter.api.Test
    public  void testRead() {
        try {
            ValueAssertions.assertValueEquals(-1, openStream.read(), "read() != -1");
        } catch (IOException ioe) {
            Assertions.fail("Unexpected IOException");
        }
    }

    @org.junit.jupiter.api.Test
    public  void testReadBII() {
        try {
            ValueAssertions.assertValueEquals(-1, openStream.read(new byte[1], 0, 1),
                "read(byte[],int,int) != -1");
        } catch (IOException ioe) {
            Assertions.fail("Unexpected IOException");
        }
    }

    @org.junit.jupiter.api.Test
    public  void testReadAllBytes() {
        try {
            ValueAssertions.assertValueEquals(0, openStream.readAllBytes().length,
                "readAllBytes().length != 0");
        } catch (IOException ioe) {
            Assertions.fail("Unexpected IOException");
        }
    }

    @org.junit.jupiter.api.Test
    public  void testReadNBytes() {
        try {
            ValueAssertions.assertValueEquals(0, openStream.readNBytes(new byte[1], 0, 1),
                "readNBytes(byte[],int,int) != 0");
        } catch (IOException ioe) {
            Assertions.fail("Unexpected IOException");
        }
    }

    @org.junit.jupiter.api.Test
    public  void testReadNBytesWithLength() {
        try {
            ValueAssertions.assertValueEquals(0, openStream.readNBytes(-1).length,
                "readNBytes(-1) != 0");
            Assertions.fail("Expected IllegalArgumentException not thrown");
        } catch (IllegalArgumentException iae) {
        } catch (IOException ioe) {
            Assertions.fail("Unexpected IOException");
        }
        try {
            ValueAssertions.assertValueEquals(0, openStream.readNBytes(0).length,
                "readNBytes(0, false) != 0");
            ValueAssertions.assertValueEquals(0, openStream.readNBytes(1).length,
                "readNBytes(1, false) != 0");
        } catch (IOException ioe) {
            Assertions.fail("Unexpected IOException");
        }
    }

    @org.junit.jupiter.api.Test
    public  void testSkip() {
        try {
            ValueAssertions.assertValueEquals(0, openStream.skip(1), "skip() != 0");
        } catch (IOException ioe) {
            Assertions.fail("Unexpected IOException");
        }
    }

    @org.junit.jupiter.api.Test
    public  void testSkipNBytes() {
        try {
            openStream.skipNBytes(-1);
            openStream.skipNBytes(0);
        } catch (IOException ioe) {
            Assertions.fail("Unexpected IOException");
        }
    }

    @org.junit.jupiter.api.Test
    public  void testSkipNBytesEOF() throws IOException {
        Assertions.assertThrows(EOFException.class, () -> {
            openStream.skipNBytes(1);
        });
    }

    @org.junit.jupiter.api.Test
    public  void testTransferTo() {
        try {
            ValueAssertions.assertValueEquals(0, openStream.transferTo(new ByteArrayOutputStream(7)),
                "transferTo() != 0");
        } catch (IOException ioe) {
            Assertions.fail("Unexpected IOException");
        }
    }

    @org.junit.jupiter.api.Test
    public  void testAvailableClosed() {
        try {
            closedStream.available();
            Assertions.fail("Expected IOException not thrown");
        } catch (IOException e) {
        }
    }

    @org.junit.jupiter.api.Test
    public  void testReadClosed() {
        try {
            closedStream.read();
            Assertions.fail("Expected IOException not thrown");
        } catch (IOException e) {
        }
    }

    @org.junit.jupiter.api.Test
    public  void testReadBIIClosed() {
        try {
            closedStream.read(new byte[1], 0, 1);
            Assertions.fail("Expected IOException not thrown");
        } catch (IOException e) {
        }
    }

    @org.junit.jupiter.api.Test
    public  void testReadAllBytesClosed() {
        try {
            closedStream.readAllBytes();
            Assertions.fail("Expected IOException not thrown");
        } catch (IOException e) {
        }
    }

    @org.junit.jupiter.api.Test
    public  void testReadNBytesClosed() {
        try {
            closedStream.readNBytes(new byte[1], 0, 1);
            Assertions.fail("Expected IOException not thrown");
        } catch (IOException e) {
        }
    }

    @org.junit.jupiter.api.Test
    public  void testReadNBytesWithLengthClosed() {
        try {
            closedStream.readNBytes(1);
            Assertions.fail("Expected IOException not thrown");
        } catch (IOException e) {
        }
    }

    @org.junit.jupiter.api.Test
    public  void testSkipClosed() {
        try {
            closedStream.skip(1);
            Assertions.fail("Expected IOException not thrown");
        } catch (IOException e) {
        }
    }

    @org.junit.jupiter.api.Test
    public  void testSkipNBytesClosed() {
        try {
            closedStream.skipNBytes(1);
            Assertions.fail("Expected IOException not thrown");
        } catch (IOException e) {
        }
    }

    @org.junit.jupiter.api.Test
    public  void testTransferToClosed() {
        try {
            closedStream.transferTo(new ByteArrayOutputStream(7));
            Assertions.fail("Expected IOException not thrown");
        } catch (IOException e) {
        }
    }
}
