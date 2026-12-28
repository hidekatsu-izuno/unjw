// OpenJDK 25 compiler fixture: test/langtools/tools/javac/DefiniteAssignment/DUParam2.java
class Compile61b2d30dca96Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/DefiniteAssignment");
        fixture("DUParam2.out",
                "DUParam2.java:15:24: compiler.err.final.parameter.may.not.be.assigned: e\n1 error\n");
        fixture("DUParam2.java",
                "\n\n\n\n\n\n\n\n\npublic class DUParam2 {\n    public static void main(String[] args) {\n        try {\n        } catch (final Exception e) {\n            // 14.19 makes it illegal to assign to a final exception parameter.\n            if (false) e = null;\n        }\n    }\n}\n");
        checkCompile(true, "DUParam2.out", "-XDrawDiagnostics", "DUParam2.java");
    }
}
