// OpenJDK 25 compiler fixture: test/langtools/tools/javac/staticImport/6695838/T6695838.java
class Compilebced958a0588Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/staticImport/6695838");
        fixture("T6695838.out",
                "Foo.java:5:1: compiler.err.cyclic.inheritance: a.Foo\n1 error");
        fixture("a/FooInterface.java",
                "/*\n * Copyright (c) 2008, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\npackage a;\n\nimport a.Foo.InnerInterface;\n\npublic interface FooInterface extends Foo.InnerInterface {}\n\n");
        fixture("a/Foo.java", "/* /nodynamiccopyright/ */\n\npackage a;\n\nclass Foo implements FooInterface {\n    public static interface InnerInterface {}\n}\n\n");
        checkCompile(true, "T6695838.out", "-XDrawDiagnostics", "a/FooInterface.java");
    }
}
