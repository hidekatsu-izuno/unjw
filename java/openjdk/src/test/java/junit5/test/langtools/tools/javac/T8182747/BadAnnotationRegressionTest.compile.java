// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8182747/BadAnnotationRegressionTest.java
class Compile9f431557419bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8182747");
        fixture("BadAnnotationRegressionTest.out",
                "BadAnnotationRegressionTest.java:39:16: compiler.err.annotation.value.must.be.class.literal\nBadAnnotationRegressionTest.java:41:16: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: int[], int)\nBadAnnotationRegressionTest.java:42:15: compiler.err.enum.annotation.must.be.enum.constant\n3 errors\n");
        fixture("BadAnnotationRegressionTest.java",
                "\n\n\n\n\n\nclass BadAnnotationRegressionTest {\n    @interface ClassAnno {\n        Class<?> value();\n    }\n\n    @interface ArrayAnno {\n        int[] value();\n    }\n\n    @interface PrimitiveAnno {\n        int value();\n    }\n\n    @interface StringAnno {\n        String value();\n    }\n\n    enum E {\n        A,\n        B,\n    }\n\n    @interface EnumAnno {\n        E value();\n    }\n\n    static final Class<?> c = Object.class;\n    static final int i = 0;\n    static final int[] arr = new int[] { 1, 2, 3 };\n    static final E a = E.A;\n    static final String s = \"\";\n\n    @ClassAnno(c)     // error\n    @PrimitiveAnno(i) // ok\n    @ArrayAnno(arr)   // error\n    @EnumAnno(a)      // error\n    @StringAnno(s)    //ok\n    void testAnno() {}\n}\n");
        checkCompile(true, "BadAnnotationRegressionTest.out", "-XDrawDiagnostics", "BadAnnotationRegressionTest.java");
    }
}
