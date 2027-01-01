import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.basic.BasicListUI;

public class SwingListUIPaint extends BasicListUI {
    static class Cell extends JComponent implements ListCellRenderer<String> {
        Color color;
        public Component getListCellRendererComponent(JList<? extends String> l,String v,int i,boolean s,boolean f) {
            System.out.println(i+"/"+v+"/"+s+"/"+f);
            color = s ? Color.BLUE : Color.YELLOW;
            return this;
        }
        public void paint(Graphics g) {
            g.setColor(color);
            g.fillRect(0,0,getWidth(),getHeight());
        }
    }
    protected void paintCell(Graphics g,int row,Rectangle r,ListCellRenderer renderer,
            ListModel data,ListSelectionModel selection,int lead) {
        System.out.println(r.x+"/"+r.y+"/"+r.width+"/"+r.height+"/"+lead);
        super.paintCell(g,row,r,renderer,data,selection,lead);
    }
    void draw(int x,int y,int w,int h) {
        BufferedImage img = new BufferedImage(60,40,BufferedImage.TYPE_INT_RGB);
        Graphics g = img.getGraphics();
        g.setClip(x,y,w,h);
        paint(g,list);
        g.dispose();
        System.out.println(img.getRGB(5,5)+"/"+img.getRGB(25,15)+"/"+img.getRGB(45,15));
    }
    public static void main(String[] args) {
        JList<String> l = new JList<>(new String[]{"a","b","c","d","e","f"});
        l.setSize(60,40);
        l.setCellRenderer(new Cell());
        l.setFixedCellWidth(20);
        l.setFixedCellHeight(10);
        SwingListUIPaint ui = new SwingListUIPaint();
        l.setUI(ui);
        l.setSelectedIndex(1);
        ui.draw(0,11,60,17);
        l.setVisibleRowCount(2);
        l.setLayoutOrientation(JList.HORIZONTAL_WRAP);
        ui.draw(0,0,60,20);
        l.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        l.setLayoutOrientation(JList.VERTICAL_WRAP);
        ui.draw(0,0,60,20);
    }
}
