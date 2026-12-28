// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/4972073/T4972073a.java
class Compiled2d53f1b992aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/4972073");
        fixture("T4972073a.out",
                "T4972073a.java:18:80: compiler.err.repeated.interface\n1 error\n");
        fixture("T4972073a.java",
                "\n\n\n\n\n\n\npublic class T4972073a {\n\n    static class D {}\n\n    static interface MyInterface<E> {\n        public String foo();\n    }\n\n    static class MyClass {}\n\n    static class Sun1 extends MyClass implements MyInterface<Sun1>, MyInterface<Sun1> {\n        public String foo() {\n            return \"test\";\n        }\n    }\n}\n");
        checkCompile(true, "T4972073a.out", "-XDrawDiagnostics", "T4972073a.java");
    }
}
