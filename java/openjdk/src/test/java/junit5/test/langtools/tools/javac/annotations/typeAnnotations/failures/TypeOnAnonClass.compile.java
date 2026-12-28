// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/TypeOnAnonClass.java
class Compiledebb80bba624Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures");
        fixture("TypeOnAnonClass.out",
                "TypeOnAnonClass.java:13:40: compiler.err.annotation.type.not.applicable.to.type: X\n1 error\n");
        fixture("TypeOnAnonClass.java",
                "\n\n\n\n\n\nimport java.lang.annotation.*;\n\n@Retention(RetentionPolicy.RUNTIME)\n@Target(ElementType.TYPE)\n@interface X {}\ninterface Foo {}\nclass TypeOnAnonClass { void m() { new @X Foo() {}; } }\n");
        checkCompile(true, "TypeOnAnonClass.out", "-XDrawDiagnostics", "TypeOnAnonClass.java");
    }
}
