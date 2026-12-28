// OpenJDK 25 compiler fixture: test/langtools/tools/javac/varargs/access/VarargsInferredPrivateType.java
class Compilef4dd8c906939Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/varargs/access");
        fixture("VarargsInferredPrivateType.out",
                "VarargsInferredPrivateType.java:16:12: compiler.err.prob.found.req: (compiler.misc.inaccessible.varargs.type: otherpackage.OtherPackage.Private, kindname.class, VarargsInferredPrivateType)\n- compiler.note.unchecked.filename: VarargsInferredPrivateType.java\n- compiler.note.unchecked.recompile\n1 error\n");
        fixture("VarargsInferredPrivateType.java",
                "\n\n\n\n\n\n\n\n\nclass VarargsInferredPrivateType {\n    interface I {\n        <T> void m(T... t);\n    }\n\n    void m(I i) {\n        i.m(otherpackage.OtherPackage.getPrivate());\n    }\n}\n");
        fixture("OtherPackage.java",
                "/*\n * Copyright (c) 2015, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n/*\n * Auxiliary file for VarargsInferredPrivateType\n */\n\npackage otherpackage;\n\npublic class OtherPackage {\n    public static Private getPrivate() {\n        return new Private();\n    }\n\n    private static class Private {}\n}");
        checkCompile(true, "VarargsInferredPrivateType.out", "-nowarn", "-XDrawDiagnostics", "VarargsInferredPrivateType.java", "OtherPackage.java");
        checkCompile(true, "VarargsInferredPrivateType.out", "--release", "8", "-nowarn", "-XDrawDiagnostics", "VarargsInferredPrivateType.java", "OtherPackage.java");
    }
}
