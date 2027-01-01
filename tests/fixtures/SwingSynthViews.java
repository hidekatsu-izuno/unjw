import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.ComponentUI;
import javax.swing.plaf.synth.*;
import javax.swing.tree.*;

public class SwingSynthViews {
    static class Painter extends SynthPainter {
        void record(SynthContext ctx, String kind, int w, int h) {
            System.out.println(ctx.getRegion().getName()+"/"+kind+"/"+w+"/"+h);
        }
        public void paintListBackground(SynthContext ctx,Graphics g,int x,int y,int w,int h) {
            record(ctx,"background",w,h);
        }
        public void paintListBorder(SynthContext ctx,Graphics g,int x,int y,int w,int h) {
            record(ctx,"border",w,h);
        }
        public void paintTreeBackground(SynthContext ctx,Graphics g,int x,int y,int w,int h) {
            record(ctx,"background",w,h);
        }
        public void paintTreeBorder(SynthContext ctx,Graphics g,int x,int y,int w,int h) {
            record(ctx,"border",w,h);
        }
        public void paintTableHeaderBackground(SynthContext ctx,Graphics g,int x,int y,int w,int h) {
            record(ctx,"background",w,h);
        }
        public void paintTableHeaderBorder(SynthContext ctx,Graphics g,int x,int y,int w,int h) {
            record(ctx,"border",w,h);
        }
        public void paintTableBackground(SynthContext ctx,Graphics g,int x,int y,int w,int h) {
            record(ctx,"background",w,h);
        }
        public void paintTableBorder(SynthContext ctx,Graphics g,int x,int y,int w,int h) {
            record(ctx,"border",w,h);
        }
    }
    static final class Style extends SynthStyle {
        private final Painter painter = new Painter();
        public SynthPainter getPainter(SynthContext ctx) { return painter; }
        protected Font getFontForState(SynthContext ctx) { return new Font("Dialog",Font.PLAIN,12); }
        protected Color getColorForState(SynthContext ctx,ColorType type) { return Color.BLUE; }
        public Object get(SynthContext ctx,Object key) {
            if ("List.cellHeight".equals(key)) return Integer.valueOf(21);
            if ("Tree.leftChildIndent".equals(key)) return Integer.valueOf(13);
            if ("Tree.rightChildIndent".equals(key)) return Integer.valueOf(6);
            if ("Table.rowHeight".equals(key)) return Integer.valueOf(24);
            return super.get(ctx,key);
        }
    }
    static void show(ComponentUI ui,JComponent c,Style style) {
        c.setSize(100,40);
        SynthUI synth = (SynthUI)ui;
        SynthContext ctx = synth.getContext(c);
        System.out.println(ctx.getRegion().getName()+"/"+(ctx.getStyle()==style)+"/"+ctx.getComponentState());
        c.setEnabled(false);
        System.out.println(synth.getContext(c).getComponentState());
        c.setEnabled(true);
        Graphics g = new BufferedImage(100,40,BufferedImage.TYPE_INT_ARGB).getGraphics();
        g.setClip(0,0,100,40);
        ui.update(g,c);
        synth.paintBorder(ctx,g,1,2,98,36);
        g.dispose();
    }
    public static void main(String[] args) {
        JList<String> l = new JList<>();
        JTable t = new JTable(0,0);
        JTree r = new JTree(new DefaultMutableTreeNode("R"));
        SynthStyleFactory old = SynthLookAndFeel.getStyleFactory();
        final Style style = new Style();
        SynthLookAndFeel.setStyleFactory(new SynthStyleFactory() {
            public SynthStyle getStyle(JComponent c,Region region) { return style; }
        });
        try {
            l.setUI(new SynthListUI());
            show(l.getUI(),l,style);
            System.out.println(l.getFixedCellHeight());
            System.out.println(((JComponent)l.getCellRenderer()).getName());
            t.setUI(new SynthTableUI());
            show(t.getUI(),t,style);
            System.out.println(t.getRowHeight());
            t.getTableHeader().setUI(new SynthTableHeaderUI());
            show(t.getTableHeader().getUI(),t.getTableHeader(),style);
            t.getTableHeader().setUI(null);
            SynthTreeUI treeUI = new SynthTreeUI();
            r.setUI(treeUI);
            show(treeUI,r,style);
            System.out.println(treeUI.getLeftChildIndent()+"/"+treeUI.getRightChildIndent());
            System.out.println(((JComponent)r.getCellRenderer()).getName());
            System.out.println(treeUI.getExpandedIcon()!=null);
            t.setRowHeight(38);
            LookAndFeel.installProperty(t,"rowHeight",Integer.valueOf(14));
            LookAndFeel.installProperty(r,"rowHeight",Integer.valueOf(14));
            System.out.println(t.getRowHeight()+"/"+r.getRowHeight());
            r.setRowHeight(22);
            r.setScrollsOnExpand(false);
            r.setShowsRootHandles(false);
            LookAndFeel.installProperty(r,"rowHeight",Integer.valueOf(12));
            LookAndFeel.installProperty(r,"scrollsOnExpand",Boolean.TRUE);
            LookAndFeel.installProperty(r,"showsRootHandles",Boolean.TRUE);
            System.out.println(r.getRowHeight()+"/"+r.getScrollsOnExpand()+"/"+r.getShowsRootHandles());
            r.setUI(null);
            t.setUI(null);
            l.setUI(null);
        } finally {
            SynthLookAndFeel.setStyleFactory(old);
        }
    }
}
