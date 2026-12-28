// OpenJDK 25 compiler fixture: test/langtools/tools/javac/switchextra/SwitchStatementBroken.java
class Compileb8bbafa82449Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/switchextra");
        fixture("SwitchStatementBroken.out",
                "SwitchStatementBroken.java:15:13: compiler.err.switch.mixing.case.types\n1 error\n");
        fixture("SwitchStatementBroken.java",
                "\n\n\n\n\n\n\npublic class SwitchStatementBroken {\n\n    private void statementBroken(int i) {\n        String res;\n\n        switch (i) {\n            case 0 -> { res = \"NULL-A\"; }\n            case 1: { res = \"NULL-A\"; break; }\n            case 2: { res = \"NULL-A\"; break; }\n            default -> { res = \"NULL-A\"; break; }\n        }\n    }\n\n}\n");
        checkCompile(true, "SwitchStatementBroken.out", "-XDrawDiagnostics", "SwitchStatementBroken.java");
    }
}
