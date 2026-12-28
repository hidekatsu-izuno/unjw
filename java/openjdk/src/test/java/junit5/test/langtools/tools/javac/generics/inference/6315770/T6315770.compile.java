// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/6315770/T6315770.java
class Compileae980e849128Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/6315770");
        fixture("T6315770.out",
                "T6315770.java:16:42: compiler.err.prob.found.req: (compiler.misc.incompatible.upper.bounds: T, java.lang.String,java.lang.Integer,java.lang.Runnable)\nT6315770.java:17:40: compiler.err.prob.found.req: (compiler.misc.incompatible.bounds: T, (compiler.misc.upper.bounds: java.lang.Integer,java.lang.Runnable), (compiler.misc.lower.bounds: java.lang.String))\n2 errors\n");
        fixture("T6315770.java",
                "\n\n\n\n\n\n\n\n\nclass T6315770<V> {\n    <T extends Integer & Runnable> T6315770<T> m() {\n        return null;\n    }\n    void test() {\n        T6315770<?> c1 = m();\n        T6315770<? extends String> c2 = m();\n        T6315770<? super String> c3 = m();\n    }\n}\n");
        checkCompile(true, "T6315770.out", "T6315770.java", "-XDrawDiagnostics");
    }
}
