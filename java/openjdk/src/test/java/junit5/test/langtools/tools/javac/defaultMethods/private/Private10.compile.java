// OpenJDK 25 compiler fixture: test/langtools/tools/javac/defaultMethods/private/Private10.java
class Compiledc1ec064860aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/defaultMethods/private");
        fixture("Private10.out",
                "Private10.java:11:31: compiler.err.illegal.combination.of.modifiers: abstract, private\nPrivate10.java:14:31: compiler.err.illegal.combination.of.modifiers: abstract, private\n2 errors\n");
        fixture("Private10.java",
                "\n\n\n\n\n\n\n\npublic class Private10 {\n    interface I {\n        private abstract void foo() {}\n    }\n    class C {\n        private abstract void foo() {}\n    }\n}\n");
        checkCompile(true, "Private10.out", "-XDrawDiagnostics", "Private10.java");
    }
}
