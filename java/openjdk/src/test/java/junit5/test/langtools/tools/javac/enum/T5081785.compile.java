// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/T5081785.java
class Compile37c6c746f8a6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum");
        fixture("T5081785.out",
                "T5081785.java:30:9: compiler.err.static.declaration.not.allowed.in.inner.classes\nT5081785.java:13:13: compiler.err.static.declaration.not.allowed.in.inner.classes\nT5081785.java:20:27: compiler.err.static.declaration.not.allowed.in.inner.classes\nT5081785.java:25:31: compiler.err.static.declaration.not.allowed.in.inner.classes\n4 errors\n");
        fixture("T5081785.java",
                "\n\n\n\n\n\n\n\n\nclass A1 {\n    public void check() {\n        class Foo {\n            enum STRENGTH{};\n        };\n    }\n}\n\nclass A2 {\n    public A2 check() {\n        return new A2() { enum STRENGTH{}; };\n    }\n}\n\nclass A3 {\n    Object o = new Object() { enum STRENGTH{}; };\n}\n\nclass A4 {\n    class B {\n        enum C { X, Y, Z }\n    }\n}\n");
        checkCompile(true, "T5081785.out", "-XDrawDiagnostics", "--release", "15", "T5081785.java");
        checkCompile(false, null, "T5081785.java");
    }
}
