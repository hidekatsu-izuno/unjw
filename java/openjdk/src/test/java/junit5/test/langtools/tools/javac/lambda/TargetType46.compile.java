// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType46.java
class Compile59584a13aeaaTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType46.out",
                "TargetType46.java:22:17: compiler.err.report.access: TargetType46Outer.PI, private, TargetType46Outer\nTargetType46.java:23:17: compiler.err.report.access: TargetType46Outer.PI, private, TargetType46Outer\nTargetType46.java:25:16: compiler.err.report.access: TargetType46Outer.PI, private, TargetType46Outer\n3 errors\n");
        fixture("TargetType46.java",
                "\n\n\n\n\n\n\nimport java.util.*;\n\nclass TargetType46Outer {\n\n    private interface PI {\n       void m();\n    }\n\n    void m(PI p) { }\n    void m(List<PI> p) { }\n}\n\nclass TargetType46 {\n    void test(TargetType46Outer outer) {\n        outer.m(()->{}); //access error\n        outer.m(this::g); //access error\n        outer.m(new ArrayList<>()); //ok\n        outer.m(new ArrayList<>() {}); // access error\n        outer.m(Collections.emptyList()); //ok\n    }\n\n    void g() { }\n}\n");
        checkCompile(true, "TargetType46.out", "-XDrawDiagnostics", "TargetType46.java");
    }
}
