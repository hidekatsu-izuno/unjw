import jakarta.validation.*;
import jakarta.validation.spi.ConfigurationState;
import java.io.*;

public class ValidationConfigurationStateProbe {
    static void attempt(Runnable operation) {
        try {
            operation.run();
            System.out.println("ok");
        } catch (RuntimeException e) {
            System.out.println(e.getClass().getSimpleName());
        }
    }
    static void checkXml(boolean ignore) {
        var config = Validation.byDefaultProvider().configure();
        if (ignore) config.ignoreXmlConfiguration();
        config.addProperty("configured", "program");
        config.addProperty("fallback", null);
        try (var factory = config.buildValidatorFactory()) {
            var values = ((ConfigurationState) config).getProperties();
            System.out.println(values.get("configured") + "/" + values.get("fallback"));
            System.out.println(config.getBootstrapConfiguration().getProperties().get("configured"));
        }
    }
    public static void main(String[] args) throws Exception {
        var config = Validation.byDefaultProvider().configure();
        var state = (ConfigurationState) config;
        // Hibernate Validator 9.1.6 retains an earlier setting on null.
        // Exercise the Jakarta Validation contract separately.
        if (args.length > 0) {
            config.addProperty("fallback", "override").addProperty("mode", "next");
            config.addProperty("fallback", null).addProperty("mode", null);
            try (var factory = config.buildValidatorFactory()) {
                var values = state.getProperties();
                if (!"A & B".equals(values.get("fallback")) || values.containsKey("mode"))
                    throw new AssertionError(values);
            }
            try {
                config.addProperty(null, "x");
                throw new AssertionError("accepted null property name");
            } catch (IllegalArgumentException expected) {}
            var stream = new ByteArrayInputStream(new byte[]{42});
            config.addMapping(stream);
            for (int i = 0; i < 2; ++i) {
                if (i == 1) config.ignoreXmlConfiguration();
                try (var unexpected = config.buildValidatorFactory()) {
                    throw new AssertionError("ignored runtime constraint mapping");
                } catch (ValidationException expected) {
                    if (!expected.getMessage().contains("addMapping")) throw expected;
                }
            }
            if (stream.read() != 42) throw new AssertionError("consumed caller stream");
            return;
        }
        var properties = state.getProperties();
        System.out.println(config == config.addProperty("mode", "first"));
        config.addProperty("mode", "next");
        System.out.println(properties.get("mode") + "/" + state.getProperties().get("mode"));
        attempt(() -> properties.put("ignored", "value"));
        attempt(() -> config.addProperty("absent", null));
        System.out.println(state.getProperties().get("mode"));
        checkXml(false);
        checkXml(true);
        attempt(() -> config.addMapping(null));
        var mappings = state.getMappingStreams();
        var first = new ByteArrayInputStream(new byte[]{7});
        System.out.println(config.addMapping(first) == config);
        config.addMapping(first);
        System.out.println(mappings.size() + "/" + state.getMappingStreams().size());
        System.out.println(state.getMappingStreams().iterator().next() == first);
        attempt(() -> mappings.clear());
        var other = new InputStream() {
            int remaining = 2;
            public int read() { return remaining > 0 ? remaining-- : -1; }
        };
        config.addMapping(other);
        for (var input : state.getMappingStreams()) {
            if (input != first) {
                System.out.println(input.markSupported());
                input.mark(10);
                System.out.println(input.read());
                input.reset();
                System.out.println(input.read());
            }
        }
    }
}
