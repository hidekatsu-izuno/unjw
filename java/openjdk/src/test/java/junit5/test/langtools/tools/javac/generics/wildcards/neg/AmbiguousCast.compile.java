// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/wildcards/neg/AmbiguousCast.java
class Compile613169a5aa7dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/wildcards/neg");
        fixture("AmbiguousCast.out",
                "AmbiguousCast.java:25:41: compiler.warn.prob.found.req: (compiler.misc.unchecked.cast.to.type), java.lang.Object, Test.GenericWrapper<java.lang.String>\n1 warning\n");
        fixture("AmbiguousCast.java",
                "\n\n\n\n\n\n\n\n\nclass Test {\n\n    private static class GenericWrapper<Elem> {\n        private Elem theObject;\n        public GenericWrapper(Elem arg) {\n            theObject = arg;\n        }\n        public <T extends Elem> GenericWrapper (GenericWrapper<T> other) {\n            this.theObject = other.theObject;\n        }\n        public String toString() {\n            return theObject.toString();\n        }\n    }\n    private static GenericWrapper<String> method (Object wrappedString) {\n        return (GenericWrapper<String>) wrappedString;\n    }\n\n    public static void main(String[] args) {\n        System.out.println(method(new GenericWrapper<String>(\"abc\")));\n        System.out.println(method(new GenericWrapper<Exception>(new Exception())));\n    }\n}\n");
        checkCompile(false, "AmbiguousCast.out", "-XDrawDiagnostics", "-Xlint:unchecked", "AmbiguousCast.java");
    }
}
