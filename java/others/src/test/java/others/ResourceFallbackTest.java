// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class ResourceFallbackTest {
    static class Defaults extends ListResourceBundle {
        int loads;
        Defaults() { super(); }
        protected Object[][] getContents() {
            InvocationEvidence.callback();
            loads++;
            return new Object[][]{{"title", "Home"}, {"action", "Go"}};
        }
    }

    static class Translation extends ResourceBundle {
        private final Map<String, String> labels = Map.of("title", "Accueil", "back", "Retour");
        Translation(ResourceBundle base) {
            super();
            setParent(base);
        }
        protected Object handleGetObject(String key) { InvocationEvidence.callback(); return labels.get(key); }
        public Enumeration<String> getKeys() {
            var all = new LinkedHashSet<>(labels.keySet());
            all.addAll(Collections.list(parent.getKeys()));
            return Collections.enumeration(all);
        }
        Set<String> local() { return super.handleKeySet(); }
    }

    @Test void localKeysExcludeFallbackAndEnumerationContainsNoDuplicates() {
        var base = new Defaults();
        var translation = new Translation(base);
        ResourceBundle bundle = translation;
        assertEquals("Accueil", bundle.getString("title"));
        assertEquals(0, base.loads);
        assertEquals("Go", bundle.getString("action"));
        assertEquals("Home", base.getString("title"));
        assertEquals(Set.of("back", "title"), translation.local());
        var keys = Collections.list(bundle.getKeys());
        assertEquals(3, keys.size());
        assertEquals(Set.of("title", "action", "back"), Set.copyOf(keys));
        assertThrows(MissingResourceException.class, () -> bundle.getString("unknown"));
        assertEquals(1, base.loads);
    }

    static class LanguageOnly extends ResourceBundle.Control {
        LanguageOnly() { super(); }
        public List<Locale> getCandidateLocales(String base, Locale target) {
            return super.getCandidateLocales(base, target).stream()
                    .filter(locale -> locale.getCountry().isEmpty()).toList();
        }
    }

    @Test void languagePolicyDropsCountryAndRetainsRoot() {
        java.util.spi.ResourceBundleControlProvider provider = base -> base.equals("Menu") ? new LanguageOnly() : null;
        assertNull(provider.getControl("Other"));
        var policy = provider.getControl("Menu");
        var names = policy.getCandidateLocales("Menu", Locale.CANADA_FRENCH).stream()
                .map(locale -> policy.toBundleName("Menu", locale)).toList();
        assertEquals(List.of("Menu_fr", "Menu"), names);
    }

    @Test void rehashPreservesPropertiesAndFallbacks() {
        class Settings extends Properties {
            Settings(Properties defaults) { super(defaults); }
            void rebuild() { super.rehash(); }
        }
        var defaults = new Properties();
        defaults.setProperty("action", "Go");
        var settings = new Settings(defaults);
        settings.setProperty("title", "Home");
        settings.rebuild();
        assertEquals("Go", settings.getProperty("action"));
        assertEquals("Home", settings.getProperty("title"));
        assertEquals(1, settings.size());
    }
}
