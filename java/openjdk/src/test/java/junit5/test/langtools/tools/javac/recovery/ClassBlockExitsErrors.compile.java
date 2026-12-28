// OpenJDK 25 compiler fixture: test/langtools/tools/javac/recovery/ClassBlockExitsErrors.java
class Compileac3cf8067557Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/recovery");
        fixture("ClassBlockExitsErrors.out",
                "ClassBlockExitsErrors.java:11:13: compiler.err.ret.outside.meth\nClassBlockExitsErrors.java:18:13: compiler.err.break.outside.switch.loop\nClassBlockExitsErrors.java:25:13: compiler.err.cont.outside.loop\nClassBlockExitsErrors.java:10:9: compiler.err.initializer.must.be.able.to.complete.normally\nClassBlockExitsErrors.java:17:9: compiler.err.initializer.must.be.able.to.complete.normally\nClassBlockExitsErrors.java:24:9: compiler.err.initializer.must.be.able.to.complete.normally\n6 errors\n");
        fixture("ClassBlockExitsErrors.java",
                "\n\n\n\n\n\n\npublic class ClassBlockExitsErrors {\n    class I1 {\n        {\n            return;\n        }\n        void test() {}\n    }\n\n    class I2 {\n        {\n            break;\n        }\n        void test() {}\n    }\n\n    class I3 {\n        {\n            continue;\n        }\n        void test() {}\n    }\n}");
        checkCompile(true, "ClassBlockExitsErrors.out", "-XDrawDiagnostics", "-XDshould-stop.at=FLOW", "ClassBlockExitsErrors.java");
    }
}
