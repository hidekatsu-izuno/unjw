// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/rare/Rare7.java
class Compile64313c51718bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/rare");
        fixture("Rare7.out",
                "Rare7.java:19:13: compiler.err.non-static.cant.be.ref: kindname.class, rare7.A.B\n1 error\n");
        fixture("Rare7.java",
                "\n\n\n\n\n\n\n\n\npackage rare7;\n\nclass A<T> {\n    class B<U> {\n        T t;\n    }\n\n    static class C {\n        {\n            B<String> b = null;\n        }\n    }\n}\n");
        checkCompile(true, "Rare7.out", "-XDrawDiagnostics", "Rare7.java");
    }
}
