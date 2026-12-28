// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/OldArray.java
class Compilefe4e1c63a3e2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures");
        fixture("OldArray.out",
                "OldArray.java:12:11: compiler.err.expected: ']'\nOldArray.java:12:13: compiler.err.expected: token.identifier\nOldArray.java:12:16: compiler.err.invalid.meth.decl.ret.type.req\n3 errors\n");
        fixture("OldArray.java",
                "\n\n\n\n\n\n\n\nimport java.lang.annotation.*;\n\nclass OldArray {\n  String [@A]  s() { return null; }\n}\n\n@Target(ElementType.TYPE_USE)\n@interface A { }\n");
        checkCompile(true, "OldArray.out", "-XDrawDiagnostics", "OldArray.java");
    }
}
