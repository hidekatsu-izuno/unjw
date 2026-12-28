import java.util.Locale;
import javax.accessibility.AccessibleRole;

public class AccessibleRoleNameProbe {
    private static void check(AccessibleRole role, String english, String japanese) {
        if (!english.equals(role.toDisplayString(Locale.US))
                || !japanese.equals(role.toDisplayString(Locale.JAPAN))) {
            throw new AssertionError(english);
        }
    }

    public static void main(String[] args) {
        check(AccessibleRole.DATE_EDITOR, "date editor", "日付エディタ");
        check(AccessibleRole.EDITBAR, "edit bar", "編集バー");
        check(AccessibleRole.FONT_CHOOSER, "font chooser", "フォント・チューザ");
        check(AccessibleRole.GROUP_BOX, "group box", "グループ・ボックス");
        check(AccessibleRole.HYPERLINK, "hyperlink", "ハイパーリンク");
        check(AccessibleRole.ICON, "icon", "アイコン");
        check(AccessibleRole.SPIN_BOX, "spin box", "スピン・ボックス");
        check(AccessibleRole.STATUS_BAR, "status bar", "ステータス・バー");
    }
}
