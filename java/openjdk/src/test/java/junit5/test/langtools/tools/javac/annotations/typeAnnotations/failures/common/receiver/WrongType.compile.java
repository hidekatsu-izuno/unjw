// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/common/receiver/WrongType.java
class Compileb14d77b83f7aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures/common/receiver");
        fixture("WrongType.out",
                "WrongType.java:25:16: compiler.err.incorrect.receiver.type: WrongType, java.lang.Object\nWrongType.java:27:16: compiler.err.incorrect.receiver.type: WrongType, java.lang.Object\nWrongType.java:32:15: compiler.err.cant.resolve.location: kindname.class, XYZ, , , (compiler.misc.location: kindname.class, WrongType, null)\nWrongType.java:40:23: compiler.err.incorrect.receiver.type: WrongType.Inner, WrongType\nWrongType.java:41:24: compiler.err.incorrect.receiver.type: WrongType.Inner, java.lang.Object\nWrongType.java:42:27: compiler.err.doesnt.exist: Outer\nWrongType.java:43:31: compiler.err.cant.resolve.location: kindname.class, XY, , , (compiler.misc.location: kindname.class, WrongType, null)\nWrongType.java:47:24: compiler.err.incorrect.receiver.type: WrongType.Generics<X>, WrongType.Generics<Y>\n8 errors\n");
        fixture("WrongType.java",
                "\n\n\n\n\n\n\n\nimport java.lang.annotation.ElementType;\nimport java.lang.annotation.Target;\n\n@Target(ElementType.TYPE_USE)\n@interface A {}\n\nclass WrongType {\n  Object f;\n\n  void good1(@A WrongType this) {}\n\n  void good2(@A WrongType this) {\n    this.f = null;\n    Object o = this.f;\n  }\n\n  void bad1(@A Object this) {}\n\n  void bad2(@A Object this) {\n    this.f = null;\n    Object o = this.f;\n  }\n\n  void wow(@A XYZ this) {\n    this.f = null;\n  }\n\n  class Inner {\n    void good1(@A Inner this) {}\n    void good2(@A WrongType.Inner this) {}\n\n    void outerOnly(@A WrongType this) {}\n    void wrongInner(@A Object this) {}\n    void badOuter(@A Outer.Inner this) {}\n    void badInner(@A WrongType.XY this) {}\n  }\n\n  class Generics<X> {\n    <Y> void m(Generics<Y> this) {}\n  }\n}\n");
        checkCompile(true, "WrongType.out", "-XDrawDiagnostics", "WrongType.java");
    }
}
