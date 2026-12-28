// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/diamond/neg/Neg10.java
class Compile52be470d94b1Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/diamond/neg");
        fixture("Neg10.java",
                "\n\n\n\n\n\n\n\n\nclass Neg10 {\n    static class Foo<X> {\n        Foo(X x) {}\n    }\n\n    Foo<Number> fw = new Foo<>(1);\n}\n");
        checkCompile(false, null, "Neg10.java", "-XDrawDiagnostics");
    }
}
