// OpenJDK 25 compiler fixture: test/langtools/tools/javac/TryWithResources/TwrForVariable2.java
class Compile6d22a54e78a0Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/TryWithResources");
        fixture("TwrForVariable2.out",
                "TwrForVariable2.java:13:21: compiler.err.expected: token.identifier\nTwrForVariable2.java:16:27: compiler.err.expected: token.identifier\nTwrForVariable2.java:19:16: compiler.err.illegal.start.of.expr\nTwrForVariable2.java:22:14: compiler.err.try.with.resources.expr.needs.var\nTwrForVariable2.java:25:16: compiler.err.try.with.resources.expr.needs.var\nTwrForVariable2.java:28:19: compiler.err.try.with.resources.expr.needs.var\nTwrForVariable2.java:31:31: compiler.err.try.with.resources.expr.needs.var\nTwrForVariable2.java:34:14: compiler.err.try.with.resources.expr.needs.var\n8 errors\n");
        fixture("TwrForVariable2.java",
                "\n\n\n\n\n\npublic class TwrForVariable2 implements AutoCloseable {\n    public static void meth() {\n        TwrForVariable2 v = new TwrForVariable2();\n        TwrForVariable3[] v2 = new TwrForVariable3[1];\n        TwrForVariable3[][] v3 = new TwrForVariable3[1][1];\n\n        try (final v) {\n            fail(\"no modifiers before variables\");\n        }\n        try (@Deprecated v) {\n            fail(\"no annotations before variables\");\n        }\n        try (v;;) {\n            fail(\"illegal double semicolon\");\n        }\n        try ((v)) {\n            fail(\"parentheses not allowed\");\n        }\n        try (v2[0]) {\n            fail(\"array access not allowed\");\n        }\n        try (v3[0][0]) {\n            fail(\"array access not allowed\");\n        }\n        try (args.length == 0 ? v : v) {\n            fail(\"general expressions not allowed\");\n        }\n        try ((TwrForVariable2)null) {\n            fail(\"null as variable is not allowed\");\n        }\n    }\n\n    static void fail(String reason) {\n        throw new RuntimeException(reason);\n    }\n\n    public void close() {\n    }\n\n}\n");
        checkCompile(true, "TwrForVariable2.out", "-XDrawDiagnostics", "-Xlint:-options", "TwrForVariable2.java");
    }
}
