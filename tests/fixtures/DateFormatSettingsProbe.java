import java.text.DateFormat;
import java.text.DateFormatSymbols;
import java.text.FieldPosition;
import java.text.ParsePosition;
import java.text.NumberFormat;
import java.text.SimpleDateFormat;
import java.util.Date;
import java.util.Locale;
import java.util.TimeZone;

public class DateFormatSettingsProbe {
    static final class Formatter extends SimpleDateFormat {
        Formatter() { super("yyyy", Locale.US); }
        boolean uses(NumberFormat n) { return numberFormat == n; }
    }

    private static void shortArrays() {
        DateFormatSymbols symbols = new DateFormatSymbols(Locale.US);
        for (String[] names : new String[][]{
                {}, {"A"}, {null}, new String[13], {"", "", "", "", "", ""}}) {
            symbols.setMonths(names);
            symbols.setShortMonths(names);
            symbols.setWeekdays(names);
            symbols.setShortWeekdays(names);
            symbols.setAmPmStrings(names);
            symbols.setEras(names);
            for (String pattern : new String[]{"MMMM", "MMM", "LLLL", "LLL", "EEEE", "E", "a", "G"}) {
                SimpleDateFormat f = new SimpleDateFormat("yyyy-" + pattern + "-dd", symbols);
                f.setTimeZone(TimeZone.getTimeZone("UTC"));
                FieldPosition pos = new FieldPosition(DateFormat.YEAR_FIELD);
                StringBuffer buffer = new StringBuffer(">");
                String result = "ok";
                try {
                    f.format(new Date(0), buffer, pos);
                } catch (ArrayIndexOutOfBoundsException error) {
                    result = error.toString();
                }
                System.out.println(pattern + " [" + buffer + "] " + pos.getBeginIndex()
                        + " " + pos.getEndIndex() + " " + result);
                f.applyPattern("yyyy-MM-dd");
                System.out.println(f.format(new Date(0)));
            }
        }
    }

    private static void parseNames() {
        DateFormatSymbols symbols = new DateFormatSymbols(Locale.US);
        for (String[] names : new String[][]{
                {}, {"Foo", "Foobar", "Foo"}, {"Foo", null}, {"\ud800"}}) {
            symbols.setMonths(names);
            symbols.setShortMonths(new String[]{"Bar"});
            for (String pattern : new String[]{"MMMM", "LLLL"}) {
                SimpleDateFormat f = new SimpleDateFormat(pattern, symbols);
                f.setTimeZone(TimeZone.getTimeZone("UTC"));
                for (String input : new String[]{"!Foo", "!Foobar", "!Bar", "!January", "!\ud800"}) {
                    ParsePosition pos = new ParsePosition(1);
                    try {
                        Date date = f.parse(input, pos);
                        System.out.println(date == null ? "-" : Long.toString(date.getTime()));
                    } catch (NullPointerException error) {
                        System.out.println(error);
                    }
                    System.out.println(pos.getIndex() + " " + pos.getErrorIndex());
                }
                if (names.length > 0) {
                    String name = f.format(new Date(0));
                    System.out.println(name.length() + " " + (name.isEmpty() ? -1 : (int) name.charAt(0)));
                }
            }
        }
    }

    public static void main(String[] args) throws Exception {
        Locale.setDefault(Locale.US);
        shortArrays();
        parseNames();
        DateFormatSymbols symbols = new DateFormatSymbols(Locale.US);
        symbols.setLocalPatternChars("GQMdkHmsSEDFwWahKzZYuXL");
        String[] months = symbols.getMonths();
        months[0] = "First";
        symbols.setMonths(months);
        String[][] zones = {{"UTC", "Long UTC", "UTC", "Long Summer", "Summer"}};
        symbols.setZoneStrings(zones);
        zones[0][1] = "changed";
        symbols.getZoneStrings()[0][1] = "changed";
        System.out.println(symbols.getZoneStrings()[0][1]);
        DateFormatSymbols copy = (DateFormatSymbols) symbols.clone();
        System.out.println(copy.equals(symbols) && copy.hashCode() == symbols.hashCode());
        SimpleDateFormat f = new SimpleDateFormat("MMMM d yyyy", symbols);
        f.setTimeZone(TimeZone.getTimeZone("UTC"));
        symbols.setMonths(new DateFormatSymbols(Locale.US).getMonths());
        System.out.println(!symbols.equals(copy));
        System.out.println(f.format(new Date(0)));
        System.out.println(f.parse("First 1 1970").getTime());
        System.out.println(f.toLocalizedPattern());
        f.applyLocalizedPattern("QQQQ 'Q' MMMM");
        System.out.println(f.toPattern());
        System.out.println(f.getDateFormatSymbols().getLocalPatternChars());
        SimpleDateFormat other = (SimpleDateFormat) f.clone();
        System.out.println(other.equals(f) && other.hashCode() == f.hashCode());
        System.out.println(other.getNumberFormat() != f.getNumberFormat());
        other.setDateFormatSymbols(symbols);
        System.out.println(!other.equals(f));
        Formatter fmt = new Formatter();
        NumberFormat n = NumberFormat.getIntegerInstance(Locale.US);
        fmt.setNumberFormat(n);
        System.out.println(fmt.uses(n) && fmt.getNumberFormat() == n);
    }
}
