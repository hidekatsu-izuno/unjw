// OpenJDK 25 compiler fixture: test/langtools/tools/javac/TryWithResources/TwrForVariable4.java
class Compile062229e1ae1aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/TryWithResources");
        fixture("TwrForVariable4.out",
                "TwrForVariable4.java:11:14: compiler.err.var.might.not.have.been.initialized: uninitialized\nTwrForVariable4.java:20:14: compiler.err.try.with.resources.expr.effectively.final.var: notEffectivellyFinal1\nTwrForVariable4.java:26:14: compiler.err.try.with.resources.expr.effectively.final.var: notEffectivellyFinal2\nTwrForVariable4.java:31:14: compiler.err.try.with.resources.expr.effectively.final.var: notFinal\n4 errors\n");
        fixture("TwrForVariable4.java",
                "\n\n\n\n\n\npublic class TwrForVariable4 implements AutoCloseable {\n    public static void meth() {\n        TwrForVariable4 uninitialized;\n\n        try (uninitialized) {\n            fail(\"must be initialized before use\");\n        }\n        uninitialized = new TwrForVariable4();\n\n        TwrForVariable4 notEffectivellyFinal1 = new TwrForVariable4();\n\n        notEffectivellyFinal1 = new TwrForVariable4();\n\n        try (notEffectivellyFinal1) {\n            fail(\"not effectivelly final\");\n        }\n\n        TwrForVariable4 notEffectivellyFinal2 = new TwrForVariable4();\n\n        try (notEffectivellyFinal2) {\n            notEffectivellyFinal2 = new TwrForVariable4();\n            fail(\"not effectivelly final\");\n        }\n\n        try (notFinal) {\n            fail(\"not final\");\n        }\n    }\n\n    static TwrForVariable4 notFinal = new TwrForVariable4();\n\n    static void fail(String reason) {\n        throw new RuntimeException(reason);\n    }\n\n    public void close() {\n    }\n\n}\n");
        checkCompile(true, "TwrForVariable4.out", "-XDrawDiagnostics", "-Xlint:-options", "TwrForVariable4.java");
    }
}
