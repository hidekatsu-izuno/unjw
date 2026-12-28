import java.text.Collator;
import java.util.Locale;
import java.util.TimeZone;

public class RegionalOrderProbe {
    private static void before(Collator c, String left, String right) {
        if (c.compare(left, right) >= 0 ||
                c.getCollationKey(left).compareTo(c.getCollationKey(right)) >= 0)
            throw new AssertionError(left + " before " + right);
    }

    public static void main(String[] args) {
        Collator ro = Collator.getInstance(Locale.forLanguageTag("ro-RO"));
        for (int decomposition : new int[]{Collator.NO_DECOMPOSITION, Collator.CANONICAL_DECOMPOSITION}) {
            ro.setDecomposition(decomposition);
            for (int strength : new int[]{Collator.PRIMARY, Collator.IDENTICAL}) {
                ro.setStrength(strength);
                before(ro, "az", "ă");
                before(ro, "Ă", "â");
                before(ro, "â", "b");
                before(ro, "sz", "ș");
                before(ro, "Ș", "t");
                before(ro, "tz", "ț");
                before(ro, "Ț", "u");
            }
            ro.setStrength(Collator.TERTIARY);
            if (ro.compare("şţ", "șț") != 0 || ro.compare("âșț", "a\u0302s\u0326t\u0326") != 0)
                throw new AssertionError("Romanian variants");
        }
        before(Collator.getInstance(Locale.ENGLISH), "â", "az");
        TimeZone troll = TimeZone.getTimeZone("Antarctica/Troll");
        for (Locale en : new Locale[]{Locale.ENGLISH, Locale.UK, Locale.US, Locale.CANADA}) {
            if (!"CEST".equals(troll.getDisplayName(true, TimeZone.SHORT, en)))
                throw new AssertionError(en);
            if ("CEST".equals(troll.getDisplayName(false, TimeZone.SHORT, en)))
                throw new AssertionError("winter");
        }
    }
}
