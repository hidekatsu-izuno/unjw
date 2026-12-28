// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/Recovery1.java
class Compilefa42e0fa3550Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("Recovery1.out",
                "Recovery1.java:14:5: compiler.err.cant.resolve.location: kindname.class, Marker, , , (compiler.misc.location: kindname.annotation, recovery1.MyAnnotation, null)\nRecovery1.java:14:30: compiler.err.cant.resolve.location: kindname.class, Marker, , , (compiler.misc.location: kindname.annotation, recovery1.MyAnnotation, null)\nRecovery1.java:18:33: compiler.err.cant.resolve.location.args: kindname.method, markerToo, , , (compiler.misc.location: kindname.annotation, recovery1.MyAnnotation, null)\n3 errors\n");
        fixture("Recovery1.java",
                "\n\n\n\n\n\n\n\n\npackage recovery1;\n\n@interface MyAnnotation {\n    String value();\n    Marker marker() default @Marker;\n}\n\ninterface MyBean {\n    @MyAnnotation (value=\"baz\", markerToo=\"not default\")\n    public String getFoo();\n}\n");
        checkCompile(true, "Recovery1.out", "-XDrawDiagnostics", "Recovery1.java");
    }
}
