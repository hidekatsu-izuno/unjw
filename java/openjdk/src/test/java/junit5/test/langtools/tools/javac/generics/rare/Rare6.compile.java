// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/rare/Rare6.java
class Compileb439563ede9aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/rare");
        fixture("Rare6.out",
                "Rare6.java:19:13: compiler.err.non-static.cant.be.ref: kindname.class, rare6.A.B\n1 error\n");
        fixture("Rare6.java",
                "\n\n\n\n\n\n\n\n\npackage rare6;\n\nclass A<T> {\n    class B<U> {\n        T t;\n    }\n\n    static class C {\n        {\n            B b = null; // static error\n            // b.t = \"foo\";\n        }\n    }\n}\n");
        checkCompile(true, "Rare6.out", "-XDrawDiagnostics", "Rare6.java");
    }
}
