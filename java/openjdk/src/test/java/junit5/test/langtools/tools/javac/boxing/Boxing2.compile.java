// OpenJDK 25 compiler fixture: test/langtools/tools/javac/boxing/Boxing2.java
class Compile64bc89495725Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/boxing");
        fixture("Boxing2.out",
                "Boxing2.java:12:18: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: int, java.lang.Long)\n1 error\n");
        fixture("Boxing2.java",
                "\n\n\n\n\n\n\n\npublic class Boxing2 {\n\n    void f() {\n        Long l = 12; // no compound boxing\n    }\n}\n");
        checkCompile(true, "Boxing2.out", "-XDrawDiagnostics", "Boxing2.java");
    }
}
