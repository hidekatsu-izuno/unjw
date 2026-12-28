// OpenJDK 25 compiler fixture: test/langtools/tools/javac/missingSuperRecovery/MissingInterfaceTest.java
class Compile50f248175bc6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/missingSuperRecovery");
        fixture("MissingInterfaceTest.out",
                "MissingInterfaceTest.java:12:10: compiler.err.cant.access: Closeable, (compiler.misc.class.file.not.found: Closeable)\nMissingInterfaceTest.java:13:10: compiler.err.cant.resolve.location.args: kindname.method, another, , , (compiler.misc.location.1: kindname.variable, s, MissingInterfaceTestDep)\n2 errors\n");
        fixture("MissingInterfaceTest.java",
                "\n\n\n\n\n\n\n\n\npublic class MissingInterfaceTest {\n    void test(MissingInterfaceTestDep s) {\n        s.call();\n        s.another();\n    }\n}\n");
        fixture("MissingInterfaceTestDep.java", "/*\n * Copyright (c) 2014, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\npublic class MissingInterfaceTestDep implements Intermediate {}\ninterface Intermediate extends Closeable { }\ninterface Closeable {}\n");
        checkCompile(false, null, "-proc:none", "MissingInterfaceTestDep.java");
        cleanClass("Closeable");
        checkCompile(true, "MissingInterfaceTest.out", "-XDrawDiagnostics", "MissingInterfaceTest.java");
    }
}
