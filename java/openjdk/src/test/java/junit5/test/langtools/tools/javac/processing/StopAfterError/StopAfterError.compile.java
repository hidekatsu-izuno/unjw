// OpenJDK 25 compiler fixture: test/langtools/tools/javac/processing/StopAfterError/StopAfterError.java
class Compile3b13aca4e925Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/processing/StopAfterError");
        fixture("StopAfterError.out",
                "- compiler.err.proc.messager: Stop!\n1 error\n");
        fixture("StopAfterErrorAux.java",
                "/* /nodynamiccopyright/ */\nclass StopAfterErrorAux {\n    public void test() {\n        should not; get here;\n    }\n}\n");
        fixture("StopAfterErrorContinue.out",
                "- compiler.err.proc.messager: Stop!\nStopAfterErrorAux.java:4:9: compiler.err.cant.resolve.location: kindname.class, should, , , (compiler.misc.location: kindname.class, StopAfterErrorAux, null)\nStopAfterErrorAux.java:4:21: compiler.err.cant.resolve.location: kindname.class, get, , , (compiler.misc.location: kindname.class, StopAfterErrorAux, null)\n3 errors\n");
        fixture("StopAfterError.java", "/*\n * Copyright (c) 2016, 2021, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\n\n\n\n\n\n\nimport java.util.Set;\n\nimport javax.annotation.processing.AbstractProcessor;\nimport javax.annotation.processing.RoundEnvironment;\nimport javax.annotation.processing.SupportedAnnotationTypes;\nimport javax.lang.model.SourceVersion;\nimport javax.lang.model.element.TypeElement;\n\n\npublic class StopAfterError extends JavacTestingAbstractProcessor {\n\n    @Override\n    public boolean process(Set<? extends TypeElement> annotations, RoundEnvironment roundEnv) {\n        if (roundEnv.processingOver()) {\n            processingEnv.getMessager().printError(\"Stop!\");\n        }\n        return false;\n    }\n}\n");
        helper("JavacTestingAbstractProcessor.java");
        checkCompile(false, null, "-proc:none", "StopAfterError.java", "JavacTestingAbstractProcessor.java");
        checkCompile(true, "StopAfterError.out", "-XDrawDiagnostics", "-processor", "StopAfterError", "StopAfterErrorAux.java");
        checkCompile(true, "StopAfterError.out", "-XDshould-stop.ifError=PROCESS", "-XDrawDiagnostics", "-processor", "StopAfterError", "StopAfterErrorAux.java");
        checkCompile(true, "StopAfterErrorContinue.out", "-XDshould-stop.ifError=ATTR", "-XDrawDiagnostics", "-processor", "StopAfterError", "StopAfterErrorAux.java");
    }
}
