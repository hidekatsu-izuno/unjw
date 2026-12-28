// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/syntax/6318240/BarNeg2.java
class Compile03aeff65878aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/syntax/6318240");
        fixture("BarNeg2.out",
                "BarNeg2.java:9:45: compiler.err.generic.array.creation\n1 error\n");
        fixture("BarNeg2.java",
                "\n\n\n\n\n\n\nclass BarNeg2<T> {\n    BarNeg2<?>.Inner<?>.InnerMost[] array = new BarNeg2<Object>.Inner<?>.InnerMost[10];\n    class Inner<S> {\n        class InnerMost {\n        }\n    }\n}\n");
        checkCompile(true, "BarNeg2.out", "-XDrawDiagnostics", "BarNeg2.java");
    }
}
