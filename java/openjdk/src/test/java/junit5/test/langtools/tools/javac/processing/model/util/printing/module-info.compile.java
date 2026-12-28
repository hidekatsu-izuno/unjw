// OpenJDK 25 compiler fixture: test/langtools/tools/javac/processing/model/util/printing/module-info.java
class Compile63a480a91915Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/processing/model/util/printing");
        fixture("module-info.out",
                "package p;\n\npublic class P {\n\n  public static class P1 extends p.P {\n\n    public P1();\n  }\n\n  public static class P2 extends p.P {\n\n    public P2();\n  }\n\n  public P();\n}\n/**\n * Printing of modules\n */\n@java.lang.Deprecated\nmodule printing {\n  requires java.base;\n  requires static transitive java.compiler;\n  exports p to m.m1, m.m2;\n  opens p to m.m1, m.m2;\n  uses p.P;\n  provides p.P with p.P.P1, p.P.P2;\n}\n");
        fixture("p/P.java",
                "package p;\n\npublic class P {\n    public static class P1 extends P {}\n    public static class P2 extends P {}\n}\n");
        fixture("module-info.java",
                "/*\n * Copyright (c) 2017, 2018, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\n/**\n * Printing of modules\n */\n@Deprecated\nmodule printing {\n    requires static transitive java.compiler;\n    exports p to m.m1, m.m2;\n    opens p to m.m1, m.m2;\n    uses p.P;\n    provides p.P with p.P.P1, p.P.P2;\n}\n");
        useJavacProcess();
        checkCompile(false, "module-info.out", "-Xprint", "p/P.java", "module-info.java");
    }
}
