// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8323502.java
class Compileacf2c2f2f5deTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T8323502.out",
                "T8323502.java:31:16: compiler.err.prob.found.req: (compiler.misc.unexpected.ret.val)\n1 error\n");
        fixture("T8323502.java",
                "/*\n * Copyright (c) 2024, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\npublic class T8323502 {\n    public void m(Object o) {\n        return switch(o) {\n            default -> System.out.println(\"boom\");\n        };\n    }\n}\n");
        checkCompile(true, "T8323502.out", "-XDrawDiagnostics", "--should-stop=at=FLOW", "-XDdev", "T8323502.java");
    }
}
