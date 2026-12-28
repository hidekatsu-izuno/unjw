// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8320144.java
class Compile695c16c6c771Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T8320144.out",
                "T8320144.java:16:54: compiler.err.new.not.allowed.in.annotation\nT8320144.java:17:45: compiler.err.new.not.allowed.in.annotation\nT8320144.java:17:56: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: int, java.lang.String)\n3 errors\n");
        fixture("T8320144.java",
                "\n\n\n\n\n\nimport java.lang.annotation.ElementType;\nimport java.lang.annotation.Retention;\nimport java.lang.annotation.RetentionPolicy;\nimport java.lang.annotation.Target;\n\npublic class T8320144 {\n    @Retention(RetentionPolicy.RUNTIME)\n    @Target({ElementType.TYPE})\n    public @interface TestAnnotation {\n        public String[] excludeModules() default new String[0];\n        public String[] value() default new String[] { 3 };\n    }\n}\n");
        checkCompile(true, "T8320144.out", "-XDrawDiagnostics", "T8320144.java");
    }
}
