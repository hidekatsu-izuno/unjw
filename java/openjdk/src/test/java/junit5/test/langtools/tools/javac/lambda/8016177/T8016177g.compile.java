// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/8016177/T8016177g.java
class Compile88750337c177Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/8016177");
        fixture("T8016177g.out",
                "T8016177g.java:34:14: compiler.err.cant.apply.symbol: kindname.method, print, java.lang.String, Test.Person, kindname.class, Test, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.incompatible.bounds: R, (compiler.misc.upper.bounds: java.lang.String,java.lang.Object), (compiler.misc.lower.bounds: Test.Person)))\nT8016177g.java:35:20: compiler.err.cant.apply.symbol: kindname.method, abs, int, java.lang.Double, kindname.class, Test, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inferred.do.not.conform.to.upper.bounds: java.lang.Double, java.lang.Integer,java.lang.Object))\n2 errors\n");
        fixture("T8016177g.java",
                "\n\n\n\n\n\n\n\nclass Test {\n\n    interface Function<X, Y> {\n        Y m(X x);\n    }\n\n    interface Box<T> {\n        T get();\n        <R> R map(Function<T,R> f);\n    }\n\n    static class Person {\n        Person(String name) { }\n    }\n\n    void print(Object arg) { }\n    void print(String arg) { }\n\n    int abs(int a) { return 0; }\n    long abs(long a) { return 0; }\n    float abs(float a) { return 0; }\n    double abs(double a) { return 0; }\n\n    void test() {\n        Box<String> b = null;\n        print(b.map(s -> new Person(s)));\n        int i = abs(b.map(s -> Double.valueOf(s)));\n    }\n}\n");
        checkCompile(true, "T8016177g.out", "-XDrawDiagnostics", "T8016177g.java");
    }
}
