// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8175790/NPEDueToErroneousLambdaTest.java
class Compile3ab41ba179b4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8175790");
        fixture("NPEDueToErroneousLambdaTest.out",
                "NPEDueToErroneousLambdaTest.java:22:33: compiler.err.override.meth.doesnt.throw: (compiler.misc.cant.implement: apply(NPEDueToErroneousLambdaTest.A), compiler.misc.anonymous.class: NPEDueToErroneousLambdaTest$1, apply(T), java.util.function.Function), java.lang.Exception\nNPEDueToErroneousLambdaTest.java:24:32: compiler.err.cant.apply.symbol: kindname.method, t, java.util.function.Function<? super I,? extends O>, java.util.function.Function<java.lang.Boolean,NPEDueToErroneousLambdaTest.S>,compiler.misc.type.null, kindname.class, NPEDueToErroneousLambdaTest, (compiler.misc.infer.arg.length.mismatch: I,O)\n2 errors\n");
        fixture("NPEDueToErroneousLambdaTest.java",
                "\n\n\n\n\n\n\nimport java.util.List;\nimport java.util.function.Function;\n\npublic abstract class NPEDueToErroneousLambdaTest {\n\n    interface R {}\n    interface A {}\n    interface S {}\n\n    abstract <I, O> Function<I, O> p(final Function<I, O> function);\n    abstract <I, O> List<O> t(Function<? super I, ? extends O> function);\n\n    public void f() {\n        t(p(new Function<A, Object>() {\n            public List<Object> apply(A a) throws Exception {\n                return t((Function<R, S>)input -> {\n                        return t(p((Function<Boolean, S>) i -> null), null);\n                });\n            }\n        }));\n    }\n}\n");
        checkCompile(true, "NPEDueToErroneousLambdaTest.out", "-XDrawDiagnostics", "NPEDueToErroneousLambdaTest.java");
    }
}
