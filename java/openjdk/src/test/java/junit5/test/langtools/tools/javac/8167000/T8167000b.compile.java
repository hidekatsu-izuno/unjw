// OpenJDK 25 compiler fixture: test/langtools/tools/javac/8167000/T8167000b.java
class Compile5c3ab2334a25Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/8167000");
        fixture("T8167000b.out",
                "T8167000b.java:18:26: compiler.err.unreported.exception.need.to.catch.or.throw: T\n1 error\n");
        fixture("T8167000b.java",
                "\n\n\n\n\n\npublic class T8167000b {\n    interface A {\n        Integer m() throws Throwable;\n    }\n\n    interface B<X extends Throwable> {\n        Object m() throws X;\n    }\n\n    static abstract class E<T extends Throwable> implements A, B<T> {\n        void test() {\n            Integer l = m(); //error: unhandled T\n        }\n    }\n}\n");
        checkCompile(true, "T8167000b.out", "-XDrawDiagnostics", "T8167000b.java");
    }
}
