// OpenJDK 25 compiler fixture: test/langtools/tools/javac/nested/StaticNestedNonStaticSuper.java
class Compile780004b2823fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/nested");
        fixture("StaticNestedNonStaticSuper.out",
                "StaticNestedNonStaticSuper.java:10:23: compiler.err.no.encl.instance.of.type.in.scope: StaticNestedNonStaticSuper\n1 error\n");
        fixture("StaticNestedNonStaticSuper.java",
                "\n\n\n\n\n\n\nclass StaticNestedNonStaticSuper{\n    public abstract class NonStaticNested {\n        public static class StaticNested extends NonStaticNested {\n        }\n    }\n}\n");
        checkCompile(true, "StaticNestedNonStaticSuper.out", "-XDrawDiagnostics", "StaticNestedNonStaticSuper.java");
    }
}
