// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8255968/T8255968_11.java
class Compile4a034a76692bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8255968");
        fixture("T8255968_11.out",
                "T8255968_11.java:9:41: compiler.err.prob.found.req: (compiler.misc.invalid.mref: kindname.constructor, (compiler.misc.cant.apply.symbol: kindname.constructor, T8255968_11_Test, java.lang.String, int, kindname.class, T8255968_11_Test, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: int, java.lang.String))))\n1 error\n");
        fixture("T8255968_11.java",
                "\n\n\n\n\n\n\nclass T8255968_11 {\n    T8255968_11_TestMethodReference c = T8255968_11_Test::new;\n}\n\ninterface T8255968_11_TestMethodReference {\n    T8255968_11_Test create(int x);\n}\n\nclass T8255968_11_Test {\n    T8255968_11_Test(String x) {}  // If this method is private, compiler will output the same error message.\n}\n");
        checkCompile(true, "T8255968_11.out", "-XDrawDiagnostics", "T8255968_11.java");
    }
}
