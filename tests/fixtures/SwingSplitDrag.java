import java.awt.Dimension;
import java.awt.event.MouseEvent;
import javax.swing.*;
import javax.swing.plaf.basic.BasicSplitPaneUI;
import javax.swing.plaf.basic.BasicSplitPaneDivider;

public class SwingSplitDrag extends BasicSplitPaneUI {
    static class Handle extends BasicSplitPaneDivider {
        Handle(BasicSplitPaneUI ui) { super(ui); }
        void drag(boolean horizontal) {
            mouseHandler.mouseEntered(event(MouseEvent.MOUSE_ENTERED,1,1));
            System.out.println(isMouseOver());
            MouseEvent down = event(MouseEvent.MOUSE_PRESSED,1,1);
            mouseHandler.mousePressed(down);
            mouseHandler.mouseDragged(event(MouseEvent.MOUSE_DRAGGED,horizontal?11:1,horizontal?1:11));
            System.out.println(down.isConsumed()+"/"+splitPaneUI.getLastDragLocation()+"/"+splitPane.getDividerLocation());
            mouseHandler.mouseReleased(event(MouseEvent.MOUSE_RELEASED,horizontal?14:1,horizontal?1:14));
            mouseHandler.mouseExited(event(MouseEvent.MOUSE_EXITED,1,1));
            System.out.println(isMouseOver()+"/"+splitPaneUI.getLastDragLocation()+"/"+splitPane.getDividerLocation());
        }
        MouseEvent event(int id,int x,int y) {
            return new MouseEvent(this,id,1,0,x,y,1,false);
        }
    }
    public BasicSplitPaneDivider createDefaultDivider(){ return new Handle(this); }
    void check(boolean continuous) {
        splitPane.setContinuousLayout(continuous);
        splitPane.setDividerLocation(60);
        splitPane.doLayout();
        startDragging();
        System.out.println(beginDragDividerLocation+"/"+getLastDragLocation()+"/"+draggingHW);
        dragDividerTo(72);
        System.out.println(getLastDragLocation()+"/"+splitPane.getDividerLocation());
        finishDraggingTo(75);
        System.out.println(getLastDragLocation()+"/"+splitPane.getDividerLocation());
        splitPane.doLayout();
        ((Handle)divider).drag(getOrientation()==JSplitPane.HORIZONTAL_SPLIT);
    }
    public static void main(String[] args) {
        JPanel a=new JPanel(), b=new JPanel();
        a.setMinimumSize(new Dimension(10,10));
        b.setMinimumSize(new Dimension(10,10));
        JSplitPane pane=new JSplitPane(JSplitPane.HORIZONTAL_SPLIT,false,a,b);
        SwingSplitDrag ui=new SwingSplitDrag();
        pane.setUI(ui);
        pane.setSize(310,220);
        ui.check(false);
        pane.setOrientation(JSplitPane.VERTICAL_SPLIT);
        ui.check(true);
    }
}
