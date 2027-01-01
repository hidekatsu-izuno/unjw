import java.awt.*;

public class AwtLayoutSizeProbe {
    static class Padded extends Panel {
        Padded(LayoutManager layout) { super(layout); }
        public Insets getInsets() { return new Insets(1, 2, 3, 4); }
    }
    static class Item extends Canvas {
        final int baseline;
        Item(int width, int height, int baseline) {
            this.baseline = baseline;
            setMinimumSize(new Dimension(width / 2, height / 2));
            setPreferredSize(new Dimension(width, height));
        }
        public int getBaseline(int w, int h) { return Math.min(h, baseline); }
    }
    static class Resizable extends Item {
        final BaselineResizeBehavior behavior;
        Resizable(BaselineResizeBehavior behavior) {
            super(26, 18, 11);
            this.behavior = behavior;
        }
        public BaselineResizeBehavior getBaselineResizeBehavior() { return behavior; }
        public int getBaseline(int width, int height) {
            if (behavior == BaselineResizeBehavior.CONSTANT_DESCENT) return height - 7;
            if (behavior == BaselineResizeBehavior.CENTER_OFFSET) return height / 2 + 2;
            return Math.min(height, 11);
        }
    }

    static class Dynamic extends Item {
        Dynamic() { super(13, 16, 7); }
        public int getBaseline(int w, int h) {
            System.out.println("query " + w + " " + h);
            return w >= 50 ? h / 2 : h / 3;
        }
    }
    static void dynamicBaseline() {
        Panel p = new Panel(new GridBagLayout());
        GridBagConstraints c = new GridBagConstraints();
        c.anchor = GridBagConstraints.BASELINE;
        c.weightx = c.weighty = 1;
        p.add(new Item(16, 24, 18), c);
        c.fill = GridBagConstraints.BOTH;
        p.add(new Dynamic(), c);
        bounds(p, 120, 90);
        bounds(p, 85, 39);
        bounds(p, 70, 28);
    }
    static void baselines() {
        Canvas canvas = new Canvas();
        System.out.println(canvas.getBaselineResizeBehavior());
        try {
            canvas.getBaseline(1, -1);
            throw new AssertionError();
        } catch (IllegalArgumentException expected) {}
        for (Component.BaselineResizeBehavior behavior : Component.BaselineResizeBehavior.values()) {
            if (Component.BaselineResizeBehavior.valueOf(behavior.name()) != behavior)
                throw new AssertionError();
            GridBagLayout grid = new GridBagLayout();
            Panel p = new Padded(grid);
            GridBagConstraints c = new GridBagConstraints();
            c.weightx = 1;
            c.weighty = 1;
            c.anchor = GridBagConstraints.BASELINE_LEADING;
            c.fill = GridBagConstraints.VERTICAL;
            p.add(new Resizable(behavior), c);
            c.insets = new Insets(2, 1, 3, 1);
            c.fill = GridBagConstraints.NONE;
            c.anchor = GridBagConstraints.BASELINE_TRAILING;
            p.add(new Item(15, 24, 17), c);
            c.anchor = GridBagConstraints.ABOVE_BASELINE;
            p.add(new Item(13, 13, 1), c);
            c.anchor = GridBagConstraints.BELOW_BASELINE_LEADING;
            p.add(new Item(14, 15, 1), c);
            report(p);
            bounds(p, 140, 85);
            p.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
            bounds(p, 139, 81);
        }
    }
    static class Custom extends FlowLayout {
        Dimension preferred = new Dimension(88, 42);
        public Dimension preferredLayoutSize(Container c) { return preferred; }
        public Dimension minimumLayoutSize(Container c) { return new Dimension(20, 30); }
    }
    static void report(Panel panel) {
        LayoutManager layout = panel.getLayout();
        System.out.println(panel.getPreferredSize() + " " + panel.getMinimumSize());
        System.out.println(layout.preferredLayoutSize(panel) + " " + layout.minimumLayoutSize(panel));
    }
    static void bounds(Panel panel, int width, int height) {
        panel.setSize(width, height);
        panel.doLayout();
        for (Component child : panel.getComponents())
            System.out.println(child.getBounds() + " " + child.isVisible());
    }
    static void gridBounds(Panel p, GridBagLayout layout, int width, int height) {
        bounds(p, width, height);
        System.out.println(layout.getLayoutOrigin());
        System.out.println(layout.location(35, 15));
        for (int[] tracks : layout.getLayoutDimensions())
            for (int value : tracks) System.out.println(value);
        for (double[] weights : layout.getLayoutWeights())
            for (double value : weights) System.out.println(value);
    }
    static void basic(LayoutManager layout) {
        Panel p = new Padded(layout);
        report(p);
        p.add("first", new Item(31, 14, 12));
        p.add("second", new Item(24, 26, 4));
        Item last = new Item(55, 23, 19);
        p.add("last", last);
        last.setVisible(false);
        bounds(p, 121, 87);
        report(p);
        p.setPreferredSize(new Dimension(3, 4));
        p.setMinimumSize(new Dimension(1, 2));
        report(p);
        p.setPreferredSize(null);
        p.setMinimumSize(null);
        last.setVisible(true);
        report(p);
        bounds(p, 81, 63);
        p.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        bounds(p, 102, 61);
        if (layout instanceof CardLayout) {
            for (Component child : p.getComponents()) child.setVisible(false);
            bounds(p, 50, 47);
        }
    }
    static class Manual implements LayoutManager {
        public void addLayoutComponent(String name, Component child) {
            System.out.println("add " + name + " " + child.getParent().getComponentCount());
        }
        public void removeLayoutComponent(Component child) {
            System.out.println("remove " + (child.getParent() != null));
        }
        public Dimension preferredLayoutSize(Container p) { return new Dimension(45, 30); }
        public Dimension minimumLayoutSize(Container p) { return new Dimension(10, 5); }
        public void layoutContainer(Container p) {
            synchronized (p.getTreeLock()) {
                for (int i = 0; i < p.getComponentCount(); i++) {
                    Component child = p.getComponent(i);
                    if (child.getTreeLock() != p.getTreeLock()) throw new AssertionError();
                    child.setBounds(i * 5, 4, p.getWidth() / 2, p.getHeight() - 8);
                }
            }
        }
    }
    static class Manual2 extends Manual implements LayoutManager2 {
        public void addLayoutComponent(Component child, Object value) {
            System.out.println("object " + value + " " + child.getParent().getComponentCount());
        }
        public void invalidateLayout(Container p) { System.out.println("invalidate"); }
        public float getLayoutAlignmentX(Container p) { return 0.25f; }
        public float getLayoutAlignmentY(Container p) { return 0.75f; }
        public Dimension maximumLayoutSize(Container p) { return new Dimension(300, 500); }
    }
    static void manual(LayoutManager layout) {
        Panel p = new Panel(layout);
        p.setSize(140, 66);
        p.add(new Canvas());
        p.add("named", new Canvas());
        p.add(new Canvas(), Integer.valueOf(7));
        p.invalidate();
        Component parent = p;
        if (parent.getTreeLock() != new Panel().getTreeLock()) throw new AssertionError();
        parent.doLayout();
        p.getComponent(0).doLayout();
        System.out.println(p.getComponent(2).getBounds());
        report(p);
        p.remove(1);
        p.removeAll();
    }
    static class Responsive extends Canvas {
        final boolean row;
        Responsive(boolean row) { this.row = row; }
        public Dimension getPreferredSize() {
            System.out.println("measuring " + getWidth() + " " + getHeight());
            return row ? new Dimension(24, getWidth() / 10) : new Dimension(getHeight() / 3, 12);
        }
    }
    static void borderRegions() {
        BorderLayout layout = new BorderLayout(4, 5);
        Panel panel = new Padded(layout);
        Responsive first = new Responsive(true);
        Responsive start = new Responsive(false);
        Item west = new Item(32, 7, 1);
        Item north = new Item(11, 14, 2);
        panel.add(first, BorderLayout.PAGE_START);
        panel.add(start, BorderLayout.LINE_START);
        panel.add(west, BorderLayout.WEST);
        panel.add(north, BorderLayout.NORTH);
        panel.add(new Item(18, 15, 1));
        panel.add(new Item(16, 13, 1), BorderLayout.SOUTH);
        if (layout.getLayoutComponent(BorderLayout.NORTH) != north ||
                layout.getLayoutComponent(panel, BorderLayout.NORTH) != first ||
                layout.getLayoutComponent(panel, BorderLayout.WEST) != start ||
                layout.getConstraints(null) != null) throw new AssertionError();
        System.out.println(layout.getConstraints(first) + " " + layout.getConstraints(start));
        report(panel);
        bounds(panel, 170, 112);
        panel.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        if (layout.getLayoutComponent(panel, BorderLayout.EAST) != start ||
                layout.getLayoutComponent(panel, BorderLayout.WEST) != west) throw new AssertionError();
        bounds(panel, 205, 127);
        first.setVisible(false);
        report(panel);
        bounds(panel, 186, 114);
        panel.remove(first);
        if (layout.getConstraints(first) != null ||
                layout.getLayoutComponent(panel, BorderLayout.NORTH) != north) throw new AssertionError();
        bounds(panel, 181, 115);
        Item replacement = new Item(5, 5, 1);
        panel.add(replacement, BorderLayout.WEST);
        if (layout.getConstraints(west) != null) throw new AssertionError();
        panel.remove(replacement);
        if (layout.getLayoutComponent(BorderLayout.WEST) != null) throw new AssertionError();
        layout.addLayoutComponent(BorderLayout.WEST, west);
        layout.removeLayoutComponent(west);
        layout.addLayoutComponent(west, null);
        if (layout.getLayoutComponent(BorderLayout.CENTER) != west) throw new AssertionError();
        try {
            layout.getLayoutComponent(panel, BorderLayout.LINE_END);
            throw new AssertionError();
        } catch (IllegalArgumentException expected) {}
        try {
            layout.addLayoutComponent(west, Integer.valueOf(3));
            throw new AssertionError();
        } catch (IllegalArgumentException expected) {}
        panel.removeAll();
        if (layout.getLayoutComponent(BorderLayout.CENTER) != null) throw new AssertionError();
    }
    static class ManagedGrid extends GridBagLayout {
        GridBagConstraints stored(Component child) { return lookupConstraints(child); }
        protected void arrangeGrid(Container parent) {
            System.out.println("arrange");
            super.arrangeGrid(parent);
        }
        protected void ArrangeGrid(Container parent) {
            System.out.println("legacy");
            super.ArrangeGrid(parent);
        }
    }

    static void management() {
        for (LayoutManager layout : new LayoutManager[] {
                new FlowLayout(FlowLayout.TRAILING, 5, 9), new FlowLayout(17),
                new GridLayout(3, 2, 1, 7), new CardLayout(2, 5), new BorderLayout(),
                new GridBagLayout(), new ManagedGrid()}) System.out.println(layout.toString());
        ManagedGrid grid = new ManagedGrid();
        Panel host = new Panel(grid);
        GridBagConstraints c = new GridBagConstraints();
        c.gridx = 2;
        Canvas a = new Canvas(), b = new Canvas(), d = new Canvas();
        grid.addLayoutComponent(a, c);
        c.gridx = 4;
        host.add(a);
        host.add(b, c);
        grid.stored(a).gridy = 3;
        System.out.println(grid.getConstraints(a).gridx + " " + grid.getConstraints(a).gridy);
        GridBagConstraints retained = grid.stored(b);
        grid.setConstraints(b, c);
        retained.gridx = 11;
        if (grid.stored(b) == retained) throw new AssertionError();
        grid.getConstraints(b).gridx = 10;
        System.out.println(grid.stored(b).gridx);
        host.setSize(100, 70);
        host.doLayout();
        host.remove(a);
        System.out.println(grid.getConstraints(a).gridx + " " + grid.getConstraints(b).gridx);
        grid.removeLayoutComponent(b);
        System.out.println(grid.getConstraints(b).gridx);
        try {
            grid.addLayoutComponent(b, "invalid");
            throw new AssertionError();
        } catch (IllegalArgumentException expected) {}
        host.removeAll();
        CardLayout cards = new CardLayout();
        Panel deck = new Panel(cards);
        deck.add("first", a);
        deck.add("second", b);
        deck.add("first", d);
        cards.show(deck, "first");
        System.out.println(a.isVisible() + " " + b.isVisible() + " " + d.isVisible());
        deck.remove(d);
        System.out.println(a.isVisible() + " " + b.isVisible() + " " + d.isVisible());
        cards.show(deck, "second");
        cards.removeLayoutComponent(b);
        System.out.println(a.isVisible() + " " + b.isVisible());
        cards.addLayoutComponent("replaced", b);
        cards.show(deck, "replaced");
        System.out.println(a.isVisible() + " " + b.isVisible());
        b.setVisible(false);
        cards.previous(deck);
        System.out.println(a.isVisible() + " " + b.isVisible());
    }

    static class Validating extends Panel {
        int layouts;
        boolean root, fail;
        Validating(boolean root) { super(null); this.root = root; }
        public boolean isValidateRoot() { return root; }
        public void doLayout() {
            layouts++;
            if (fail) throw new IllegalArgumentException();
            super.doLayout();
        }
    }

    static void validation() {
        Validating outer = new Validating(false);
        Validating inner = new Validating(true);
        Canvas child = new Canvas();
        outer.add(inner);
        inner.add(child);
        outer.validate();
        System.out.println("unrealized " + outer.isValid() + " " + outer.layouts);
        outer.addNotify();
        outer.validate();
        outer.validate();
        System.out.println("validated " + outer.layouts + " " + inner.layouts + " " + child.isValid());
        child.setSize(25, 18);
        System.out.println("resize " + outer.isValid() + " " + inner.isValid() + " " + child.isValid());
        child.revalidate();
        System.out.println("root " + outer.isValid() + " " + inner.isValid() + " " + child.isValid());
        outer.validate();
        child.setLocation(4, 5);
        System.out.println("move " + outer.isValid() + " " + inner.isValid() + " " + child.isValid());
        outer.validate();
        child.setLocale(java.util.Locale.JAPAN);
        System.out.println("locale " + outer.isValid() + " " + child.isValid());
        outer.validate();
        inner.add(new Canvas());
        System.out.println("add " + outer.isValid() + " " + inner.isValid());
        inner.fail = true;
        try { outer.validate(); throw new AssertionError(); }
        catch (IllegalArgumentException expected) {}
        inner.fail = false;
        outer.validate();
        System.out.println("retry " + inner.isValid() + " " + inner.layouts + " " + outer.layouts);
        inner.remove(child);
        System.out.println("remove " + outer.isValid() + " " + child.isValid());
        outer.removeNotify();
        System.out.println("removed " + outer.isValid() + " " + inner.isValid());
    }

    static void gridArithmetic(int rows, int columns, int children) {
        GridLayout grid = new GridLayout(rows, columns);
        Panel panel = new Panel(grid);
        for (int i = 0; i < children; i++) panel.add(new Canvas());
        for (int op = 0; op < 3; op++) {
            try {
                if (op == 0) grid.preferredLayoutSize(panel);
                else if (op == 1) grid.minimumLayoutSize(panel);
                else grid.layoutContainer(panel);
                System.out.println("grid ok");
            } catch (ArithmeticException e) {
                System.out.println("grid " + e.getMessage());
            }
        }
    }

    public static void main(String[] args) {
        gridArithmetic(-1, 0, 0);
        gridArithmetic(-1, 0, 2);
        gridArithmetic(0, -1, 2);
        validation();
        management();
        borderRegions();
        baselines();
        dynamicBaseline();
        manual(new Manual());
        manual(new Manual2());
        FlowLayout flow = new FlowLayout(FlowLayout.TRAILING, 7, 3);
        basic(flow);
        flow.setAlignOnBaseline(true);
        System.out.println(flow.getAlignOnBaseline());
        basic(flow);
        basic(new GridLayout(2, 8, 3, 5));
        basic(new GridLayout(0, 2, 4, 2));
        basic(new CardLayout(4, 7));
        Panel border = new Padded(new BorderLayout(5, 3));
        border.add(new Item(30, 16, 4), BorderLayout.WEST);
        border.add(new Item(111, 12, 8), BorderLayout.PAGE_START);
        border.add(new Item(35, 18, 9));
        Item south = new Item(80, 21, 1);
        border.add(south, BorderLayout.SOUTH);
        report(border);
        bounds(border, 188, 99);
        south.setVisible(false);
        bounds(border, 147, 80);
        report(border);
        Panel outer = new Panel();
        outer.add(border);
        report(outer);

        GridBagLayout bag = new GridBagLayout();
        Panel p = new Padded(bag);
        GridBagConstraints c = new GridBagConstraints();
        c.insets = new Insets(1, 2, 3, 4);
        c.ipadx = 5;
        c.ipady = 3;
        c.weightx = 1;
        p.add(new Item(14, 8, 1), c);
        c.gridwidth = GridBagConstraints.REMAINDER;
        c.weightx = 2;
        p.add(new Item(20, 13, 1), c);
        c.gridwidth = 2;
        c.gridheight = 2;
        p.add(new Item(93, 22, 1), c);
        report(p);
        gridBounds(p, bag, 199, 150);
        gridBounds(p, bag, 72, 51);
        bag.columnWidths = new int[]{60, 80, 15};
        bag.rowHeights = new int[]{42, 10, 8};
        bag.columnWeights = new double[]{1, 2, 0};
        report(p);
        gridBounds(p, bag, 245, 163);
        c.fill = GridBagConstraints.HORIZONTAL;
        c.anchor = GridBagConstraints.SOUTHEAST;
        bag.setConstraints(p.getComponent(2), c);
        gridBounds(p, bag, 302, 126);
        Custom custom = new Custom();
        Panel test = new Panel(custom);
        test.getPreferredSize().width = 0;
        report(test);
    }
}
