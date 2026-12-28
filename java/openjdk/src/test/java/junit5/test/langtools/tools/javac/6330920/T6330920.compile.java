// OpenJDK 25 compiler fixture: test/langtools/tools/javac/6330920/T6330920.java
class Compile440f8d9f185cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/6330920");
        fixture("T6330920.out",
                "T6330920.java:11:22: compiler.err.cant.resolve.location: kindname.class, T6330920Missing, , , (compiler.misc.location: kindname.class, T6330920, null)\n1 error\n");
        fixture("T6330920.java",
                "\n\n\n\n\n\n\n\npublic class T6330920 {\n    public void test(T6330920 x) {}\n    public void test(T6330920Missing x) {}\n}\n");
        checkCompile(true, "T6330920.out", "-XDrawDiagnostics", "T6330920.java");
    }
}
