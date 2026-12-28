// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/8043926/T8043926.java
class Compilee2fba2225dbbTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/8043926");
        fixture("T8043926.java",
                "/*\n * Copyright (c) 2014, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\nclass T8043926 {\n    interface Iface<T1> {}\n\n    static class Impl implements Iface<Impl> {}\n\n    static class Acceptor<T2 extends Iface<T2>> {\n        public Acceptor(T2 obj) {}\n    }\n\n    void test(Impl impl) {\n        Acceptor<?> acceptor1 = new Acceptor<>(impl);\n        Acceptor<? extends Object> acceptor2 = new Acceptor<>(impl);\n    }\n}\n");
        checkCompile(false, null, "T8043926.java");
    }
}
