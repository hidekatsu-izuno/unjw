// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/typevars/5060485/Neg1.java
class Compile104f1b7f581fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/typevars/5060485");
        fixture("Neg1.out",
                "Neg1.java:9:29: compiler.err.cant.resolve: kindname.class, Y, , \n1 error\n");
        fixture("Neg1.java",
                "\n\n\n\n\n\n\n\npublic class Neg1<X extends Y> {\n    public static class Y {}\n}\n");
        checkCompile(true, "Neg1.out", "-XDrawDiagnostics", "Neg1.java");
    }
}
