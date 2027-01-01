import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.synth.*;

public class SwingSynthMenus extends SynthMenuItemUI {
    static class Paint extends SynthPainter {
        public void paintMenuItemBackground(SynthContext c,Graphics g,int x,int y,int w,int h) {
            System.out.println("fill/" + c.getComponentState() + "/" + w + "/" + h);
        }
        public void paintMenuItemBorder(SynthContext c,Graphics g,int x,int y,int w,int h) {
            System.out.println("border/" + x + "/" + y + "/" + w + "/" + h);
        }
    }
    static class Style extends SynthStyle {
        protected Color getColorForState(SynthContext c,ColorType type) { return Color.BLUE; }
        protected Font getFontForState(SynthContext c) { return new Font("Dialog",0,12); }
        public SynthPainter getPainter(SynthContext c) { return new Paint(); }
        public Object get(SynthContext c,Object key) {
            if ("MenuItem.textIconGap".equals(key)) return Integer.valueOf(6);
            if ("Menu.delay".equals(key)) return Integer.valueOf(43);
            return null;
        }
    }
    protected void paint(SynthContext c,Graphics g) {
        System.out.println("item/" + c.getComponentState() + "/" + defaultTextIconGap
            + "/" + acceleratorDelimiter);
    }
    void run() {
        JMenuBar bar = new JMenuBar();
        JPopupMenu p = new JPopupMenu();
        JMenu menu = new JMenu("Edit");
        JMenuItem item = new JMenuItem("Copy");
        JCheckBoxMenuItem check = new JCheckBoxMenuItem();
        JRadioButtonMenuItem radio = new JRadioButtonMenuItem();
        Style style = new Style();
        SynthStyleFactory old = SynthLookAndFeel.getStyleFactory();
        SynthLookAndFeel.setStyleFactory(new SynthStyleFactory() {
            public SynthStyle getStyle(JComponent c, Region r) { return style; }
        });
        try {
            SynthMenuBarUI barUI = new SynthMenuBarUI();
            SynthPopupMenuUI popupUI = new SynthPopupMenuUI();
            SynthMenuUI menuUI = new SynthMenuUI();
            SynthCheckBoxMenuItemUI checkUI = new SynthCheckBoxMenuItemUI();
            SynthRadioButtonMenuItemUI radioUI = new SynthRadioButtonMenuItemUI();
            bar.setUI(barUI);
            p.setUI(popupUI);
            menu.setUI(menuUI);
            item.setUI(this);
            check.setUI(checkUI);
            radio.setUI(radioUI);
            System.out.println((barUI.getContext(bar).getRegion()==Region.MENU_BAR) + "/"
                + (popupUI.getContext(p).getRegion()==Region.POPUP_MENU) + "/" + menu.getDelay());
            item.setArmed(true);
            item.setSize(80,20);
            Graphics g = new BufferedImage(80,20,BufferedImage.TYPE_INT_RGB).getGraphics();
            update(g,item);
            paintBorder(getContext(item),g,1,2,30,16);
            g.dispose();
            menu.setSelected(true);
            menu.setEnabled(false);
            check.setSelected(true);
            check.setEnabled(false);
            radio.setSelected(true);
            System.out.println(menuUI.getContext(menu).getComponentState() + "/"
                + checkUI.getContext(check).getComponentState() + "/"
                + radioUI.getContext(radio).getComponentState());
            bar.setUI(null);
            p.setUI(null);
            menu.setUI(null);
            item.setUI(null);
            check.setUI(null);
            radio.setUI(null);
        } finally {
            SynthLookAndFeel.setStyleFactory(old);
        }
    }
    public static void main(String[] args) { new SwingSynthMenus().run(); }
}
