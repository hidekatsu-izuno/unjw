// OpenJDK 25 compiler fixture: test/langtools/tools/javac/switchextra/SwitchStatementBroken2.java
class Compilec8883016099cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/switchextra");
        fixture("SwitchStatementBroken2.out",
                "SwitchStatementBroken2.java:17:23: compiler.err.switch.case.unexpected.statement\nSwitchStatementBroken2.java:18:23: compiler.err.switch.case.unexpected.statement\nSwitchStatementBroken2.java:19:23: compiler.err.switch.case.unexpected.statement\nSwitchStatementBroken2.java:22:27: compiler.err.variable.not.allowed\nSwitchStatementBroken2.java:23:24: compiler.err.switch.case.unexpected.statement\n5 errors\n");
        fixture("SwitchStatementBroken2.java",
                "\n\n\n\n\n\n\npublic class SwitchStatementBroken2 {\n\n    private void statementArrowNotArbitraryStatements(int i, int j) {\n        String res;\n\n        switch (i) {\n            case 0 -> res = \"NULL-A\";\n            case 1 -> { res = \"NULL-A\"; }\n            case 2 -> throw new IllegalStateException();\n            case 3 -> if  (j < 0) res = \"A\"; else res = \"B\";\n            case 4 -> while (j-- > 0) res += \"I\";\n            case 5 -> switch (j) {\n                case 0: res = \"0\"; break;\n            }\n            case 7 -> int i;\n            default -> if  (j < 0) res = \"A\"; else res = \"B\";\n        }\n    }\n\n}\n");
        checkCompile(true, "SwitchStatementBroken2.out", "-XDrawDiagnostics", "SwitchStatementBroken2.java");
    }
}
