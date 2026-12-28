// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lint/LintOptions.java
class Compile38dab67a7728Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lint");
        fixture("LintOptions.out",
                "- compiler.warn.source.no.system.modules.path: 21, (compiler.misc.source.no.system.modules.path.with.target: 21, 21)\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        fixture("LintOptions.java",
                "/*\n * Copyright (c) 2025, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.  Oracle designates this\n * particular file as subject to the \"Classpath\" exception as provided\n * by Oracle in the LICENSE file that accompanied this code.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\n\n\n\n\nclass LintOptions {\n}\n");
        checkCompile(true, "LintOptions.out", "-Werror", "-XDrawDiagnostics", "-source", "21", "-target", "21", "LintOptions.java");
        checkCompile(true, "LintOptions.out", "-Werror", "-XDrawDiagnostics", "-source", "21", "-target", "21", "-Xlint:options", "LintOptions.java");
        checkCompile(false, null, "-Werror", "-XDrawDiagnostics", "-source", "21", "-target", "21", "-Xlint:-options", "LintOptions.java");
        checkCompile(false, null, "-Werror", "-XDrawDiagnostics", "-source", "21", "-target", "21", "-Xlint:options", "-Xlint:-options", "LintOptions.java");
        checkCompile(false, null, "-Werror", "-XDrawDiagnostics", "-source", "21", "-target", "21", "-Xlint:none", "LintOptions.java");
        checkCompile(false, null, "-Werror", "-XDrawDiagnostics", "-source", "21", "-target", "21", "-Xlint:options", "-Xlint:none", "LintOptions.java");
    }
}
