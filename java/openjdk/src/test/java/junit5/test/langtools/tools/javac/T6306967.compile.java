// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T6306967.java
class Compile16919f8db8d2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T6306967.out",
                "T6306967.java:18:28: compiler.err.var.might.not.have.been.initialized: x\n1 error\n");
        fixture("T6306967.java",
                "\n\n\n\n\n\n\n\npublic class T6306967 {\n    public static void meth() {\n        final int x;\n        while(true) {\n            if (true) {\n                break;\n            }\n            x = 1;\n        }\n        System.out.println(x);\n    }\n}\n");
        checkCompile(true, "T6306967.out", "-XDrawDiagnostics", "T6306967.java");
    }
}
