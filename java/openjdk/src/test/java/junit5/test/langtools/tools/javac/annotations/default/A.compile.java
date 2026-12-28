// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/default/A.java
class Compile60c17d338b91Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/default");
        fixture("A.java",
                "\n\n\n\n\n\n\n\n\n\n\npublic @interface A {\n    int x();\n    int y() default 3;\n}\n");
        fixture("B.java",
                "/*\n * Copyright (c) 2003, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n@A(x=1, y=2)\nclass B {\n}\n");
        fixture("C.java",
                "/*\n * Copyright (c) 2003, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n@A(x=1)\nclass C {\n}\n");
        fixture("Derr.out",
                "Derr.java:3:1: compiler.err.annotation.missing.default.value: A, x\n1 error\n");
        fixture("Derr.java",
                "/* /nodynamiccopyright/ */\n\n@A(y=1) // error: x missing\nclass D {\n}\n");
        fixture("Eerr.out",
                "Eerr.java:3:9: compiler.err.duplicate.annotation.member.value: x, A\n1 error\n");
        fixture("Eerr.java",
                "/* /nodynamiccopyright/ */\n\n@A(x=1, x=2) // error: duplicate x\nclass E {\n}\n");
        checkCompile(false, null, "A.java", "B.java", "C.java");
        checkCompile(true, "Derr.out", "-XDrawDiagnostics", "Derr.java");
        checkCompile(true, "Eerr.out", "-XDrawDiagnostics", "Eerr.java");
    }
}
