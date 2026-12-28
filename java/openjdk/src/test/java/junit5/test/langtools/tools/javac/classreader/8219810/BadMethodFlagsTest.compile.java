// OpenJDK 25 compiler fixture: test/langtools/tools/javac/classreader/8219810/BadMethodFlagsTest.java
class Compilec3816cd485eeTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/classreader/8219810");
        fixture("BadMethodFlagsTest.out",
                "BadMethodFlagsTest.java:10:13: compiler.err.cant.access: BadMethodFlags, (compiler.misc.bad.class.file.header: BadMethodFlags.class, (compiler.misc.illegal.flag.combo: public protected native, method, my_method()))\n1 error\n");
        fixture("BadMethodFlagsTest.java",
                "\n\n\n\n\n\n\npublic class BadMethodFlagsTest {\n    {\n        new BadMethodFlags().my_method();\n    }\n}\n");
        checkCompile(true, "BadMethodFlagsTest.out", "-XDrawDiagnostics", "BadMethodFlagsTest.java");
    }
}
