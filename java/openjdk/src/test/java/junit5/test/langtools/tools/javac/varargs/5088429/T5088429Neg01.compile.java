// OpenJDK 25 compiler fixture: test/langtools/tools/javac/varargs/5088429/T5088429Neg01.java
class Compile33a950138c50Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/varargs/5088429");
        fixture("T5088429Neg01.out",
                "T5088429Neg01.java:19:9: compiler.err.ref.ambiguous: T5088429Neg01, kindname.constructor, T5088429Neg01(T5088429Neg01.A...), T5088429Neg01, kindname.constructor, T5088429Neg01(T5088429Neg01.A,T5088429Neg01.A...), T5088429Neg01\n1 error\n");
        fixture("T5088429Neg01.java",
                "\n\n\n\n\n\n\n\n\n\nclass T5088429Neg01 {\n    interface A {}\n    interface B extends A {}\n\n    T5088429Neg01(A... args) {}\n    T5088429Neg01(A a, A... args) {}\n\n    void test(B b) {\n        new T5088429Neg01(b);\n    }\n}\n");
        checkCompile(true, "T5088429Neg01.out", "-XDrawDiagnostics", "T5088429Neg01.java");
    }
}
