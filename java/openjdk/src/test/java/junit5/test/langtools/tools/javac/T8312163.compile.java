// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8312163.java
class Compile252efd50c8fcTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T8312163.out",
                "T8312163.java:18:18: compiler.err.pattern.dominated\nT8312163.java:28:18: compiler.err.pattern.dominated\nT8312163.java:33:18: compiler.err.pattern.dominated\nT8312163.java:39:18: compiler.err.pattern.dominated\nT8312163.java:49:18: compiler.err.pattern.dominated\nT8312163.java:54:18: compiler.err.pattern.dominated\n6 errors");
        fixture("T8312163.java",
                "\n\n\n\n\n\n\npublic class T8312163 {\n    sealed interface A permits B {}\n    record B() implements A {}\n\n    record Rec(A a, A b) {}\n\n    public void test(Rec r)\n    {\n        switch (r) {\n            case Rec(_, _): break;\n            case Rec(_, B()):   // dominated\n        }\n\n        switch (r) {\n            case Rec(_, B()): break;\n            case Rec(_, _):\n        }\n\n        switch (r) {\n            case Rec(_, _): break;\n            case Rec(_, A a):   // dominated\n        }\n\n        switch (r) {\n            case Rec(_, A a): break;\n            case Rec(_, _): // dominated\n        }\n\n        // duplicated unnamed patterns with unnamed pattern variables for reference\n        switch (r) {\n            case Rec(var _, var _): break;\n            case Rec(var _, B()):   // dominated\n        }\n\n        switch (r) {\n            case Rec(var _, B()): break;\n            case Rec(var _, var _):\n        }\n\n        switch (r) {\n            case Rec(var _, var _): break;\n            case Rec(var _, A a):   // dominated\n        }\n\n        switch (r) {\n            case Rec(var _, A a): break;\n            case Rec(var _, var _): // dominated\n        }\n    }\n}\n");
        checkCompile(true, "T8312163.out", "-XDrawDiagnostics", "T8312163.java");
    }
}
