// OpenJDK 25 compiler fixture: test/langtools/tools/javac/StringsInSwitch/NonConstantLabel.java
class Compile6faa9735bd14Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/StringsInSwitch");
        fixture("NonConstantLabel.out",
                "NonConstantLabel.java:13:14: compiler.err.string.const.req\n1 error\n");
        fixture("NonConstantLabel.java",
                "\n\n\n\n\n\nclass NonConstantLabel {\n    String m(String s) {\n        String fauxConstant = \"Goodbye Cruel World\";\n        switch(s) {\n        case \"Hello World\":\n            return(s);\n        case fauxConstant:\n            return (s + s);\n        }\n    }\n}\n");
        checkCompile(true, "NonConstantLabel.out", "-XDrawDiagnostics", "NonConstantLabel.java");
    }
}
