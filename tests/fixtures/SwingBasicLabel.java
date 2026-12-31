import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.basic.BasicLabelUI;

public class SwingBasicLabel {
    static class Metrics extends FontMetrics {
        Metrics(Font font){super(font);}
        public int getHeight(){return 13;}
        public int getAscent(){return 9;}
        public int stringWidth(String s){return 5*s.length();}
        public int charWidth(char c){return 5;}
    }
    static class Label extends JLabel {
        Label(String s, Icon i){super(s,i,SwingConstants.LEFT);}
        public FontMetrics getFontMetrics(Font font){return new Metrics(font);}
    }
    static class Picture implements Icon {
        public int getIconWidth(){return 7;}
        public int getIconHeight(){return 5;}
        public void paintIcon(Component c,Graphics g,int x,int y){System.out.println("icon "+x+","+y);}
    }
    static class Delegate extends BasicLabelUI {
        protected String layoutCL(JLabel c,FontMetrics f,String s,Icon i,Rectangle v,Rectangle image,Rectangle text) {
            String result=super.layoutCL(c,f,s,i,v,image,text);
            text.translate(2,1);
            return result;
        }
        protected void paintEnabledText(JLabel l,Graphics g,String s,int x,int y){System.out.println("text "+s+" "+x+","+y);}
        protected void paintDisabledText(JLabel l,Graphics g,String s,int x,int y){System.out.println("off "+s+" "+x+","+y);}
    }
    public static void main(String[] args){
        Picture picture=new Picture();
        Label l=new Label("Test",picture);
        l.setFont(new Font("Dialog",Font.PLAIN,12));
        l.setBorder(BorderFactory.createEmptyBorder(2,3,4,5));
        l.setIconTextGap(3);
        l.setDisabledIcon(picture);
        l.setSize(90,30);
        Delegate ui=new Delegate();
        l.setUI(ui);
        Dimension size=ui.getPreferredSize(l);
        System.out.println(size.width+"/"+size.height+"/"+ui.getMinimumSize(l).width+"/"+ui.getMaximumSize(l).height);
        Graphics g=new BufferedImage(90,30,BufferedImage.TYPE_INT_RGB).getGraphics();
        try {
            for(int alignment:new int[]{SwingConstants.TOP,SwingConstants.CENTER,SwingConstants.BOTTOM}){
                l.setVerticalAlignment(alignment);
                System.out.println(ui.getBaseline(l,90,30)+"/"+ui.getBaselineResizeBehavior(l).name());
                ui.paint(g,l);
            }
            l.setEnabled(false);
            ui.paint(g,l);
            l.setText(null);
            size=ui.getPreferredSize(l);
            System.out.println(size.width+"/"+size.height+"/"+ui.getBaseline(l,90,30));
        }finally{g.dispose();}
    }
}
