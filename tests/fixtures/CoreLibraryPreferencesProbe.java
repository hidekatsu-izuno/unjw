import java.util.prefs.Preferences;

public class CoreLibraryPreferencesProbe {
    public static void main(String[] args) throws Exception {
        System.setProperty("java.util.prefs.systemRoot", "prefs-" + args[0]);
        Preferences p = Preferences.systemRoot();
        String key = "test\003&";
        String value = "a\003b\037\t\n\r&#3;&C&amp;";
        if (args.length == 1) {
            p.put("plain", "ok");
            p.put(key, value);
            p.flush();
        } else if (!"ok".equals(p.get("plain", null)) || !value.equals(p.get(key, null))) {
            throw new AssertionError("preferences lost after restart");
        }
    }
}
