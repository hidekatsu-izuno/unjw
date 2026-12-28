// OpenJDK 25 compiler fixture: test/langtools/tools/javac/6717241/T6717241b.java
class Compile40122df12603Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/6717241");
        fixture("T6717241b.out",
                "T6717241b.java:12:20: compiler.err.cant.resolve.location: kindname.variable, v, , , (compiler.misc.location: kindname.class, T6717241b, null)\nT6717241b.java:14:9: compiler.err.cant.resolve.location.args: kindname.method, m1, , int,java.lang.String, (compiler.misc.location: kindname.class, T6717241b, null)\nT6717241b.java:16:18: compiler.err.cant.resolve.location.args.params: kindname.method, m2, java.lang.Integer,java.lang.Double, int,java.lang.String, (compiler.misc.location: kindname.class, T6717241b, null)\n3 errors\n");
        fixture("T6717241b.java",
                "\n\n\n\n\n\n\n\nclass T6717241b {\n    void test() {\n        //this will generate a 'cant.resolve.location'\n        Object o = v;\n        //this will generate a 'cant.resolve.location.args'\n        m1(1, \"\");\n        //this will generate a 'cant.resolve.location.args.params'\n        T6717241b.<Integer,Double>m2(1, \"\");\n    }\n}\n");
        checkCompile(true, "T6717241b.out", "-XDrawDiagnostics", "T6717241b.java");
    }
}
