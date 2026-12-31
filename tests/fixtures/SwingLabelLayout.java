import java.awt.*;
import javax.swing.*;
public class SwingLabelLayout implements SwingConstants {
    static class Metrics extends FontMetrics {
        Metrics() { super(new Font("Dialog",Font.PLAIN,12)); }
        public int getHeight() { return 13; }
        public int stringWidth(String s) { return 5*s.length(); }
        public int charWidth(char c) { return 5; }
    }
    static class Picture implements Icon {
        public int getIconWidth(){return 11;}
        public int getIconHeight(){return 17;}
        public void paintIcon(Component c,Graphics g,int x,int y){}
    }
    static String show(Rectangle r){return r.x+","+r.y+","+r.width+","+r.height;}
    static void check(JComponent c,String text,Icon icon,int align,int textX,int textY,int width){
        Rectangle view=new Rectangle(4,5,width,30);
        Rectangle image=new Rectangle(1,2,0,0);
        Rectangle label=new Rectangle();
        Metrics fm=new Metrics();
        String result=c==null?
            SwingUtilities.layoutCompoundLabel(fm,text,icon,CENTER,align,textY,textX,view,image,label,3):
            SwingUtilities.layoutCompoundLabel(c,fm,text,icon,CENTER,align,textY,textX,view,image,label,3);
        System.out.println(result+"/"+show(image)+"/"+show(label));
    }
    public static void main(String[] args){
        Picture picture=new Picture();
        check(null,"text",picture,LEFT,RIGHT,CENTER,100);
        check(null,"abcdefgh",picture,CENTER,LEFT,TOP,40);
        check(null,"abcdefgh",null,CENTER,RIGHT,BOTTOM,10);
        check(null,null,picture,RIGHT,CENTER,BOTTOM,45);
        check(null,"x",picture,LEADING,TRAILING,CENTER,80);
        JPanel panel=new JPanel();
        check(panel,"x",picture,LEADING,TRAILING,CENTER,80);
        panel.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        check(panel,"x",picture,LEADING,TRAILING,CENTER,80);
        check(panel,"x",picture,TRAILING,CENTER,TOP,80);
    }
}
