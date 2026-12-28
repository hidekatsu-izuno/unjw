// OpenJDK 25 compiler fixture: test/langtools/tools/javac/flow/T8042741/LambdaArgumentsTest.java
class Compilebd0d1492470eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/flow/T8042741");
        fixture("LambdaArgumentsTest.java",
                "/*\n * Copyright (c) 2014, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\npublic class LambdaArgumentsTest  {\n    interface Thrower<E extends Exception> { void apply() throws E; }\n    interface Consumer<E> { void take(E arg); }\n\n    <E extends Exception>\n    void m1(Thrower<E> a1, Consumer<E> a2) {}\n\n    <E extends Exception>\n    void m2(Thrower<E> a1, Consumer<RuntimeException> a2) {}\n\n    void test() {\n        m1(() -> {}, e -> {});\n        m2(() -> {}, (RuntimeException e) -> {});\n    }\n}\n");
        checkCompile(false, null, "LambdaArgumentsTest.java");
    }
}
