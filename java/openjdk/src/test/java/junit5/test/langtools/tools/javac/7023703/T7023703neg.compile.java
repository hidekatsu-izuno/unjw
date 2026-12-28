// OpenJDK 25 compiler fixture: test/langtools/tools/javac/7023703/T7023703neg.java
class Compile373110478dfdTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/7023703");
        fixture("T7023703neg.out",
                "T7023703neg.java:14:13: compiler.err.var.might.be.assigned.in.loop: bug2\nT7023703neg.java:24:13: compiler.err.var.might.be.assigned.in.loop: bug2\nT7023703neg.java:34:13: compiler.err.var.might.be.assigned.in.loop: bug2\nT7023703neg.java:44:13: compiler.err.var.might.be.assigned.in.loop: bug2\n4 errors\n");
        fixture("T7023703neg.java",
                "\n\n\n\n\n\nclass T7023703neg {\n\n    void testForLoop(boolean cond) {\n        final int bug;\n        final int bug2;\n        for (;cond;) {\n            final int item = 0;\n            bug2 = 1; //error\n        }\n        bug = 0; //ok\n    }\n\n    void testForEachLoop(java.util.Collection<Integer> c) {\n        final int bug;\n        final int bug2;\n        for (Integer i : c) {\n            final int item = 0;\n            bug2 = 1; //error\n        }\n        bug = 0; //ok\n    }\n\n    void testWhileLoop(boolean cond) {\n        final int bug;\n        final int bug2;\n        while (cond) {\n            final int item = 0;\n            bug2 = 1; //error\n        }\n        bug = 0; //ok\n    }\n\n    void testDoWhileLoop(boolean cond) {\n        final int bug;\n        final int bug2;\n        do {\n            final int item = 0;\n            bug2 = 1; //error\n        } while (cond);\n        bug = 0; //ok\n    }\n}\n");
        checkCompile(true, "T7023703neg.out", "-XDrawDiagnostics", "T7023703neg.java");
    }
}
