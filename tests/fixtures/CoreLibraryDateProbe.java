import java.text.SimpleDateFormat;
import java.time.Instant;
import java.time.LocalTime;
import java.util.*;

public class CoreLibraryDateProbe {
    public static void main(String[] args) throws Exception {
        SimpleDateFormat f = new SimpleDateFormat("yyyy-MM-dd'T'HH:mm zzzz", Locale.US);
        f.setTimeZone(TimeZone.getTimeZone("Asia/Tokyo"));
        for (String kind : new String[]{"Daylight", "Standard"}) {
            Date parsed = f.parse("1948-12-21T10:00 Japan " + kind + " Time");
            String hour = kind.equals("Daylight") ? "00" : "01";
            if (!Instant.parse("1948-12-21T" + hour + ":00:00Z").equals(parsed.toInstant())) {
                throw new AssertionError(kind);
            }
        }
        String time = String.format(Locale.forLanguageTag("hu-HU"), "%tr", LocalTime.of(16, 55, 59));
        if (!"DU. 04:55:59".equals(time)) throw new AssertionError(time);
        if (Integer.parseInt(args[0]) >= 25) {
            SimpleDateFormat period = new SimpleDateFormat("a", Locale.forLanguageTag("ug"));
            period.setTimeZone(TimeZone.getTimeZone("UTC"));
            for (String label : new String[]{"چ.ب", "چ.ك"}) {
                Date date = period.parse(label);
                if (!label.equals(period.format(date))) throw new AssertionError(label);
            }
        }
    }
}
