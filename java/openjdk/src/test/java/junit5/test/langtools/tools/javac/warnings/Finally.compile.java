// OpenJDK 25 compiler fixture: test/langtools/tools/javac/warnings/Finally.java
class Compilef138eb6cd4c4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/warnings");
        fixture("Finally.out",
                "Finally.java:16:9: compiler.warn.finally.cannot.complete\n1 warning\n");
        fixture("Finally.java",
                "\n\n\n\n\n\n// control: this class should generate a warning\nclass Finally\n{\n    int m1(int i) {\n        try {\n            return 0;\n        }\n        finally {\n            throw new IllegalArgumentException();\n        }\n    }\n}\n\n// tests: the warnings that would otherwise be generated should all be suppressed\n@SuppressWarnings(\"finally\")\nclass Finally1\n{\n    int m1(int i) {\n        try {\n            return 0;\n        }\n        finally {\n            throw new IllegalArgumentException();\n        }\n    }\n}\n\nclass Finally2\n{\n    @SuppressWarnings(\"finally\")\n    class Bar {\n        int m1(int i) {\n            try {\n                return 0;\n            }\n            finally {\n                throw new IllegalArgumentException();\n            }\n        }\n    }\n\n    @SuppressWarnings(\"finally\")\n    int m2(int i) {\n        try {\n            return 0;\n        }\n        finally {\n            throw new IllegalArgumentException();\n        }\n    }\n\n\n    @SuppressWarnings(\"finally\")\n    static int x = new Finally2() {\n            int m1(int i) {\n                try {\n                    return 0;\n                }\n                finally {\n                    throw new IllegalArgumentException();\n                }\n            }\n        }.m1(0);\n\n}\n");
        checkCompile(false, "Finally.out", "-XDrawDiagnostics", "-Xlint:all", "Finally.java");
    }
}
