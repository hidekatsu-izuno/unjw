/*
 * Copyright (c) 2011, 2014, Oracle and/or its affiliates. All rights reserved.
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

import java.io.*;
import java.util.*;
import com.sun.tools.javac.main.Main;

/*
 * Utility class to emulate jtreg @compile/fail, but also checking the specific
 * exit code, given as the first arg.
 */
public class CompileFail {
    @org.junit.jupiter.api.DisplayName("main CompileFail ERROR -processor TestReturnCode -proc:only -AErrorOnFirst Foo.java")
    @org.junit.jupiter.api.Test
    void regression1() throws Throwable {
        String[] args = {"ERROR", "-processor", "TestReturnCode", "-proc:only", "-AErrorOnFirst", "Foo.java"};
        if (args.length < 2)
            throw new IllegalArgumentException("insufficient args");
        int expected_rc = getReturnCode(args[0]);

        List<String> javacArgs = new ArrayList<>();
        javacArgs.addAll(Arrays.asList(
            "-d", "."
        ));

        File testSrc = new File(System.getProperty("test.src"));
        for (int i = 1; i < args.length; i++) { // skip first arg
            String arg = args[i];
            if (arg.endsWith(".java"))
                javacArgs.add(new File(testSrc, arg).getPath());
            else
                javacArgs.add(arg);
        }

        int rc = com.sun.tools.javac.Main.compile(
            javacArgs.toArray(new String[javacArgs.size()]));

        if (rc != expected_rc)
            throw new Error("unexpected exit code: " + rc
                        + ", expected: " + expected_rc);
    }

    @org.junit.jupiter.api.DisplayName("main CompileFail ERROR -processor TestReturnCode -proc:only -AErrorOnLast Foo.java")
    @org.junit.jupiter.api.Test
    void regression2() throws Throwable {
        String[] args = {"ERROR", "-processor", "TestReturnCode", "-proc:only", "-AErrorOnLast", "Foo.java"};
        if (args.length < 2)
            throw new IllegalArgumentException("insufficient args");
        int expected_rc = getReturnCode(args[0]);

        List<String> javacArgs = new ArrayList<>();
        javacArgs.addAll(Arrays.asList(
            "-d", "."
        ));

        File testSrc = new File(System.getProperty("test.src"));
        for (int i = 1; i < args.length; i++) { // skip first arg
            String arg = args[i];
            if (arg.endsWith(".java"))
                javacArgs.add(new File(testSrc, arg).getPath());
            else
                javacArgs.add(arg);
        }

        int rc = com.sun.tools.javac.Main.compile(
            javacArgs.toArray(new String[javacArgs.size()]));

        if (rc != expected_rc)
            throw new Error("unexpected exit code: " + rc
                        + ", expected: " + expected_rc);
    }

    @org.junit.jupiter.api.DisplayName("main CompileFail ERROR -processor TestReturnCode -proc:only -AErrorOnLast -AErrorOnFirst Foo.java")
    @org.junit.jupiter.api.Test
    void regression3() throws Throwable {
        String[] args = {"ERROR", "-processor", "TestReturnCode", "-proc:only", "-AErrorOnLast", "-AErrorOnFirst", "Foo.java"};
        if (args.length < 2)
            throw new IllegalArgumentException("insufficient args");
        int expected_rc = getReturnCode(args[0]);

        List<String> javacArgs = new ArrayList<>();
        javacArgs.addAll(Arrays.asList(
            "-d", "."
        ));

        File testSrc = new File(System.getProperty("test.src"));
        for (int i = 1; i < args.length; i++) { // skip first arg
            String arg = args[i];
            if (arg.endsWith(".java"))
                javacArgs.add(new File(testSrc, arg).getPath());
            else
                javacArgs.add(arg);
        }

        int rc = com.sun.tools.javac.Main.compile(
            javacArgs.toArray(new String[javacArgs.size()]));

        if (rc != expected_rc)
            throw new Error("unexpected exit code: " + rc
                        + ", expected: " + expected_rc);
    }

    @org.junit.jupiter.api.DisplayName("main CompileFail SYSERR -processor TestReturnCode -proc:only -AExceptionOnFirst Foo.java")
    @org.junit.jupiter.api.Test
    void regression4() throws Throwable {
        String[] args = {"SYSERR", "-processor", "TestReturnCode", "-proc:only", "-AExceptionOnFirst", "Foo.java"};
        if (args.length < 2)
            throw new IllegalArgumentException("insufficient args");
        int expected_rc = getReturnCode(args[0]);

        List<String> javacArgs = new ArrayList<>();
        javacArgs.addAll(Arrays.asList(
            "-d", "."
        ));

        File testSrc = new File(System.getProperty("test.src"));
        for (int i = 1; i < args.length; i++) { // skip first arg
            String arg = args[i];
            if (arg.endsWith(".java"))
                javacArgs.add(new File(testSrc, arg).getPath());
            else
                javacArgs.add(arg);
        }

        int rc = com.sun.tools.javac.Main.compile(
            javacArgs.toArray(new String[javacArgs.size()]));

        if (rc != expected_rc)
            throw new Error("unexpected exit code: " + rc
                        + ", expected: " + expected_rc);
    }

    @org.junit.jupiter.api.DisplayName("main CompileFail SYSERR -processor TestReturnCode -proc:only -AExceptionOnFirst -AErrorOnFirst Foo.java")
    @org.junit.jupiter.api.Test
    void regression5() throws Throwable {
        String[] args = {"SYSERR", "-processor", "TestReturnCode", "-proc:only", "-AExceptionOnFirst", "-AErrorOnFirst", "Foo.java"};
        if (args.length < 2)
            throw new IllegalArgumentException("insufficient args");
        int expected_rc = getReturnCode(args[0]);

        List<String> javacArgs = new ArrayList<>();
        javacArgs.addAll(Arrays.asList(
            "-d", "."
        ));

        File testSrc = new File(System.getProperty("test.src"));
        for (int i = 1; i < args.length; i++) { // skip first arg
            String arg = args[i];
            if (arg.endsWith(".java"))
                javacArgs.add(new File(testSrc, arg).getPath());
            else
                javacArgs.add(arg);
        }

        int rc = com.sun.tools.javac.Main.compile(
            javacArgs.toArray(new String[javacArgs.size()]));

        if (rc != expected_rc)
            throw new Error("unexpected exit code: " + rc
                        + ", expected: " + expected_rc);
    }

    @org.junit.jupiter.api.DisplayName("main CompileFail SYSERR -processor TestReturnCode -proc:only -AExceptionOnFirst -AErrorOnLast Foo.java")
    @org.junit.jupiter.api.Test
    void regression6() throws Throwable {
        String[] args = {"SYSERR", "-processor", "TestReturnCode", "-proc:only", "-AExceptionOnFirst", "-AErrorOnLast", "Foo.java"};
        if (args.length < 2)
            throw new IllegalArgumentException("insufficient args");
        int expected_rc = getReturnCode(args[0]);

        List<String> javacArgs = new ArrayList<>();
        javacArgs.addAll(Arrays.asList(
            "-d", "."
        ));

        File testSrc = new File(System.getProperty("test.src"));
        for (int i = 1; i < args.length; i++) { // skip first arg
            String arg = args[i];
            if (arg.endsWith(".java"))
                javacArgs.add(new File(testSrc, arg).getPath());
            else
                javacArgs.add(arg);
        }

        int rc = com.sun.tools.javac.Main.compile(
            javacArgs.toArray(new String[javacArgs.size()]));

        if (rc != expected_rc)
            throw new Error("unexpected exit code: " + rc
                        + ", expected: " + expected_rc);
    }

    @org.junit.jupiter.api.DisplayName("main CompileFail SYSERR -processor TestReturnCode -proc:only -AExceptionOnFirst -AErrorOnLast -AErrorOnFirst Foo.java")
    @org.junit.jupiter.api.Test
    void regression7() throws Throwable {
        String[] args = {"SYSERR", "-processor", "TestReturnCode", "-proc:only", "-AExceptionOnFirst", "-AErrorOnLast", "-AErrorOnFirst", "Foo.java"};
        if (args.length < 2)
            throw new IllegalArgumentException("insufficient args");
        int expected_rc = getReturnCode(args[0]);

        List<String> javacArgs = new ArrayList<>();
        javacArgs.addAll(Arrays.asList(
            "-d", "."
        ));

        File testSrc = new File(System.getProperty("test.src"));
        for (int i = 1; i < args.length; i++) { // skip first arg
            String arg = args[i];
            if (arg.endsWith(".java"))
                javacArgs.add(new File(testSrc, arg).getPath());
            else
                javacArgs.add(arg);
        }

        int rc = com.sun.tools.javac.Main.compile(
            javacArgs.toArray(new String[javacArgs.size()]));

        if (rc != expected_rc)
            throw new Error("unexpected exit code: " + rc
                        + ", expected: " + expected_rc);
    }

    @org.junit.jupiter.api.DisplayName("main CompileFail SYSERR -processor TestReturnCode -proc:only -AExceptionOnLast Foo.java")
    @org.junit.jupiter.api.Test
    void regression8() throws Throwable {
        String[] args = {"SYSERR", "-processor", "TestReturnCode", "-proc:only", "-AExceptionOnLast", "Foo.java"};
        if (args.length < 2)
            throw new IllegalArgumentException("insufficient args");
        int expected_rc = getReturnCode(args[0]);

        List<String> javacArgs = new ArrayList<>();
        javacArgs.addAll(Arrays.asList(
            "-d", "."
        ));

        File testSrc = new File(System.getProperty("test.src"));
        for (int i = 1; i < args.length; i++) { // skip first arg
            String arg = args[i];
            if (arg.endsWith(".java"))
                javacArgs.add(new File(testSrc, arg).getPath());
            else
                javacArgs.add(arg);
        }

        int rc = com.sun.tools.javac.Main.compile(
            javacArgs.toArray(new String[javacArgs.size()]));

        if (rc != expected_rc)
            throw new Error("unexpected exit code: " + rc
                        + ", expected: " + expected_rc);
    }

    @org.junit.jupiter.api.DisplayName("main CompileFail SYSERR -processor TestReturnCode -proc:only -AExceptionOnLast -AErrorOnFirst Foo.java")
    @org.junit.jupiter.api.Test
    void regression9() throws Throwable {
        String[] args = {"SYSERR", "-processor", "TestReturnCode", "-proc:only", "-AExceptionOnLast", "-AErrorOnFirst", "Foo.java"};
        if (args.length < 2)
            throw new IllegalArgumentException("insufficient args");
        int expected_rc = getReturnCode(args[0]);

        List<String> javacArgs = new ArrayList<>();
        javacArgs.addAll(Arrays.asList(
            "-d", "."
        ));

        File testSrc = new File(System.getProperty("test.src"));
        for (int i = 1; i < args.length; i++) { // skip first arg
            String arg = args[i];
            if (arg.endsWith(".java"))
                javacArgs.add(new File(testSrc, arg).getPath());
            else
                javacArgs.add(arg);
        }

        int rc = com.sun.tools.javac.Main.compile(
            javacArgs.toArray(new String[javacArgs.size()]));

        if (rc != expected_rc)
            throw new Error("unexpected exit code: " + rc
                        + ", expected: " + expected_rc);
    }

    @org.junit.jupiter.api.DisplayName("main CompileFail SYSERR -processor TestReturnCode -proc:only -AExceptionOnLast -AErrorOnLast Foo.java")
    @org.junit.jupiter.api.Test
    void regression10() throws Throwable {
        String[] args = {"SYSERR", "-processor", "TestReturnCode", "-proc:only", "-AExceptionOnLast", "-AErrorOnLast", "Foo.java"};
        if (args.length < 2)
            throw new IllegalArgumentException("insufficient args");
        int expected_rc = getReturnCode(args[0]);

        List<String> javacArgs = new ArrayList<>();
        javacArgs.addAll(Arrays.asList(
            "-d", "."
        ));

        File testSrc = new File(System.getProperty("test.src"));
        for (int i = 1; i < args.length; i++) { // skip first arg
            String arg = args[i];
            if (arg.endsWith(".java"))
                javacArgs.add(new File(testSrc, arg).getPath());
            else
                javacArgs.add(arg);
        }

        int rc = com.sun.tools.javac.Main.compile(
            javacArgs.toArray(new String[javacArgs.size()]));

        if (rc != expected_rc)
            throw new Error("unexpected exit code: " + rc
                        + ", expected: " + expected_rc);
    }

    @org.junit.jupiter.api.DisplayName("main CompileFail SYSERR -processor TestReturnCode -proc:only -AExceptionOnLast -AErrorOnLast -AErrorOnFirst Foo.java")
    @org.junit.jupiter.api.Test
    void regression11() throws Throwable {
        String[] args = {"SYSERR", "-processor", "TestReturnCode", "-proc:only", "-AExceptionOnLast", "-AErrorOnLast", "-AErrorOnFirst", "Foo.java"};
        if (args.length < 2)
            throw new IllegalArgumentException("insufficient args");
        int expected_rc = getReturnCode(args[0]);

        List<String> javacArgs = new ArrayList<>();
        javacArgs.addAll(Arrays.asList(
            "-d", "."
        ));

        File testSrc = new File(System.getProperty("test.src"));
        for (int i = 1; i < args.length; i++) { // skip first arg
            String arg = args[i];
            if (arg.endsWith(".java"))
                javacArgs.add(new File(testSrc, arg).getPath());
            else
                javacArgs.add(arg);
        }

        int rc = com.sun.tools.javac.Main.compile(
            javacArgs.toArray(new String[javacArgs.size()]));

        if (rc != expected_rc)
            throw new Error("unexpected exit code: " + rc
                        + ", expected: " + expected_rc);
    }

    @org.junit.jupiter.api.DisplayName("main CompileFail SYSERR -processor TestReturnCode -proc:only -AExceptionOnLast -AExceptionOnFirst Foo.java")
    @org.junit.jupiter.api.Test
    void regression12() throws Throwable {
        String[] args = {"SYSERR", "-processor", "TestReturnCode", "-proc:only", "-AExceptionOnLast", "-AExceptionOnFirst", "Foo.java"};
        if (args.length < 2)
            throw new IllegalArgumentException("insufficient args");
        int expected_rc = getReturnCode(args[0]);

        List<String> javacArgs = new ArrayList<>();
        javacArgs.addAll(Arrays.asList(
            "-d", "."
        ));

        File testSrc = new File(System.getProperty("test.src"));
        for (int i = 1; i < args.length; i++) { // skip first arg
            String arg = args[i];
            if (arg.endsWith(".java"))
                javacArgs.add(new File(testSrc, arg).getPath());
            else
                javacArgs.add(arg);
        }

        int rc = com.sun.tools.javac.Main.compile(
            javacArgs.toArray(new String[javacArgs.size()]));

        if (rc != expected_rc)
            throw new Error("unexpected exit code: " + rc
                        + ", expected: " + expected_rc);
    }

    @org.junit.jupiter.api.DisplayName("main CompileFail SYSERR -processor TestReturnCode -proc:only -AExceptionOnLast -AExceptionOnFirst -AErrorOnFirst Foo.java")
    @org.junit.jupiter.api.Test
    void regression13() throws Throwable {
        String[] args = {"SYSERR", "-processor", "TestReturnCode", "-proc:only", "-AExceptionOnLast", "-AExceptionOnFirst", "-AErrorOnFirst", "Foo.java"};
        if (args.length < 2)
            throw new IllegalArgumentException("insufficient args");
        int expected_rc = getReturnCode(args[0]);

        List<String> javacArgs = new ArrayList<>();
        javacArgs.addAll(Arrays.asList(
            "-d", "."
        ));

        File testSrc = new File(System.getProperty("test.src"));
        for (int i = 1; i < args.length; i++) { // skip first arg
            String arg = args[i];
            if (arg.endsWith(".java"))
                javacArgs.add(new File(testSrc, arg).getPath());
            else
                javacArgs.add(arg);
        }

        int rc = com.sun.tools.javac.Main.compile(
            javacArgs.toArray(new String[javacArgs.size()]));

        if (rc != expected_rc)
            throw new Error("unexpected exit code: " + rc
                        + ", expected: " + expected_rc);
    }

    @org.junit.jupiter.api.DisplayName("main CompileFail SYSERR -processor TestReturnCode -proc:only -AExceptionOnLast -AExceptionOnFirst -AErrorOnLast Foo.java")
    @org.junit.jupiter.api.Test
    void regression14() throws Throwable {
        String[] args = {"SYSERR", "-processor", "TestReturnCode", "-proc:only", "-AExceptionOnLast", "-AExceptionOnFirst", "-AErrorOnLast", "Foo.java"};
        if (args.length < 2)
            throw new IllegalArgumentException("insufficient args");
        int expected_rc = getReturnCode(args[0]);

        List<String> javacArgs = new ArrayList<>();
        javacArgs.addAll(Arrays.asList(
            "-d", "."
        ));

        File testSrc = new File(System.getProperty("test.src"));
        for (int i = 1; i < args.length; i++) { // skip first arg
            String arg = args[i];
            if (arg.endsWith(".java"))
                javacArgs.add(new File(testSrc, arg).getPath());
            else
                javacArgs.add(arg);
        }

        int rc = com.sun.tools.javac.Main.compile(
            javacArgs.toArray(new String[javacArgs.size()]));

        if (rc != expected_rc)
            throw new Error("unexpected exit code: " + rc
                        + ", expected: " + expected_rc);
    }

    @org.junit.jupiter.api.DisplayName("main CompileFail SYSERR -processor TestReturnCode -proc:only -AExceptionOnLast -AExceptionOnFirst -AErrorOnLast -AErrorOnFirst Foo.java")
    @org.junit.jupiter.api.Test
    void regression15() throws Throwable {
        String[] args = {"SYSERR", "-processor", "TestReturnCode", "-proc:only", "-AExceptionOnLast", "-AExceptionOnFirst", "-AErrorOnLast", "-AErrorOnFirst", "Foo.java"};
        if (args.length < 2)
            throw new IllegalArgumentException("insufficient args");
        int expected_rc = getReturnCode(args[0]);

        List<String> javacArgs = new ArrayList<>();
        javacArgs.addAll(Arrays.asList(
            "-d", "."
        ));

        File testSrc = new File(System.getProperty("test.src"));
        for (int i = 1; i < args.length; i++) { // skip first arg
            String arg = args[i];
            if (arg.endsWith(".java"))
                javacArgs.add(new File(testSrc, arg).getPath());
            else
                javacArgs.add(arg);
        }

        int rc = com.sun.tools.javac.Main.compile(
            javacArgs.toArray(new String[javacArgs.size()]));

        if (rc != expected_rc)
            throw new Error("unexpected exit code: " + rc
                        + ", expected: " + expected_rc);
    }

    static int getReturnCode(String name) {
        return Main.Result.valueOf(name).exitCode;
    }

}
