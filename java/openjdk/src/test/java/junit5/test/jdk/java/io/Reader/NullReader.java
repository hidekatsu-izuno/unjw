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
import java.io.Reader;
import java.io.IOException;
import java.io.StringWriter;
import java.nio.CharBuffer;
import java.nio.ReadOnlyBufferException;



/*
 * @test
 * @bug 8196298 8204930
 * @run testng NullReader
 * @summary Check for expected behavior of Reader.nullReader().
 */
@org.junit.jupiter.api.TestInstance(org.junit.jupiter.api.TestInstance.Lifecycle.PER_CLASS)
public class NullReader {
    private static Reader openReader;
    private static Reader closedReader;

    @org.junit.jupiter.api.BeforeAll
    public static void setup() throws IOException {
        openReader = Reader.nullReader();
        closedReader = Reader.nullReader();
        closedReader.close();
    }

    @org.junit.jupiter.api.AfterAll
    public static void closeStream() throws IOException {
        openReader.close();
    }

    @org.junit.jupiter.api.Test
    public  void testOpen() {
        Assertions.assertNotNull(openReader, "Reader.nullReader() returned null");
    }

    @org.junit.jupiter.api.Test
    public  void testRead() throws IOException {
        ValueAssertions.assertValueEquals(-1, openReader.read(), "read() != -1");
    }

    @org.junit.jupiter.api.Test
    public  void testReadBII() throws IOException {
        ValueAssertions.assertValueEquals(-1, openReader.read(new char[1], 0, 1),
                "read(char[],int,int) != -1");
    }

    @org.junit.jupiter.api.Test
    public  void testReadBIILenZero() throws IOException {
        ValueAssertions.assertValueEquals(0, openReader.read(new char[1], 0, 0),
                "read(char[],int,int) != 0");
    }

    @org.junit.jupiter.api.Test
    public  void testReadCharBuffer() throws IOException {
        CharBuffer charBuffer = CharBuffer.allocate(1);
        ValueAssertions.assertValueEquals(-1, openReader.read(charBuffer),
                "read(CharBuffer) != -1");
    }

    @org.junit.jupiter.api.Test
    public  void testReadCharBufferZeroRemaining() throws IOException {
        CharBuffer charBuffer = CharBuffer.allocate(0);
        ValueAssertions.assertValueEquals(0, openReader.read(charBuffer),
                "read(CharBuffer) != 0");
    }

    @org.junit.jupiter.api.Test
    public  void testReady() throws IOException {
        Assertions.assertFalse(openReader.ready());
    }

    @org.junit.jupiter.api.Test
    public  void testSkip() throws IOException {
        ValueAssertions.assertValueEquals(0, openReader.skip(1), "skip() != 0");
    }

    @org.junit.jupiter.api.Test
    public  void testTransferTo() throws IOException {
        ValueAssertions.assertValueEquals(0, openReader.transferTo(new StringWriter(7)),
                "transferTo() != 0");
    }

    @org.junit.jupiter.api.Test
    public  void testReadClosed() throws IOException {
        Assertions.assertThrows(IOException.class, () -> {
            closedReader.read();
        });
    }

    @org.junit.jupiter.api.Test
    public  void testReadBIIClosed() throws IOException {
        Assertions.assertThrows(IOException.class, () -> {
            closedReader.read(new char[1], 0, 1);
        });
    }

    @org.junit.jupiter.api.Test
    public  void testReadCharBufferClosed() throws IOException {
        Assertions.assertThrows(IOException.class, () -> {
            CharBuffer charBuffer = CharBuffer.allocate(0);
            closedReader.read(charBuffer);
        });
    }

    @org.junit.jupiter.api.Test
    public  void testReadCharBufferZeroRemainingClosed() throws IOException {
        Assertions.assertThrows(IOException.class, () -> {
            CharBuffer charBuffer = CharBuffer.allocate(0);
            closedReader.read(charBuffer);
        });
    }

    @org.junit.jupiter.api.Test
    public  void testReadyClosed() throws IOException {
        Assertions.assertThrows(IOException.class, () -> {
            closedReader.ready();
        });
    }

    @org.junit.jupiter.api.Test
    public  void testSkipClosed() throws IOException {
        Assertions.assertThrows(IOException.class, () -> {
            closedReader.skip(1);
        });
    }

    @org.junit.jupiter.api.Test
    public  void testTransferToClosed() throws IOException {
        Assertions.assertThrows(IOException.class, () -> {
            closedReader.transferTo(new StringWriter(7));
        });
    }
}
