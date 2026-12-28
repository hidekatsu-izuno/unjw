// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/TypeVariableMissingTA.java
class Compile97653f2faf09Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures");
        fixture("DummyProcessor.java",
                "/*\n * Copyright (c) 2013, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\nimport javax.annotation.processing.*;\nimport javax.lang.model.SourceVersion;\nimport javax.lang.model.element.TypeElement;\n\nimport java.util.Set;\n\n/* A simple annotation processor. */\n@SupportedAnnotationTypes(\"*\")\npublic class DummyProcessor extends AbstractProcessor {\n    @Override\n    public SourceVersion getSupportedSourceVersion() {\n        return SourceVersion.latest();\n    }\n\n    @Override\n    public final boolean process(Set<? extends TypeElement> annotations,\n            RoundEnvironment roundEnv) {\n        return false;\n    }\n}\n");
        fixture("TypeVariableMissingTA.out",
                "TypeVariableMissingTA.java:18:40: compiler.err.cant.resolve: kindname.class, MISSING, , \n1 error\n");
        fixture("TypeVariableMissingTA.java",
                "\n\n\n\n\n\n\n\n\n\n\n\n\n\n\nimport java.lang.annotation.*;\n\nclass TypeVariableMissingTA<T extends @MISSING Object> {}\n");
        useJavacProcess();
        checkCompile(false, null, "DummyProcessor.java");
        checkCompile(true, "TypeVariableMissingTA.out", "-XDrawDiagnostics", "TypeVariableMissingTA.java");
        checkCompile(true, "TypeVariableMissingTA.out", "-XDrawDiagnostics", "-cp", "${test.classes}", "-processor", "DummyProcessor", "TypeVariableMissingTA.java");
    }
}
