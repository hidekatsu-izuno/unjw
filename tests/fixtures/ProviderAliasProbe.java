import java.security.Provider;

public class ProviderAliasProbe extends Provider {
    private ProviderAliasProbe() {
        super("Trial", 1.0, "trial");
    }

    public static void main(String[] args) {
        for (int i = 0; i < 3; i++) {
            Provider p = new ProviderAliasProbe();
            String alias = "Alg.Alias.MessageDigest.alias1";
            p.put(alias, "alg1");
            if (i == 1 && !p.getServices().isEmpty()) throw new AssertionError();
            if (i == 2 && p.getService("MessageDigest", "alias1") != null) throw new AssertionError();
            p.put("MessageDigest.alg1", "class1");
            Service service = p.getService("MessageDigest", "alg1");
            if (service == null || p.getService("MessageDigest", "ALIAS1") != service
                    || p.getServices().size() != 1) throw new AssertionError(i);
            p.remove(alias);
            if (p.getService("MessageDigest", "alias1") != null) throw new AssertionError();
            p.put(alias, "alg1");
            p.clear();
            p.put("MessageDigest.alg1", "class2");
            if (p.getService("MessageDigest", "alias1") != null) throw new AssertionError();
        }
    }
}
