// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/typevars/6968793/T6968793.java
class Compilef8e9aac15354Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/typevars/6968793");
        fixture("T6968793.out",
                "T6968793.java:10:14: compiler.err.not.within.bounds: java.lang.Object, X\nT6968793.java:10:22: compiler.err.not.within.bounds: java.lang.Object, Y\nT6968793.java:10:30: compiler.err.not.within.bounds: java.lang.Object, Z\n3 errors\n");
        fixture("T6968793.java",
                "\n\n\n\n\n\n\n\nclass T6968793<X extends Number, Y extends X, Z extends Object & Comparable<Y>> {\n    T6968793<Object, Object, Object> o;\n}\n");
        checkCompile(true, "T6968793.out", "-XDrawDiagnostics", "T6968793.java");
    }
}
