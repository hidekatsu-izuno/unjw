import javax.swing.text.html.parser.*;

public class SwingDtd extends DTD {
    SwingDtd() { super("demo"); }

    void check() throws Exception {
        System.out.println(this + "/" + elements.size() + "/" + (getElement(p.index) == p));
        Entity e = defEntity("plus", GENERAL | CDATA, '+');
        System.out.println(e.getName() + "/" + e.getString() + "/" + e.getType()
            + "/" + e.isGeneral() + "/" + e.isParameter() + "/" + (getEntity('+') == e));
        System.out.println(getEntity("plus") == defEntity("plus", GENERAL, 'x'));
        AttributeList attrs = defAttributeList("mode", NAME, FIXED, "X", "X|Y", new AttributeList("id"));
        Element el = defElement("entry", EMPTY, true, false, null,
            new String[]{"head"}, new String[]{"p"}, attrs);
        System.out.println(el + "/" + el.isEmpty() + "/" + el.omitStart() + "/" + el.omitEnd()
            + "/" + el.exclusions.get(head.index) + "/" + el.inclusions.get(p.index));
        System.out.println(el.getAttribute("id") + "/" + el.getAttributeByValue("Y")
            + "/" + attrs.getValue() + "/" + attrs.getValues().nextElement());
        System.out.println(AttributeList.name2type("ID") + "/" + AttributeList.type2name(NAME)
            + "/" + Element.name2type("EMPTY") + "/" + Entity.name2type("SDATA"));
        TagElement tag = new TagElement(p, true);
        System.out.println(tag.getHTMLTag() + "/" + tag.fictional() + "/" + tag.breaksFlow());
        putDTDHash("demo", this);
        System.out.println(getDTD("DEMO") == this);
    }
    public static void main(String[] args) throws Exception { new SwingDtd().check(); }
}
