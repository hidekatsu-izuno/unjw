// OpenJDK 25 compiler fixture: test/langtools/tools/javac/switchexpr/ExpressionSwitchNotExhaustive.java
class Compile2fdf0eb5ddbcTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/switchexpr");
        fixture("ExpressionSwitchNotExhaustive.out",
                "ExpressionSwitchNotExhaustive.java:10:16: compiler.err.not.exhaustive\nExpressionSwitchNotExhaustive.java:16:16: compiler.err.not.exhaustive\nExpressionSwitchNotExhaustive.java:29:23: compiler.err.var.might.not.have.been.initialized: s\n3 errors\n");
        fixture("ExpressionSwitchNotExhaustive.java",
                "\n\n\n\n\n\n\npublic class ExpressionSwitchNotExhaustive {\n    private String print(int i) {\n        return switch (i) {\n            case 42 -> \"42\";\n            case 43 -> \"43\";\n        };\n    }\n    private String e(E e) {\n        return switch (e) {\n            case A -> \"42\";\n        };\n    }\n    private String f(int i, E e) {\n        return switch (i) {\n            case 0:\n                String s;\n                switch (e) {\n                    case A:\n                        s = \"42\";\n                        break;\n                }\n                yield s;\n            default:\n                yield \"43\";\n        };\n    }\n    enum E {\n        A, B;\n    }\n}\n");
        checkCompile(true, "ExpressionSwitchNotExhaustive.out", "-XDrawDiagnostics", "ExpressionSwitchNotExhaustive.java");
    }
}
