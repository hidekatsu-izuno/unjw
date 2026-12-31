import javax.swing.text.TabSet;
import javax.swing.text.TabStop;
public class SwingTabs {
    public static void main(String[] args) {
        TabStop a = new TabStop(-1.5f);
        TabStop b = new TabStop(2f, TabStop.ALIGN_RIGHT, TabStop.LEAD_DOTS);
        TabStop c = new TabStop(3.75f, TabStop.ALIGN_DECIMAL, TabStop.LEAD_EQUALS);
        TabStop[] stops = {a,b,b,c};
        TabSet tabs = new TabSet(stops);
        stops[0] = c;
        System.out.println(tabs);
        System.out.println((tabs.getTab(0) == a) + "/" + tabs.getTabIndex(b) + "/" + tabs.getTabCount());
        for (float x : new float[]{-2f,-1.5f,1f,2f,3f,3.75f,5f,Float.NaN}) {
            System.out.println(tabs.getTabIndexAfter(x) + "/" + tabs.getTabAfter(x));
        }
        TabStop copy = new TabStop(-1.5f);
        System.out.println(copy.equals(a) + "/" + tabs.getTabIndex(copy) + "/" + copy.hashCode());
        System.out.println(tabs.equals(new TabSet(new TabStop[]{copy,b,b,c})) + "/" + tabs.hashCode());
        TabSet empty = new TabSet(null);
        System.out.println(empty + "/" + empty.getTabIndexAfter(1) + "/" + empty.getTabCount());
        try { tabs.getTab(-1); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
    }
}
