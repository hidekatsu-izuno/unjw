// OpenJDK 25 compiler fixture: test/langtools/tools/javac/preview/classReaderTest/Client.java
class Compile2a7a74f7cd8bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/preview/classReaderTest");
        fixture("Bar.java",
                "/*\n * Copyright (c) 2018, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\npublic class Bar {\n    record R() {}\n}\n");
        fixture("Client.nopreview.out",
                "- compiler.err.preview.feature.disabled.classfile: Bar.class, 25\n1 error\n");
        fixture("Client.java",
                "\n\n\n\n\n\n\n\n\npublic class Client {\n    void test() {\n        new Bar();\n    }\n}\n");
        fixture("Client.preview.out",
                "- compiler.warn.preview.feature.use.classfile: Bar.class, 25\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        checkCompile(false, null, "-XDforcePreview", "--enable-preview", "-source", "${jdk.version}", "Bar.java");
        checkCompile(true, "Client.nopreview.out", "-Xlint:preview", "-XDrawDiagnostics", "Client.java");
        checkCompile(true, "Client.preview.out", "-Werror", "-Xlint:preview", "-XDrawDiagnostics", "--enable-preview", "-source", "${jdk.version}", "Client.java");
    }
}
