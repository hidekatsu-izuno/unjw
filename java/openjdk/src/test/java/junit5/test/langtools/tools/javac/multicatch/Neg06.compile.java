// OpenJDK 25 compiler fixture: test/langtools/tools/javac/multicatch/Neg06.java
class Compileff68431463f3Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/multicatch");
        fixture("Neg06.out",
                "Neg06.java:14:16: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.String, java.lang.Throwable)\nNeg06.java:14:25: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.Integer, java.lang.Throwable)\n2 errors\n");
        fixture("Neg06.java",
                "\n\n\n\n\n\n\n\n\n\nclass Neg06 {\n    void test() {\n        try { }\n        catch (String | Integer s) {}\n    }\n}\n");
        checkCompile(true, "Neg06.out", "-XDrawDiagnostics", "Neg06.java");
    }
}
