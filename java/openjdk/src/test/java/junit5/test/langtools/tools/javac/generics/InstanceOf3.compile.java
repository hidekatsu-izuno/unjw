// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/InstanceOf3.java
class Compile9e8082f2218aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("InstanceOf3.out",
                "InstanceOf3.java:12:32: compiler.err.feature.not.supported.in.source.plural: (compiler.misc.feature.reifiable.types.instanceof), 15, 16\n1 error\n");
        fixture("InstanceOf3.java",
                "\n\n\n\n\n\n\n\n\npublic class InstanceOf3 {\n    boolean m() {\n        return this.getClass() instanceof Class<? extends InstanceOf3>;\n    }\n}\n");
        checkCompile(true, "InstanceOf3.out", "-XDrawDiagnostics", "--release", "15", "InstanceOf3.java");
    }
}
