// OpenJDK 25 compiler fixture: test/langtools/tools/javac/capture/Martin.java
class Compile96d9f15edde0Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/capture");
        fixture("Martin.out",
                "Martin.java:15:11: compiler.err.cant.apply.symbols: kindname.method, addAll, java.util.List<compiler.misc.type.captureof: 1, ?>,{(compiler.misc.inapplicable.method: kindname.method, java.util.List, addAll(java.util.Collection<? extends compiler.misc.type.captureof: 2, ?>), (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: java.util.List<compiler.misc.type.captureof: 1, ?>, java.util.Collection<? extends compiler.misc.type.captureof: 2, ?>))),(compiler.misc.inapplicable.method: kindname.method, java.util.List, addAll(int,java.util.Collection<? extends compiler.misc.type.captureof: 2, ?>), (compiler.misc.arg.length.mismatch))}\n1 error\n");
        fixture("Martin.java",
                "\n\n\n\n\n\n\n\nimport java.util.List;\n\npublic class Martin {\n    public static void meth() {\n        List<?> x1 = null;\n        List<?> x2 = null;\n        x1.addAll(x2);\n    }\n}\n");
        checkCompile(true, "Martin.out", "-XDrawDiagnostics", "Martin.java");
    }
}
