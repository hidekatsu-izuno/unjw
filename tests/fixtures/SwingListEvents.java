import java.util.Arrays;
import javax.swing.*;

public class SwingListEvents {
    static void show(JList<String> list) {
        System.out.println(Arrays.toString(list.getSelectedIndices())+" "+list.getSelectedValuesList());
    }
    public static void main(String[] args) {
        DefaultListModel<String> model=new DefaultListModel<>();
        for(String s:new String[]{"red","green","blue","cyan"}) model.addElement(s);
        JList<String> list=new JList<>(model);
        list.setSelectionInterval(1,2);
        model.add(0,"white");
        show(list);
        model.remove(1);
        show(list);
        model.set(1,"yellow");
        show(list);
        DefaultListModel<String> replacement=new DefaultListModel<>();
        replacement.addElement("orange");
        list.setModel(replacement);
        list.setSelectedIndex(0);
        model.removeAllElements();
        show(list);
        list.updateUI();
        replacement.add(0,"pink");
        show(list);
        replacement.removeAllElements();
        show(list);
    }
}
