// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8201281/NullInErrorMessageTest.java
class Compile088277e5ca7eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8201281");
        fixture("NullInErrorMessageTest.out",
                "NullInErrorMessageTest.java:26:40: compiler.err.prob.found.req: (compiler.misc.incompatible.ret.type.in.lambda: (compiler.misc.infer.no.conforming.assignment.exists: U, (compiler.misc.incompatible.ret.type.in.lambda: (compiler.misc.not.a.functional.intf.1: java.util.concurrent.CompletionStage, (compiler.misc.incompatible.abstracts: kindname.interface, java.util.concurrent.CompletionStage)))))\n1 error\n");
        fixture("NullInErrorMessageTest.java",
                "\n\n\n\n\n\n\nimport java.util.concurrent.CompletionStage;\nimport java.util.function.Function;\nimport java.util.function.Supplier;\n\npublic class NullInErrorMessageTest {\n    private CompletionStage<String> test() {\n        return null;\n    }\n\n    private CompletionStage<Integer> test2() {\n        return null;\n    }\n\n    public static <T> Function<Throwable, T> test3() {\n        return null;\n    }\n\n    private Supplier<CompletionStage<Integer>> createSupplier() {\n        return () -> test().thenCompose(value -> {\n            return () -> test2().exceptionally(test3());\n        });\n    }\n}\n");
        checkCompile(true, "NullInErrorMessageTest.out", "-XDrawDiagnostics", "NullInErrorMessageTest.java");
    }
}
