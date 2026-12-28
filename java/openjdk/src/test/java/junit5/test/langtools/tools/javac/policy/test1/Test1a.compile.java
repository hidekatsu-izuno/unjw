// OpenJDK 25 compiler fixture: test/langtools/tools/javac/policy/test1/Test1a.java
class Compile4a48d7ed412dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/policy/test1");
        fixture("bytodo.ABD.out",
                "[attribute A]\n[flow A]\n[warn A]\n[desugar A]\n[generate code A]\n[attribute A1]\n[flow A1]\n[warn A1]\n[desugar A1]\n[generate code A1]\n[attribute A2]\n[flow A2]\n[warn A2]\n[desugar A2]\n[generate code A2]\n[attribute B]\n[flow B]\n[warn B]\n[desugar B]\n[generate code B]\n[attribute B1]\nB.java:12:9: compiler.err.cant.resolve.location: kindname.variable, x, , , (compiler.misc.location: kindname.class, B1, null)\n[attribute B2]\n[attribute D]\n[attribute D1]\n[attribute D2]\n1 error\n");
        fixture("A.java",
                "/*\n * Copyright (c) 2005, 2008, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\nclass A\n{\n    A() {\n        D d = new D();\n    }\n}\n\nclass A1\n{\n    A1() {\n    }\n}\n\nclass A2\n{\n    A2() {\n    }\n}\n");
        fixture("B.java",
                "/* /nodynamiccopyright/ */\nclass B\n{\n    B() {\n    }\n}\n\n\nclass B1\n{\n    B1() {\n        x = 1;\n    }\n}\n\nclass B2\n{\n    B2() {\n    }\n}\n");
        fixture("D.java",
                "/*\n * Copyright (c) 2005, 2008, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\nclass D\n{\n    D() {\n    }\n}\n\nclass D1\n{\n    D1() {\n    }\n}\n\nclass D2\n{\n    D2() {\n    }\n}\n");
        fixture("simple.ABD.out",
                "[attribute A]\n[attribute A1]\n[attribute A2]\n[attribute B]\n[attribute B1]\nB.java:12:9: compiler.err.cant.resolve.location: kindname.variable, x, , , (compiler.misc.location: kindname.class, B1, null)\n[attribute B2]\n[attribute D]\n[attribute D1]\n[attribute D2]\n1 error\n");
        fixture("byfile.ABD.out",
                "[attribute A]\n[attribute A1]\n[attribute A2]\n[flow A]\n[flow A1]\n[flow A2]\n[warn A]\n[warn A1]\n[warn A2]\n[desugar A]\n[desugar A1]\n[desugar A2]\n[generate code A]\n[generate code A1]\n[generate code A2]\n[attribute B]\n[attribute B1]\nB.java:12:9: compiler.err.cant.resolve.location: kindname.variable, x, , , (compiler.misc.location: kindname.class, B1, null)\n[attribute B2]\n1 error\n");
        fixture("bytodo.ACD.out",
                "[attribute A]\n[flow A]\n[warn A]\n[desugar A]\n[generate code A]\n[attribute A1]\n[flow A1]\n[warn A1]\n[desugar A1]\n[generate code A1]\n[attribute A2]\n[flow A2]\n[warn A2]\n[desugar A2]\n[generate code A2]\n[attribute C]\n[flow C]\n[warn C]\n[desugar C]\n[generate code C]\n[attribute C1]\n[flow C1]\nC.java:12:17: compiler.err.unreachable.stmt\n[attribute C2]\n[attribute D]\n[attribute D1]\n[attribute D2]\n1 error\n");
        fixture("C.java",
                "/* /nodynamiccopyright/ */\nclass C\n{\n    C() {\n    }\n}\n\n\nclass C1\n{\n    C1() {\n        return; return;\n    }\n}\n\nclass C2\n{\n    C2() {\n    }\n}\n");
        fixture("simple.ACD.out",
                "[attribute A]\n[attribute A1]\n[attribute A2]\n[attribute C]\n[attribute C1]\n[attribute C2]\n[attribute D]\n[attribute D1]\n[attribute D2]\n[flow A]\n[flow A1]\n[flow A2]\n[flow C]\n[flow C1]\nC.java:12:17: compiler.err.unreachable.stmt\n1 error\n");
        fixture("byfile.ACD.out",
                "[attribute A]\n[attribute A1]\n[attribute A2]\n[flow A]\n[flow A1]\n[flow A2]\n[warn A]\n[warn A1]\n[warn A2]\n[desugar A]\n[desugar A1]\n[desugar A2]\n[generate code A]\n[generate code A1]\n[generate code A2]\n[attribute C]\n[attribute C1]\n[attribute C2]\n[flow C]\n[flow C1]\nC.java:12:17: compiler.err.unreachable.stmt\n1 error\n");
        checkCompile(true, "bytodo.ABD.out", "-XDrawDiagnostics", "-XDverboseCompilePolicy", "A.java", "B.java", "D.java");
        checkCompile(true, "bytodo.ABD.out", "-XDrawDiagnostics", "-XDverboseCompilePolicy", "-XDcompilePolicy=bytodo", "A.java", "B.java", "D.java");
        checkCompile(true, "simple.ABD.out", "-XDrawDiagnostics", "-XDverboseCompilePolicy", "-XDcompilePolicy=simple", "A.java", "B.java", "D.java");
        checkCompile(true, "byfile.ABD.out", "-XDrawDiagnostics", "-XDverboseCompilePolicy", "-XDcompilePolicy=byfile", "A.java", "B.java", "D.java");
        checkCompile(true, "bytodo.ACD.out", "-XDrawDiagnostics", "-XDverboseCompilePolicy", "A.java", "C.java", "D.java");
        checkCompile(true, "bytodo.ACD.out", "-XDrawDiagnostics", "-XDverboseCompilePolicy", "-XDcompilePolicy=bytodo", "A.java", "C.java", "D.java");
        checkCompile(true, "simple.ACD.out", "-XDrawDiagnostics", "-XDverboseCompilePolicy", "-XDcompilePolicy=simple", "A.java", "C.java", "D.java");
        checkCompile(true, "byfile.ACD.out", "-XDrawDiagnostics", "-XDverboseCompilePolicy", "-XDcompilePolicy=byfile", "A.java", "C.java", "D.java");
    }
}
