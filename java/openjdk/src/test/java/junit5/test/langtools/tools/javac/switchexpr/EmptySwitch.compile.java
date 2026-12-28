// OpenJDK 25 compiler fixture: test/langtools/tools/javac/switchexpr/EmptySwitch.java
class Compile53bd0ab61449Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/switchexpr");
        fixture("EmptySwitch.out",
                "EmptySwitch.java:10:10: compiler.err.switch.expression.empty\nEmptySwitch.java:12:10: compiler.err.switch.expression.no.result.expressions\nEmptySwitch.java:15:10: compiler.err.switch.expression.no.result.expressions\nEmptySwitch.java:21:9: compiler.err.switch.expression.completes.normally\nEmptySwitch.java:24:26: compiler.err.rule.completes.normally\n5 errors\n");
        fixture("EmptySwitch.java",
                "\n\n\n\n\n\n\npublic class EmptySwitch {\n    private void print(EmptySwitchEnum t) {\n        (switch (t) {\n        }).toString();\n        (switch (t) {\n            default -> throw new IllegalStateException();\n        }).toString();\n        (switch (t) {\n            default: throw new IllegalStateException();\n        }).toString();\n        (switch (0) {\n            case 0: yield \"\";\n            default:\n        }).toString();\n        (switch (0) {\n            case 0 -> { yield \"\"; }\n            default -> { }\n        }).toString();\n    }\n\n    enum EmptySwitchEnum {\n    }\n}\n");
        checkCompile(true, "EmptySwitch.out", "-XDrawDiagnostics", "-XDshould-stop.at=FLOW", "EmptySwitch.java");
    }
}
