// OpenJDK 25 compiler fixture: test/langtools/tools/javac/warnings/DeprecationSE8Test.java
class Compilec500d5099c1cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/warnings");
        fixture("DeprecationSE8Test.noLint.out",
                "- compiler.note.deprecated.filename: DeprecationSE8Test.java\n- compiler.note.deprecated.recompile\n");
        fixture("DeprecationSE8Test.java",
                "\n\n\n\n\n\n\n\n\nclass DeprecationSE8Test {\n    @FunctionalInterface\n    interface I {\n        DeprecationSE8Test meth();\n    }\n\n    @FunctionalInterface\n    interface J {\n        int meth();\n    }\n\n    @Deprecated\n    public DeprecationSE8Test() {\n    }\n\n    @Deprecated\n    public static int foo() {\n        return 1;\n    }\n\n    // Using deprecated entities from within one's own top level class does not merit warning.\n    void notBadUsages() {\n        I i = DeprecationSE8Test::new;\n        new DeprecationSE8Test();\n        J j = DeprecationSE8Test::foo;\n        foo();\n    }\n}\n\nclass DeprecationSE8_01 {\n    // Using deprecated entities from outside one's own top level class deserves warning.\n    void badUsages() {\n        DeprecationSE8Test.I i = DeprecationSE8Test::new;\n        new DeprecationSE8Test();\n        DeprecationSE8Test.foo();\n        DeprecationSE8Test.J j = DeprecationSE8Test::foo;\n    }\n}\n");
        fixture("DeprecationSE8Test.out",
                "DeprecationSE8Test.java:42:34: compiler.warn.has.been.deprecated: DeprecationSE8Test(), DeprecationSE8Test\nDeprecationSE8Test.java:43:9: compiler.warn.has.been.deprecated: DeprecationSE8Test(), DeprecationSE8Test\nDeprecationSE8Test.java:44:27: compiler.warn.has.been.deprecated: foo(), DeprecationSE8Test\nDeprecationSE8Test.java:45:34: compiler.warn.has.been.deprecated: foo(), DeprecationSE8Test\n4 warnings\n");
        checkCompile(false, "DeprecationSE8Test.noLint.out", "-XDrawDiagnostics", "DeprecationSE8Test.java");
        checkCompile(false, "DeprecationSE8Test.out", "-Xlint:deprecation,-options", "--release", "8", "-XDrawDiagnostics", "DeprecationSE8Test.java");
    }
}
