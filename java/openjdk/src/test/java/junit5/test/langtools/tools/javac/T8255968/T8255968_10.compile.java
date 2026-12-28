// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8255968/T8255968_10.java
class Compileab6970b1fb58Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8255968");
        fixture("T8255968_10.out",
                "T8255968_10.java:9:41: compiler.err.prob.found.req: (compiler.misc.invalid.mref: kindname.constructor, (compiler.misc.report.access: T8255968_10_Test(int), private, T8255968_10_Test))\n1 error\n");
        fixture("T8255968_10.java",
                "\n\n\n\n\n\n\nclass T8255968_10 {\n    T8255968_10_TestMethodReference c = T8255968_10_Test::new;\n}\n\ninterface T8255968_10_TestMethodReference {\n    T8255968_10_Test create(int x);\n}\n\nclass T8255968_10_Test {\n    private T8255968_10_Test(int x) {}\n}\n");
        checkCompile(true, "T8255968_10.out", "-XDrawDiagnostics", "T8255968_10.java");
    }
}
