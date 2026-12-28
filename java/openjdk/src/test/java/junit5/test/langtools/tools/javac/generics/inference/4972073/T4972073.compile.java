// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/4972073/T4972073.java
class Compile0619a162c448Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/4972073");
        fixture("T4972073.out",
                "T4972073.java:18:80: compiler.err.repeated.interface\nT4972073.java:24:68: compiler.err.repeated.interface\n2 errors\n");
        fixture("T4972073.java",
                "\n\n\n\n\n\n\npublic class T4972073 {\n\n    static class D {}\n\n    static interface MyInterface<E> {\n        public String foo();\n    }\n\n    static class MyClass {}\n\n    static class Sun1 extends MyClass implements MyInterface<Sun1>, MyInterface<Sun1> {\n        public String foo() {\n            return \"test\";\n        }\n    }\n\n    static class B<E extends MyClass & MyInterface<E> & MyInterface<E>> extends D {}\n}\n");
        checkCompile(true, "T4972073.out", "-XDrawDiagnostics", "T4972073.java");
    }
}
