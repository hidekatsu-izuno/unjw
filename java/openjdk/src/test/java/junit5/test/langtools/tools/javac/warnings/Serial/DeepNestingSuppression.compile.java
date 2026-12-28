// OpenJDK 25 compiler fixture: test/langtools/tools/javac/warnings/Serial/DeepNestingSuppression.java
class Compile4e3b1158e6d0Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/warnings/Serial");
        fixture("DeepNestingSuppression.out",
                "DeepNestingSuppression.java:29:42: compiler.warn.long.SVUID: DeepNestingSuppression.Outer.Intermediate.Inner\n1 warning\n");
        fixture("DeepNestingSuppression.java",
                "\n\n\n\n\n\nimport java.io.Serializable;\n\n/*\n * Verify suppressing serial warnings works through several levels of\n * nested types.\n */\nclass DeepNestingSuppression {\n\n    @SuppressWarnings(\"serial\")\n    static class SuppressedOuter {\n        static class Intermediate {\n            static class Inner implements Serializable {\n                // warning for int rather than long svuid\n                private static final int serialVersionUID = 42;\n            }\n        }\n    }\n\n    static class Outer {\n        static class Intermediate {\n            static class Inner implements Serializable {\n                // warning for int rather than long svuid\n                private static final int serialVersionUID = 42;\n            }\n        }\n    }\n}\n");
        checkCompile(false, "DeepNestingSuppression.out", "-XDrawDiagnostics", "-Xlint:serial", "DeepNestingSuppression.java");
    }
}
