// OpenJDK 25 compiler fixture: test/langtools/tools/javac/6840059/T6840059.java
class Compile348e1ccabaf7Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/6840059");
        fixture("T6840059.out",
                "T6840059.java:15:9: compiler.err.cant.apply.symbol: kindname.constructor, T6840059, java.lang.Integer, java.lang.String, kindname.class, T6840059, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: java.lang.String, java.lang.Integer))\n1 error\n");
        fixture("T6840059.java",
                "\n\n\n\n\n\n\n\n\nclass T6840059 {\n\n    T6840059(Integer x) {}\n\n    void test() {\n        new T6840059(\"\"){};\n    }\n}\n");
        checkCompile(true, "T6840059.out", "-XDrawDiagnostics", "T6840059.java");
    }
}
