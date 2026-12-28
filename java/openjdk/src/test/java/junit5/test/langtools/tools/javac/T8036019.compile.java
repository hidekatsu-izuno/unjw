// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8036019.java
class Compilebf8ccc1747a3Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T8036019.out",
                "T8036019.java:34:17: compiler.err.expected2: ')', ','\nT8036019.java:34:23: compiler.err.expected3: ',', '}', ';'\nT8036019.java:34:25: compiler.err.enum.constant.expected\nT8036019.java:40:24: compiler.err.expected2: >, ','\nT8036019.java:40:26: compiler.err.expected: token.identifier\nT8036019.java:40:32: compiler.err.expected: token.identifier\nT8036019.java:43:25: compiler.err.annotation.missing.element.value\nT8036019.java:43:27: compiler.err.class.method.or.field.expected\nT8036019.java:46:1: compiler.err.class.method.or.field.expected\n9 errors");
        fixture("T8036019.java",
                "/*\n * Copyright (c) 2021, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\n\npublic class T8036019 {\n    enum E {\n        E(String value) {  }\n    }\n\n    interface A {}\n    interface B {}\n    public class Foo<T> {\n        Foo<? extends A|B> foo1 = null;\n    }\n\n    @SuppressWarnings({,0})\n    public class AV {\n    }\n}\n");
        checkCompile(true, "T8036019.out", "-XDrawDiagnostics", "T8036019.java");
    }
}
