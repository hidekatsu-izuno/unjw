// OpenJDK 25 compiler fixture: test/langtools/tools/javac/classreader/8219810/BadFieldFlagsTest.java
class Compilee4768cd4739eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/classreader/8219810");
        fixture("BadFieldFlagsTest.out",
                "BadFieldFlagsTest.java:10:32: compiler.err.cant.access: BadFieldFlags, (compiler.misc.bad.class.file.header: BadFieldFlags.class, (compiler.misc.illegal.flag.combo: private protected, field, my_field))\n1 error\n");
        fixture("BadFieldFlagsTest.java",
                "\n\n\n\n\n\n\npublic class BadFieldFlagsTest {\n    {\n        System.out.println(new BadFieldFlags().my_field);\n    }\n}\n");
        checkCompile(true, "BadFieldFlagsTest.out", "-XDrawDiagnostics", "BadFieldFlagsTest.java");
    }
}
