// OpenJDK 25 compiler fixture: test/langtools/tools/javac/diags/DiagnosticRewriterTest3.java
class Compile2fc844cc0203Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/diags");
        fixture("DiagnosticRewriterTest3.java",
                "/*\n * Copyright (c) 2022, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\nimport java.util.Optional;\n\nclass DiagnosticRewriterTest3 {\n    void m() {\n        Optional.of(\"\").map(outer -> {\n            Optional.of(\"\")\n                    .map(inner -> returnGeneric(outer))\n                    .ifPresent(String::toString);\n            return \"\";\n        });\n    }\n\n    <T> T returnGeneric(T generic) {\n        return generic;\n    }\n}\n");
        checkCompile(false, null, "DiagnosticRewriterTest3.java");
    }
}
