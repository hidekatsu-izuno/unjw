// OpenJDK 25 compiler fixture: test/langtools/tools/javac/DefiniteAssignment/T4717164.java
class Compile3605c8c38fcbTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/DefiniteAssignment");
        fixture("T4717164.out",
                "T4717164.java:20:11: compiler.err.except.never.thrown.in.try: java.lang.ClassNotFoundException\n1 error\n");
        fixture("T4717164.java",
                "\n\n\n\n\n\n\n\n\nclass T4717164 {\n    public static void meth() {\n        try {\n            try {\n                throw new ClassNotFoundException();\n            } catch (ClassNotFoundException e) {\n                throw e;\n            } finally {\n                return; // discards ClassNotFoundException\n            }\n        } catch (ClassNotFoundException e1) { // error: unreachable\n        }\n    }\n}\n");
        checkCompile(true, "T4717164.out", "-XDrawDiagnostics", "T4717164.java");
    }
}
