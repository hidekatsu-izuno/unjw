// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/typevars/6569404/T6569404b.java
class Compilea62e367c025dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/typevars/6569404");
        fixture("T6569404b.out",
                "T6569404b.java:13:48: compiler.err.type.var.cant.be.deref\n1 error\n");
        fixture("T6569404b.java",
                "\n\n\n\n\n\n\n\nclass T6569404b {\n\n    static class A<X> {}\n\n    static class B<T extends Outer> extends A<T.Inner> {}\n\n    static class Outer {\n        public class Inner {}\n    }\n}\n");
        checkCompile(true, "T6569404b.out", "T6569404b.java", "-XDrawDiagnostics");
    }
}
