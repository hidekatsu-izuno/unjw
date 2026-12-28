// OpenJDK 25 compiler fixture: test/langtools/tools/javac/cast/6558559/T6558559b.java
class Compiled223bb66891dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/cast/6558559");
        fixture("T6558559b.java",
                "/*\n * Copyright (c) 2008, 2010, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\n\n\nimport java.util.*;\n\nclass T6558559b {\n    void test(List rawList, List<?> unboundList) {\n        Throwable t0 = (Throwable) Collections.emptyList();\n        Throwable t1 = (Throwable) rawList;\n        Throwable t2 = (Throwable) unboundList;\n        Object o = unboundList;\n        Throwable t3 = (Throwable) o;\n    }\n}\n");
        checkCompile(false, null, "T6558559b.java", "-Xlint:unchecked", "-Werror");
    }
}
