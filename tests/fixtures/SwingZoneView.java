import java.util.ArrayList;
import javax.swing.text.*;

public class SwingZoneView extends ZoneView {
    private final ArrayList<View> discarded = new ArrayList<>();
    SwingZoneView(Element e) { super(e, View.Y_AXIS); }
    protected void unloadZone(View v) { discarded.add(v); super.unloadZone(v); }
    public ViewFactory getViewFactory() { return LabelView::new; }
    void dump() {
        System.out.println(getViewCount());
        for (int i=0; i<getViewCount(); ++i) {
            View v = getView(i);
            System.out.println(v.getStartOffset() + "/" + v.getEndOffset() + "/" + isZoneLoaded(v)
                    + "/" + getViewIndexAtPosition(v.getStartOffset()));
        }
        System.out.println(getViewIndexAtPosition(getEndOffset()));
    }
    void exercise() {
        System.out.println(getMaximumZoneSize() + "/" + getMaxZonesLoaded());
        try { setMaxZonesLoaded(0); }
        catch (IllegalArgumentException ex) { System.out.println(ex.getMessage()); }
        setMaximumZoneSize(7);
        loadChildren(getViewFactory());
        dump();
        setMaxZonesLoaded(2);
        for (int i=0; i<3; ++i) zoneWasLoaded(new BoxView(getElement(), View.Y_AXIS));
        System.out.println(discarded.size());
        setMaxZonesLoaded(1);
        System.out.println(discarded.size());
    }
    public static void main(String[] args) throws Exception {
        DefaultStyledDocument d = new DefaultStyledDocument();
        d.insertString(0, "one\ntwo\nthree\nlong paragraph\nfour\nfive", null);
        new SwingZoneView(d.getDefaultRootElement()).exercise();
    }
}
