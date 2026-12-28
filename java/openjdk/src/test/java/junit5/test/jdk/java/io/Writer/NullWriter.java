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





import java.io.IOException;
import java.io.Writer;

import static org.testng.Assert.assertNotNull;
import static org.testng.Assert.assertSame;

/*
 * @test
 * @bug 8196298
 * @run testng NullWriter
 * @summary Check for expected behavior of Writer.nullWriter().
 */
@org.junit.jupiter.api.TestInstance(org.junit.jupiter.api.TestInstance.Lifecycle.PER_CLASS)
public class NullWriter {
    private static Writer openWriter;
    private static Writer closedWriter;

    @org.junit.jupiter.api.BeforeAll
    public static void setup() throws IOException {
        openWriter = Writer.nullWriter();
        closedWriter = Writer.nullWriter();
        closedWriter.close();
    }

    @org.junit.jupiter.api.AfterAll
    public static void closeStream() throws IOException {
        openWriter.close();
    }

    @org.junit.jupiter.api.Test
    public  void testOpen() {
        assertNotNull(openWriter, "Writer.nullWriter() returned null");
    }

    @org.junit.jupiter.api.Test
    public  void testAppendChar() throws IOException {
        assertSame(openWriter, openWriter.append('x'));
    }

    @org.junit.jupiter.api.Test
    public  void testAppendCharSequence() throws IOException {
        CharSequence cs = "abc";
        assertSame(openWriter, openWriter.append(cs));
    }

    @org.junit.jupiter.api.Test
    public  void testAppendCharSequenceNull() throws IOException {
        assertSame(openWriter, openWriter.append(null));
    }

    @org.junit.jupiter.api.Test
    public  void testAppendCharSequenceII() throws IOException {
        CharSequence cs = "abc";
        assertSame(openWriter, openWriter.append(cs, 0, 1));
    }

    @org.junit.jupiter.api.Test
    public  void testAppendCharSequenceIINull() throws IOException {
        assertSame(openWriter, openWriter.append(null, 2, 1));
    }

    @org.junit.jupiter.api.Test
    public  void testFlush() throws IOException {
        openWriter.flush();
    }

    @org.junit.jupiter.api.Test
    public  void testWrite() throws IOException {
        openWriter.write(62832);
    }

    @org.junit.jupiter.api.Test
    public  void testWriteString() throws IOException {
        openWriter.write("");
    }

    @org.junit.jupiter.api.Test
    public  void testWriteStringII() throws IOException {
        openWriter.write("", 0, 0);
    }

    @org.junit.jupiter.api.Test
    public  void testWriteBII() throws IOException, Exception {
        openWriter.write(new char[]{(char) 6}, 0, 1);
    }

    @org.junit.jupiter.api.Test
    public  void testAppendCharClosed() throws IOException {
        org.junit.jupiter.api.Assertions.assertThrows(IOException.class, () -> {
            closedWriter.append('x');
        });
    }

    @org.junit.jupiter.api.Test
    public  void testAppendCharSequenceClosed() throws IOException {
        org.junit.jupiter.api.Assertions.assertThrows(IOException.class, () -> {
            CharSequence cs = "abc";
            closedWriter.append(cs);
        });
    }

    @org.junit.jupiter.api.Test
    public  void testAppendCharSequenceNullClosed() throws IOException {
        org.junit.jupiter.api.Assertions.assertThrows(IOException.class, () -> {
            closedWriter.append(null);
        });
    }

    @org.junit.jupiter.api.Test
    public  void testAppendCharSequenceIIClosed() throws IOException {
        org.junit.jupiter.api.Assertions.assertThrows(IOException.class, () -> {
            CharSequence cs = "abc";
            closedWriter.append(cs, 0, 1);
        });
    }

    @org.junit.jupiter.api.Test
    public  void testAppendCharSequenceIINullClosed() throws IOException {
        org.junit.jupiter.api.Assertions.assertThrows(IOException.class, () -> {
            closedWriter.append(null, 2, 1);
        });
    }

    @org.junit.jupiter.api.Test
    public  void testFlushClosed() throws IOException {
        org.junit.jupiter.api.Assertions.assertThrows(IOException.class, () -> {
            closedWriter.flush();
        });
    }

    @org.junit.jupiter.api.Test
    public  void testWriteClosed() throws IOException {
        org.junit.jupiter.api.Assertions.assertThrows(IOException.class, () -> {
            closedWriter.write(62832);
        });
    }

    @org.junit.jupiter.api.Test
    public  void testWriteStringClosed() throws IOException {
        org.junit.jupiter.api.Assertions.assertThrows(IOException.class, () -> {
            closedWriter.write("");
        });
    }

    @org.junit.jupiter.api.Test
    public  void testWriteStringIIClosed() throws IOException {
        org.junit.jupiter.api.Assertions.assertThrows(IOException.class, () -> {
            closedWriter.write("", 0, 0);
        });
    }

    @org.junit.jupiter.api.Test
    public  void testWriteBIIClosed() throws IOException {
        org.junit.jupiter.api.Assertions.assertThrows(IOException.class, () -> {
            closedWriter.write(new char[]{(char) 6}, 0, 1);
        });
    }
}
