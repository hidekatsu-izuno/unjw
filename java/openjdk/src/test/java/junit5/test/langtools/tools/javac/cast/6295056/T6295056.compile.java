// OpenJDK 25 compiler fixture: test/langtools/tools/javac/cast/6295056/T6295056.java
class Compile0bd0cfad4ce0Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/cast/6295056");
        fixture("T6295056.out",
                "T6295056.java:13:29: compiler.warn.prob.found.req: (compiler.misc.unchecked.cast.to.type), T6295056.Foo, T6295056.Bar<java.lang.Object>\n1 warning\n");
        fixture("T6295056.java",
                "\n\n\n\n\n\n\npublic class T6295056 {\n    interface Foo {}\n    interface Bar<X> {}\n\n    Object m(Foo f) {\n        return (Bar<Object>)f;\n    }\n\n}\n");
        checkCompile(false, "T6295056.out", "-XDrawDiagnostics", "-Xlint:unchecked", "T6295056.java");
        checkCompile(false, null, "T6295056.java");
    }
}
