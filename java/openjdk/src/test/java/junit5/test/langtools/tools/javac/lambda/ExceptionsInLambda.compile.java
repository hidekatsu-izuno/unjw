// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/ExceptionsInLambda.java
class Compilea54b3b243be6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("ExceptionsInLambda.out",
                "ExceptionsInLambda.java:20:25: compiler.err.unreported.exception.need.to.catch.or.throw: java.io.FileNotFoundException\nExceptionsInLambda.java:23:32: compiler.err.unreported.exception.need.to.catch.or.throw: java.io.IOException\nExceptionsInLambda.java:28:22: compiler.err.unreported.exception.need.to.catch.or.throw: java.io.FileNotFoundException\n3 errors\n");
        fixture("ExceptionsInLambda.java",
                "\n\n\n\n\n\n\nimport java.io.File;\nimport java.io.FileInputStream;\nimport java.io.FileReader;\nimport java.io.InputStream;\nimport java.io.Reader;\n\npublic class ExceptionsInLambda {\n\n    public static void main(Runnable p, File f) {\n        main(() -> {\n            StringBuilder sb = new StringBuilder();\n\n            Reader in = new FileReader(f);\n            int r;\n\n            while ((r = in.read()) != (-1)) {\n                sb.append((char) r);\n            }\n        }, f);\n\n        doOpen(() -> new FileInputStream(f));\n    }\n\n    public static InputStream doOpen(Open open) {\n        return open.open();\n    }\n\n    public interface Open {\n        public InputStream open();\n    }\n}\n");
        checkCompile(true, "ExceptionsInLambda.out", "-XDrawDiagnostics", "ExceptionsInLambda.java");
    }
}
