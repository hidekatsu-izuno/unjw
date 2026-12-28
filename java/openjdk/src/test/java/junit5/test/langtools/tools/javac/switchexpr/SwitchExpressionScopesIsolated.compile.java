// OpenJDK 25 compiler fixture: test/langtools/tools/javac/switchexpr/SwitchExpressionScopesIsolated.java
class Compile413828126d5eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/switchexpr");
        fixture("SwitchExpressionScopesIsolated.out",
                "SwitchExpressionScopesIsolated.java:13:25: compiler.err.cant.resolve.location: kindname.variable, res, , , (compiler.misc.location: kindname.class, SwitchExpressionScopesIsolated, null)\nSwitchExpressionScopesIsolated.java:13:41: compiler.err.cant.resolve.location: kindname.variable, res, , , (compiler.misc.location: kindname.class, SwitchExpressionScopesIsolated, null)\nSwitchExpressionScopesIsolated.java:14:26: compiler.err.cant.resolve.location: kindname.variable, res, , , (compiler.misc.location: kindname.class, SwitchExpressionScopesIsolated, null)\nSwitchExpressionScopesIsolated.java:14:42: compiler.err.cant.resolve.location: kindname.variable, res, , , (compiler.misc.location: kindname.class, SwitchExpressionScopesIsolated, null)\n4 errors\n");
        fixture("SwitchExpressionScopesIsolated.java",
                "\n\n\n\n\n\n\npublic class SwitchExpressionScopesIsolated {\n\n    private String scopesIsolated(int i) {\n        return switch (i) {\n            case 0 -> { String res = \"\"; yield res; }\n            case 1 -> { res = \"\"; yield res; }\n            default -> { res = \"\"; yield res; }\n        };\n    }\n\n}\n");
        checkCompile(true, "SwitchExpressionScopesIsolated.out", "-XDrawDiagnostics", "SwitchExpressionScopesIsolated.java");
    }
}
