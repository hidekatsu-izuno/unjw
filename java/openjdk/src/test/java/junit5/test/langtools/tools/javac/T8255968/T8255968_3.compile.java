// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8255968/T8255968_3.java
class Compilef9ef3bddd805Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8255968");
        fixture("T8255968_3.out",
                "T8255968_3.java:9:25: compiler.err.cant.apply.symbols: kindname.constructor, T8255968_3_Test, int,{(compiler.misc.inapplicable.method: kindname.constructor, T8255968_3_Test, T8255968_3_Test(int), (compiler.misc.report.access: T8255968_3_Test(int), private, T8255968_3_Test)),(compiler.misc.inapplicable.method: kindname.constructor, T8255968_3_Test, T8255968_3_Test(java.lang.String), (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: int, java.lang.String)))}\n1 error\n");
        fixture("T8255968_3.java",
                "\n\n\n\n\n\n\nclass T8255968_3 {\n    T8255968_3_Test c = new T8255968_3_Test(0);\n}\n\nclass T8255968_3_Test {\n    private T8255968_3_Test(int x) {}  // This method is not at the end.\n    T8255968_3_Test(String x) {}  // If this method is private, compiler will output the same error message.\n}\n");
        checkCompile(true, "T8255968_3.out", "-XDrawDiagnostics", "T8255968_3.java");
    }
}
