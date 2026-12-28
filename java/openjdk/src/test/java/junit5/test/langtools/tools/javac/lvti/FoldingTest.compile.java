// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lvti/FoldingTest.java
class Compile8e364a70697aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lvti");
        fixture("FoldingTest.out",
                "FoldingTest.java:20:18: compiler.err.string.const.req\nFoldingTest.java:21:18: compiler.err.string.const.req\nFoldingTest.java:26:16: compiler.err.attribute.value.must.be.constant\nFoldingTest.java:28:16: compiler.err.annotation.value.must.be.class.literal\nFoldingTest.java:30:16: compiler.err.enum.annotation.must.be.enum.constant\n5 errors\n");
        fixture("FoldingTest.java",
                "\n\n\n\n\n\nclass FoldingTest {\n\n        void testReachability() {\n        for(var i = 0; i < 3; i++) {\n              // ok\n        }\n            System.out.println(\"foo\");   //this should be reachable\n        }\n\n    void testCase(String s) {\n        var c = \"\";\n        final String c2 = \"\" + c;\n        switch (s) {\n            case c: break; //error!\n            case c2: break; //error!\n        }\n    }\n\n    void testAnno() {\n        @Anno1(s1) //error\n        var s1 = \"\";\n        @Anno2(s2) //error\n        var s2 = \"\";\n        @Anno3(s3) //error\n        var s3 = \"\";\n    }\n\n    @interface Anno1 {\n        String value();\n    }\n    @interface Anno2 {\n        Class<?> value();\n    }\n    @interface Anno3 {\n        Foo value();\n    }\n\n    enum Foo {\n        A, B;\n    }\n}\n");
        checkCompile(true, "FoldingTest.out", "-XDrawDiagnostics", "FoldingTest.java");
    }
}
