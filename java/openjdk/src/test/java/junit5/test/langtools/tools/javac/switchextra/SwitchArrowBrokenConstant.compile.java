// OpenJDK 25 compiler fixture: test/langtools/tools/javac/switchextra/SwitchArrowBrokenConstant.java
class Compile2ac742bf47f4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/switchextra");
        fixture("SwitchArrowBrokenConstant.out",
                "SwitchArrowBrokenConstant.java:13:20: compiler.err.expected: ')'\nSwitchArrowBrokenConstant.java:13:23: compiler.err.expected2: :, ->\nSwitchArrowBrokenConstant.java:16:20: compiler.err.expected: ')'\nSwitchArrowBrokenConstant.java:16:23: compiler.err.expected2: :, ->\nSwitchArrowBrokenConstant.java:19:19: compiler.err.expected2: :, ->\nSwitchArrowBrokenConstant.java:22:19: compiler.err.expected2: :, ->\nSwitchArrowBrokenConstant.java:25:20: compiler.err.expected2: :, ->\nSwitchArrowBrokenConstant.java:28:20: compiler.err.expected2: :, ->\n8 errors\n");
        fixture("SwitchArrowBrokenConstant.java",
                "\n\n\n\n\n\n\n\npublic class SwitchArrowBrokenConstant {\n\n    private String likeLambda(int i) {\n        switch (i) {\n            case (a, b) -> {}\n        }\n        return switch (i) {\n            case (a, b) -> {}\n        };\n        switch (i) {\n            case a;\n        }\n        return switch (i) {\n            case a;\n        };\n        switch (i) {\n            default ;\n        }\n        return switch (i) {\n            default ;\n        };\n    }\n\n}\n");
        checkCompile(true, "SwitchArrowBrokenConstant.out", "-Xlint:-preview", "-XDrawDiagnostics", "SwitchArrowBrokenConstant.java");
    }
}
