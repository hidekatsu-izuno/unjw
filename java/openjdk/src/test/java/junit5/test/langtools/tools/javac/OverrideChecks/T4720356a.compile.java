// OpenJDK 25 compiler fixture: test/langtools/tools/javac/OverrideChecks/T4720356a.java
class Compileb53a36b55694Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/OverrideChecks");
        fixture("T4720356a.out",
                "T4720356a.java:16:16: compiler.err.override.incompatible.ret: (compiler.misc.cant.override: m(), p1.T4720356c, m(), p1.T4720356a), int, void\n1 error\n");
        fixture("T4720356a.java",
                "\n\n\n\n\n\n\n\n\npackage p1;\npublic class T4720356a {\n    void m() {}\n}\nclass T4720356c extends p2.T4720356b {\n    // conflicting return type, even though a.m() not inherited\n    public int m() { return 1; }\n}\n");
        fixture("T4720356b.java",
                "/*\n * Copyright (c) 2002, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\npackage p2;\npublic class T4720356b extends p1.T4720356a {\n    public int m() { return 1; }\n}\n");
        checkCompile(true, "T4720356a.out", "-XDrawDiagnostics", "T4720356a.java", "T4720356b.java");
    }
}
