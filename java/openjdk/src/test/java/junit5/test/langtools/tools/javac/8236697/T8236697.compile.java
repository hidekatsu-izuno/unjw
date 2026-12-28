// OpenJDK 25 compiler fixture: test/langtools/tools/javac/8236697/T8236697.java
class Compile898dc0f7f5eeTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/8236697");
        fixture("T8236697.out",
                "T8236697.java:10:19: compiler.err.override.incompatible.ret: (compiler.misc.clashes.with: iterator(), T8236697, iterator(), java.lang.Iterable), Cyclic, java.util.Iterator\n1 error");
        fixture("T8236697.java",
                "\n\n\n\n\n\n\ninterface T8236697 extends Iterable {\n\n    public Cyclic iterator();\n\n}\n");
        checkCompile(true, "T8236697.out", "-XDrawDiagnostics", "T8236697.java");
    }
}
