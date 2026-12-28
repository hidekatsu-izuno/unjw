// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType68.java
class Compile5b17b7cd9142Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType68.out",
                "TargetType68.java:38:32: compiler.err.cant.inherit.from.final: TargetType68.XYChart.Series\n1 error\n");
        fixture("TargetType68.java",
                "\n\n\n\n\n\nimport java.util.*;\n\nclass TargetType68 {\n\n    //derived from FX 2.2 API\n    static class XYChart<X,Y> {\n        static final class Series<X,Y> {\n            Series(java.lang.String name, ObservableList<XYChart.Data<X,Y>> data) { }\n        }\n\n        static final class Data<X,Y> { }\n\n        ObservableList<XYChart.Series<X,Y>> getData() { return null; }\n    }\n\n    //derived from FX 2.2 API\n    interface ObservableList<X> extends List<X> {\n        boolean setAll(Collection<? extends X> col);\n    }\n\n    //derived from FX 2.2 API\n    static class FXCollections {\n        static <E> ObservableList<E> observableList(List<E> l) { return null; }\n    }\n\n    private void testMethod() {\n            XYChart<Number, Number> numberChart = null;\n            List<XYChart.Data<Number, Number>> data_1 = new ArrayList<>();\n            List<XYChart.Data<Number, Number>> data_2 = new ArrayList<>();\n            numberChart.getData().setAll(\n                    Arrays.asList(new XYChart.Series<>(\"Data\", FXCollections.observableList(data_1)),\n                    new XYChart.Series<>(\"Data\", FXCollections.observableList(data_2)) {}));\n    }\n}\n");
        checkCompile(true, "TargetType68.out", "-XDrawDiagnostics", "TargetType68.java");
    }
}
