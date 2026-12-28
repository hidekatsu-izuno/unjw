// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8255968/T8255968_12.java
class Compilee35648294c42Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8255968");
        fixture("T8255968_12.out",
                "T8255968_12.java:9:41: compiler.err.prob.found.req: (compiler.misc.invalid.mref: kindname.constructor, (compiler.misc.cant.apply.symbols: kindname.constructor, T8255968_12_Test, int,{(compiler.misc.inapplicable.method: kindname.constructor, T8255968_12_Test, T8255968_12_Test(int), (compiler.misc.report.access: T8255968_12_Test(int), private, T8255968_12_Test)),(compiler.misc.inapplicable.method: kindname.constructor, T8255968_12_Test, T8255968_12_Test(java.lang.String), (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: int, java.lang.String)))}))\n1 error\n");
        fixture("T8255968_12.java",
                "\n\n\n\n\n\n\nclass T8255968_12 {\n    T8255968_12_TestMethodReference c = T8255968_12_Test::new;\n}\n\ninterface T8255968_12_TestMethodReference {\n    T8255968_12_Test create(int x);\n}\n\nclass T8255968_12_Test {\n    private T8255968_12_Test(int x) {}  // This method is not at the end.\n    T8255968_12_Test(String x) {}  // If this method is private, compiler will output the same error message.\n}\n");
        checkCompile(true, "T8255968_12.out", "-XDrawDiagnostics", "T8255968_12.java");
    }
}
