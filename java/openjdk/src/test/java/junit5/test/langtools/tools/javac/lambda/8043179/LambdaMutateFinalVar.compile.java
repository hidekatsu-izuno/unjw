// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/8043179/LambdaMutateFinalVar.java
class Compile531fd16fac89Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/8043179");
        fixture("LambdaMutateFinalVar.out",
                "LambdaMutateFinalVar.java:10:29: compiler.err.var.might.already.be.assigned: x\n1 error\n");
        fixture("LambdaMutateFinalVar.java",
                "\n\n\n\n\n\nclass LambdaMutateFinalVar {\n    LambdaMutateFinalVar() {\n        final String x;\n        Runnable r1 = () -> x = \"not ok\";\n        x = \"ok\";\n    }\n}\n");
        checkCompile(true, "LambdaMutateFinalVar.out", "-XDrawDiagnostics", "LambdaMutateFinalVar.java");
    }
}
