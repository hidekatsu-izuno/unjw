// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/clinit/AnnoWithClinitFail.java
class Compile5b7aa1c6ae4aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/clinit");
        fixture("AnnoWithClinitFail.out",
                "AnnoWithClinitFail.java:14:5: compiler.err.annotation.missing.default.value: AnnoWithClinitFail, foo\nAnnoWithClinitFail.java:21:1: compiler.err.annotation.missing.default.value: AnnoWithClinitFail, foo\n2 errors\n");
        fixture("AnnoWithClinitFail.java",
                "\n\n\n\n\n\n\npublic @interface AnnoWithClinitFail {\n    Foo f = new Foo();\n\n    String foo();\n    String bar() default \"bar\";\n\n    @AnnoWithClinitFail\n    static class C {} // this is in the same CU so there wont be a\n                      // <clinit> when the this anno instance is checked\n\n    class Foo {}\n}\n\n@AnnoWithClinitFail\nclass TestAnnoWithClinitFail { }\n");
        checkCompile(true, "AnnoWithClinitFail.out", "-XDrawDiagnostics", "AnnoWithClinitFail.java");
    }
}
