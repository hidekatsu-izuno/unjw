// OpenJDK 25 compiler fixture: test/langtools/tools/javac/StringsInSwitch/BadlyTypedLabel1.java
class Compile2b825dd94ef2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/StringsInSwitch");
        fixture("BadlyTypedLabel1.out",
                "BadlyTypedLabel1.java:12:14: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: int, java.lang.String)\n1 error\n");
        fixture("BadlyTypedLabel1.java",
                "\n\n\n\n\n\nclass BadlyTypedLabel1 {\n    String m(String s) {\n        switch(s) {\n        case \"Hello World\":\n            return(s);\n        case 42:\n            return (\"Don't forget your towel!\");\n        }\n    }\n}\n");
        checkCompile(true, "BadlyTypedLabel1.out", "-XDrawDiagnostics", "BadlyTypedLabel1.java");
    }
}
