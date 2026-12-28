// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/rawOverride/7062745/T7062745neg.java
class Compile1f2622adec07Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/rawOverride/7062745");
        fixture("T7062745neg.out",
                "T7062745neg.java:16:36: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.Object, java.lang.Number)\n1 error\n");
        fixture("T7062745neg.java",
                "\n\n\n\n\n\n\nimport java.util.*;\n\nclass T7062745neg {\n    interface A { List<Number> getList(); }\n    interface B { ArrayList getList(); }\n    interface AB extends A, B {}\n\n    void test(AB ab) {\n        Number n = ab.getList().get(1);\n    }\n}\n");
        checkCompile(true, "T7062745neg.out", "-XDrawDiagnostics", "T7062745neg.java");
    }
}
