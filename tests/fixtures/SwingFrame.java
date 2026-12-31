import javax.swing.*;
import javax.swing.event.*;

public class SwingFrame extends InternalFrameAdapter {
    final String name;
    SwingFrame(String name){this.name=name;}
    void log(InternalFrameEvent e){
        JInternalFrame f=e.getInternalFrame();
        System.out.println(name+" "+e.paramString()+" "+f.getTitle()+" "+f.isClosed()+" "+f.isIcon());
    }
    public void internalFrameClosing(InternalFrameEvent e){log(e);}
    public void internalFrameClosed(InternalFrameEvent e){log(e);}
    public void internalFrameIconified(InternalFrameEvent e){log(e);}
    public void internalFrameDeiconified(InternalFrameEvent e){log(e);}
    public static void main(String[] args) throws Exception {
        JInternalFrame f=new JInternalFrame("test",true,true,true,true);
        System.out.println(f.getTitle()+" "+f.getUIClassID()+" "+f.getDefaultCloseOperation());
        System.out.println(f.isResizable()+" "+f.isClosable()+" "+f.isMaximizable()+" "+f.isIconifiable());
        f.setMaximum(true);
        System.out.println(f.isMaximum()+" "+f.isResizable());
        f.setMaximum(false);
        for(int id=InternalFrameEvent.INTERNAL_FRAME_FIRST;id<=InternalFrameEvent.INTERNAL_FRAME_LAST+1;id++){
            InternalFrameEvent e=new InternalFrameEvent(f,id);
            System.out.println(e.getID()+" "+e.paramString()+" "+(e.getInternalFrame()==f));
        }
        SwingFrame a=new SwingFrame("first"),b=new SwingFrame("second");
        f.addInternalFrameListener(a);
        f.addInternalFrameListener(b);
        System.out.println(f.getInternalFrameListeners()[0]==b);
        f.setIcon(true);
        f.setIcon(true);
        f.setIcon(false);
        f.removeInternalFrameListener(b);
        f.setTitle("renamed");
        f.setDefaultCloseOperation(WindowConstants.DO_NOTHING_ON_CLOSE);
        f.doDefaultCloseAction();
        f.setClosed(true);
        f.dispose();
    }
}
