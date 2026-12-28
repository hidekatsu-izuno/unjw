// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8255968/T8255968_2.java
class Compile249a7e2f0807Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8255968");
        fixture("T8255968_2.out",
                "T8255968_2.java:9:25: compiler.err.cant.apply.symbol: kindname.constructor, T8255968_2_Test, java.lang.String, int, kindname.class, T8255968_2_Test, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: int, java.lang.String))\n1 error\n");
        fixture("T8255968_2.java",
                "\n\n\n\n\n\n\nclass T8255968_2 {\n    T8255968_2_Test c = new T8255968_2_Test(0);\n}\n\nclass T8255968_2_Test {\n    T8255968_2_Test(String x) {}  // If this method is private, compiler will output the same error message.\n}\n");
        checkCompile(true, "T8255968_2.out", "-XDrawDiagnostics", "T8255968_2.java");
    }
}
