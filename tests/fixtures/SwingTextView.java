import java.awt.*;
import javax.swing.*;
import javax.swing.event.DocumentEvent;
import javax.swing.text.*;

public class SwingTextView {
    static class Leaf extends View {
        final String name;
        final int start;
        Leaf(Element e, String n, int offset) {
            super(e);
            name = n;
            start = offset;
        }
        public float getPreferredSpan(int axis) { return axis == X_AXIS ? 12 : 7; }
        public void paint(Graphics g, Shape a) {}
        public Shape modelToView(int p, Shape a, Position.Bias b) {
            return new Rectangle(p * 2, 0, b == Position.Bias.Forward ? 1 : 0, 8);
        }
        public int viewToModel(float x, float y, Shape a, Position.Bias[] bias) {
            int result = (int) x / 2 + (bias[0] == Position.Bias.Forward ? 0 : 1);
            bias[0] = Position.Bias.Backward;
            return result;
        }
        public int getStartOffset() { return start; }
        public String getToolTipText(float x, float y, Shape allocation) { return name; }
        public void insertUpdate(DocumentEvent e, Shape a, ViewFactory f) { log("insert", a); }
        public void removeUpdate(DocumentEvent e, Shape a, ViewFactory f) { log("remove", a); }
        public void changedUpdate(DocumentEvent e, Shape a, ViewFactory f) { log("change", a); }
        void log(String op, Shape a) { System.out.println(name + "/" + op + "/" + a.getBounds().x); }
    }

    static class Rows extends JTextArea {
        Rows() { super("abcdefgh"); }
        public Rectangle modelToView(int p) { return new Rectangle(4 * (p % 3), 8 * (p / 3), 1, 8); }
        public java.awt.geom.Rectangle2D modelToView2D(int p) { return modelToView(p); }
    }

    static class Group extends View {
        final View[] children;
        Group(Element e) {
            super(e);
            children = new View[]{new Leaf(e, "a", 0), new Leaf(e, "b", 3), new Leaf(e, "c", 6)};
            for (View v : children) v.setParent(this);
        }
        public int getViewCount() { return children.length; }
        public View getView(int n) { return children[n]; }
        public Shape getChildAllocation(int i, Shape a) { return new Rectangle(i * 5, 0, 8, 10); }
        public int getViewIndex(int p, Position.Bias bias) { return p >= 9 ? -1 : p / 3; }
        public int getResizeWeight(int axis) { return axis == Y_AXIS ? 1 : 0; }
        public float getPreferredSpan(int axis) { return 18; }
        public void paint(Graphics g, Shape a) {}
        public Shape modelToView(int p, Shape a, Position.Bias b) { return null; }
        public int viewToModel(float x, float y, Shape a, Position.Bias[] bias) { return 0; }
        public void preferenceChanged(View v, boolean width, boolean height) {
            System.out.println("pref/" + (v == null ? "all" : ((Leaf) v).name) + "/" + width + "/" + height);
        }
        public void replace(int offset, int count, View[] views) {
            String names = "";
            if (views != null) for (View v : views) names += ((Leaf) v).name;
            System.out.println("replace/" + offset + "/" + count + "/" + names);
        }
    }

    static class Change implements DocumentEvent, DocumentEvent.ElementChange {
        final Document doc;
        final EventType kind;
        Change(Document d, EventType type) { doc = d; kind = type; }
        public int getOffset() { return 3; }
        public int getLength() { return 4; }
        public Document getDocument() { return doc; }
        public EventType getType() { return kind; }
        public ElementChange getChange(Element e) { return kind == EventType.INSERT ? this : null; }
        public int getIndex() { return 1; }
        public Element getElement() { return doc.getDefaultRootElement(); }
        public Element[] getChildrenRemoved() { return new Element[]{getElement()}; }
        public Element[] getChildrenAdded() { return new Element[]{getElement()}; }
    }

    public static void main(String[] args) throws Exception {
        PlainDocument doc = new PlainDocument();
        doc.insertString(0, "abcdefgh", null);
        Element root = doc.getDefaultRootElement();
        Group group = new Group(root);
        View leaf = group.getView(0);
        Rectangle bounds = new Rectangle(0, 0, 30, 10);
        System.out.println(leaf.isVisible() + "/" + leaf.getViewCount() + "/" + (leaf.getParent() == group)
                + "/" + (leaf.getDocument() == doc) + "/" + (leaf.getAttributes() == root.getAttributes()));
        System.out.println(group.getMinimumSpan(View.X_AXIS) + "/" + group.getMinimumSpan(View.Y_AXIS)
                + "/" + (group.getMaximumSpan(View.Y_AXIS) == (float)Integer.MAX_VALUE)
                + "/" + group.getAlignment(View.X_AXIS));
        System.out.println((leaf.breakView(0, 0, 2, 3) == leaf) + "/" + (leaf.createFragment(1, 2) == leaf)
                + "/" + leaf.getBreakWeight(0, 0, 12) + "/" + leaf.getBreakWeight(0, 0, 13));
        System.out.println(group.getViewIndex(6, 4, bounds) + "/" + group.getToolTipText(6, 4, bounds)
                + "/" + group.getToolTipText(22, 9, bounds));
        System.out.println(leaf.modelToView(3, bounds).getBounds().x + "/" + leaf.viewToModel(5, 2, bounds)
                + "/" + leaf.viewToModel(7, 2, bounds));
        leaf.preferenceChanged(null, true, false);
        group.append(leaf);
        group.insert(2, leaf);
        group.remove(1);
        group.removeAll();
        Position.Bias[] bias = new Position.Bias[1];
        for (int d : new int[]{View.NORTH, View.SOUTH, View.EAST, View.WEST}) {
            int entry = leaf.getNextVisualPositionFrom(-1, null, bounds, d, bias);
            int move = leaf.getNextVisualPositionFrom(2, bias[0], bounds, d, bias);
            System.out.println(entry + "/" + move + "/" + (bias[0] == Position.Bias.Forward));
        }
        try { leaf.getNextVisualPositionFrom(9, null, bounds, View.EAST, bias); }
        catch (BadLocationException e) { System.out.println(e.offsetRequested()); }
        try { leaf.getNextVisualPositionFrom(0, null, bounds, 42, bias); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        final Rows rows = new Rows();
        View target = new Leaf(root, "moving", 0) {
            public Container getContainer() { return rows; }
        };
        rows.getCaret().setMagicCaretPosition(new Point(8, 0));
        System.out.println(target.getNextVisualPositionFrom(3, bias[0], bounds, View.NORTH, bias)
                + "/" + target.getNextVisualPositionFrom(4, bias[0], bounds, View.SOUTH, bias));
        ViewFactory factory = new ViewFactory() {
            public View create(Element e) { return new Leaf(e, "created", 3); }
        };
        group.insertUpdate(new Change(doc, DocumentEvent.EventType.INSERT), bounds, factory);
        group.removeUpdate(new Change(doc, DocumentEvent.EventType.REMOVE), bounds, factory);
        group.changedUpdate(new Change(doc, DocumentEvent.EventType.CHANGE), bounds, factory);
        group.setParent(null);
        System.out.println(leaf.getParent() == null);
    }
}
