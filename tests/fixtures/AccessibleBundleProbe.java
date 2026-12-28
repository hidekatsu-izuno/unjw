import java.util.Locale;
import javax.accessibility.AccessibleState;

public class AccessibleBundleProbe extends AccessibleState {
    private AccessibleBundleProbe(String key) {
        super(key);
    }

    @Override public String toDisplayString(Locale locale) {
        return toDisplayString("labels.states", locale);
    }

    public static void main(String[] args) {
        AccessibleBundleProbe state = new AccessibleBundleProbe("custom");
        if (!"English".equals(state.toDisplayString(Locale.UK))
                || !"Francais".equals(state.toDisplayString(Locale.FRANCE))
                || !"unknown".equals(new AccessibleBundleProbe("unknown").toDisplayString(Locale.UK)))
            throw new AssertionError("application accessibility bundle");
    }
}
