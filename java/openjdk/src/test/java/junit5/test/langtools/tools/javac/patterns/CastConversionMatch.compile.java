// OpenJDK 25 compiler fixture: test/langtools/tools/javac/patterns/CastConversionMatch.java
class Compile5433195a1beaTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/patterns");
        fixture("CastConversionMatch.out",
                "CastConversionMatch.java:11:26: compiler.err.preview.feature.disabled.plural: (compiler.misc.feature.primitive.patterns)\n1 error\n");
        fixture("CastConversionMatch.java",
                "\n\n\n\n\n\n\npublic class CastConversionMatch {\n    public static void meth() {\n        Object o = 42;\n        if (o instanceof int s) {\n            System.out.println(\"Okay\");\n        } else {\n            throw new AssertionError(\"broken\");\n        }\n        System.out.println(\">Test complete\");\n    }\n}\n");
        checkCompile(true, "CastConversionMatch.out", "-XDrawDiagnostics", "CastConversionMatch.java");
        checkCompile(false, null, "--enable-preview", "--source", "${jdk.version}", "CastConversionMatch.java");
    }
}
