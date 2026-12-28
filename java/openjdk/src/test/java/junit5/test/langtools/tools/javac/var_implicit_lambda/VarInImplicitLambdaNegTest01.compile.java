// OpenJDK 25 compiler fixture: test/langtools/tools/javac/var_implicit_lambda/VarInImplicitLambdaNegTest01.java
class Compile516b4a7ecb14Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/var_implicit_lambda");
        fixture("VarInImplicitLambdaNegTest01.out",
                "VarInImplicitLambdaNegTest01.java:12:28: compiler.err.invalid.lambda.parameter.declaration: (compiler.misc.var.and.implicit.not.allowed)\nVarInImplicitLambdaNegTest01.java:13:28: compiler.err.invalid.lambda.parameter.declaration: (compiler.misc.var.and.implicit.not.allowed)\nVarInImplicitLambdaNegTest01.java:14:28: compiler.err.invalid.lambda.parameter.declaration: (compiler.misc.var.and.explicit.not.allowed)\nVarInImplicitLambdaNegTest01.java:15:28: compiler.err.invalid.lambda.parameter.declaration: (compiler.misc.implicit.and.explicit.not.allowed)\nVarInImplicitLambdaNegTest01.java:17:52: compiler.err.restricted.type.not.allowed.array: var\n5 errors\n");
        fixture("VarInImplicitLambdaNegTest01.java",
                "\n\n\n\n\n\n\n\nimport java.util.function.*;\n\nclass VarInImplicitLambdaNegTest01 {\n    IntBinaryOperator f1 = (x, var y) -> x + y;                              // error implicit and var\n    IntBinaryOperator f2 = (var x, y) -> x + y;                              // error var and implicit\n    IntBinaryOperator f3 = (int x, var y) -> x + y;                          // error var and explicit\n    IntBinaryOperator f4 = (int x, y) -> x + y;                              // error explicit and implicit\n\n    BiFunction<String[], String, String> f5 = (var s1[], var s2) -> s2;      // error var and array\n\n    // correct use\n    IntBinaryOperator f6 = (var x, var y) -> x + y;                          // ok\n    BiFunction<Function<String, String>, String, String> f = (Function<String, String> s1, String s2) -> s2; // ok\n}\n");
        fixture("VarInImplicitLambdaNegTest01_source10.out",
                "- compiler.warn.source.no.system.modules.path: 10, (compiler.misc.source.no.system.modules.path: 10)\nVarInImplicitLambdaNegTest01.java:12:36: compiler.err.feature.not.supported.in.source.plural: (compiler.misc.feature.var.syntax.in.implicit.lambda), 10, 11\nVarInImplicitLambdaNegTest01.java:15:28: compiler.err.invalid.lambda.parameter.declaration: (compiler.misc.implicit.and.explicit.not.allowed)\nVarInImplicitLambdaNegTest01.java:17:52: compiler.err.restricted.type.not.allowed.here: var\n3 errors\n1 warning\n");
        checkCompile(true, "VarInImplicitLambdaNegTest01.out", "-XDrawDiagnostics", "VarInImplicitLambdaNegTest01.java");
        checkCompile(true, "VarInImplicitLambdaNegTest01_source10.out", "-source", "10", "-XDrawDiagnostics", "VarInImplicitLambdaNegTest01.java");
    }
}
