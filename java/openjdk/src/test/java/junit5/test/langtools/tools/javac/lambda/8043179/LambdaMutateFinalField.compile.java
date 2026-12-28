// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/8043179/LambdaMutateFinalField.java
class Compile37c65c00d0e1Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/8043179");
        fixture("LambdaMutateFinalField.out",
                "LambdaMutateFinalField.java:10:29: compiler.err.var.might.already.be.assigned: x\n1 error\n");
        fixture("LambdaMutateFinalField.java",
                "\n\n\n\n\n\nclass LambdaMutateFinalField {\n    final String x;\n    LambdaMutateFinalField() {\n        Runnable r1 = () -> x = \"not ok\";\n        this.x = \"ok\";\n    }\n}\n");
        checkCompile(true, "LambdaMutateFinalField.out", "-XDrawDiagnostics", "LambdaMutateFinalField.java");
    }
}
