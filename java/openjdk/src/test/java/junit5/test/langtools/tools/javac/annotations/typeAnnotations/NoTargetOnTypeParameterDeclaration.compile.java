// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/NoTargetOnTypeParameterDeclaration.java
class Compilefb6deb109d97Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations");
        fixture("NoTargetOnTypeParameterDeclaration.out",
                "NoTargetOnTypeParameterDeclaration.java:41:11: compiler.err.annotation.type.not.applicable.to.type: NoTargetOnTypeParameterDeclaration.A\nNoTargetOnTypeParameterDeclaration.java:42:6: compiler.err.annotation.type.not.applicable.to.type: NoTargetOnTypeParameterDeclaration.A\n2 errors\n");
        fixture("NoTargetOnTypeParameterDeclaration.java",
                "/*\n * Copyright (c) 2023, Alphabet LLC. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\n\n\nimport java.lang.annotation.RetentionPolicy;\nimport java.lang.annotation.Retention;\n\nclass NoTargetOnTypeParameterDeclaration {\n\n  @Retention(RetentionPolicy.RUNTIME)\n  @interface A {}\n\n  class B<@A X> {\n    <@A Y> void f() {}\n  }\n}\n");
        checkCompile(true, "NoTargetOnTypeParameterDeclaration.out", "--release", "13", "-XDrawDiagnostics", "NoTargetOnTypeParameterDeclaration.java");
        checkCompile(false, null, "--release", "14", "NoTargetOnTypeParameterDeclaration.java");
        checkCompile(false, null, "NoTargetOnTypeParameterDeclaration.java");
    }
}
