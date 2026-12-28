// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6495506/T6495506.java
class Compilec3f241650203Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6495506");
        fixture("A.java",
                "/*\n * Copyright (c) 2006, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\npackage a;\n\nimport java.util.Vector;\n\npublic class A {\n    private class P {}\n    public P p;\n    public Vector<P> vec;\n    public A() {\n        vec = new Vector<P>();\n        vec.add(new P());\n    }\n}\n");
        fixture("T6495506.out",
                "T6495506.java:12:28: compiler.err.report.access: a.A.P, private, a.A\n1 error\n");
        fixture("T6495506.java",
                "\n\n\n\n\n\n\n\npublic class T6495506 {\n    public static void meth() {\n        a.A myA = new a.A();\n        myA.p = myA.vec.get(0);\n    }\n}\n");
        checkCompile(false, null, "A.java");
        checkCompile(true, "T6495506.out", "-XDrawDiagnostics", "T6495506.java");
    }
}
