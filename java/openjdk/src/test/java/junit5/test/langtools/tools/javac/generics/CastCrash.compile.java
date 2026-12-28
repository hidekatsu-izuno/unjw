// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/CastCrash.java
class Compile730b57879d43Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("CastCrash.out",
                "CastCrash.java:19:22: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: cast.crash.LI, cast.crash.SN)\n1 error\n");
        fixture("CastCrash.java",
                "\n\n\n\n\n\n\n\n\npackage cast.crash;\n\nimport java.util.*;\n\ninterface SN extends Set<Number>{}\ninterface LI extends List<Integer>{}\n\nclass CastCrash {\n    void f(LI l) {\n        SN sn = (SN) l;\n    }\n}\n");
        checkCompile(true, "CastCrash.out", "-XDrawDiagnostics", "CastCrash.java");
    }
}
