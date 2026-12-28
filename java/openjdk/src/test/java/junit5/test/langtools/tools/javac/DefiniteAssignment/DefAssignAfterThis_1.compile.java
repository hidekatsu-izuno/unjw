// OpenJDK 25 compiler fixture: test/langtools/tools/javac/DefiniteAssignment/DefAssignAfterThis_1.java
class Compile41791fcde06bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/DefiniteAssignment");
        fixture("DefAssignAfterThis_1.out",
                "DefAssignAfterThis_1.java:16:9: compiler.err.var.might.already.be.assigned: x\n1 error\n");
        fixture("DefAssignAfterThis_1.java",
                "\n\n\n\n\n\n\n\n\npublic class DefAssignAfterThis_1 {\n\n    final int x;\n\n    DefAssignAfterThis_1() {\n        this(0);\n        x = 1;          // ERROR -- duplicate assignment to blank final\n    }\n\n    DefAssignAfterThis_1(int i) {\n        x = 1;\n    }\n}\n");
        checkCompile(true, "DefAssignAfterThis_1.out", "-XDrawDiagnostics", "DefAssignAfterThis_1.java");
    }
}
