import java.text.DateFormat;
import java.text.FieldPosition;
import java.text.SimpleDateFormat;
import java.util.Arrays;
import java.util.Date;
import java.util.Locale;
import java.util.TimeZone;

public class DateNumberWidthProbe {
    public static void main(String[] args) {
        SimpleDateFormat format = new SimpleDateFormat("yyyy", Locale.US);
        format.setTimeZone(TimeZone.getTimeZone("UTC"));
        for (int width : new int[] {65536, 70000, 65535, 310, 309, 4, 2}) {
            char[] pattern = new char[width];
            Arrays.fill(pattern, 'y');
            format.applyPattern(new String(pattern) + "-MM-dd");
            FieldPosition year = new FieldPosition(DateFormat.YEAR_FIELD);
            String text = format.format(new Date(0), new StringBuffer(), year).toString();
            System.out.println(width + " " + year.getEndIndex() + " " + text.length() + " " + text.hashCode());
        }
    }
}
