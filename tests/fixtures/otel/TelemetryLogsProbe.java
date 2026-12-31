import io.opentelemetry.api.*;
import io.opentelemetry.api.logs.*;
import io.opentelemetry.api.trace.*;
import io.opentelemetry.api.common.AttributeKey;
import io.opentelemetry.api.common.Attributes;
import io.opentelemetry.api.common.KeyValue;
import io.opentelemetry.api.common.Value;
import io.opentelemetry.context.Context;
import java.time.Instant;
import java.util.concurrent.TimeUnit;

public final class TelemetryLogsProbe {
    public static void main(String[] args) {
        Logger logger = GlobalOpenTelemetry.get().getLogsBridge().loggerBuilder("service")
            .setInstrumentationVersion("1").setSchemaUrl("https://example.org/").build();
        Logger other = LoggerProvider.noop().get("other");
        System.out.println(logger == other);
        for (Severity level : Severity.values()) {
            System.out.println(level.name() + "/" + level.ordinal() + "/" + level.getSeverityNumber()
                + "/" + (Severity.valueOf(level.name()) == level) + "/" + logger.isEnabled(level)
                + "/" + other.isEnabled(level, Context.current()));
        }
        LogRecordBuilder event = logger.logRecordBuilder().setContext(Context.current())
            .setTimestamp(123L, TimeUnit.MILLISECONDS).setObservedTimestamp(Instant.EPOCH)
            .setSeverity(Severity.WARN).setSeverityText("warn").setBody(Value.of("discarded")).setBody("body")
            .setEventName("test")
            .setAllAttributes(Attributes.of(AttributeKey.stringKey("key"), "old",
                    AttributeKey.longKey("bulk"), Long.MAX_VALUE))
            .setAttribute(AttributeKey.booleanKey("typed"), false)
            .setAttribute(AttributeKey.stringArrayKey("labels"), java.util.Arrays.asList("abc", "日本"))
            .setAttribute(AttributeKey.longArrayKey("counts"), java.util.Arrays.asList(-1L, 2L))
            .setAttribute(AttributeKey.booleanArrayKey("flags"), java.util.Arrays.asList(false, true))
            .setAttribute(AttributeKey.doubleArrayKey("samples"), java.util.Arrays.asList(0.5, Double.NaN))
            .setAttribute("negative", -12)
            .setAttribute("id", 42L).setAttribute("key", "v")
            .setAttribute("d", 3.5).setAttribute("b", true).setException(new Exception("example"));
        SpanContext sc = SpanContext.createFromRemoteParent(
            "11111111111111111111111111111111", "2222222222222222",
            TraceFlags.getSampled(), TraceState.getDefault());
        Context parent = Context.current().with(Span.wrap(sc));
        LogRecordBuilder implicit = logger.logRecordBuilder().setBody("implicit");
        try (io.opentelemetry.context.Scope scope = parent.makeCurrent()) {
            event.emit(); // Explicit root wins over the current span.
            implicit.emit();
        }
        implicit.emit(); // Reusing a builder must not leak the closed scope.
        logger.logRecordBuilder().setContext(parent).setBody("explicit").emit();
        java.util.List<Value<?>> list = new java.util.ArrayList<>();
        Value<?> live = Value.of(list);
        Value<?> nested = Value.of(KeyValue.of("k", live), KeyValue.of("k", live));
        LogRecordBuilder structured = logger.logRecordBuilder().setBody("discarded").setBody(nested)
            .setAttribute("binary", Value.of(new byte[] {0, -1}))
            .setAttribute(AttributeKey.valueKey("typed"), Value.of(true))
            .setAllAttributes(Attributes.builder().put("bulk", Value.of(-1L)).build());
        list.add(Value.of(3.5));
        list.add(Value.empty());
        structured.emit();
        list.add(live);
        for (LogRecordBuilder cyclic : new LogRecordBuilder[]{
                logger.logRecordBuilder().setBody(live),
                logger.logRecordBuilder().setBody("PRIVATE").setAttribute("cycle", live),
                logger.logRecordBuilder().setBody(nested)}) {
            try {
                cyclic.emit();
            } catch (StackOverflowError expected) {
                System.out.println("caught cycle");
            }
        }
        other.logRecordBuilder().setBody(live).emit();
        Value<?> deep = Value.of("boundary");
        for (int i = 1; i < 64; i++) deep = Value.of(new Value<?>[] {deep});
        logger.logRecordBuilder().setBody(Value.of(new Value<?>[] {deep})).emit();
        logger.logRecordBuilder().setBody(deep).emit();
        for (int i = 64; i < 128; i++) deep = Value.of(new Value<?>[] {deep});
        logger.logRecordBuilder().setBody(deep).emit();
        other.logRecordBuilder().setBody("NOOP").emit();
        OpenTelemetry.noop().getLogsBridge().get("inactive").logRecordBuilder().setBody("NOOP").emit();
        System.out.println("emitted");
    }
}
