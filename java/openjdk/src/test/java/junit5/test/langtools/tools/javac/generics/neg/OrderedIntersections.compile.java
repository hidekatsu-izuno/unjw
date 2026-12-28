// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/neg/OrderedIntersections.java
class Compile9c63c7b6149aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/neg");
        fixture("OrderedIntersections.out",
                "OrderedIntersections.java:17:40: compiler.err.already.defined: kindname.method, <t1>smf(t1), kindname.class, OrderedIntersections\n1 error\n");
        fixture("OrderedIntersections.java",
                "\n\n\n\n\n\n\ninterface i1 {}\ninterface i2 {}\n\npublic class OrderedIntersections {\n    static <t1 extends i1 & i2> Object smf(t1 x) {\n        System.out.println( \" smf1 \" );\n        return null;\n    }\n\n    static <t2 extends i2 & i1> Object smf(t2 x) {\n        System.out.println( \" smf2 \" );\n        return null;\n    }\n}\n");
        checkCompile(true, "OrderedIntersections.out", "-XDrawDiagnostics", "OrderedIntersections.java");
    }
}
