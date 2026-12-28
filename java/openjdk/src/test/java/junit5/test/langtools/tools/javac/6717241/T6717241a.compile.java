// OpenJDK 25 compiler fixture: test/langtools/tools/javac/6717241/T6717241a.java
class Compilef9bc3d5fcaf9Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/6717241");
        fixture("T6717241a.out",
                "T6717241a.java:13:21: compiler.err.cant.resolve.location: kindname.variable, v, , , (compiler.misc.location.1: kindname.variable, x, X)\nT6717241a.java:15:10: compiler.err.cant.resolve.location.args: kindname.method, m1, , int,java.lang.String, (compiler.misc.location.1: kindname.variable, x, X)\nT6717241a.java:17:10: compiler.err.cant.resolve.location.args.params: kindname.method, m2, java.lang.Integer,java.lang.Double, int,java.lang.String, (compiler.misc.location.1: kindname.variable, x, X)\n3 errors\n");
        fixture("T6717241a.java",
                "\n\n\n\n\n\n\n\nclass T6717241a<X extends Object & java.io.Serializable> {\n    X x;\n    void test() {\n        //this will generate a 'cant.resolve'\n        Object o = x.v;\n        //this will generate a 'cant.resolve.args'\n        x.m1(1, \"\");\n        //this will generate a 'cant.resolve.args.params'\n        x.<Integer,Double>m2(1, \"\");\n    }\n}\n");
        checkCompile(true, "T6717241a.out", "-XDrawDiagnostics", "T6717241a.java");
    }
}
