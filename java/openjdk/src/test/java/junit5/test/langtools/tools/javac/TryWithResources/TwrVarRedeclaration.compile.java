// OpenJDK 25 compiler fixture: test/langtools/tools/javac/TryWithResources/TwrVarRedeclaration.java
class Compile6e8aed761116Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/TryWithResources");
        fixture("TwrVarRedeclaration.out",
                "TwrVarRedeclaration.java:14:33: compiler.err.already.defined: kindname.variable, r, kindname.method, meth()\nTwrVarRedeclaration.java:18:20: compiler.err.already.defined: kindname.variable, r, kindname.method, meth()\nTwrVarRedeclaration.java:23:23: compiler.err.already.defined: kindname.variable, r, kindname.method, meth()\n3 errors\n");
        fixture("TwrVarRedeclaration.java",
                "\n\n\n\n\n\n\npublic class TwrVarRedeclaration implements AutoCloseable {\n\n    public static void meth() {\n        TwrVarRedeclaration r = new TwrVarRedeclaration();\n\n        try (r) {\n            TwrVarRedeclaration r = new TwrVarRedeclaration();\n        }\n\n        try (r) {\n            Object r = new Object();\n        }\n\n        try (r) {\n        } catch (Exception e) {\n            Exception r = new Exception();\n        }\n    }\n\n    public void close() {}\n}\n");
        checkCompile(true, "TwrVarRedeclaration.out", "-XDrawDiagnostics", "TwrVarRedeclaration.java");
    }
}
