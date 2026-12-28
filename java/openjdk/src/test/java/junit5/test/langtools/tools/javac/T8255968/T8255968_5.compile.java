// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8255968/T8255968_5.java
class Compile7bb8d545700dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8255968");
        fixture("T8255968_5.out",
                "T8255968_5.java:9:25: compiler.err.cant.apply.symbols: kindname.constructor, T8255968_5_Test, int,{(compiler.misc.inapplicable.method: kindname.constructor, T8255968_5_Test, T8255968_5_Test(int), (compiler.misc.report.access: T8255968_5_Test(int), private, T8255968_5_Test)),(compiler.misc.inapplicable.method: kindname.constructor, T8255968_5_Test, T8255968_5_Test(java.lang.String), (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: int, java.lang.String))),(compiler.misc.inapplicable.method: kindname.constructor, T8255968_5_Test, T8255968_5_Test(int[]), (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: int, int[])))}\n1 error\n");
        fixture("T8255968_5.java",
                "\n\n\n\n\n\n\nclass T8255968_5 {\n    T8255968_5_Test c = new T8255968_5_Test(0);\n}\n\nclass T8255968_5_Test {\n    private T8255968_5_Test(int x) {}  // This method is not at the end.\n    T8255968_5_Test(String x) {}  // If this method is private, compiler will output the same error message.\n    private T8255968_5_Test(int[] x) {}\n}\n");
        checkCompile(true, "T8255968_5.out", "-XDrawDiagnostics", "T8255968_5.java");
    }
}
