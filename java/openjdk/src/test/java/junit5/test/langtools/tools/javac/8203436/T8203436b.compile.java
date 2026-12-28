// OpenJDK 25 compiler fixture: test/langtools/tools/javac/8203436/T8203436b.java
class Compile3815159aeb86Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/8203436");
        fixture("T8203436b.out",
                "T8203436b.java:17:10: compiler.err.enclosing.class.type.non.denotable: T8203436b<java.lang.Object&T8203436b.A&T8203436b.B>\n1 error\n");
        fixture("T8203436b.java",
                "\n\n\n\n\n\n\nclass T8203436b<X> {\n    interface A { }\n    interface B { }\n\n    class Inner { }\n\n    <Z extends A & B> T8203436b<Z> m() { return null; }\n\n    void test() {\n        m().new Inner() { };\n    }\n}\n");
        checkCompile(true, "T8203436b.out", "-XDrawDiagnostics", "T8203436b.java");
    }
}
