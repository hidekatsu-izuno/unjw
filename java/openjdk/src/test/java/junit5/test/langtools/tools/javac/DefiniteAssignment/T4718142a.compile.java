// OpenJDK 25 compiler fixture: test/langtools/tools/javac/DefiniteAssignment/T4718142a.java
class Compilefa2d894c58b0Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/DefiniteAssignment");
        fixture("T4718142a.out",
                "T4718142a.java:18:21: compiler.err.var.might.be.assigned.in.loop: i\n1 error\n");
        fixture("T4718142a.java",
                "\n\n\n\n\n\n\n\n\nclass T4718142a {\n    public static void meth() {\n        final int i;\n        for (int n=0; n<10; n++) {\n            b: {\n                try {\n                    if (true) break b;\n                } finally {\n                    i = n;\n                    System.out.println(\"i = \" + i);\n                }\n                return;\n            }\n        }\n    }\n}\n");
        checkCompile(true, "T4718142a.out", "-XDrawDiagnostics", "T4718142a.java");
    }
}
