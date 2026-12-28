// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/8171322/TypeVariableAsAnnotationTest.java
class Compile370fd2366202Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg/8171322");
        fixture("SimpleProcessor.java",
                "/*\n * Copyright (c) 2017, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\nimport java.util.Set;\nimport javax.annotation.processing.AbstractProcessor;\nimport javax.annotation.processing.RoundEnvironment;\nimport javax.annotation.processing.SupportedAnnotationTypes;\nimport javax.lang.model.SourceVersion;\nimport javax.lang.model.element.TypeElement;\n\n@SupportedAnnotationTypes(\"*\")\npublic class SimpleProcessor extends AbstractProcessor {\n\n  @Override\n  public SourceVersion getSupportedSourceVersion() {\n    return SourceVersion.latestSupported();\n  }\n\n  @Override\n  public boolean process(Set<? extends TypeElement> annotations, RoundEnvironment roundEnv) {\n    return false;\n  }\n}");
        fixture("TypeVariableAsAnnotationTest.out",
                "TypeVariableAsAnnotationTest.java:10:33: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: Override, java.lang.annotation.Annotation)\nTypeVariableAsAnnotationTest.java:10:55: compiler.err.cant.resolve.location: kindname.class, XXX, , , (compiler.misc.location: kindname.class, TypeVariableAsAnnotationTest<Override>, null)\n2 errors");
        fixture("TypeVariableAsAnnotationTest.java",
                "\n\n\n\n\n\n\n\nclass TypeVariableAsAnnotationTest<Override> {\n  TypeVariableAsAnnotationTest(@Override String foo, @XXX String goo) {}\n}");
        useJavacProcess();
        checkCompile(false, null, "SimpleProcessor.java");
        checkCompile(true, "TypeVariableAsAnnotationTest.out", "-processor", "SimpleProcessor", "-XDrawDiagnostics", "TypeVariableAsAnnotationTest.java");
    }
}
