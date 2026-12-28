// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MostSpecific12.java
class Compilef5602c8a347eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MostSpecific12.out",
                "MostSpecific12.java:25:9: compiler.err.ref.ambiguous: m3, kindname.method, <T>m3(MostSpecific12.I<T>), MostSpecific12, kindname.method, <T>m3(MostSpecific12.J<T>), MostSpecific12\nMostSpecific12.java:29:9: compiler.err.ref.ambiguous: m3, kindname.method, <T>m3(MostSpecific12.I<T>), MostSpecific12, kindname.method, <T>m3(MostSpecific12.J<T>), MostSpecific12\nMostSpecific12.java:33:9: compiler.err.ref.ambiguous: m3, kindname.method, <T>m3(MostSpecific12.I<T>), MostSpecific12, kindname.method, <T>m3(MostSpecific12.J<T>), MostSpecific12\n3 errors\n");
        fixture("MostSpecific12.java",
                "\n\n\n\n\n\nclass MostSpecific12 {\n\n    interface I<T> { void take(T arg1, String arg2); }\n    interface J<T> { void take(String arg1, T arg2); }\n    interface K { void take(String arg1, String arg2); }\n\n    <T> void m1(I<T> arg) {}\n    void m1(K arg) {}\n\n    <T> void m2(J<T> arg) {}\n    <T> void m2(K arg) {}\n\n    <T> void m3(I<T> arg) {}\n    <T> void m3(J<T> arg) {}\n\n    void test() {\n        m1((String s1, String s2) -> {}); // ok\n        m2((String s1, String s2) -> {}); // ok\n        m3((String s1, String s2) -> {}); // error\n\n        m1(this::referencedMethod); // ok\n        m2(this::referencedMethod); // ok\n        m3(this::referencedMethod); // error\n\n        m1(String::compareTo); // ok\n        m2(String::compareTo); // ok\n        m3(String::compareTo); // error\n    }\n\n    void referencedMethod(String s1, String s2) {}\n\n}\n");
        checkCompile(true, "MostSpecific12.out", "-XDrawDiagnostics", "MostSpecific12.java");
    }
}
