// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference62.java
class Compile6d24f9655924Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference62.out",
                "MethodReference62.java:19:21: compiler.err.abstract.cant.be.accessed.directly: kindname.method, foo(), MethodReference62.Sup\n1 error\n");
        fixture("MethodReference62.java",
                "\n\n\n\n\n\nclass MethodReference62 {\n    interface SAM {\n        int m();\n    }\n\n    static abstract class Sup {\n        abstract int foo() ;\n    }\n\n    static abstract class Sub extends Sup {\n        abstract int foo() ;\n        void test() {\n            SAM s = super::foo;\n        }\n    }\n}\n");
        checkCompile(true, "MethodReference62.out", "-XDrawDiagnostics", "MethodReference62.java");
    }
}
