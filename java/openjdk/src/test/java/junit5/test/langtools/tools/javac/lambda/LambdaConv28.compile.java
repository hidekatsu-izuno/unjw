// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/LambdaConv28.java
class Compilec1945b25765dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("LambdaConv28.out",
                "LambdaConv28.java:17:22: compiler.warn.potential.lambda.found\n1 warning\n");
        fixture("LambdaConv28.java",
                "\n\n\n\n\n\n\nclass LambdaConv28 {\n\n    public void test(A a) {\n        test(()-> {\n            return new I() {\n                public <T> void t() {\n                }\n            };\n        });\n        test(new A() {\n            public I get() {\n                return null;\n            }\n        });\n    }\n\n    public interface I {\n        public <T> void t();\n    }\n\n    public interface A {\n        public I get();\n    }\n\n}\n");
        checkCompile(false, "LambdaConv28.out", "-XDrawDiagnostics", "-XDfind=lambda", "LambdaConv28.java");
    }
}
