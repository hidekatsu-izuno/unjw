// OpenJDK 25 compiler fixture: test/langtools/tools/javac/ExtendsScope.java
class Compile3af76c77add4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("ExtendsScope.out",
                "ExtendsScope.java:15:30: compiler.err.cant.resolve: kindname.class, I, , \n1 error\n");
        fixture("ExtendsScope.java",
                "\n\n\n\n\n\n\n\n\n\nclass P {\n    interface I {}\n}\n\nclass T extends P implements I { // error: no I in scope\n}\n");
        checkCompile(true, "ExtendsScope.out", "-XDrawDiagnostics", "ExtendsScope.java");
    }
}
