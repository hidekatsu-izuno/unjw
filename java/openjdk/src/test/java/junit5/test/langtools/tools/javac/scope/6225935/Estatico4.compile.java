// OpenJDK 25 compiler fixture: test/langtools/tools/javac/scope/6225935/Estatico4.java
class Compile50168e2d43c1Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/scope/6225935");
        fixture("Estatico4.out",
                "Estatico4.java:16:24: compiler.err.ref.ambiguous: CENTER, kindname.variable, CENTER, java.awt.FlowLayout, kindname.variable, CENTER, javax.swing.SwingConstants\n1 error\n");
        fixture("Estatico4.java",
                "\n\n\n\n\n\n\n\nimport static javax.swing.JLabel.*;\nimport static java.awt.FlowLayout.*;\nimport static javax.swing.JLabel.*;\n\npublic class Estatico4 {\n\n  public static void meth() {\n    System.out.println(CENTER);\n  }\n\n}\n");
        checkCompile(true, "Estatico4.out", "-XDrawDiagnostics", "Estatico4.java");
    }
}
