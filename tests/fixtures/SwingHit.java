import javax.swing.*;
import java.awt.*;
public class SwingHit {
    static class Part extends JComponent {
        String label;
        Part(String name) {label=name;}
        public void updateUI(){System.out.println("update/"+label);}
        public void validate(){System.out.println("validate/"+label);}
        public void repaint(){if(label!=null)System.out.println("repaint/"+label);}
        public boolean contains(int x,int y){return x!=3 && super.contains(x,y);}
    }
    public static void main(String[] args){
        Part root=new Part("root"),front=new Part("front"),back=new Part("back");
        Container middle=new Container();
        root.setBounds(0,0,100,100);
        middle.setBounds(0,0,100,100);
        front.setBounds(5,5,30,30);
        back.setBounds(4,4,40,40);
        root.add(middle);
        middle.add(front);
        middle.add(back);
        System.out.println(SwingUtilities.getDeepestComponentAt(root,7,7)==front);
        System.out.println(SwingUtilities.getDeepestComponentAt(root,8,8)==back);
        System.out.println(SwingUtilities.getDeepestComponentAt(root,100,100)==null);
        front.setVisible(false);
        System.out.println(SwingUtilities.getDeepestComponentAt(root,7,7)==back);
        SwingUtilities.updateComponentTreeUI(root);
    }
}
