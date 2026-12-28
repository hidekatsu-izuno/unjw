// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/speculative/Main.java
class Compilefd071612bb50Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/speculative");
        fixture("Main.out",
                "A.java:4:14: compiler.err.cant.resolve.location: kindname.class, NonExistentClass, , , (compiler.misc.location: kindname.class, A, null)\n1 error\n");
        fixture("Main.java",
                "\n\n\n\n\n\n\nclass Main {\n    void test() {\n        m(new A(new Object()));\n        m(new A(null));\n    }\n\n    void m(Object o) {}\n}\n");
        fixture("A.java", "/* /nodynamiccopyright/ */\n\npublic class A {\n    public A(NonExistentClass nec) {}\n}\n");
        checkCompile(true, "Main.out", "-XDrawDiagnostics", "Main.java");
    }
}
