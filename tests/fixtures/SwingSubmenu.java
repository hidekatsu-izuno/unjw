import javax.swing.*;

public class SwingSubmenu {
    public static void main(String[] args) {
        JMenuBar bar=new JMenuBar();
        JMenu menu=bar.add(new JMenu("File"));
        System.out.println(menu.getUIClassID()+"/"+menu.getUI().getClass().getName());
        System.out.println(menu.getDelay()+"/"+menu.isTopLevelMenu()+"/"+(bar.getMenu(0)==menu));
        menu.setDelay(300);
        System.out.println(menu.getDelay());
        try { menu.setDelay(-1); } catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        System.out.println(menu.getMenuComponentCount()+"/"+menu.getSubElements().length+"/"+menu.getMenuComponents().length);
        JMenuItem file=menu.add("Save");
        JMenu recent=new JMenu("Recent");
        menu.add(recent);
        JMenuItem doc=recent.add("doc");
        menu.insert("Open",0);
        menu.insertSeparator(2);
        System.out.println(menu.getItemCount()+"/"+menu.getItem(0).getText()+"/"+(menu.getItem(2)==null));
        System.out.println((menu.getPopupMenu().getInvoker()==menu)+"/"+menu.isPopupMenuVisible());
        System.out.println(menu.getSubElements().length+"/"+(menu.getSubElements()[0]==menu.getPopupMenu()));
        System.out.println(menu.isMenuComponent(doc)+"/"+menu.isMenuComponent(menu)+"/"+menu.isMenuComponent(recent.getPopupMenu()));
        System.out.println(menu.isMenuComponent(bar)+"/"+recent.isTopLevelMenu());
        menu.menuSelectionChanged(true);
        System.out.println(menu.isSelected()+"/"+menu.isArmed());
        menu.menuSelectionChanged(false);
        menu.remove(file);
        System.out.println(menu.getMenuComponentCount()+"/"+menu.isMenuComponent(file));
        menu.removeAll();
        System.out.println(menu.getItemCount());
        bar.add(new JPanel());
        System.out.println((bar.getMenu(1)==null)+"/"+(bar.getMenu(2)==null));
        try { bar.getHelpMenu(); } catch (Error e) { System.out.println(e.getMessage()); }
        try { menu.isTearOff(); } catch (Error e) { System.out.println(e.getMessage()); }
    }
}
