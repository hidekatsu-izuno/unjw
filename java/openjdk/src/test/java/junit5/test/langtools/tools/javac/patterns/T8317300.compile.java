// OpenJDK 25 compiler fixture: test/langtools/tools/javac/patterns/T8317300.java
class Compileadf1b4836415Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/patterns");
        fixture("T8317300.out",
                "T8317300.java:13:18: compiler.err.mod.not.allowed.here: final\nT8317300.java:20:22: compiler.err.mod.not.allowed.here: final\n2 errors\n");
        fixture("T8317300.java",
                "\n\n\n\n\n\npublic class T8317300 {\n    record Foo (int x) {}\n    record Bar (Foo x) {}\n\n    void test1(Object obj) {\n        switch (obj) {\n            case final Foo(int x) -> {}\n            default -> {}\n        }\n    }\n\n    void test2(Object obj) {\n        switch (obj) {\n            case Bar(final Foo(int x)) -> {}\n            default -> {}\n        }\n    }\n}\n");
        checkCompile(true, "T8317300.out", "-XDrawDiagnostics", "T8317300.java");
    }
}
