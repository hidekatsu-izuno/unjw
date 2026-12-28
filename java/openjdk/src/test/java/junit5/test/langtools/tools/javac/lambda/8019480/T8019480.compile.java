// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/8019480/T8019480.java
class Compile4c27f3537fb4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/8019480");
        fixture("T8019480.out",
                "T8019480.java:21:34: compiler.err.cant.apply.symbols: kindname.method, add, java.lang.Object,{(compiler.misc.inapplicable.method: kindname.method, java.util.List, add(U), (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: java.lang.Object, U))),(compiler.misc.inapplicable.method: kindname.method, java.util.List, add(int,U), (compiler.misc.arg.length.mismatch))}\nT8019480.java:21:46: compiler.err.report.access: clone(), protected, java.lang.Object\n2 errors\n");
        fixture("T8019480.java",
                "\n\n\n\n\n\n\nimport java.util.*;\n\nclass T8019480<U> {\n    interface Predicate<T> {\n       void m(T t);\n    }\n\n    interface Stream<T> {\n       void forEach(Predicate<T> pt);\n    }\n\n    void test(U current, Stream<U> stream) {\n        List<U> list3 = new ArrayList<>();\n        stream.forEach(i -> list3.add(current.clone()));\n    }\n}\n");
        checkCompile(true, "T8019480.out", "-XDrawDiagnostics", "T8019480.java");
    }
}
