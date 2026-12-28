// OpenJDK 25 compiler fixture: test/langtools/tools/javac/DefiniteAssignment/DUParam1.java
class Compilea1f2eb11d3afTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/DefiniteAssignment");
        fixture("DUParam1.out",
                "DUParam1.java:13:20: compiler.err.final.parameter.may.not.be.assigned: args\n1 error\n");
        fixture("DUParam1.java",
                "\n\n\n\n\n\n\n\n\npublic class DUParam1 {\n    public static void meth(final String[] args) {\n        // 8.4.1 makes it illegal to assign to a final parameter.\n        if (false) args = null;\n    }\n}\n");
        checkCompile(true, "DUParam1.out", "-XDrawDiagnostics", "DUParam1.java");
    }
}
