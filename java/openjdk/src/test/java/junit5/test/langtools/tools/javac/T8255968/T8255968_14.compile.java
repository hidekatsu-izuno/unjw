// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8255968/T8255968_14.java
class Compilef9ccaa3f267dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8255968");
        fixture("T8255968_14.out",
                "T8255968_14.java:9:41: compiler.err.prob.found.req: (compiler.misc.invalid.mref: kindname.constructor, (compiler.misc.cant.apply.symbols: kindname.constructor, T8255968_14_Test, int,{(compiler.misc.inapplicable.method: kindname.constructor, T8255968_14_Test, T8255968_14_Test(int), (compiler.misc.report.access: T8255968_14_Test(int), private, T8255968_14_Test)),(compiler.misc.inapplicable.method: kindname.constructor, T8255968_14_Test, T8255968_14_Test(java.lang.String), (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: int, java.lang.String))),(compiler.misc.inapplicable.method: kindname.constructor, T8255968_14_Test, T8255968_14_Test(int[]), (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: int, int[])))}))\n1 error\n");
        fixture("T8255968_14.java",
                "\n\n\n\n\n\n\nclass T8255968_14 {\n    T8255968_14_TestMethodReference c = T8255968_14_Test::new;\n}\n\ninterface T8255968_14_TestMethodReference {\n    T8255968_14_Test create(int x);\n}\n\nclass T8255968_14_Test {\n    private T8255968_14_Test(int x) {}  // This method is not at the end.\n    T8255968_14_Test(String x) {}  // If this method is private, compiler will output the same error message.\n    private T8255968_14_Test(int[] x) {}\n}\n");
        checkCompile(true, "T8255968_14.out", "-XDrawDiagnostics", "T8255968_14.java");
    }
}
