// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/8071432/T8071432.java
class Compilecac67011aaefTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/8071432");
        fixture("T8071432.out",
                "T8071432.java:47:45: compiler.err.prob.found.req: (compiler.misc.infer.no.conforming.assignment.exists: U, (compiler.misc.incompatible.ret.type.in.lambda: (compiler.misc.inconvertible.types: int, java.lang.Double)))\nT8071432.java:47:27: compiler.err.cant.apply.symbol: kindname.method, println, java.lang.Object, <any>, kindname.class, java.io.PrintStream, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.infer.no.conforming.assignment.exists: U, (compiler.misc.incompatible.ret.type.in.lambda: (compiler.misc.inconvertible.types: int, java.lang.Double))))\n2 errors\n");
        fixture("T8071432.java",
                "\n\n\n\n\n\n\nimport java.util.Arrays;\nimport java.util.Collection;\n\nclass T8071432 {\n\n    static class Point {\n\n        private double x, y;\n\n        public Point(double x, double y) {\n            this.x = x;\n            this.y = y;\n        }\n\n        public double getX() {\n            return x;\n        }\n\n        public double getY() {\n            return y;\n        }\n\n        public double distance(Point p) {\n            return Math.sqrt((this.x - p.x) * (this.x - p.x) +\n                             (this.y - p.y) * (this.y - p.y));\n        }\n\n        public double distance() {\n            return Math.sqrt(this.x * this.x + this.y * this.y);\n        }\n\n        public String toString() {\n            return \"(\" + x + \":\" + y + \")\";\n        }\n    }\n\n    public static void meth() {\n        Collection<Point> c = Arrays.asList(new Point(1.0, 0.1));\n        System.out.println(\"------- 1 ---------------\");\n        System.out.println(c.stream().reduce(0.0,\n                                            (s, p) -> s += p.distance(), (d1, d2) -> 0));\n    }\n}\n");
        checkCompile(true, "T8071432.out", "-XDrawDiagnostics", "T8071432.java");
    }
}
