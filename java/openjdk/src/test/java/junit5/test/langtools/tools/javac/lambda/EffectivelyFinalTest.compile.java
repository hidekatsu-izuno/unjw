// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/EffectivelyFinalTest.java
class Compile32c8dd9682ecTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("EffectivelyFinalTest01.out",
                "EffectivelyFinalTest.java:25:47: compiler.err.var.might.not.have.been.initialized: y\nEffectivelyFinalTest.java:39:47: compiler.err.cant.ref.non.effectively.final.var: y, (compiler.misc.inner.cls)\nEffectivelyFinalTest.java:43:45: compiler.err.cant.ref.non.effectively.final.var: x, (compiler.misc.inner.cls)\nEffectivelyFinalTest.java:48:45: compiler.err.cant.ref.non.effectively.final.var: x, (compiler.misc.inner.cls)\nEffectivelyFinalTest.java:53:45: compiler.err.cant.ref.non.effectively.final.var: y, (compiler.misc.inner.cls)\n5 errors\n");
        fixture("EffectivelyFinalTest.java",
                "\n\n\n\n\n\n\n\nclass EffectivelyFinalTest {\n\n    void m1(int x) {\n        int y = 1;\n        new Object() { { System.out.println(x+y); } }; //ok - both x and y are EF\n    }\n\n    void m2(int x) {\n        int y;\n        y = 1;\n        new Object() { { System.out.println(x+y); } }; //ok - both x and y are EF\n    }\n\n    void m3(int x, boolean cond) {\n        int y;\n        if (cond) y = 1;\n        new Object() { { System.out.println(x+y); } }; //error - y not DA\n    }\n\n    void m4(int x, boolean cond) {\n        int y;\n        if (cond) y = 1;\n        else y = 2;\n        new Object() { { System.out.println(x+y); } }; //ok - both x and y are EF\n    }\n\n    void m5(int x, boolean cond) {\n        int y;\n        if (cond) y = 1;\n        y = 2;\n        new Object() { { System.out.println(x+y); } }; //error - y not EF\n    }\n\n    void m6(int x) {\n        new Object() { { System.out.println(x+1); } }; //error - x not EF\n        x++; // Illegal: x is not effectively final.\n    }\n\n    void m7(int x) {\n        new Object() { { System.out.println(x=1); } }; //error - x not EF\n    }\n\n    void m8() {\n        int y;\n        new Object() { { System.out.println(y=1); } }; //error - y not EF\n    }\n}\n");
        checkCompile(true, "EffectivelyFinalTest01.out", "-XDrawDiagnostics", "EffectivelyFinalTest.java");
    }
}
