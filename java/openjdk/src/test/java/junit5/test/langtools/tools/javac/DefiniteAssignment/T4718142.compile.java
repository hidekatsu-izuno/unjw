// OpenJDK 25 compiler fixture: test/langtools/tools/javac/DefiniteAssignment/T4718142.java
class Compilea94672ee1760Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/DefiniteAssignment");
        fixture("T4718142.out",
                "T4718142.java:20:17: compiler.err.var.might.be.assigned.in.loop: i\n1 error\n");
        fixture("T4718142.java",
                "\n\n\n\n\n\n\n\n\nclass T4718142 {\n    static class E extends Exception {}\n    static void thr() throws E {\n        throw new E();\n    }\n    public static void meth() {\n        int count = 0;\n        final int i;\n        while (true) {\n            try {\n                i = count++;\n                System.out.println(\"assigned \" + i);\n                thr();\n                while (true) {}\n            } catch (E e) {}\n        }\n    }\n}\n");
        checkCompile(true, "T4718142.out", "-XDrawDiagnostics", "T4718142.java");
    }
}
