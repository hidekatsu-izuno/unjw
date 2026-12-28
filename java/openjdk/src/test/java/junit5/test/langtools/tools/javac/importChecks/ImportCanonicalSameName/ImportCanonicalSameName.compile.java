// OpenJDK 25 compiler fixture: test/langtools/tools/javac/importChecks/ImportCanonicalSameName/ImportCanonicalSameName.java
class Compilec83dfd891642Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/importChecks/ImportCanonicalSameName");
        fixture("p1/A.java",
                "/*\n * Copyright (c) 2017, Google Inc. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\npackage p1;\npublic class A extends p2.A {}\n");
        fixture("p2/A.java",
                "/*\n * Copyright (c) 2017, Google Inc. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\npackage p2;\npublic class A {\n    public static class I {}\n}\n");
        fixture("ImportCanonicalSameName.out",
                "ImportCanonicalSameName.java:13:12: compiler.err.import.requires.canonical: p2.A.I\n1 error\n");
        fixture("ImportCanonicalSameName.java",
                "\n\n\n\n\n\n\n\n\n\npackage p1;\n\nimport p1.A.I;\n\nclass T {\n    I i;\n}\n");
        checkCompile(false, null, "p1/A.java", "p2/A.java");
        checkCompile(true, "ImportCanonicalSameName.out", "-XDrawDiagnostics", "ImportCanonicalSameName.java");
    }
}
