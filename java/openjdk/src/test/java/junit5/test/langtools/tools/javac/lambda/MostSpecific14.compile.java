// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MostSpecific14.java
class Compile86b17cb49878Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MostSpecific14.out",
                "MostSpecific14.java:24:9: compiler.err.ref.ambiguous: m2, kindname.method, m2(MostSpecific14.Factory<MostSpecific14.Factory<java.lang.Number>>), MostSpecific14, kindname.method, m2(MostSpecific14.ToToNumber), MostSpecific14\nMostSpecific14.java:28:9: compiler.err.ref.ambiguous: m2, kindname.method, m2(MostSpecific14.Factory<MostSpecific14.Factory<java.lang.Number>>), MostSpecific14, kindname.method, m2(MostSpecific14.ToToNumber), MostSpecific14\n2 errors\n");
        fixture("MostSpecific14.java",
                "\n\n\n\n\n\nclass MostSpecific14 {\n    interface ToNumber { Number get(); }\n    interface ToToNumber { ToNumber get(); }\n    interface Factory<T> { T get(); }\n\n    void m1(Factory<Factory<Object>> f) {}\n    void m1(ToToNumber f) {}\n\n    void m2(Factory<Factory<Number>> f) {}\n    void m2(ToToNumber f) {}\n\n    void m3(Factory<Factory<Integer>> f) {}\n    void m3(ToToNumber f) {}\n\n\n    void test() {\n        m1(() -> () -> 23); // ok: choose ToToNumber\n        m2(() -> () -> 23); // error: ambiguous\n        m3(() -> () -> 23); // ok: choose Factory<Factory<Integer>>\n\n        m1(() -> this::getInteger); // ok: choose ToToNumber\n        m2(() -> this::getInteger); // error: ambiguous\n        m3(() -> this::getInteger); // ok: choose Factory<Factory<Integer>>\n    }\n\n    Integer getInteger() { return 23; }\n}");
        checkCompile(true, "MostSpecific14.out", "-XDrawDiagnostics", "MostSpecific14.java");
    }
}
