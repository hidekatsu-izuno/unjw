// OpenJDK 25 compiler fixture: test/langtools/tools/javac/varargs/6569633/T6569633.java
class Compile652d122e49f9Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/varargs/6569633");
        fixture("T6569633.out",
                "T6569633.java:10:27: compiler.err.varargs.and.old.array.syntax\nT6569633.java:12:29: compiler.err.varargs.and.old.array.syntax\n2 errors\n");
        fixture("T6569633.java",
                "\n\n\n\n\n\n\n\nclass T6569633 {\n    void  m1 (Integer... i[]) { }\n    void  m2 (Integer[]... i) { }\n    void  m3 (Integer[]... i[]) { }\n}\n");
        checkCompile(true, "T6569633.out", "-XDrawDiagnostics", "T6569633.java");
    }
}
