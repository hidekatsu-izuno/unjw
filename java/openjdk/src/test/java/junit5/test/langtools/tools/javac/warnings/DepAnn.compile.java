// OpenJDK 25 compiler fixture: test/langtools/tools/javac/warnings/DepAnn.java
class Compiledf68b7242e36Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/warnings");
        fixture("DepAnn.out",
                "DepAnn.java:12:10: compiler.warn.missing.deprecated.annotation\nDepAnn.java:9:1: compiler.warn.missing.deprecated.annotation\nDepAnn.java:59:10: compiler.warn.missing.deprecated.annotation\nDepAnn.java:56:1: compiler.warn.missing.deprecated.annotation\n4 warnings\n");
        fixture("DepAnn.java",
                "\n\n\n\n\n\n// control: this class should generate warnings\n/** @deprecated */\nclass DepAnn\n{\n    /** @deprecated */\n    void m1(int i) {\n    }\n}\n\n// tests: the warnings that would otherwise be generated should all be suppressed\n@SuppressWarnings(\"dep-ann\")\n/** @deprecated */\nclass DepAnn1\n{\n    /** @deprecated */\n    void m1(int i) {\n        /** @deprecated */\n        int x = 3;\n    }\n}\n\nclass DepAnn2\n{\n    @SuppressWarnings(\"dep-ann\")\n    /** @deprecated */\n    class Bar {\n        /** @deprecated */\n        void m1(int i) {\n        }\n    }\n\n    @SuppressWarnings(\"dep-ann\")\n    /** @deprecated */\n    void m2(int i) {\n    }\n\n\n    @SuppressWarnings(\"dep-ann\")\n    static int x = new DepAnn2() {\n            /** @deprecated */\n            int m1(int i) {\n                return 0;\n            }\n        }.m1(0);\n\n}\n\n// this class should produce warnings because @SuppressWarnings should not be inherited\n/** @deprecated */\nclass DepAnn3 extends DepAnn1\n{\n    /** @deprecated */\n    void m1(int i) {\n    }\n}\n");
        checkCompile(false, "DepAnn.out", "-XDrawDiagnostics", "-Xlint:all,-dangling-doc-comments", "DepAnn.java");
    }
}
