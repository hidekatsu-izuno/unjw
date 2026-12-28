// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/syntax/6318240/BarNeg1.java
class Compile6b1eb3dee280Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/syntax/6318240");
        fixture("BarNeg1.out",
                "BarNeg1.java:9:45: compiler.err.generic.array.creation\n1 error\n");
        fixture("BarNeg1.java",
                "\n\n\n\n\n\n\nclass BarNeg1<T> {\n    BarNeg1<?>.Inner<?>.InnerMost[] array = new BarNeg1<?>.Inner<Object>.InnerMost[10];\n    class Inner<S> {\n        class InnerMost {\n        }\n    }\n}\n");
        checkCompile(true, "BarNeg1.out", "-XDrawDiagnostics", "BarNeg1.java");
    }
}
