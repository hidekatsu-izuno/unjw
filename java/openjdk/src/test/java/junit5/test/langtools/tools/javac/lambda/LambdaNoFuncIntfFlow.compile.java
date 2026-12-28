// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/LambdaNoFuncIntfFlow.java
class Compile730b5001e224Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("LambdaNoFuncIntfFlow.out",
                "LambdaNoFuncIntfFlow.java:12:42: compiler.err.prob.found.req: (compiler.misc.incompatible.type.in.conditional: (compiler.misc.inconvertible.types: java.util.ArrayList<java.lang.String>, int))\nLambdaNoFuncIntfFlow.java:12:66: compiler.err.prob.found.req: (compiler.misc.incompatible.type.in.conditional: (compiler.misc.not.a.functional.intf: int))\nLambdaNoFuncIntfFlow.java:14:30: compiler.err.cant.ref.non.effectively.final.var: j, (compiler.misc.lambda)\n- compiler.note.unchecked.filename: LambdaNoFuncIntfFlow.java\n- compiler.note.unchecked.recompile\n3 errors\n");
        fixture("LambdaNoFuncIntfFlow.java",
                "\n\n\n\n\n\n\nimport java.util.*;\n\npublic class LambdaNoFuncIntfFlow {\n    private void t(Object i) {\n        int j = i instanceof ArrayList ? (ArrayList<String>) i : () -> { return null; };\n        j = 0;\n        Runnable r = () -> t(j);\n    }\n}\n");
        checkCompile(true, "LambdaNoFuncIntfFlow.out", "-XDshould-stop.at=FLOW", "-XDrawDiagnostics", "LambdaNoFuncIntfFlow.java");
    }
}
