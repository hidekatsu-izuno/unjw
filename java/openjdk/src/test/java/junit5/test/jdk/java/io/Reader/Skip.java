/*
 * Copyright (c) 1998, 2021, Oracle and/or its affiliates. All rights reserved.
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

/* @test
 * @bug 4134311 8247918
 * @summary Test if skip works correctly
 * @run testng Skip
*/

import org.junit.jupiter.api.Assertions;
import openjdk.ValueAssertions;
import java.io.CharArrayReader;
import java.io.File;
import java.io.FileReader;
import java.io.IOException;
import java.io.LineNumberReader;
import java.io.PushbackReader;
import java.io.RandomAccessFile;
import java.io.Reader;
import java.io.StringReader;




@org.junit.jupiter.api.TestInstance(org.junit.jupiter.api.TestInstance.Lifecycle.PER_CLASS)
public class Skip {
    private static String FILENAME =
        System.getProperty("test.src", ".") + File.separator + "SkipInput.txt";
    private static File file = new File(FILENAME);

    @org.junit.jupiter.api.Test
    public void skip() throws IOException {
        try (FileReader fr = new FileReader(file)) {
            long nchars = 8200;
            long actual = fr.skip(nchars);

            Assertions.assertFalse(actual > nchars,
                "Should skip " + nchars + ", but skipped " +actual+" chars");
        }
    }

    
    public Object[][] getReaders() throws IOException {
        return new Object[][] {
            {new LineNumberReader(new FileReader(file))},
            {new CharArrayReader(new char[] {27})},
            {new PushbackReader(new FileReader(file))},
            {new FileReader(file)},
            {new StringReader(new String(new byte[] {(byte)42}))}
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("getReaders")
    public void eof(Reader r) throws IOException {
         r.skip(Long.MAX_VALUE);
         ValueAssertions.assertValueEquals(r.skip(1), 0);
         ValueAssertions.assertValueEquals(r.read(), -1);
    }

    
    public Object[][] getSkipIAEs() throws IOException {
        return new Object[][] {
            {new LineNumberReader(new FileReader(file))},
            {new PushbackReader(new FileReader(file))},
            {new FileReader(file)}
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("getSkipIAEs")
    public void testThrowsIAE(Reader r) throws IOException {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            r.skip(-1);
        });
    }

    
    public Object[][] getSkipNoIAEs() throws IOException {
        return new Object[][] {
            {new CharArrayReader(new char[] {27})},
            {new StringReader(new String(new byte[] {(byte)42}))}
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("getSkipNoIAEs")
    public void testNoIAE(Reader r) throws IOException {
        r.skip(-1);
    }
}
