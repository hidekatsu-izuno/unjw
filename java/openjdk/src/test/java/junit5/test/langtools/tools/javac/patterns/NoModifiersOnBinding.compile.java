// OpenJDK 25 compiler fixture: test/langtools/tools/javac/patterns/NoModifiersOnBinding.java
class Compile11cefde5a48fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/patterns");
        fixture("NoModifiersOnBinding.out",
                "NoModifiersOnBinding.java:10:32: compiler.err.mod.not.allowed.here: final\nNoModifiersOnBinding.java:16:33: compiler.err.mod.not.allowed.here: static\n2 errors\n");
        fixture("NoModifiersOnBinding.java",
                "\n\n\n\n\n\npublic class NoModifiersOnBinding {\n\n    private static void test(Object o) {\n        if (o instanceof final String) {\n            System.err.println(s);\n        }\n        if (o instanceof /**@deprecated*/ String) {\n            System.err.println(s);\n        }\n        if (o instanceof static String s) {\n            System.err.println(s);\n        }\n        if (o instanceof /**@deprecated*/ String s) {\n            System.err.println(s);\n        }\n    }\n\n}\n");
        checkCompile(true, "NoModifiersOnBinding.out", "-XDrawDiagnostics", "NoModifiersOnBinding.java");
    }
}
