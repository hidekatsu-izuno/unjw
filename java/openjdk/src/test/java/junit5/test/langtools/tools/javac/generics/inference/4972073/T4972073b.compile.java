// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/4972073/T4972073b.java
class Compile33d79a3bf480Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/4972073");
        fixture("T4972073b.out",
                "T4972073b.java:18:68: compiler.err.repeated.interface\n1 error\n");
        fixture("T4972073b.java",
                "\n\n\n\n\n\n\npublic class T4972073b {\n\n    static class D {}\n\n    static interface MyInterface<E> {\n        public String foo();\n    }\n\n    static class MyClass {}\n\n    static class B<E extends MyClass & MyInterface<E> & MyInterface<E>> extends D {}\n\n}\n");
        checkCompile(true, "T4972073b.out", "-XDrawDiagnostics", "T4972073b.java");
    }
}
