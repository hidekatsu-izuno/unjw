// OpenJDK 25 compiler fixture: test/langtools/tools/javac/defaultMethods/private/Private09.java
class Compile9413a7b78cb3Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/defaultMethods/private");
        fixture("Private09.out",
                "Private09.java:9:17: compiler.err.repeated.modifier\n1 error\n");
        fixture("Private09.java",
                "\n\n\n\n\n\nclass Private09 {\n    interface I {\n        private private void poo() {}\n    }\n}\n");
        checkCompile(true, "Private09.out", "-XDrawDiagnostics", "Private09.java");
    }
}
