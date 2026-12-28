// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8161383/LookingForOperatorSymbolsAtWrongPlaceTest.java
class Compile7bd6c5742c74Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8161383");
        fixture("LookingForOperatorSymbolsAtWrongPlaceTest.java",
                "\n\n\n\n\n\n\npublic class LookingForOperatorSymbolsAtWrongPlaceTest {\n    class Base {\n        protected int i = 1;\n    }\n\n    class Sub extends Base {\n        void func(){\n            Sub.super.i += 10;\n        }\n    }\n}\n");
        checkCompile(false, null, "LookingForOperatorSymbolsAtWrongPlaceTest.java");
    }
}
