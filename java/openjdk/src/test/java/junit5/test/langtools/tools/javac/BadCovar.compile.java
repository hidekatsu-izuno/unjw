// OpenJDK 25 compiler fixture: test/langtools/tools/javac/BadCovar.java
class Compile74cf78f82400Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("BadCovar.out",
                "BadCovar.java:22:10: compiler.err.types.incompatible: bad.covar.B, bad.covar.A, (compiler.misc.incompatible.diff.ret: f, )\n1 error\n");
        fixture("BadCovar.java",
                "\n\n\n\n\n\n\n\n\npackage bad.covar;\n\nimport java.util.*;\n\ninterface A{\n        List<? extends A> f();\n}\n\ninterface B{\n        List<? extends B> f();\n}\n\nabstract class C implements A, B {} // should give error\n");
        checkCompile(true, "BadCovar.out", "-XDrawDiagnostics", "BadCovar.java");
    }
}
