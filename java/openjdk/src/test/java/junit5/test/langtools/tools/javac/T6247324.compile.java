// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T6247324.java
class Compile489595968dccTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T6247324.out",
                "T6247324.java:18:6: compiler.err.cant.resolve.location: kindname.class, Seetharam, , , (compiler.misc.location: kindname.class, Pair<X,Y>, null)\n1 error\n");
        fixture("T6247324.java",
                "\n\n\n\n\nclass Pair<X,Y> {\n    private X x;\n    private Y y;\n\n    public Pair(X x, Y y){\n        this.x = x;\n        this.y = y;\n    }\n\n    public X getX(){\n        return x;\n    }\n    @Seetharam // Undefined annotation...\n    public Y getY(){\n        return y;\n    }\n}\n\npublic class T6247324{\n    public void myMethod(){\n        Pair<Integer, String> pair = new Pair<Integer, String>(0, \"I am not sure\");\n        int intValue = pair.getX();\n        String strValue = pair.getY();\n    }\n}\n");
        checkCompile(true, "T6247324.out", "-XDrawDiagnostics", "-Xlint", "T6247324.java");
    }
}
