// OpenJDK 25 compiler fixture: test/langtools/tools/javac/HiddenAbstractMethod/Test.java
class Compile9353f35dc707Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/HiddenAbstractMethod");
        fixture("Test.out",
                "Child.java:5:8: compiler.err.does.not.override.abstract: two.Child, method(), one.Parent\n1 error\n");
        fixture("one/Parent.java",
                "/* /nodynamiccopyright/ */\n\npackage one;\n\npublic abstract class Parent {\n    abstract void method();\n}\n");
        fixture("two/Child.java",
                "/* /nodynamiccopyright/ */\n\npackage two;\n\npublic class Child extends one.Parent {\n    void method() {}\n}\n");
        checkCompile(true, "Test.out", "-XDrawDiagnostics", "one/Parent.java", "two/Child.java");
    }
}
