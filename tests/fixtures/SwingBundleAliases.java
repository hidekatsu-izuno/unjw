import java.util.ListResourceBundle;
import javax.swing.UIDefaults;
import javax.swing.UIManager;

public class SwingBundleAliases {
    public static class Labels extends ListResourceBundle {
        protected Object[][] getContents() {
            return new Object[][] {
                {"Test.action.textAndMnemonic", "S&ave"},
                {"Test.action.titleAndMnemonic", "&Title"},
                {"Test.actionNameText", "explicit"},
                {"Test.other.titleAndMnemonic", "Open &dialog"},
                {"Test.end.textAndMnemonic", "End&"}
            };
        }
    }
    public static void main(String[] args) {
        UIDefaults d = UIManager.getDefaults();
        String bundle = Labels.class.getName();
        d.addResourceBundle(bundle);
        for (String name : new String[]{"actionText", "actionNameText", "action.nameText",
                "actionMnemonic", "action.mnemonic", "actionDisplayedMnemonicIndex",
                "actionTitle", "otherTitle", "otherMnemonic", "endMnemonic", "endDisplayedMnemonicIndex"}) {
            String key = "Test." + name;
            System.out.println(name + " " + d.get(key) + " " + d.keySet().contains(key));
        }
        d.put("Test.actionText", "override");
        System.out.println(d.get("Test.actionText"));
        d.remove("Test.actionText");
        System.out.println(d.get("Test.actionText"));
        d.removeResourceBundle(bundle);
        System.out.println(d.get("Test.actionText") == null);
    }
}
