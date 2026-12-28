// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType36.java
class Compile0cbe7e6be9f1Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType36.out",
                "TargetType36.java:17:30: compiler.err.unexpected.lambda\nTargetType36.java:17:43: compiler.err.unexpected.lambda\n2 errors\n");
        fixture("TargetType36.java",
                "\n\n\n\n\n\n\nclass TargetType36 { //awaits spec wording on cast vs. poly\n\n    interface SAM {\n       int m(int i, int j);\n    }\n\n    void test() {\n        SAM s1 = (SAM)((a,b)->a+b);\n        SAM s2 = (SAM)(true? (SAM)((a,b)->a+b) : (SAM)((a,b)->a+b));\n        SAM s3 = (SAM)(true? (a,b)->a+b : (a,b)->a+b);\n    }\n}\n");
        checkCompile(true, "TargetType36.out", "-XDrawDiagnostics", "TargetType36.java");
    }
}
