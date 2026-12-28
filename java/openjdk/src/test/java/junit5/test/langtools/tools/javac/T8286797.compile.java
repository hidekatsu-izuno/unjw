// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8286797.java
class Compile5389ecd14d76Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T8286797.out",
                "T8286797.java:35:32: compiler.err.guard.has.constant.expression.false\nT8286797.java:43:34: compiler.err.guard.has.constant.expression.false\n2 errors");
        fixture("T8286797.java",
                "/*\n * Copyright (c) 2022, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\npublic class T8286797 {\n\n    public void testWithConstant(Object o) {\n        switch (o) {\n            case String s when false -> {}\n            default -> {}\n        }\n    }\n\n    public void testWithSimpleName(Object o) {\n        final int x = 0;\n        switch (o) {\n            case String s when x == 42 -> {}\n            default -> {}\n        }\n    }\n}\n");
        checkCompile(true, "T8286797.out", "-XDrawDiagnostics", "-XDshould-stop.at=FLOW", "T8286797.java");
    }
}
