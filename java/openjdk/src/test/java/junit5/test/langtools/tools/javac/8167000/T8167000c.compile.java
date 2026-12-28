// OpenJDK 25 compiler fixture: test/langtools/tools/javac/8167000/T8167000c.java
class Compile4416eb32d72dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/8167000");
        fixture("T8167000c.out",
                "T8167000c.java:19:27: compiler.err.unreported.exception.need.to.catch.or.throw: java.lang.Throwable\n- compiler.note.unchecked.filename: T8167000c.java\n- compiler.note.unchecked.recompile\n1 error\n");
        fixture("T8167000c.java",
                "\n\n\n\n\n\npublic class T8167000c<X extends Throwable> {\n    interface A {\n        Integer m() throws Throwable;\n    }\n\n    interface B<X extends Throwable> {\n        Object m() throws X;\n    }\n\n    interface E<T extends Throwable> extends A, B<T> { }\n\n    void test() {\n        E<X> ex = () -> { throw new Throwable(); };\n    }\n}\n");
        checkCompile(true, "T8167000c.out", "-XDrawDiagnostics", "T8167000c.java");
    }
}
