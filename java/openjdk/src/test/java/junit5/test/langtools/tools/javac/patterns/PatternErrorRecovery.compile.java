// OpenJDK 25 compiler fixture: test/langtools/tools/javac/patterns/PatternErrorRecovery.java
class Compile16a3c16d2f99Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/patterns");
        fixture("PatternErrorRecovery.out",
                "PatternErrorRecovery.java:17:27: compiler.err.illegal.start.of.type\nPatternErrorRecovery.java:11:18: compiler.err.pattern.expected\nPatternErrorRecovery.java:17:18: compiler.err.incorrect.number.of.nested.patterns: java.lang.String, java.lang.String,<any>\n3 errors\n");
        fixture("PatternErrorRecovery.java",
                "\n\n\n\n\n\n\npublic class PatternErrorRecovery {\n    void errorRecoveryNoPattern1(Object o) {\n        switch (o) {\n            case String: break;\n            case Object obj: break;\n        }\n    }\n    int errorRecoveryNoPattern2(Object o) {\n        return switch(o) {\n            case R(var v, ) -> 1;\n            default -> -1;\n        };\n    }\n\n    record R(String x) {}\n}\n");
        fixture("PatternErrorRecovery-old.out",
                "PatternErrorRecovery.java:12:18: compiler.err.feature.not.supported.in.source.plural: (compiler.misc.feature.pattern.switch), 20, 21\nPatternErrorRecovery.java:17:19: compiler.err.feature.not.supported.in.source.plural: (compiler.misc.feature.deconstruction.patterns), 20, 21\nPatternErrorRecovery.java:17:27: compiler.err.illegal.start.of.type\nPatternErrorRecovery.java:11:18: compiler.err.pattern.expected\n4 errors\n");
        checkCompile(true, "PatternErrorRecovery.out", "-XDrawDiagnostics", "-XDshould-stop.at=FLOW", "-XDdev", "PatternErrorRecovery.java");
        checkCompile(true, "PatternErrorRecovery-old.out", "--release", "20", "-XDrawDiagnostics", "-XDshould-stop.at=FLOW", "PatternErrorRecovery.java");
    }
}
