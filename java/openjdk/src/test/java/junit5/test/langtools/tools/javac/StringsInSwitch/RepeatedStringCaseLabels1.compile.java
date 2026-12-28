// OpenJDK 25 compiler fixture: test/langtools/tools/javac/StringsInSwitch/RepeatedStringCaseLabels1.java
class Compile3040949b36caTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/StringsInSwitch");
        fixture("RSCL1.out",
                "RepeatedStringCaseLabels1.java:12:9: compiler.err.duplicate.case.label\n1 error\n");
        fixture("RepeatedStringCaseLabels1.java",
                "\n\n\n\n\n\nclass RepeatedStringCaseLabels1 {\n    String m(String s) {\n        switch(s) {\n        case \"Hello World\":\n            return(s);\n        case \"Hello\" + \" \" + \"World\":\n            return (s + s);\n        }\n    }\n}\n");
        checkCompile(true, "RSCL1.out", "-XDrawDiagnostics", "RepeatedStringCaseLabels1.java");
    }
}
