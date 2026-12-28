// OpenJDK 25 compiler fixture: test/langtools/tools/javac/patterns/PatternCaseErrorRecovery.java
class Compile38d17bd0ab6dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/patterns");
        fixture("PatternCaseErrorRecovery.out",
                "PatternCaseErrorRecovery.java:13:22: compiler.err.expected2: :, ->\nPatternCaseErrorRecovery.java:13:23: compiler.err.not.stmt\nPatternCaseErrorRecovery.java:14:23: compiler.err.expected2: :, ->\nPatternCaseErrorRecovery.java:14:24: compiler.err.not.stmt\nPatternCaseErrorRecovery.java:15:31: compiler.err.expected2: :, ->\nPatternCaseErrorRecovery.java:15:32: compiler.err.not.stmt\n6 errors\n");
        fixture("PatternCaseErrorRecovery.java",
                "\n\n\n\n\n\n\npublic class PatternCaseErrorRecovery {\n    Object expressionLikeType(Object o1, Object o2) {\n        final int a = 1;\n        final int b = 2;\n        return switch (o1) {\n            case true t -> o2;\n            case 1 + 1 e -> o2;\n            case a < b ? a : b e -> o2;\n            default -> null;\n        };\n    }\n}\n");
        checkCompile(true, "PatternCaseErrorRecovery.out", "-XDrawDiagnostics", "PatternCaseErrorRecovery.java");
    }
}
