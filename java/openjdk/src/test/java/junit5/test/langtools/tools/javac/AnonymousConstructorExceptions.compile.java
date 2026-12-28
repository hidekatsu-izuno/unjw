// OpenJDK 25 compiler fixture: test/langtools/tools/javac/AnonymousConstructorExceptions.java
class Compilef1d5b1b4352cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("AnonymousConstructorExceptions.java",
                "/*\n * Copyright (c) 2000, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\n\n\n\nclass AnonymousConstructorExceptions {\n\n    static class A1 {\n        A1() throws RuntimeException {}\n    }\n\n    static class A2 {\n        A2() throws Error {}\n    }\n\n    static class A3 {\n        A3() throws Exception {}\n    }\n\n    void test1() {\n        A1 bar = new A1() { };\n    }\n\n    void test2() {\n        A2 bar = new A2() { };\n    }\n\n    void test3() throws Exception {\n        A3 bar = new A3() { };\n    }\n\n}\n");
        checkCompile(false, null, "AnonymousConstructorExceptions.java");
    }
}
