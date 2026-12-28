// OpenJDK 25 compiler fixture: test/langtools/tools/javac/warnings/AuxiliaryClass/ClassUsingAuxiliary.java
class Compilea54201ff961aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/warnings/AuxiliaryClass");
        fixture("ClassUsingAuxiliary.java",
                "\n\n\n\n\n\n\n\n\nclass ClassUsingAuxiliary {\n    AuxiliaryClass ahem;\n}\n");
        fixture("ClassWithAuxiliary.java",
                "/*\n * Copyright (c) 2012, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\npublic class ClassWithAuxiliary {\n    public static class NotAnAuxiliaryClass { }\n    public class NotAnAuxiliaryClassEither { }\n}\n\n// Auxiliary class that cannot be found through implicit compilation.\nclass AuxiliaryClass {\n}\n");
        fixture("ClassUsingAuxiliary1.out",
                "ClassUsingAuxiliary.java:11:5: compiler.warn.auxiliary.class.accessed.from.outside.of.its.source.file: AuxiliaryClass, ClassWithAuxiliary.java\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        fixture("ClassUsingAuxiliary2.out",
                "ClassUsingAuxiliary.java:11:5: compiler.warn.auxiliary.class.accessed.from.outside.of.its.source.file: AuxiliaryClass, ClassWithAuxiliary.java\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        checkCompile(false, null, "ClassUsingAuxiliary.java", "ClassWithAuxiliary.java");
        checkCompile(true, "ClassUsingAuxiliary1.out", "-XDrawDiagnostics", "-Werror", "-Xlint:auxiliaryclass", "ClassUsingAuxiliary.java", "ClassWithAuxiliary.java");
        checkCompile(true, "ClassUsingAuxiliary2.out", "-XDrawDiagnostics", "-Werror", "-Xlint:auxiliaryclass", "ClassUsingAuxiliary.java");
    }
}
