import java.awt.*;
import javax.swing.*;

public class SwingListGeometry {
    static void size(Dimension size){System.out.println(size.width+"/"+size.height);}
    static void bounds(Rectangle r){
        System.out.println(r==null?"null":r.x+","+r.y+" "+r.width+"/"+r.height);
    }
    static void check(JList<String> list,int orientation,boolean rtl){
        list.setLayoutOrientation(orientation);
        list.setComponentOrientation(rtl?ComponentOrientation.RIGHT_TO_LEFT:ComponentOrientation.LEFT_TO_RIGHT);
        size(list.getPreferredSize());
        size(list.getPreferredScrollableViewportSize());
        bounds(list.getCellBounds(1,1));
        bounds(list.getCellBounds(2,4));
        bounds(list.getCellBounds(5,8));
        Point p=list.indexToLocation(3);
        System.out.println(p.x+","+p.y+" "+list.locationToIndex(new Point(42,15)));
        System.out.println(list.getFirstVisibleIndex()+"/"+list.getLastVisibleIndex());
        Rectangle view=new Rectangle(5,6,60,25);
        System.out.println(list.getScrollableUnitIncrement(view,SwingConstants.VERTICAL,1)+"/"+list.getScrollableBlockIncrement(view,SwingConstants.VERTICAL,1));
    }
    public static void main(String[] args) {
        JList<String> list=new JList<>(new String[]{"a","b","c","d","e"});
        list.setFixedCellHeight(12);
        list.setFixedCellWidth(27);
        list.setVisibleRowCount(2);
        list.setBorder(BorderFactory.createEmptyBorder(2,3,4,5));
        list.setSize(90,53);
        check(list,JList.VERTICAL,false);
        check(list,JList.VERTICAL_WRAP,true);
        check(list,JList.HORIZONTAL_WRAP,false);
        list.setCellRenderer((l,v,i,s,f)->{
            JPanel p=new JPanel();
            p.setPreferredSize(new Dimension(10+i,8+2*i));
            return p;
        });
        list.setFixedCellHeight(-1);
        list.setFixedCellWidth(-1);
        check(list,JList.VERTICAL,false);
        list.setPrototypeCellValue("sample");
        System.out.println(list.getFixedCellWidth()+"/"+list.getFixedCellHeight());
        list.setCellRenderer((l,v,i,s,f)->{
            JPanel p=new JPanel();
            p.setPreferredSize(new Dimension(27,11));
            return p;
        });
        System.out.println(list.getFixedCellWidth()+"/"+list.getFixedCellHeight());
    }
}
