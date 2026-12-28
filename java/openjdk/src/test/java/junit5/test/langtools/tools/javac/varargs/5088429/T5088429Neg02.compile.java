// OpenJDK 25 compiler fixture: test/langtools/tools/javac/varargs/5088429/T5088429Neg02.java
class Compile8014d531b4d0Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/varargs/5088429");
        fixture("T5088429Neg02.out",
                "T5088429Neg02.java:19:9: compiler.err.ref.ambiguous: m, kindname.method, m(T5088429Neg02.A...), T5088429Neg02, kindname.method, m(T5088429Neg02.A,T5088429Neg02.A...), T5088429Neg02\n1 error\n");
        fixture("T5088429Neg02.java",
                "\n\n\n\n\n\n\n\n\n\nclass T5088429Neg02 {\n    interface A {}\n    interface B extends A {}\n\n    void m(A... args) {}\n    void m(A a, A... args) {}\n\n    void test(B b) {\n        m(b);\n    }\n}\n");
        checkCompile(true, "T5088429Neg02.out", "-XDrawDiagnostics", "T5088429Neg02.java");
    }
}
