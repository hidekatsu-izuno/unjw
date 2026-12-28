// OpenJDK 25 compiler fixture: test/langtools/tools/javac/StringsInSwitch/RepeatedStringCaseLabels2.java
class Compile99fa2c655e03Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/StringsInSwitch");
        fixture("RSCL2.out",
                "RepeatedStringCaseLabels2.java:13:9: compiler.err.duplicate.case.label\n1 error\n");
        fixture("RepeatedStringCaseLabels2.java",
                "\n\n\n\n\n\nclass RepeatedStringCaseLabels2 {\n    String m(String s) {\n        final String constant = \"Hello\" + \" \" + \"World\";\n        switch(s) {\n        case \"Hello World\":\n            return(s);\n        case constant:\n            return (s + s);\n        }\n    }\n}\n");
        checkCompile(true, "RSCL2.out", "-XDrawDiagnostics", "RepeatedStringCaseLabels2.java");
    }
}
