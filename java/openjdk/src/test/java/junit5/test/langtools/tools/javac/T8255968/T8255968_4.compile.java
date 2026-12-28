// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8255968/T8255968_4.java
class Compile8221737b89cfTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8255968");
        fixture("T8255968_4.out",
                "T8255968_4.java:9:25: compiler.err.cant.apply.symbols: kindname.constructor, T8255968_4_Test, int,{(compiler.misc.inapplicable.method: kindname.constructor, T8255968_4_Test, T8255968_4_Test(int), (compiler.misc.report.access: T8255968_4_Test(int), private, T8255968_4_Test)),(compiler.misc.inapplicable.method: kindname.constructor, T8255968_4_Test, T8255968_4_Test(java.lang.String), (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: int, java.lang.String)))}\n1 error\n");
        fixture("T8255968_4.java",
                "\n\n\n\n\n\n\nclass T8255968_4 {\n    T8255968_4_Test c = new T8255968_4_Test(0);\n}\n\nclass T8255968_4_Test {\n    T8255968_4_Test(String x) {}  // If this method is private, compiler will output the same error message.\n    private T8255968_4_Test(int x) {}  // This method is at the end.\n}\n");
        checkCompile(true, "T8255968_4.out", "-XDrawDiagnostics", "T8255968_4.java");
    }
}
