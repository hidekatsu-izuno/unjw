// OpenJDK 25 compiler fixture: test/langtools/tools/javac/StringsInSwitch/BadlyTypedLabel2.java
class Compile019e92adbcf0Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/StringsInSwitch");
        fixture("BadlyTypedLabel2.out",
                "BadlyTypedLabel2.java:14:14: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.math.RoundingMode, java.lang.String)\n1 error\n");
        fixture("BadlyTypedLabel2.java",
                "\n\n\n\n\n\nimport static java.math.RoundingMode.*;\n\nclass BadlyTypedLabel2 {\n    String m(String s) {\n        switch(s) {\n        case \"Oh what a feeling...\":\n            return(s);\n        case CEILING:\n            return (\"... switching on the ceiling!\");\n        }\n    }\n}\n");
        checkCompile(true, "BadlyTypedLabel2.out", "-XDrawDiagnostics", "BadlyTypedLabel2.java");
    }
}
