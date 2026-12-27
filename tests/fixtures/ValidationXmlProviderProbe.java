import jakarta.validation.*;
import jakarta.validation.spi.*;
import java.util.List;

public class ValidationXmlProviderProbe {
    interface Config extends Configuration<Config> {}
    static ValidationProvider<?> builtin;
    public static class First implements ValidationProvider<Config> {
        final String label;
        First(String label) { this.label = label; }
        public Config createSpecializedConfiguration(BootstrapState state) {
            throw new AssertionError();
        }
        public Configuration<?> createGenericConfiguration(BootstrapState state) {
            builtin = state.getDefaultValidationProviderResolver().getValidationProviders().get(0);
            return builtin.createGenericConfiguration(state);
        }
        public ValidatorFactory buildValidatorFactory(ConfigurationState state) {
            System.out.println(label + "/" + state.getProperties().get("key"));
            return builtin.buildValidatorFactory(state);
        }
    }
    public static class Chosen extends First {
        Chosen(String label) { super(label); }
    }
    public static class Derived extends Chosen {
        Derived() { super("derived"); }
    }
    static void check(boolean ignore, ValidationProvider<?>... providers) {
        var config = Validation.byDefaultProvider().providerResolver(() -> List.of(providers)).configure();
        if (ignore) config.ignoreXmlConfiguration();
        try (var factory = config.buildValidatorFactory()) {
            System.out.println(factory != null);
        } catch (ValidationException error) {
            System.out.println("unavailable");
        }
    }
    static void changing(First first, Chosen chosen) {
        List<ValidationProvider<?>> providers = new java.util.ArrayList<>();
        providers.add(first);
        providers.add(chosen);
        var config = Validation.byDefaultProvider().providerResolver(() -> providers).configure();
        try (var firstFactory = config.buildValidatorFactory()) {
            providers.set(1, new Derived());
            try (var secondFactory = config.buildValidatorFactory()) {
                System.out.println(firstFactory != secondFactory);
            }
        }
    }
    @SuppressWarnings({"rawtypes", "unchecked"})
    static void specific() {
        var direct = Validation.byProvider((Class) builtin.getClass());
        var resolved = Validation.byProvider((Class) builtin.getClass())
            .providerResolver(() -> List.of(new Chosen("other"), builtin));
        for (var selection : List.of(resolved, direct)) {
            var config = selection.configure();
            try (var factory = config.buildValidatorFactory()) {
                System.out.println("explicit " + (factory != null));
            }
        }
    }
    public static void main(String[] args) {
        var first = new First("first");
        var chosen = new Chosen("chosen");
        check(false, first, chosen, new Chosen("later"));
        check(false, first, new Derived(), chosen);
        check(false, first);
        check(true, first, chosen);
        check(false, first, chosen);
        changing(first, chosen);
        specific();
        try (var factory = Validation.buildDefaultValidatorFactory()) {
            System.out.println("unexpected");
        } catch (ValidationException error) {
            System.out.println("missing");
        }
    }
}
