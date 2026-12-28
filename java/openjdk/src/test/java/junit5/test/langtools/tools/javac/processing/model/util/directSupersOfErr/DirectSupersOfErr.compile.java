// OpenJDK 25 compiler fixture: test/langtools/tools/javac/processing/model/util/directSupersOfErr/DirectSupersOfErr.java
class Compilec5fccf2d391aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/processing/model/util/directSupersOfErr");
        fixture("DirectSupersOfErr.ref",
                "C1.java:3:18: compiler.err.cant.resolve: kindname.class, Bogus, , \n1 error\n");
        fixture("C1.java",
                "/* /nodynamiccopyright/ */\n\nclass C1 extends Bogus {\n}\n");
        helper("JavacTestingAbstractProcessor.java");
        fixture("DirectSupersOfErr.java", "/*\n * Copyright (c) 2006, 2015, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\n\n\n\n\n\nimport java.util.Set;\nimport javax.annotation.processing.*;\nimport javax.lang.model.element.*;\nimport javax.lang.model.type.*;\nimport javax.lang.model.util.*;\nimport static javax.lang.model.util.ElementFilter.*;\n\npublic class DirectSupersOfErr extends JavacTestingAbstractProcessor {\n    public boolean process(Set<? extends TypeElement> tes,\n                           RoundEnvironment round) {\n        if (round.processingOver()) return true;\n\n        for (TypeElement te : typesIn(round.getRootElements())) {\n            TypeMirror sup = te.getSuperclass();\n            for (TypeMirror supOfSup : types.directSupertypes(sup)) {\n                if (sup == supOfSup)\n                    throw new AssertionError(\"I'm my own supertype.\");\n            }\n        }\n        return true;\n    }\n}\n");
        checkCompile(false, null, "-proc:none", "JavacTestingAbstractProcessor.java", "DirectSupersOfErr.java");
        checkCompile(true, "DirectSupersOfErr.ref", "-processor", "DirectSupersOfErr", "-proc:only", "-XDrawDiagnostics", "C1.java");
    }
}
