// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/LambdaConv18.java
class Compilee10adf1fb199Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("LambdaConv18.out",
                "LambdaConv18.java:18:5: compiler.err.cant.resolve.location: kindname.class, NonExistent, , , (compiler.misc.location: kindname.class, LambdaConv18, null)\nLambdaConv18.java:18:26: compiler.err.cant.resolve.location: kindname.class, NonExistent, , , (compiler.misc.location: kindname.class, LambdaConv18, null)\n2 errors\n");
        fixture("LambdaConv18.java",
                "\n\n\n\n\n\n\n\nclass LambdaConv18 {\n\n    interface NonSAM {\n        void m1();\n        void m2();\n    }\n\n    NonSAM s1 = new NonSAM() { public void m1() {}\n                              public void m2() {} };\n    NonExistent s2 = new NonExistent() { public void m() {} };\n}\n");
        checkCompile(true, "LambdaConv18.out", "-XDrawDiagnostics", "LambdaConv18.java");
    }
}
