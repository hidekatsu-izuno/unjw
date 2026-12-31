import java.util.Calendar;
import java.util.Date;
import java.util.TimeZone;
import javax.swing.SpinnerDateModel;
import javax.swing.event.ChangeEvent;
import javax.swing.event.ChangeListener;

public class SwingDateSpinner {
    static class Limit implements Comparable<Date> {
        final long at;
        Limit(long at) { this.at = at; }
        public int compareTo(Date d) {
            System.out.println("compare " + at + " " + d.getTime());
            return Long.compare(at, d.getTime());
        }
    }
    static String time(Object d) {
        return d == null ? "-" : Long.toString(((Date)d).getTime());
    }
    static void show(SpinnerDateModel m) {
        System.out.println(time(m.getPreviousValue()) + ":" + time(m.getValue()) + ":" + time(m.getNextValue()));
    }
    public static void main(String[] args) {
        TimeZone.setDefault(TimeZone.getTimeZone("UTC"));
        SpinnerDateModel defaults = new SpinnerDateModel();
        System.out.println(defaults.getCalendarField());
        Date d = new Date(0);
        SpinnerDateModel m = new SpinnerDateModel(d, new Limit(-1), new Limit(1000), Calendar.SECOND);
        d.setTime(99);
        m.getDate().setTime(77);
        show(m);
        m.addChangeListener(new ChangeListener() {
            public void stateChanged(ChangeEvent e) {
                SpinnerDateModel model = (SpinnerDateModel)e.getSource();
                System.out.println("change " + model.getCalendarField() + " " + time(model.getDate()));
            }
        });
        m.setValue(new Date(0));
        m.setValue(m.getNextValue());
        show(m);
        m.setCalendarField(Calendar.MILLISECOND);
        m.setCalendarField(Calendar.MILLISECOND);
        show(m);
        m.setEnd(null);
        m.setStart(null);
        System.out.println((m.getStart() == null) + " " + (m.getEnd() == null));
        m.setValue(new Date(1580428800000L));
        m.setCalendarField(Calendar.MONTH);
        show(m);
        try { m.setCalendarField(Calendar.ZONE_OFFSET); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        try { m.setValue(null); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        try { new SpinnerDateModel(null, null, null, Calendar.YEAR); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        try { new SpinnerDateModel(new Date(0), new Date(1), null, Calendar.YEAR); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
    }
}
