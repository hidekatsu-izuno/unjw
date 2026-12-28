// OpenJDK 25 compiler fixture: test/langtools/tools/javac/DefiniteAssignment/T8039026.java
class Compileaacdc8343be3Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/DefiniteAssignment");
        fixture("T8039026.out",
                "T8039026.java:10:23: compiler.err.var.might.not.have.been.initialized: y\nT8039026.java:12:28: compiler.err.var.might.not.have.been.initialized: x\nT8039026.java:18:13: compiler.err.var.might.already.be.assigned: y\n3 errors\n");
        fixture("T8039026.java",
                "\n\n\n\n\n\n\npublic class T8039026 {\n    final int x,y,z;\n    final int a = this.y;  // <- error\n    {\n        int b = true ? this.x : 0;  // <- error\n        System.out.println(this.x); // <- error\n        this.y = 1;\n    }\n    T8039026() {\n        this.x = 1;      // <- no error!\n        this.y = 1;      // <- error\n        this.z = this.x; // <- no error\n    }\n}\n");
        checkCompile(true, "T8039026.out", "-XDrawDiagnostics", "T8039026.java");
    }
}
