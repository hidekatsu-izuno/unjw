// OpenJDK 25 compiler fixture: test/langtools/tools/javac/warnings/FallThrough.java
class Compile6814dd201159Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/warnings");
        fixture("FallThrough.noLint.out",
                "");
        fixture("FallThrough.java",
                "\n\n\n\n\n\n\n\n// control: this class should generate a warning\nclass FallThrough\n{\n    int m1(int i) {\n        switch (i) {\n        case 1: i++; case 2: i++;\n        }\n        return i;\n    }\n}\n\n// tests: the warnings that would otherwise be generated should all be suppressed\n@SuppressWarnings(\"fallthrough\")\nclass FallThrough1\n{\n    int m1(int i) {\n        switch (i) {\n        case 1: i++; case 2: i++;\n        }\n        return i;\n    }\n}\n\nclass FallThrough2\n{\n    @SuppressWarnings(\"fallthrough\")\n    class Bar {\n        int m1(int i) {\n            switch (i) {\n            case 1: i++; case 2: i++;\n            }\n            return i;\n        }\n    }\n\n    @SuppressWarnings(\"fallthrough\")\n    void m2(int i) {\n        switch (i) {\n        case 1: i++; case 2: i++;\n        }\n    }\n\n\n    @SuppressWarnings(\"fallthrough\")\n    static int x = new FallThrough2() {\n            int m1(int i) {\n                switch (i) {\n                case 1: i++; case 2: i++;\n                }\n                return i;\n            }\n        }.m1(0);\n\n}\n");
        fixture("FallThrough.lintAll.out",
                "FallThrough.java:14:22: compiler.warn.possible.fall-through.into.case\n1 warning\n");
        fixture("FallThrough.lintFallThrough.out",
                "FallThrough.java:14:22: compiler.warn.possible.fall-through.into.case\n1 warning\n");
        checkCompile(false, "FallThrough.noLint.out", "-XDrawDiagnostics", "FallThrough.java");
        checkCompile(false, "FallThrough.lintAll.out", "-Xlint:all", "-XDrawDiagnostics", "FallThrough.java");
        checkCompile(false, "FallThrough.lintFallThrough.out", "-Xlint:fallthrough", "-XDrawDiagnostics", "FallThrough.java");
    }
}
