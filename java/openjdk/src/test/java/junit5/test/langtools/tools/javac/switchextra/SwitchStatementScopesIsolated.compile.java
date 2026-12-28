// OpenJDK 25 compiler fixture: test/langtools/tools/javac/switchextra/SwitchStatementScopesIsolated.java
class Compile67a2e0dc0bc1Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/switchextra");
        fixture("SwitchStatementScopesIsolated.out",
                "SwitchStatementScopesIsolated.java:13:25: compiler.err.cant.resolve.location: kindname.variable, res, , , (compiler.misc.location: kindname.class, SwitchStatementScopesIsolated, null)\nSwitchStatementScopesIsolated.java:14:26: compiler.err.cant.resolve.location: kindname.variable, res, , , (compiler.misc.location: kindname.class, SwitchStatementScopesIsolated, null)\n2 errors\n");
        fixture("SwitchStatementScopesIsolated.java",
                "\n\n\n\n\n\n\npublic class SwitchStatementScopesIsolated {\n\n    private void scopesIsolated(int i) {\n        switch (i) {\n            case 0 -> { String res = \"NULL-A\"; }\n            case 1 -> { res = \"NULL-A\"; }\n            default -> { res = \"NULL-A\"; }\n        }\n    }\n\n}\n");
        checkCompile(true, "SwitchStatementScopesIsolated.out", "-XDrawDiagnostics", "SwitchStatementScopesIsolated.java");
    }
}
