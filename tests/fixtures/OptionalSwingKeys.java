import java.awt.*;
import java.awt.event.*;
import java.util.*;
import java.util.concurrent.*;
import javax.swing.*;
import javax.swing.table.TableCellEditor;
import javax.swing.plaf.basic.*;
import static java.awt.event.KeyEvent.*;

public class OptionalSwingKeys {
    static Robot robot;
    static Set<String> only=new HashSet<>();
    static <T> T edt(Callable<T> call) throws Exception {
        if(SwingUtilities.isEventDispatchThread()) return call.call();
        FutureTask<T> f=new FutureTask<>(call);
        SwingUtilities.invokeAndWait(f);
        return f.get();
    }
    static String result(boolean bug,String info){ return (bug?"REPRO ":"CLEAR ")+info; }
    static int failures;
    static void check(String id,Callable<String> test)throws Exception {
        if(!only.isEmpty()&&!only.contains(id))return;
        try {
            if(robot==null){ robot=new Robot(); robot.setAutoDelay(20); }
            String result=test.call();
            System.out.println("JDK-"+id+" "+result);
            if(!result.startsWith("CLEAR ")) failures++;
        }catch(Throwable t){
            failures++;
            Throwable cause=t instanceof ExecutionException?t.getCause():t;
            System.out.println("JDK-"+id+" ERROR "+cause);
            cause.printStackTrace(System.out);
        }finally {
            edt(()->{
                MenuSelectionManager.defaultManager().clearSelectedPath();
                for(Window w:Window.getWindows())if(w.isDisplayable())w.dispose();
                return null;
            });
        }
    }
    static void settle(){
        robot.waitForIdle();robot.delay(100);robot.waitForIdle();
    }
    static void press(int...keys){
        for(int k:keys) robot.keyPress(k);
        for(int i=keys.length-1;i>=0;i--)robot.keyRelease(keys[i]);
        settle();
    }
    static void click(Component c)throws Exception{
        Point p=edt(()->{Point b=c.getLocationOnScreen();b.translate(c.getWidth()/2,c.getHeight()/2);return b;});
        robot.mouseMove(p.x,p.y);
        robot.mousePress(InputEvent.BUTTON1_DOWN_MASK);
        robot.mouseRelease(InputEvent.BUTTON1_DOWN_MASK);
        settle();
    }
    static Component focus(){return KeyboardFocusManager.getCurrentKeyboardFocusManager().getFocusOwner();}
    static String owner(){
        Component c=focus();
        return c==null?"null":c.getClass().getSimpleName()+"/"+c.getName();
    }
    static JFrame show(Component c,int w,int h){
        JFrame f=new JFrame("OptionalSwingKeys");
        f.setDefaultCloseOperation(JFrame.DISPOSE_ON_CLOSE);
        f.add(c);f.setBounds(60,60,w,h);f.setVisible(true);
        return f;
    }
    static String combo()throws Exception{
        var c=edt(()->{
            String[] months=new String[12];
            for(int i=0;i<12;i++)months[i]=Integer.toString(i+1);
            var box=new JComboBox<>(months);
            box.setSelectedItem(months[3]);box.setSelectedItem(months[2]);
            var f=new JFrame();
            f.add(box);f.pack();f.setLocation(160,100);f.setVisible(true);
            return box;
        });
        settle();click(c);
        return edt(()->{
            if(!c.isPopupVisible())return "INCONCLUSIVE no popup";
            JList<?> l=((ComboPopup)c.getUI().getAccessibleChild(c,0)).getList();
            int i=c.getSelectedIndex();
            var cell=l.getCellBounds(i,i);
            return result(l.getSelectedIndex()!=i || !l.getVisibleRect().intersects(cell),
                 "selected="+i+" popupSelection="+l.getSelectedIndex()+" visible="+l.getFirstVisibleIndex()+".."+l.getLastVisibleIndex());
        });
    }
    static class Compound extends AbstractCellEditor implements TableCellEditor {
        JTextField first=new JTextField("1",4),second=new JTextField("2",4);
        JPanel panel=new JPanel(new BorderLayout());
        Compound(){
            first.setName("first");second.setName("second");
            panel.add(first,BorderLayout.WEST);panel.add(second);panel.add(new JTextField("3",4),BorderLayout.EAST);
        }
        public Object getCellEditorValue(){return null;}
        public Component getTableCellEditorComponent(JTable t,Object v,boolean s,int r,int c){return panel;}
    }
    static String compoundTab()throws Exception{
        var edit=edt(()->{
            JTable t=new JTable(2,2);
            Compound e=new Compound();
            t.getColumnModel().getColumn(0).setCellEditor(e);
            t.getColumnModel().getColumn(1).setCellEditor(new Compound());
            t.setRowHeight(26);
            JPanel p=new JPanel(new BorderLayout());
            p.add(new JScrollPane(t));p.add(new JButton("Button"),BorderLayout.SOUTH);
            show(p,550,200);
            t.changeSelection(0,0,false,false);
            t.editCellAt(0,0);
            return e;
        });
        settle();click(edit.first);
        if(!edt(edit.first::hasFocus))return "INCONCLUSIVE initial="+edt(OptionalSwingKeys::owner);
        press(VK_TAB);
        if(!edt(edit.second::hasFocus)) return "REPRO first -> "+edt(OptionalSwingKeys::owner);
        press(VK_SHIFT,VK_TAB);
        if(!edt(edit.first::hasFocus)) return "REPRO second -> "+edt(OptionalSwingKeys::owner);
        JTable table=edt(()->(JTable)edit.panel.getParent());
        press(VK_TAB);press(VK_TAB);press(VK_TAB);
        return edt(()->result(table.isEditing() || table.getSelectedColumn()!=1,
                "end -> "+owner()+" selected="+table.getSelectedColumn()));
    }
    @SuppressWarnings("deprecation")
    static String surrender()throws Exception{
        var t=edt(()->new JTable(15,4));
        var next=edt(()->{
            t.setSurrendersFocusOnKeystroke(true);
            t.setRowHeight(25);
            var p=new JPanel(new BorderLayout());
            p.add(new JScrollPane(t));var checks=new JPanel();
            var first=new JCheckBox("First");first.setName("firstCheck");
            checks.add(first);checks.add(new JCheckBox("Second"));p.add(checks,BorderLayout.SOUTH);
            show(p,740,245);
            t.setNextFocusableComponent(first);
            t.changeSelection(14,3,false,false);t.editCellAt(14,3);
            t.scrollRectToVisible(t.getCellRect(14,3,true));
            return first;
        });
        settle();
        Component editor=edt(t::getEditorComponent);
        click(editor);
        if(!edt(editor::hasFocus))return "INCONCLUSIVE initial="+edt(OptionalSwingKeys::owner);
        press(VK_CONTROL,VK_TAB);
        String one=edt(OptionalSwingKeys::owner);
        boolean wrong=!edt(next::hasFocus);
        if(wrong)press(VK_CONTROL,VK_TAB);
        return result(wrong,"ctrlTab="+one+" final="+edt(OptionalSwingKeys::owner));
    }
    static String dividerCaret()throws Exception{
        JTable table=edt(()->new JTable(4,5));
        JSplitPane split=edt(()->{
            var s=new JSplitPane(JSplitPane.HORIZONTAL_SPLIT,new JScrollPane(new JTextArea()),new JScrollPane(table));
            s.setOneTouchExpandable(true);s.setDividerLocation(350);
            show(s,700,180);
            table.changeSelection(0,0,false,false);table.editCellAt(0,0);
            return s;
        });
        settle();
        JTextField field=edt(()->(JTextField)table.getEditorComponent());
        edt(()->{field.getCaret().setBlinkRate(0);return null;});
        click(field);press(VK_A);
        if(!edt(()->field.hasFocus()&&field.getCaret().isVisible()))return "INCONCLUSIVE initial="+edt(OptionalSwingKeys::owner);
        Point p=edt(()->{
            Component bar=((BasicSplitPaneUI)split.getUI()).getDivider();
            var point=bar.getLocationOnScreen();
            point.translate(bar.getWidth()/2,bar.getHeight()/2);return point;
        });
        int before=edt(split::getDividerLocation);
        robot.mouseMove(p.x,p.y);robot.mousePress(InputEvent.BUTTON1_DOWN_MASK);
        for(int d=5;d<=60;d+=5)robot.mouseMove(p.x-d,p.y);
        robot.mouseRelease(InputEvent.BUTTON1_DOWN_MASK);settle();
        boolean lost=edt(()->!field.getCaret().isVisible());
        press(VK_B);
        return edt(()->{
            int now=split.getDividerLocation();
            String detail="divider="+before+"->"+now+" hidden="+lost+" focus="+owner()+" typed="+field.getText();
            return before==now || !field.getText().contains("b")?"INCONCLUSIVE "+detail:
                    result(lost || !field.hasFocus() || table.getEditorComponent()!=field,detail);
        });
    }
    record Popup(JFrame frame,JButton open,JTextArea area,JPopupMenu popup){}
    static Popup openPopup(boolean internal,boolean order)throws Exception{
        Popup x=edt(()->{
            var panel=new JPanel(new FlowLayout());
            JButton open=new JButton("Click me");open.setName("invoker");
            if(order)panel.add(new JButton("Test1"));
            panel.add(open);panel.add(new JButton("Button 2"));
            JTextArea area=new JTextArea();
            area.setLineWrap(true);area.setWrapStyleWord(true);area.setRows(5);
            area.setMargin(new Insets(2,4,2,4));area.setName("popup text");
            JPopupMenu popup=new JPopupMenu();
            popup.add(new JScrollPane(area));
            popup.setPreferredSize(new Dimension(180,105));
            open.addActionListener(e->{
                popup.show(panel,open.getX(),open.getY()+open.getHeight());
                area.requestFocus();
            });
            JFrame frame;
            if(internal){
                var desktop=new JDesktopPane();
                frame=show(desktop,540,340);
                var inner=new JInternalFrame("Internal",true,true,true,true);
                inner.setBounds(20,20,300,230);inner.setContentPane(panel);
                desktop.add(inner);inner.setVisible(true);inner.setSelected(true);
            }else frame=show(panel,540,340);
            if(order)frame.setFocusTraversalPolicy(new ContainerOrderFocusTraversalPolicy());
            return new Popup(frame,open,area,popup);
        });
        settle();
        if(order){edt(()->x.open().requestFocusInWindow());settle();press(VK_SPACE);}
        else click(x.open());
        return x;
    }
    static String popupEsc()throws Exception{
        StringJoiner info=new StringJoiner(" ");
        boolean[] lost=new boolean[2];
        for(int i=0;i<2;i++){
            Popup x=openPopup(i==1,false);
            boolean shown=edt(()->x.popup().isVisible() && x.area().hasFocus());
            String before=edt(OptionalSwingKeys::owner);
            press(VK_ESCAPE);
            boolean visible=edt(()->x.popup().isVisible());
            info.add((i==0?"frame":"internal")+" shown="+shown+" before="+before+" after="+edt(OptionalSwingKeys::owner)+" visible="+visible);
            lost[i]=visible;
            edt(()->{x.popup().setVisible(false);x.frame().dispose();return null;});settle();
            if(!shown)return "INCONCLUSIVE "+info;
        }
        return lost[0]?"INCONCLUSIVE "+info:result(lost[1],info.toString());
    }
    static String popupTab()throws Exception{
        Popup x=openPopup(false,true);
        if(!edt(()->x.popup().isVisible() && x.area().hasFocus()))return "INCONCLUSIVE initial="+edt(OptionalSwingKeys::owner);
        press(VK_CONTROL,VK_TAB);
        String step=edt(OptionalSwingKeys::owner);
        boolean outside=edt(()->x.popup().isVisible() && focus()!=null && !SwingUtilities.isDescendingFrom(focus(),x.popup()));
        press(VK_TAB);
        return edt(()->result(outside || (x.popup().isVisible() && focus()!=null && !SwingUtilities.isDescendingFrom(focus(),x.popup())),
              "ctrlTab="+step+" tab="+owner()+" stillVisible="+x.popup().isVisible()));
    }

    static void inputVerifier() throws Exception {
        JTextField source = edt(() -> new JTextField(8));
        JTextField target = edt(() -> new JTextField(8));
        JFrame frame = edt(() -> {
            JPanel panel = new JPanel();
            panel.add(source);
            panel.add(target);
            source.setInputVerifier(new InputVerifier() {
                public boolean verify(JComponent component) { return false; }
            });
            return show(panel, 300, 120);
        });
        try {
            settle();
            click(source);
            edt(() -> {
                if (!source.hasFocus() || target.requestFocusInWindow()) {
                    throw new AssertionError("input verifier should veto the request");
                }
                target.setVerifyInputWhenFocusTarget(false);
                target.requestFocusInWindow();
                return null;
            });
            settle();
            if (!edt(target::hasFocus)) throw new AssertionError("input verifier opt-out");
        } finally {
            edt(() -> { frame.dispose(); return null; });
        }
        System.out.println("PASS Swing input verifier");
    }

    public static void main(String[] args) throws Exception {
        only.addAll(Arrays.asList(args));
        check("8265189",OptionalSwingKeys::combo);
        check("6225300",OptionalSwingKeys::compoundTab);
        check("6423444",OptionalSwingKeys::surrender);
        check("6726342",OptionalSwingKeys::dividerCaret);
        check("8065535",OptionalSwingKeys::popupEsc);
        check("6468247",OptionalSwingKeys::popupTab);
        if(failures!=0) throw new AssertionError("failed or inconclusive: "+failures);
        if (only.isEmpty()) inputVerifier();
    }
}
