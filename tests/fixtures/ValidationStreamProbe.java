import jakarta.validation.*;
import jakarta.validation.spi.*;
import java.io.*;
import java.util.*;

public class ValidationStreamProbe {
    static ConfigurationState state;
    static boolean fail;
    static boolean abort;
    static boolean forward;
    static ValidationProvider<?> delegate;
    static class CallerStream extends ByteArrayInputStream {
        boolean closed;
        CallerStream() {
            super(("<constraint-mappings xmlns=\"https://jakarta.ee/xml/ns/validation/mapping\""
                  + " version=\"3.1\"/>").getBytes(java.nio.charset.StandardCharsets.UTF_8));
        }
        public void close() { closed=true; }
    }
    static Set<InputStream> before;
    public static class Observer implements MessageInterpolator {
        public Observer() {
            System.out.println("constructor " + state.getMappingStreams().size());
            if (fail) throw new IllegalStateException();
        }
        public String interpolate(String message, Context ctx) { return message; }
        public String interpolate(String message, Context ctx, Locale locale) { return message; }
    }
    static void show() {
        var streams = state.getMappingStreams();
        System.out.println("sizes " + before.size() + " " + streams.size() + " " + streams.equals(state.getMappingStreams()));
        var rows = new ArrayList<String>();
        for (var stream : streams) {
            try {
                if (stream instanceof CallerStream caller) {
                    rows.add("caller/" + caller.closed);
                    continue;
                }
                int a = stream.read();
                stream.reset();
                rows.add(stream.getClass().getName() + "/" + stream.markSupported() + "/" + a + "/" + stream.read());
            } catch (IOException e) { rows.add("closed/" + stream.markSupported()); }
        }
        Collections.sort(rows);
        System.out.println(rows);
    }
    static void check(boolean ignore, boolean broken) {
        var config = Validation.byDefaultProvider().configure();
        state = (ConfigurationState) config;
        fail = broken;
        if (ignore) config.ignoreXmlConfiguration();
        before = state.getMappingStreams();
        System.out.println(config.getBootstrapConfiguration().getConstraintMappingResourcePaths().size());
        try (var factory = config.buildValidatorFactory()) {
            show();
        } catch (ValidationException e) { System.out.println("error"); }
        show();
    }
    interface Config extends Configuration<Config> {}
    public static class Reader implements ValidationProvider<Config> {
        public Config createSpecializedConfiguration(BootstrapState bootstrap) {
            throw new AssertionError();
        }
        public Configuration<?> createGenericConfiguration(BootstrapState bootstrap) {
            delegate = bootstrap.getDefaultValidationProviderResolver().getValidationProviders().get(0);
            return delegate.createGenericConfiguration(bootstrap);
        }
        public ValidatorFactory buildValidatorFactory(ConfigurationState active) {
            System.out.println("provider " + (state == active));
            System.out.println(active.getMessageInterpolator() instanceof Observer);
            var contents = new ArrayList<String>();
            try {
                for (var stream : active.getMappingStreams()) {
                    stream.mark(1024);
                    String xml = new String(stream.readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
                    stream.reset();
                    contents.add(xml.contains("first") ? "first" : xml.contains("second") ? "second" : "other");
                }
            } catch (IOException e) { throw new AssertionError(e); }
            Collections.sort(contents);
            System.out.println(contents);
            if (abort) throw new ValidationException("failure");
            if (forward) return delegate.buildValidatorFactory(active);
            // This provider consumed the supplied mappings above. Request a
            // separate factory with no programmatic streams for its delegate.
            return Validation.byDefaultProvider().configure().ignoreXmlConfiguration().buildValidatorFactory();
        }
    }
    static void provider(boolean broken) {
        abort = broken;
        var config = Validation.byDefaultProvider().providerResolver(() -> List.of(new Reader())).configure();
        var caller = new CallerStream();
        config.addMapping(caller);
        state = (ConfigurationState) config;
        before = state.getMappingStreams();
        try (var factory = config.buildValidatorFactory()) {
            System.out.println("built");
        } catch (ValidationException e) {
            if (!broken) throw e;
            System.out.println(e.getMessage());
        }
        if (caller.closed) throw new AssertionError("closed caller mapping");
        show();
    }
    static void readFailure() {
        var input = new InputStream() {
            boolean reset, closed;
            public int read() throws IOException { throw new IOException("read failed"); }
            public boolean markSupported() { return true; }
            public void reset() { reset = true; }
            public void close() { closed = true; }
        };
        var config = Validation.byDefaultProvider().configure().ignoreXmlConfiguration().addMapping(input);
        try (var unexpected = config.buildValidatorFactory()) {
            throw new AssertionError("accepted unreadable stream");
        } catch (ValidationException expected) {
            if (!(expected.getCause() instanceof IOException) || input.closed || !input.reset)
                throw new AssertionError(expected);
        }
    }
    public static void main(String[] args) {
        if (args.length != 0) {
            readFailure();
            forward = true;
            provider(false);
            return;
        }
        check(false, false);
        check(false, true);
        check(true, false);
        provider(true);
        provider(false);
    }
}
