// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/diamond/neg/Neg12.java
class Compileb3c75a09d0dbTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/diamond/neg");
        fixture("Neg12.out",
                "Neg12.java:25:24: compiler.err.cant.apply.diamond.1: (compiler.misc.diamond: Neg12.Foo), (compiler.misc.diamond.invalid.arg: Neg12.Foo<compiler.misc.type.captureof: 1, ? extends java.lang.Integer>, (compiler.misc.diamond: Neg12.Foo))\nNeg12.java:28:38: compiler.err.cant.apply.diamond.1: (compiler.misc.diamond: Neg12.DoubleFoo), (compiler.misc.diamond.invalid.args: Neg12.Foo<compiler.misc.type.captureof: 1, ? extends java.lang.Integer>,Neg12.Foo<compiler.misc.type.captureof: 2, ? extends java.lang.Double>, (compiler.misc.diamond: Neg12.DoubleFoo))\nNeg12.java:31:40: compiler.err.cant.apply.diamond.1: (compiler.misc.diamond: Neg12.TripleFoo), (compiler.misc.diamond.invalid.args: Neg12.Foo<compiler.misc.type.captureof: 1, ? extends java.lang.Integer>,Neg12.Foo<compiler.misc.type.captureof: 2, ? extends java.lang.Double>, (compiler.misc.diamond: Neg12.TripleFoo))\n3 errors\n");
        fixture("Neg12.java",
                "\n\n\n\n\n\n\n\n\n\n class Neg12 {\n    static class Foo<X> {\n        Foo(X x) {  }\n    }\n\n    static class DoubleFoo<X,Y> {\n        DoubleFoo(X x,Y y) {  }\n    }\n\n    static class TripleFoo<X,Y,Z> {\n        TripleFoo(X x,Y y,Z z) {  }\n    }\n\n    Foo<? extends Integer> fi = new Foo<>(1);\n    Foo<?> fw = new Foo<>(fi) {}; // Error.\n    Foo<?> fw1 = new Foo<>(fi); // OK.\n    Foo<? extends Double> fd = new Foo<>(3.0);\n    DoubleFoo<?,?> dw = new DoubleFoo<>(fi,fd) {}; // Error.\n    DoubleFoo<?,?> dw1 = new DoubleFoo<>(fi,fd); // OK.\n    Foo<String> fs = new Foo<>(\"one\");\n    TripleFoo<?,?,?> tw = new TripleFoo<>(fi,fd,fs) {}; // Error.\n    TripleFoo<?,?,?> tw1 = new TripleFoo<>(fi,fd,fs); // OK.\n }\n");
        checkCompile(true, "Neg12.out", "Neg12.java", "-XDrawDiagnostics");
    }
}
