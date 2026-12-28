// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8314216.java
class Compile31ce6a885ed7Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T8314216.out",
                "T8314216.java:13:23: compiler.err.invalid.case.label.combination\nT8314216.java:14:28: compiler.err.invalid.case.label.combination\n2 errors");
        fixture("T8314216.java",
                "\n\n\n\n\n\n\npublic class T8314216 {\n    enum X {A, B}\n\n    void test(Object obj) {\n        switch (obj) {\n            case X.A, Integer _ -> System.out.println(\"A or Integer\");\n            case String _, X.B -> System.out.println(\"B or String\");\n            default -> System.out.println(\"other\");\n        }\n    }\n}\n");
        checkCompile(true, "T8314216.out", "-XDrawDiagnostics", "T8314216.java");
    }
}
