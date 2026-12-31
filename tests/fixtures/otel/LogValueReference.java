// Reference only. Use the official OTLP encoder directly so no exporter
// thread or network connection can hide the conversion error.
import io.opentelemetry.api.common.KeyValue;
import io.opentelemetry.api.common.Value;
import io.opentelemetry.exporter.internal.otlp.AnyValueMarshaler;
import java.util.ArrayList;
import java.util.List;

public class LogValueReference {
    private static void encode(Value<?> value) {
        AnyValueMarshaler.create(value).getBinarySerializedSize();
    }

    public static void main(String[] args) {
        List<Value<?>> list = new ArrayList<>();
        Value<?> live = Value.of(list);
        Value<?> shared = Value.of(KeyValue.of("k", live), KeyValue.of("k", live));
        list.add(Value.of(3.5));
        list.add(Value.empty());
        encode(shared);
        list.add(live);
        for (Value<?> cycle : new Value<?>[]{live, shared}) {
            try {
                encode(cycle);
                throw new AssertionError("Cycle accepted");
            } catch (StackOverflowError expected) {
                // Java 1.68.0 recursively visits the active ancestor.
            }
        }
        list.clear();
        encode(shared);
        Value<?> tree = Value.of(true);
        for (int depth = 1; depth <= 128; depth++) {
            if (depth == 64 || depth == 65 || depth == 128) encode(tree);
            tree = Value.of(new Value<?>[]{tree});
        }
        System.out.println("PASS Java OTLP shared values, cycles, recovery and depth");
    }
}
