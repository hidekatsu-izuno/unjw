// OpenJDK 25 compiler fixture: test/langtools/tools/javac/TryWithResources/ResDeclOutsideTry.java
class Compile769bfad9e285Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/TryWithResources");
        fixture("ResDeclOutsideTry.out",
                "ResDeclOutsideTry.java:14:18: compiler.err.try.with.resources.expr.needs.var\n1 error\n");
        fixture("ResDeclOutsideTry.java",
                "\n\n\n\n\n\n\n\npublic class ResDeclOutsideTry implements AutoCloseable {\n    ResDeclOutsideTry tr1;\n    ResDeclOutsideTry tr2 = new ResDeclOutsideTry();\n\n    String test1() {\n        try (tr1 = new ResDeclOutsideTry(); tr2;) {\n        }\n        return null;\n    }\n\n    @Override\n    public void close() throws Exception {\n    }\n}\n\n");
        checkCompile(true, "ResDeclOutsideTry.out", "-XDrawDiagnostics", "ResDeclOutsideTry.java");
    }
}
