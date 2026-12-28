// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/CaptureLowerBound.java
class Compilebb5da6d611d5Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference");
        fixture("CaptureLowerBound.java",
                "\n\n\n\n\n\n\npublic class CaptureLowerBound {\n\n    interface I<X1,X2> {}\n    static class C<T> implements I<T,T> {}\n\n    <X> void m(I<? extends X, X> arg) {}\n\n    void test(C<?> arg) {\n      m(arg);\n    }\n\n}\n");
        checkCompile(false, null, "CaptureLowerBound.java");
    }
}
