// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/typevars/5061359/T5061359a.java
class Compile4e9eabd032ceTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/typevars/5061359");
        fixture("T5061359a.out",
                "T5061359a.java:16:30: compiler.err.override.incompatible.ret: (compiler.misc.cant.implement: m1(), Base, m1(), Intf), int, void\n1 error\n");
        fixture("T5061359a.java",
                "\n\n\n\n\n\n\n\n\n\n\n\nimport java.util.*;\n\npublic class T5061359a {\n    public static class Test<T extends Base & Intf> {}\n}\n");
        fixture("Base.java",
                "/*\n * Copyright (c) 2006, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\nclass Base {\n    static class Inner {}\n    int _field;\n    public int m1(){ return 0;}\n}\n");
        fixture("Intf.java",
                "/*\n * Copyright (c) 2006, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\ninterface Intf {\n    static final String C1 = \"BLAH\";\n    static class Inner{}\n    void m1();\n}\n");
        checkCompile(true, "T5061359a.out", "-XDrawDiagnostics", "T5061359a.java");
        checkCompile(true, "T5061359a.out", "-XDrawDiagnostics", "Base.java", "Intf.java", "T5061359a.java");
        checkCompile(true, "T5061359a.out", "-XDrawDiagnostics", "T5061359a.java", "Base.java", "Intf.java");
    }
}
