// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6677785/T6677785.java
class Compile1d25dd91d4ffTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6677785");
        fixture("T6677785.out",
                "T6677785.java:8:23: compiler.err.cyclic.inheritance: E\n1 error\n");
        fixture("T6677785.java",
                "\n\n\n\n\n\n\npublic class T6677785<E extends T, T extends E> {\n     T6677785() {}\n     T6677785(E e) {}\n     T6677785(E e, T t) {}\n}\n");
        checkCompile(true, "T6677785.out", "-XDrawDiagnostics", "T6677785.java");
    }
}
