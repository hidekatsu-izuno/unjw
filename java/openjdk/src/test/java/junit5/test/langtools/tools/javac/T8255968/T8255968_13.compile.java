// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8255968/T8255968_13.java
class Compile30049b9ba20bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8255968");
        fixture("T8255968_13.out",
                "T8255968_13.java:9:41: compiler.err.prob.found.req: (compiler.misc.invalid.mref: kindname.constructor, (compiler.misc.cant.apply.symbols: kindname.constructor, T8255968_13_Test, int,{(compiler.misc.inapplicable.method: kindname.constructor, T8255968_13_Test, T8255968_13_Test(int), (compiler.misc.report.access: T8255968_13_Test(int), private, T8255968_13_Test)),(compiler.misc.inapplicable.method: kindname.constructor, T8255968_13_Test, T8255968_13_Test(java.lang.String), (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: int, java.lang.String)))}))\n1 error\n");
        fixture("T8255968_13.java",
                "\n\n\n\n\n\n\nclass T8255968_13 {\n    T8255968_13_TestMethodReference c = T8255968_13_Test::new;\n}\n\ninterface T8255968_13_TestMethodReference {\n    T8255968_13_Test create(int x);\n}\n\nclass T8255968_13_Test {\n    T8255968_13_Test(String x) {}  // If this method is private, compiler will output the same error message.\n    private T8255968_13_Test(int x) {}  // This method is at the end.\n}\n");
        checkCompile(true, "T8255968_13.out", "-XDrawDiagnostics", "T8255968_13.java");
    }
}
