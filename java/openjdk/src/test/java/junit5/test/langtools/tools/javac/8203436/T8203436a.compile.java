// OpenJDK 25 compiler fixture: test/langtools/tools/javac/8203436/T8203436a.java
class Compile032ee02ccc1aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/8203436");
        fixture("T8203436a.out",
                "T8203436a.java:12:7: compiler.err.enclosing.class.type.non.denotable: T8203436a<compiler.misc.type.captureof: 1, ?>\n1 error\n");
        fixture("T8203436a.java",
                "\n\n\n\n\n\n\nclass T8203436a<X> {\n   class Inner { }\n\n   void test(T8203436a<?> outer) {\n      outer.new Inner() { };\n   }\n}\n");
        checkCompile(true, "T8203436a.out", "-XDrawDiagnostics", "T8203436a.java");
    }
}
