// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/Scope.java
class Compile77ebbb228eadTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("Scope.out",
                "Scope.java:12:4: compiler.err.cant.resolve: kindname.variable, red, , \n1 error\n");
        fixture("Scope.java",
                "\n\n\n\n\n\n\n\n\npackage annotation.scope;\n\n@A(red) // error: red not in scope.\nenum E {\n    red, green, blue;\n}\n\n@interface A {\n    E value();\n}\n");
        checkCompile(true, "Scope.out", "-XDrawDiagnostics", "Scope.java");
    }
}
