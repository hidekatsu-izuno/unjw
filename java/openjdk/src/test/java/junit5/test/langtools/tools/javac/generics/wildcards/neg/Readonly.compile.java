// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/wildcards/neg/Readonly.java
class Compile64d3fb938ecfTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/wildcards/neg");
        fixture("Readonly.out",
                "Readonly.java:15:10: compiler.err.cant.apply.symbol: kindname.method, put, Err<compiler.misc.type.captureof: 1, ? extends java.lang.String>, Err<compiler.misc.type.captureof: 2, ? extends java.lang.String>, kindname.class, Err<T>, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: Err<compiler.misc.type.captureof: 3, ? extends java.lang.String>, Err<compiler.misc.type.captureof: 1, ? extends java.lang.String>))\n1 error\n");
        fixture("Readonly.java",
                "\n\n\n\n\n\n\n\n\nclass Err<T> {\n    Err<T> get() { return null; }\n    void put(Err<T> t) {}\n\n    static void f(Err<? extends String> e) {\n        e.put(e.get());\n    }\n}\n");
        checkCompile(true, "Readonly.out", "-XDrawDiagnostics", "Readonly.java");
    }
}
