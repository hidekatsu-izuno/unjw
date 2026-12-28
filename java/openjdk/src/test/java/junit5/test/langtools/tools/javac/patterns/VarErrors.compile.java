// OpenJDK 25 compiler fixture: test/langtools/tools/javac/patterns/VarErrors.java
class Compileb18eeefbee71Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/patterns");
        fixture("VarErrors.out",
                "VarErrors.java:9:27: compiler.err.restricted.type.not.allowed.here: var\nVarErrors.java:13:18: compiler.err.restricted.type.not.allowed.here: var\nVarErrors.java:18:18: compiler.err.restricted.type.not.allowed.here: var\n3 errors\n");
        fixture("VarErrors.java",
                "\n\n\n\n\n\npublic class VarErrors {\n    void testIf(CharSequence cs) {\n        if (cs instanceof var v) {}\n    }\n    void testSwitchStatement(CharSequence cs) {\n        switch (cs) {\n            case var v -> {}\n        }\n    }\n    void testSwitchExpression(CharSequence cs) {\n        int i = switch (cs) {\n            case var v -> 0;\n        };\n    }\n}\n");
        checkCompile(true, "VarErrors.out", "-XDrawDiagnostics", "-XDshould-stop.at=FLOW", "-XDdev", "VarErrors.java");
    }
}
