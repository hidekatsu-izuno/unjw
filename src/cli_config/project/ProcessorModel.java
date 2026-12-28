import java.io.*;
import java.lang.annotation.Annotation;
import java.util.*;
import javax.lang.model.element.*;
import javax.lang.model.element.ModuleElement.*;
import javax.lang.model.type.*;
import javax.lang.model.util.*;

// The compiler enters declarations before it attributes bodies. Keep symbols
// across rounds, but expose only the current input through RoundEnvironment.
final class ProcessorModel implements Elements, Types {
    final Map<String,Decl> declarations = new LinkedHashMap<>();
    final Map<String,String> binaries = new HashMap<>();
    final Set<String> inherited = new HashSet<>();
    final Map<String,Pkg> packages = new HashMap<>();
    final Set<Element> roots = new LinkedHashSet<>();
    final Map<String,Set<Element>> annotated = new LinkedHashMap<>();

    static final class Text implements Name {
        final String s;
        Text(String s) { this.s = s; }
        public int length() { return s.length(); }
        public char charAt(int i) { return s.charAt(i); }
        public CharSequence subSequence(int a, int b) { return s.substring(a,b); }
        public boolean contentEquals(CharSequence x) { return s.equals(x.toString()); }
        public String toString() { return s; }
        public int hashCode() { return s.hashCode(); }
        public boolean equals(Object x) { return x instanceof Text && s.equals(x.toString()); }
    }

    static abstract class Annotated {
        final List<AnnotationMirror> annotations = new ArrayList<>();
        public List<? extends AnnotationMirror> getAnnotationMirrors() { return Collections.unmodifiableList(annotations); }
        public <A extends Annotation> A getAnnotation(Class<A> type) {
            List<? extends AnnotationMirror> all=annotations;
            if (this instanceof Decl) all=((Decl)this).model.getAllAnnotationMirrors((Decl)this);
            for (AnnotationMirror a : all) {
                if (a.getAnnotationType().toString().equals(type.getCanonicalName()))
                    return (A)((Use)a).instance(type);
            }
            return null;
        }
        public <A extends Annotation> A[] getAnnotationsByType(Class<A> type) {
            List<Use> found=new ArrayList<>();
            String name=type.getCanonicalName();
            List<? extends AnnotationMirror> all=annotations;
            if (this instanceof Decl) all=((Decl)this).model.getAllAnnotationMirrors((Decl)this);
            for (AnnotationMirror a : all) {
                Use use=(Use)a;
                if (use.type.name.equals(name)) found.add(use);
                else {
                    TypeElement item=use.type.model.getTypeElement(name);
                    if (item==null || !use.type.name.equals(container((Decl)item))) continue;
                    for (ExecutableElement key : use.values.keySet()) {
                        if (!key.getSimpleName().contentEquals("value")) continue;
                        List<?> nested=(List<?>)use.values.get(key).getValue();
                        for (Object entry : nested) found.add((Use)((AnnotationValue)entry).getValue());
                    }
                }
            }
            A[] result = (A[])java.lang.reflect.Array.newInstance(type,found.size());
            for (int i=0;i<found.size();i++) result[i]=(A)found.get(i).instance(type);
            return result;
        }
    }

    static abstract class Node extends Annotated implements Element {
        final ProcessorModel model;
        final ElementKind kind;
        final String name;
        final String signature;
        final Node owner;
        String doc, location;
        final List<AnnotationMirror> typeUses=new ArrayList<>();
        final List<Element> members = new ArrayList<>();
        final Set<Modifier> flags = new LinkedHashSet<>();
        final List<TypeParameterElement> params = new ArrayList<>();
        Node(ProcessorModel m, Node parent, ElementKind k, String n, String t) {
            model=m;
            owner=parent;
            kind=k;
            name=n;
            signature=t;
        }
        public ElementKind getKind() { return kind; }
        public Name getSimpleName() { return new Text(name.substring(name.lastIndexOf('.')+1)); }
        public Element getEnclosingElement() { return owner; }
        public List<? extends Element> getEnclosedElements() { return Collections.unmodifiableList(members); }
        public Set<Modifier> getModifiers() { return Collections.unmodifiableSet(flags); }
        public String toString() { return name; }
        TypeMirror declaredType() {
            Mirror type=(Mirror)model.mirror(signature,this);
            Mirror base=type;
            while (base instanceof Array) base=(Mirror)((Array)base).component;
            base.annotations.addAll(typeUses);
            return type;
        }
        public TypeMirror asType() { return declaredType(); }
        public List<? extends TypeParameterElement> getTypeParameters() { return Collections.unmodifiableList(params); }
    }

    final Map<String,Mod> modules=new LinkedHashMap<>();
    Mod current;
    Mod module(String name) {
        Mod m=modules.get(name);
        if (m==null) { m=new Mod(this,name); modules.put(name,m); }
        return m;
    }
    static final class Mod extends Node implements ModuleElement {
        boolean open;
        final List<Directive> directives=new ArrayList<>();
        Mod(ProcessorModel m,String name) { super(m,null,ElementKind.MODULE,name,name); }
        public Name getQualifiedName() { return new Text(name); }
        public boolean isUnnamed() { return name.isEmpty(); }
        public boolean isOpen() { return open; }
        public List<? extends Directive> getDirectives() { return Collections.unmodifiableList(directives); }
        public TypeMirror asType() { return new None(TypeKind.MODULE,name); }
        public <R,P> R accept(ElementVisitor<R,P> v,P p) { return v.visitModule(this,p); }
        void add(String text) {
            String[] f=text.split(":",-1);
            if (f[0].equals("REQUIRES")) directives.add(new Requires(model.module(f[1]),Boolean.parseBoolean(f[2]),Boolean.parseBoolean(f[3])));
            if (f[0].equals("EXPORTS") || f[0].equals("OPENS")) {
                List<ModuleElement> targets=null;
                if (!f[2].isEmpty()) {
                    targets=new ArrayList<>();
                    for (String target : f[2].split(",")) targets.add(model.module(target));
                }
                if (f[0].equals("EXPORTS")) directives.add(new Exports(model.pkg(f[1]),targets));
                else directives.add(new Opens(model.pkg(f[1]),targets));
            }
            if (f[0].equals("USES")) directives.add(new Uses(model.external(f[1],ElementKind.INTERFACE)));
            if (f[0].equals("PROVIDES")) {
                List<TypeElement> impl=new ArrayList<>();
                for (String s : f[2].split(",")) impl.add(model.external(s,ElementKind.CLASS));
                directives.add(new Provides(model.external(f[1],ElementKind.INTERFACE),impl));
            }
        }
        static final class Requires implements RequiresDirective {
            final Mod dependency;
            final boolean phase,transitive;
            Requires(Mod m,boolean s,boolean t) { dependency=m; phase=s; transitive=t; }
            public boolean isStatic() { return phase; }
            public boolean isTransitive() { return transitive; }
            public ModuleElement getDependency() { return dependency; }
            public DirectiveKind getKind() { return DirectiveKind.REQUIRES; }
            public <R,P> R accept(DirectiveVisitor<R,P> v,P p) { return v.visitRequires(this,p); }
        }
        static final class Exports implements ExportsDirective {
            final Pkg pkg;
            final List<ModuleElement> targets;
            Exports(Pkg p,List<ModuleElement> t) { pkg=p; targets=t; }
            public PackageElement getPackage() { return pkg; }
            public List<? extends ModuleElement> getTargetModules() { return targets; }
            public DirectiveKind getKind() { return DirectiveKind.EXPORTS; }
            public <R,P> R accept(DirectiveVisitor<R,P> v,P p) { return v.visitExports(this,p); }
        }
        static final class Opens implements OpensDirective {
            final Pkg pkg;
            final List<ModuleElement> targets;
            Opens(Pkg p,List<ModuleElement> t) { pkg=p; targets=t; }
            public PackageElement getPackage() { return pkg; }
            public List<? extends ModuleElement> getTargetModules() { return targets; }
            public DirectiveKind getKind() { return DirectiveKind.OPENS; }
            public <R,P> R accept(DirectiveVisitor<R,P> v,P p) { return v.visitOpens(this,p); }
        }
        static final class Uses implements UsesDirective {
            final TypeElement service;
            Uses(TypeElement s) { service=s; }
            public TypeElement getService() { return service; }
            public DirectiveKind getKind() { return DirectiveKind.USES; }
            public <R,P> R accept(DirectiveVisitor<R,P> v,P p) { return v.visitUses(this,p); }
        }
        static final class Provides implements ProvidesDirective {
            final TypeElement service;
            final List<TypeElement> impl;
            Provides(TypeElement s,List<TypeElement> i) { service=s; impl=i; }
            public TypeElement getService() { return service; }
            public List<? extends TypeElement> getImplementations() { return Collections.unmodifiableList(impl); }
            public DirectiveKind getKind() { return DirectiveKind.PROVIDES; }
            public <R,P> R accept(DirectiveVisitor<R,P> v,P p) { return v.visitProvides(this,p); }
        }
    }
    public ModuleElement getModuleElement(CharSequence name) { return modules.get(name.toString()); }
    public ModuleElement getModuleOf(Element e) {
        while (e!=null && !(e instanceof Mod)) e=e.getEnclosingElement();
        return (ModuleElement)e;
    }
    public Set<? extends ModuleElement> getAllModuleElements() { return Collections.unmodifiableSet(new LinkedHashSet<>(modules.values())); }
    public PackageElement getPackageElement(ModuleElement m,CharSequence n) {
        PackageElement p=getPackageElement(n);
        return p!=null && getModuleOf(p)==m ? p : null;
    }
    public TypeElement getTypeElement(ModuleElement m,CharSequence n) {
        TypeElement t=getTypeElement(n);
        return t!=null && getModuleOf(t)==m ? t : null;
    }

    static final class Pkg extends Node implements PackageElement {
        Mod module;
        Pkg(ProcessorModel m, String name) { super(m,null,ElementKind.PACKAGE,name,name); }
        public Element getEnclosingElement() { return module; }
        void attach(Mod parent) {
            if (module!=null) return;
            module=parent;
            parent.members.add(this);
        }
        public Name getQualifiedName() { return new Text(name); }
        public boolean isUnnamed() { return name.isEmpty(); }
        public TypeMirror asType() { return new None(TypeKind.PACKAGE, name); }
        public <R,P> R accept(ElementVisitor<R,P> v,P p) { return v.visitPackage(this,p); }
    }

    static final class Decl extends Node implements TypeElement {
        final List<TypeMirror> interfaces = new ArrayList<>();
        final List<TypeMirror> permitted = new ArrayList<>();
        public List<? extends TypeMirror> getPermittedSubclasses() { return Collections.unmodifiableList(permitted); }
        final List<RecordComponentElement> components = new ArrayList<>();
        Decl(ProcessorModel m, Node parent, ElementKind kind, String name, String base) {
            super(m,parent,kind,name,base);
        }
        public Name getQualifiedName() { return new Text(name); }
        public NestingKind getNestingKind() { return owner instanceof Pkg ? NestingKind.TOP_LEVEL : NestingKind.MEMBER; }
        public TypeMirror getSuperclass() { return model.mirror(signature,this); }
        public List<? extends TypeMirror> getInterfaces() { return Collections.unmodifiableList(interfaces); }
        public List<? extends RecordComponentElement> getRecordComponents() { return Collections.unmodifiableList(components); }
        public TypeMirror asType() {
            List<TypeMirror> args = new ArrayList<>();
            for (TypeParameterElement t : params) args.add(t.asType());
            return new Ref(this,args);
        }
        public <R,P> R accept(ElementVisitor<R,P> v,P p) { return v.visitType(this,p); }
    }

    static final class Var extends Node implements VariableElement {
        Var(Node parent, ElementKind k, String n, String t) { super(parent.model,parent,k,n,t); }
        Value constant;
        public Object getConstantValue() { return constant==null ? null : constant.getValue(); }
        public <R,P> R accept(ElementVisitor<R,P> v,P p) { return v.visitVariable(this,p); }
    }

    static final class Component extends Node implements RecordComponentElement {
        Component(Node parent, String n, String t) { super(parent.model,parent,ElementKind.RECORD_COMPONENT,n,t); }
        public ExecutableElement getAccessor() {
            for (Element e : owner.members)
                if (e instanceof ExecutableElement && e.getSimpleName().contentEquals(name)) return (ExecutableElement)e;
            return null;
        }
        public <R,P> R accept(ElementVisitor<R,P> v,P p) { return v.visitRecordComponent(this,p); }
    }

    static final class Param extends Node implements TypeParameterElement {
        TypeMirror lower=new Null();
        final List<TypeMirror> bounds = new ArrayList<>();
        Param(Node parent,String name) { super(parent.model,parent,ElementKind.TYPE_PARAMETER,name,name); }
        public Element getGenericElement() { return owner; }
        public List<? extends TypeMirror> getBounds() { return Collections.unmodifiableList(bounds); }
        public TypeMirror asType() { return new Generic(this); }
        public <R,P> R accept(ElementVisitor<R,P> v,P p) { return v.visitTypeParameter(this,p); }
    }

    static final class Method extends Node implements ExecutableElement {
        final List<VariableElement> arguments = new ArrayList<>();
        Method(Node parent, ElementKind k, String n, String t) { super(parent.model,parent,k,n,t); }
        public List<? extends VariableElement> getParameters() { return Collections.unmodifiableList(arguments); }
        public TypeMirror getReturnType() { return declaredType(); }
        public TypeMirror getReceiverType() { return model.mirror(""); }
        public TypeMirror asType() { return new Function(this); }
        final List<TypeMirror> thrown = new ArrayList<>();
        boolean varargs;
        Value defaultValue;
        public boolean isVarArgs() { return varargs; }
        public boolean isDefault() { return flags.contains(Modifier.DEFAULT); }
        public List<? extends TypeMirror> getThrownTypes() { return Collections.unmodifiableList(thrown); }
        public AnnotationValue getDefaultValue() { return defaultValue; }
        public <R,P> R accept(ElementVisitor<R,P> v,P p) { return v.visitExecutable(this,p); }
    }

    static abstract class Mirror extends Annotated implements TypeMirror {
        final TypeKind kind;
        final String name;
        Mirror(TypeKind k,String n) { kind=k; name=n; }
        public TypeKind getKind() { return kind; }
        public String toString() { return name; }
    }
    static final class None extends Mirror implements NoType {
        None(TypeKind k,String name) { super(k,name); }
        public <R,P> R accept(TypeVisitor<R,P> v,P p) { return v.visitNoType(this,p); }
    }
    static final class Null extends Mirror implements NullType {
        Null() { super(TypeKind.NULL,"<nulltype>"); }
        public <R,P> R accept(TypeVisitor<R,P> v,P p) { return v.visitNull(this,p); }
    }
    static final class Primitive extends Mirror implements PrimitiveType {
        Primitive(TypeKind k) { super(k,k.name().toLowerCase(Locale.ROOT)); }
        public <R,P> R accept(TypeVisitor<R,P> v,P p) { return v.visitPrimitive(this,p); }
    }
    static final class Array extends Mirror implements ArrayType {
        final TypeMirror component;
        Array(TypeMirror c) { super(TypeKind.ARRAY,c+"[]"); component=c; }
        public TypeMirror getComponentType() { return component; }
        public <R,P> R accept(TypeVisitor<R,P> v,P p) { return v.visitArray(this,p); }
    }
    static final class Generic extends Mirror implements TypeVariable {
        final Param param;
        Generic(Param p) { super(TypeKind.TYPEVAR,p.name); param=p; }
        public Element asElement() { return param; }
        public TypeMirror getUpperBound() { return param.bounds.size()==1 ? param.bounds.get(0) : new Intersection(param.bounds); }
        public TypeMirror getLowerBound() { return param.lower; }
        public <R,P> R accept(TypeVisitor<R,P> v,P p) { return v.visitTypeVariable(this,p); }
    }
    static final class Intersection extends Mirror implements IntersectionType {
        final List<TypeMirror> bounds;
        Intersection(List<TypeMirror> b) { super(TypeKind.INTERSECTION,join(b).replace(",","&")); bounds=b; }
        public List<? extends TypeMirror> getBounds() { return Collections.unmodifiableList(bounds); }
        public <R,P> R accept(TypeVisitor<R,P> v,P p) { return v.visitIntersection(this,p); }
    }
    static final class Wild extends Mirror implements WildcardType {
        final TypeMirror upper, lower;
        Wild(TypeMirror a,TypeMirror b) {
            super(TypeKind.WILDCARD,a != null ? "? extends "+a : b != null ? "? super "+b : "?");
            upper=a; lower=b;
        }
        public TypeMirror getExtendsBound() { return upper; }
        public TypeMirror getSuperBound() { return lower; }
        public <R,P> R accept(TypeVisitor<R,P> v,P p) { return v.visitWildcard(this,p); }
    }
    static final class Missing extends Ref implements ErrorType {
        Missing(Decl d,List<TypeMirror> a) { super(d,a); }
        public TypeKind getKind() { return TypeKind.ERROR; }
        public <R,P> R accept(TypeVisitor<R,P> v,P p) { return v.visitError(this,p); }
    }
    static class Ref extends Mirror implements DeclaredType {
        final Decl decl;
        final List<TypeMirror> args;
        Ref(Decl d,List<TypeMirror> a) {
            super(TypeKind.DECLARED,d.name + (a.isEmpty() ? "" : "<"+join(a)+">"));
            decl=d; args=a;
        }
        public Element asElement() { return decl; }
        public TypeMirror getEnclosingType() {
            if (decl.owner instanceof Decl && !decl.flags.contains(Modifier.STATIC)) return decl.owner.asType();
            return decl.model.mirror("");
        }
        public List<? extends TypeMirror> getTypeArguments() { return Collections.unmodifiableList(args); }
        public <R,P> R accept(TypeVisitor<R,P> v,P p) { return v.visitDeclared(this,p); }
    }
    static String join(List<? extends TypeMirror> list) {
        StringBuilder s = new StringBuilder();
        for (TypeMirror t : list) {
            if (s.length()>0) s.append(',');
            s.append(t);
        }
        return s.toString();
    }
    static final class Function extends Mirror implements ExecutableType {
        final Method method;
        final List<TypeMirror> args, thrown;
        final TypeMirror result;
        final List<TypeVariable> vars=new ArrayList<>();
        Function(Method m) { this(m,parameters(m),m.getReturnType(),m.thrown,false); }
        Function(Method m,List<TypeMirror> a,TypeMirror r,List<TypeMirror> exceptions,boolean erased) {
            super(TypeKind.EXECUTABLE,"("+join(a)+")"+r);
            method=m; args=a; result=r; thrown=exceptions;
            if (!erased) for (TypeParameterElement p : m.params) vars.add((TypeVariable)p.asType());
        }
        static List<TypeMirror> parameters(Method m) {
            List<TypeMirror> result = new ArrayList<>();
            for (VariableElement v : m.arguments) result.add(v.asType());
            return result;
        }
        public List<? extends TypeMirror> getParameterTypes() { return Collections.unmodifiableList(args); }
        public TypeMirror getReturnType() { return result; }
        public List<? extends TypeVariable> getTypeVariables() { return Collections.unmodifiableList(vars); }
        public TypeMirror getReceiverType() { return method.getReceiverType(); }
        public List<? extends TypeMirror> getThrownTypes() { return Collections.unmodifiableList(thrown); }
        public <R,P> R accept(TypeVisitor<R,P> v,P p) { return v.visitExecutable(this,p); }
    }

    static String decode(String s) {
        return s.replace("%09","\t").replace("%0D","\r").replace("%0C","\f")
            .replace("%0A","\n").replace("%3B",";").replace("%7C","|").replace("%25","%");
    }

    // Commas within literals, nested annotations and arrays do not split values.
    static List<String> parts(String s) {
        List<String> result=new ArrayList<>();
        int depth=0, start=0;
        char quote=0;
        for (int i=0;i<s.length();i++) {
            char c=s.charAt(i);
            if (quote!=0) {
                if (c=='\\') i++;
                else if (c==quote) quote=0;
            } else if (c=='"' || c=='\'') quote=c;
            else if (c=='(' || c=='{') depth++;
            else if (c==')' || c=='}') depth--;
            else if (c==',' && depth==0) {
                result.add(s.substring(start,i).trim());
                start=i+1;
            }
        }
        if (!s.substring(start).trim().isEmpty()) result.add(s.substring(start).trim());
        return result;
    }

    static String unquote(String s) {
        StringBuilder value=new StringBuilder();
        for (int i=1;i<s.length()-1;i++) {
            char c=s.charAt(i);
            if (c=='\\') {
                c=s.charAt(++i);
                if (c=='u') {
                    c=(char)Integer.parseInt(s.substring(i+1,i+5),16);
                    i+=4;
                } else {
                    int index="nrtbf".indexOf(c);
                    if (index>=0) c="\n\r\t\b\f".charAt(index);
                }
            }
            value.append(c);
        }
        return value.toString();
    }

    static final class Value implements AnnotationValue {
        final Node member;
        final String signature, raw;
        String location;
        Value(Node m,String s) { this(m,m.signature,s); }
        Value(Node m,String t,String s) { member=m; signature=t; raw=s; }
        public Object getValue() {
            ProcessorModel model=member.model;
            String t=signature;
            if (t.endsWith("[]")) {
                List<AnnotationValue> values=new ArrayList<>();
                String list=raw.startsWith("{") ? raw.substring(1,raw.length()-1) : raw;
                for (String s : parts(list)) values.add(new Value(member,t.substring(0,t.length()-2),s));
                return Collections.unmodifiableList(values);
            }
            if (raw.startsWith("\"")) return unquote(raw);
            if (raw.startsWith("'")) return unquote(raw).charAt(0);
            if (raw.endsWith(".class")) return model.mirror(raw.substring(0,raw.length()-6));
            if (raw.startsWith("@")) {
                int left=raw.indexOf('(');
                List<String> pairs=new ArrayList<>();
                pairs.add(t);
                if (left>=0) for (String s : parts(raw.substring(left+1,raw.length()-1))) {
                    int split=s.indexOf('=');
                    pairs.add(split<0 ? "value="+s : s.substring(0,split).trim()+"="+s.substring(split+1).trim());
                }
                return new Use(model.external(t,ElementKind.ANNOTATION_TYPE),pairs.toArray(new String[0]));
            }
            if (t.equals("boolean")) return Boolean.valueOf(raw);
            if (t.equals("byte")) return Byte.decode(raw);
            if (t.equals("short")) return Short.decode(raw);
            if (t.equals("char")) return (char)Integer.decode(raw).intValue();
            if (t.equals("int")) return Integer.decode(raw);
            if (t.equals("long")) return Long.decode(raw.endsWith("L") || raw.endsWith("l") ? raw.substring(0,raw.length()-1) : raw);
            if (t.equals("float")) return Float.valueOf(raw);
            if (t.equals("double")) return Double.valueOf(raw);
            TypeElement e=model.getTypeElement(t);
            if (e!=null && e.getKind()==ElementKind.ENUM) {
                String simple=raw.substring(raw.lastIndexOf('.')+1);
                for (Element field : e.getEnclosedElements())
                    if (field.getSimpleName().contentEquals(simple)) return field;
            }
            return raw;
        }
        Object proxyValue(Class<?> c) {
            Object v=getValue();
            if (v instanceof TypeMirror) throw new MirroredTypeException((TypeMirror)v);
            if (v instanceof Use) return ((Use)v).instance(c);
            if (v instanceof VariableElement) return Enum.valueOf((Class)c,((VariableElement)v).getSimpleName().toString());
            if (v instanceof List) {
                List<?> items=(List<?>)v;
                Class<?> component=c.getComponentType();
                if (component==Class.class) {
                    List<TypeMirror> mirrors=new ArrayList<>();
                    for (Object item : items) mirrors.add((TypeMirror)((Value)item).getValue());
                    throw new MirroredTypesException(mirrors);
                }
                Object array=java.lang.reflect.Array.newInstance(component,items.size());
                for (int i=0;i<items.size();i++)
                    java.lang.reflect.Array.set(array,i,((Value)items.get(i)).proxyValue(component));
                return array;
            }
            return v;
        }
        public String toString() { return raw; }
        public <R,P> R accept(AnnotationValueVisitor<R,P> v, P p) {
            Object o = getValue();
            if (o instanceof String) return v.visitString((String)o,p);
            if (o instanceof Integer) return v.visitInt((Integer)o,p);
            if (o instanceof Boolean) return v.visitBoolean((Boolean)o,p);
            if (o instanceof Character) return v.visitChar((Character)o,p);
            if (o instanceof Byte) return v.visitByte((Byte)o,p);
            if (o instanceof Short) return v.visitShort((Short)o,p);
            if (o instanceof Long) return v.visitLong((Long)o,p);
            if (o instanceof Float) return v.visitFloat((Float)o,p);
            if (o instanceof Double) return v.visitDouble((Double)o,p);
            if (o instanceof TypeMirror) return v.visitType((TypeMirror)o,p);
            if (o instanceof AnnotationMirror) return v.visitAnnotation((AnnotationMirror)o,p);
            if (o instanceof VariableElement) return v.visitEnumConstant((VariableElement)o,p);
            if (o instanceof List) return v.visitArray((List<AnnotationValue>)o,p);
            return v.visitUnknown(this,p);
        }
    }

    static final class Use implements AnnotationMirror, java.lang.reflect.InvocationHandler {
        final Decl type;
        final Map<ExecutableElement,AnnotationValue> values = new LinkedHashMap<>();
        String location;
        Use(Decl t, String[] pairs) {
            type=t;
            String position=null;
            for (int i=1; i<pairs.length; i++) {
                String pair=pairs[i];
                int split=pair.indexOf('=');
                String key=pair.substring(0,split);
                String raw=decode(pair.substring(split+1));
                if (key.equals("@")) { location=raw; continue; }
                if (key.equals("@value")) { position=raw; continue; }
                ExecutableElement method=null;
                for (Element member : t.members)
                    if (member instanceof ExecutableElement && member.getSimpleName().contentEquals(key))
                        method=(ExecutableElement)member;
                if (method==null) method=new Method(t,ElementKind.METHOD,key,"java.lang.Object");
                Value value=new Value((Node)method,raw);
                value.location=position;
                position=null;
                values.put(method,value);
            }
        }
        public DeclaredType getAnnotationType() { return (DeclaredType)type.asType(); }
        public Map<? extends ExecutableElement,? extends AnnotationValue> getElementValues() {
            return Collections.unmodifiableMap(values);
        }
        public String toString() {
            StringBuilder result=new StringBuilder("@").append(type.name);
            if (values.isEmpty()) return result.toString();
            result.append('(');
            int count=0;
            for (ExecutableElement key : values.keySet()) {
                if (count++>0) result.append(", ");
                if (values.size()!=1 || !key.getSimpleName().contentEquals("value"))
                    result.append(key.getSimpleName()).append('=');
                result.append(values.get(key));
            }
            return result.append(')').toString();
        }
        Object instance(Class<?> c) {
            return java.lang.reflect.Proxy.newProxyInstance(c.getClassLoader(),new Class<?>[]{c},this);
        }
        public Object invoke(Object proxy, java.lang.reflect.Method method, Object[] args) {
            String name = method.getName();
            if (name.equals("annotationType")) return proxy.getClass().getInterfaces()[0];
            if (name.equals("toString")) return toString();
            if (name.equals("hashCode")) return hashCode();
            if (name.equals("equals")) return proxy == args[0];
            Map<? extends ExecutableElement,? extends AnnotationValue> all=type.model.getElementValuesWithDefaults(this);
            for (ExecutableElement key : all.keySet())
                if (key.getSimpleName().contentEquals(name)) return ((Value)all.get(key)).proxyValue(method.getReturnType());
            return method.getDefaultValue();
        }
    }

    static String container(Decl item) {
        for (AnnotationMirror a : item.annotations)
            if (a.getAnnotationType().toString().equals("java.lang.annotation.Repeatable"))
                for (AnnotationValue v : a.getElementValues().values()) return v.getValue().toString();
        return null;
    }

    // Repeatable annotations are exposed as one container in the declaration
    // model. Only getAnnotationsByType expands the container for its caller.
    void groupRepeated(Node node) {
        if (node.annotations.size()<2) return;
        for (int i=0;i<node.annotations.size();i++) {
            Use first=(Use)node.annotations.get(i);
            String name=container(first.type);
            if (name==null) continue;
            StringBuilder list=new StringBuilder("{").append(first);
            boolean repeated=false;
            for (int j=i+1;j<node.annotations.size();) {
                Use next=(Use)node.annotations.get(j);
                if (next.type!=first.type) { j++; continue; }
                list.append(", ").append(next);
                node.annotations.remove(j);
                repeated=true;
            }
            if (repeated) {
                Decl type=external(name,ElementKind.ANNOTATION_TYPE);
                node.annotations.set(i,new Use(type,new String[]{name,"value="+list.append('}')}));
            }
        }
    }

    Pkg pkg(String name) {
        Pkg p=packages.get(name);
        if (p==null) { p=new Pkg(this,name); packages.put(name,p); }
        return p;
    }
    static String prefix(String name) {
        int dot=name.lastIndexOf('.');
        return dot<0 ? "" : name.substring(0,dot);
    }
    Decl external(String name, ElementKind kind) {
        Decl d=declarations.get(name);
        if (d==null) {
            String line=binaries.get(name);
            if (line!=null) {
                enter(Arrays.asList(line.split("\f",-1)),true);
                d=declarations.get(name);
            } else {
                String base = name.equals("java.lang.Object") || kind.isInterface() ? "" : "java.lang.Object";
                d=new Decl(this,pkg(prefix(name)),kind,name,base);
                declarations.put(name,d);
            }
        }
        return d;
    }
    void separateTypeUses(Node node) {
        if (!(node instanceof Var || node instanceof Method || node instanceof Component)) return;
        String target=node.kind.name();
        for (int i=node.annotations.size()-1;i>=0;i--) {
            Use use=(Use)node.annotations.get(i);
            for (AnnotationMirror meta : use.type.annotations) {
                if (!meta.getAnnotationType().toString().equals("java.lang.annotation.Target")) continue;
                for (AnnotationValue v : meta.getElementValues().values()) {
                    String targets=v.toString();
                    if (!targets.contains("TYPE_USE")) continue;
                    node.typeUses.add(0,use);
                    if (!targets.contains(target)) node.annotations.remove(i);
                }
            }
        }
    }

    void clearRound() { roots.clear(); annotated.clear(); }

    // Register all types before resolving forward references in annotations,
    // fields and supertypes. Parent indices follow the parser's nesting depth.
    void readRound() throws IOException {
        clearRound();
        List<String> lines = java.nio.file.Files.readAllLines(new File("/generated/.unjw-round").toPath());
        int start=0;
        while (start<lines.size() && lines.get(start).startsWith("B\t")) {
            String line=lines.get(start++);
            int pos=line.indexOf('\t',2)+1;
            String name=line.substring(pos,line.indexOf('\t',pos));
            if (!binaries.containsKey(name)) binaries.put(name,line);
            int end=line.indexOf('\f');
            String[] header=(end<0 ? line : line.substring(0,end)).split("\t",-1);
            if (header.length>11 && header[11].isEmpty()) pkg(prefix(name)).attach(module(header[10]));
        }
        if (current==null) current=module("");
        for (int i=start;i<lines.size();i++)
            if (lines.get(i).startsWith("0\tMODULE\t")) current=module(lines.get(i).split("\t")[2]);
        enter(lines.subList(start,lines.size()),false);
    }

    void enter(List<String> lines, boolean binary) {
        List<Node> nodes=new ArrayList<>();
        List<Node> parents=new ArrayList<>();
        for (String line : lines) {
            String[] f=line.split("\t",-1);
            int depth=f[0].equals("B") ? 0 : Integer.parseInt(f[0]);
            ElementKind kind=ElementKind.valueOf(f[1]);
            String n=f[2];
            Node owner=depth==0 ? pkg(prefix(n)) : parents.get(depth-1);
            if (depth==0 && f.length>11 && !f[11].isEmpty()) owner=external(f[11],ElementKind.CLASS);
            Node node;
            if (kind==ElementKind.MODULE) {
                node=module(n);
                ((Mod)node).open=f[3].equals("open");
            } else if (kind==ElementKind.PACKAGE) {
                node=pkg(n);
                ((Pkg)node).attach(current);
            }
            else if (kind.isClass() || kind.isInterface()) {
                if (owner instanceof Pkg) ((Pkg)owner).attach(binary ? module(f[10]) : current);
                Decl d=new Decl(this,owner,kind,n,f[3]);
                declarations.put(n,d);
                node=d;
            } else if (kind==ElementKind.METHOD || kind==ElementKind.CONSTRUCTOR) {
                node=new Method(owner,kind,n,f[3]);
            } else if (kind==ElementKind.TYPE_PARAMETER) {
                Param p=new Param(owner,n);
                owner.params.add(p);
                node=p;
            } else if (kind==ElementKind.RECORD_COMPONENT) {
                Component c=new Component(owner,n,f[3]);
                ((Decl)owner).components.add(c);
                node=c;
            } else {
                Var var=new Var(owner,kind,n,f[3]);
                if (kind==ElementKind.PARAMETER) ((Method)owner).arguments.add(var);
                node=var;
            }
            if (!binary && depth==0) roots.add(node);
            if (kind!=ElementKind.PARAMETER && kind!=ElementKind.TYPE_PARAMETER && kind!=ElementKind.PACKAGE && kind!=ElementKind.MODULE)
                owner.members.add(node);
            if (!f[4].isEmpty()) for (String flag : f[4].split(",")) if (!flag.isEmpty()) node.flags.add(Modifier.valueOf(flag));
            if (kind.isInterface()) node.flags.add(Modifier.ABSTRACT);
            if (kind==ElementKind.RECORD) node.flags.add(Modifier.FINAL);
            if (f.length>7 && !f[7].isEmpty()) {
                Value v=new Value(node,decode(f[7]));
                if (node instanceof Method) ((Method)node).defaultValue=v;
                if (node instanceof Var) ((Var)node).constant=v;
            }
            if (node instanceof Method && f.length>8) ((Method)node).varargs=!f[8].isEmpty();
            if (f.length>9 && !f[9].isEmpty()) node.doc=decode(f[9]);
            if (f.length>13) node.location=decode(f[13]);
            if (parents.size()==depth) parents.add(node);
            else parents.set(depth,node);
            nodes.add(node);
        }
        int i=0;
        for (String line : lines) {
            String[] f=line.split("\t",-1);
            Node node=nodes.get(i++);
            if (!f[6].isEmpty()) for (String t : f[6].split(";")) {
                if (node instanceof Mod) ((Mod)node).add(t);
                if (node instanceof Decl) ((Decl)node).interfaces.add(mirror(t,node));
                if (node instanceof Param) ((Param)node).bounds.add(mirror(t,node));
                if (node instanceof Method) ((Method)node).thrown.add(mirror(t,node));
            }
            if (node instanceof Param && ((Param)node).bounds.isEmpty())
                ((Param)node).bounds.add(mirror("java.lang.Object"));
            if (node instanceof Decl && f.length>12 && !f[12].isEmpty()) {
                node.flags.add(Modifier.SEALED);
                for (String t : f[12].split(";")) ((Decl)node).permitted.add(mirror(t,node));
            }
            if (f[5].isEmpty()) continue;
            for (String annotation : f[5].split(";")) {
                String[] parts=annotation.split("[|]");
                Decl type=external(parts[0],ElementKind.ANNOTATION_TYPE);
                node.annotations.add(new Use(type,parts));
                if (type.name.equals("java.lang.annotation.Inherited")) inherited.add(node.name);
            }
        }
        if (binary) return;
        for (Node node : nodes) {
            groupRepeated(node);
            separateTypeUses(node);
        }
        for (Node node : nodes) {
            for (AnnotationMirror a : getAllAnnotationMirrors(node)) {
                String name=a.getAnnotationType().toString();
                Set<Element> set=annotated.get(name);
                if (set==null) { set=new LinkedHashSet<>(); annotated.put(name,set); }
                set.add(node);
            }
        }
    }

    public PackageElement getPackageElement(CharSequence n) { return packages.get(n.toString()); }
    public TypeElement getTypeElement(CharSequence n) {
        String name=n.toString();
        Decl d=declarations.get(name);
        if (d!=null) return d;
        if (binaries.containsKey(name)) return external(name,ElementKind.CLASS);
        return null;
    }
    public Map<? extends ExecutableElement,? extends AnnotationValue> getElementValuesWithDefaults(AnnotationMirror a) {
        Map<ExecutableElement,AnnotationValue> all=new LinkedHashMap<>(a.getElementValues());
        for (Element e : a.getAnnotationType().asElement().getEnclosedElements()) {
            if (!(e instanceof ExecutableElement)) continue;
            ExecutableElement key=(ExecutableElement)e;
            if (!all.containsKey(key) && key.getDefaultValue()!=null) all.put(key,key.getDefaultValue());
        }
        return Collections.unmodifiableMap(all);
    }
    public String getDocComment(Element e) { return ((Node)e).doc; }
    public boolean isDeprecated(Element e) { return e.getAnnotation(Deprecated.class)!=null; }
    public Name getBinaryName(TypeElement t) {
        Element parent=t.getEnclosingElement();
        if (parent instanceof TypeElement) return getName(getBinaryName((TypeElement)parent)+"$"+t.getSimpleName());
        return t.getQualifiedName();
    }
    public PackageElement getPackageOf(Element e) {
        while (e!=null && !(e instanceof PackageElement)) e=e.getEnclosingElement();
        return (PackageElement)e;
    }
    public List<? extends Element> getAllMembers(TypeElement t) {
        List<Element> result=new ArrayList<>();
        Set<Element> visited=new HashSet<>();
        collect(t,t,result,visited);
        return Collections.unmodifiableList(result);
    }
    boolean accessible(Element e,TypeElement from) {
        Set<Modifier> flags=e.getModifiers();
        if (flags.contains(Modifier.PRIVATE)) return false;
        return flags.contains(Modifier.PUBLIC) || flags.contains(Modifier.PROTECTED)
            || getPackageOf(e)==getPackageOf(from);
    }
    void collect(TypeElement root,TypeElement t,List<Element> result,Set<Element> visited) {
        if (!visited.add(t)) return;
        for (Element e : t.getEnclosedElements()) {
            if (t!=root) {
                if (e.getKind()==ElementKind.CONSTRUCTOR || !accessible(e,root)) continue;
                if (e.getKind()==ElementKind.METHOD) {
                    if (t.getKind().isInterface() && e.getModifiers().contains(Modifier.STATIC)) continue;
                    boolean overridden=false;
                    for (Element prior : result) {
                        if (prior.getKind()==ElementKind.METHOD && overrides((ExecutableElement)prior,(ExecutableElement)e,root)) {
                            overridden=true;
                            break;
                        }
                    }
                    if (overridden) continue;
                }
            }
            result.add(e);
        }
        for (TypeMirror m : directSupertypes(t.asType())) {
            Element e=asElement(m);
            if (e instanceof TypeElement) collect(root,(TypeElement)e,result,visited);
        }
    }
    public List<? extends AnnotationMirror> getAllAnnotationMirrors(Element e) {
        List<AnnotationMirror> all=new ArrayList<>(e.getAnnotationMirrors());
        if (!(e instanceof TypeElement)) return Collections.unmodifiableList(all);
        Set<Element> seen=new HashSet<>();
        Set<String> names=new HashSet<>();
        for (AnnotationMirror a : all) names.add(a.getAnnotationType().toString());
        while (e instanceof TypeElement && seen.add(e)) {
            e=asElement(((TypeElement)e).getSuperclass());
            if (e==null) break;
            for (AnnotationMirror a : e.getAnnotationMirrors()) {
                String n=a.getAnnotationType().toString();
                if (inherited.contains(n) && names.add(n)) all.add(a);
            }
        }
        return Collections.unmodifiableList(all);
    }
    public boolean hides(Element a,Element b) {
        if (a==b || !a.getSimpleName().equals(b.getSimpleName()) || a.getKind()!=b.getKind()) return false;
        Element x=a.getEnclosingElement(), y=b.getEnclosingElement();
        if (x==y || !(x instanceof Decl) || !(y instanceof Decl) || !accessible(b,(Decl)x)) return false;
        if (!isSubtype(x.asType(),erasure(y.asType()))) return false;
        if (a.getKind()==ElementKind.METHOD)
            return a.getModifiers().contains(Modifier.STATIC) && b.getModifiers().contains(Modifier.STATIC)
                && isSubsignature((ExecutableType)a.asType(),(ExecutableType)b.asType());
        return a instanceof Decl || a.getKind()==ElementKind.FIELD;
    }
    public boolean overrides(ExecutableElement a,ExecutableElement b,TypeElement t) {
        if (a==b || a.getKind()!=ElementKind.METHOD || b.getKind()!=ElementKind.METHOD
                || !a.getSimpleName().equals(b.getSimpleName()) || a.getEnclosingElement()==b.getEnclosingElement()
                || a.getModifiers().contains(Modifier.STATIC) || b.getModifiers().contains(Modifier.STATIC)
                || a.getModifiers().contains(Modifier.PRIVATE) || !accessible(b,t)) return false;
        DeclaredType site=(DeclaredType)t.asType();
        if (!isSubtype(site,erasure(a.getEnclosingElement().asType()))
                || !isSubtype(site,erasure(b.getEnclosingElement().asType()))) return false;
        if (!isSubtype(a.getEnclosingElement().asType(),erasure(b.getEnclosingElement().asType()))
                && !b.getEnclosingElement().getKind().isInterface()) return false;
        return isSubsignature((ExecutableType)asMemberOf(site,a),(ExecutableType)asMemberOf(site,b));
    }
    public String getConstantExpression(Object value) {
        if (value instanceof String) return "\""+value.toString().replace("\\","\\\\").replace("\"","\\\"").replace("\n","\\n")+"\"";
        if (value instanceof Character) return "'"+value+"'";
        if (value instanceof Long) return value+"L";
        if (value instanceof Float) return value+"f";
        return value.toString();
    }
    public void printElements(Writer w,Element... elements) {
        try { for (Element e : elements) w.write(e.toString()+"\n"); }
        catch (IOException ex) { throw new UncheckedIOException(ex); }
    }
    public Name getName(CharSequence n) { return new Text(n.toString()); }
    public boolean isFunctionalInterface(TypeElement t) {
        if (t.getKind()!=ElementKind.INTERFACE || t.getModifiers().contains(Modifier.SEALED)) return false;
        int count=0;
        for (Element e : getAllMembers(t))
            if (e.getKind()==ElementKind.METHOD && e.getModifiers().contains(Modifier.ABSTRACT)) {
                String signature=e.getSimpleName()+"("+join(((ExecutableType)e.asType()).getParameterTypes())+")";
                if (!signature.equals("equals(java.lang.Object)") && !signature.equals("hashCode()") && !signature.equals("toString()")) count++;
            }
        return count==1;
    }

    TypeMirror mirror(String name) { return mirror(name,null); }
    TypeMirror mirror(String name,Node scope) {
        if (name.startsWith("@{")) {
            int end=name.indexOf('}');
            String list=decode(name.substring(2,end).replace("%2C",",").replace("%3C","<")
                .replace("%3E",">").replace("%7D","}"));
            Mirror t=(Mirror)mirror(name.substring(end+1),scope);
            for (String a : list.split(";")) {
                String[] f=a.split("[|]");
                t.annotations.add(new Use(external(f[0],ElementKind.ANNOTATION_TYPE),f));
            }
            return t;
        }
        if (name.startsWith("[") && name.endsWith("]")) return new Array(mirror(name.substring(1,name.length()-1),scope));
        for (Node n=scope; n!=null; n=n.owner)
            for (TypeParameterElement p : n.params)
                if (p.getSimpleName().contentEquals(name)) return p.asType();
        if (name.isEmpty()) return getNoType(TypeKind.NONE);
        if (name.equals("void")) return getNoType(TypeKind.VOID);
        if (name.endsWith("[]")) return new Array(mirror(name.substring(0,name.length()-2),scope));
        if (name.equals("?")) return new Wild(null,null);
        if (name.startsWith("? extends ")) return new Wild(mirror(name.substring(10),scope),null);
        if (name.startsWith("? super ")) return new Wild(null,mirror(name.substring(8),scope));
        if (name.indexOf('.')<0) {
            for (TypeKind k : TypeKind.values())
                if (k.isPrimitive() && k.name().equalsIgnoreCase(name)) return getPrimitiveType(k);
        }
        List<TypeMirror> args=new ArrayList<>();
        int a=name.indexOf('<');
        if (a>=0) {
            int start=a+1, depth=0;
            for (int i=start; i<name.length(); i++) {
                char c=name.charAt(i);
                if ((c==',' || c=='>') && depth==0) {
                    args.add(mirror(name.substring(start,i),scope));
                    start=i+1;
                }
                if (c=='<') depth++;
                if (c=='>') depth--;
            }
            name=name.substring(0,a);
        }
        if (scope!=null && !binaries.containsKey(name) && !declarations.containsKey(name)) {
            Decl missing=new Decl(this,pkg(prefix(name)),ElementKind.CLASS,name,"java.lang.Object");
            return new Missing(missing,args);
        }
        return new Ref(external(name,ElementKind.CLASS),args);
    }

    public Element asElement(TypeMirror t) {
        if (t instanceof DeclaredType) return ((DeclaredType)t).asElement();
        if (t instanceof TypeVariable) return ((TypeVariable)t).asElement();
        return null;
    }
    public boolean isSameType(TypeMirror a,TypeMirror b) {
        if (a.getKind()!=b.getKind() || a instanceof Wild) return false;
        if (a instanceof Generic) return asElement(a)==asElement(b);
        if (a instanceof Array) return isSameType(((Array)a).component,((Array)b).component);
        if (a instanceof Ref) {
            Ref x=(Ref)a,y=(Ref)b;
            if (x.decl!=y.decl || x.args.size()!=y.args.size()) return false;
            for (int i=0;i<x.args.size();i++) {
                TypeMirror p=x.args.get(i),q=y.args.get(i);
                if (p instanceof Wild && q instanceof Wild && p.toString().equals(q.toString())) continue;
                if (!isSameType(p,q)) return false;
            }
            return true;
        }
        return a.toString().equals(b.toString());
    }
    public boolean isSubtype(TypeMirror a,TypeMirror b) {
        if (isSameType(a,b)) return true;
        if (a.getKind()==TypeKind.NULL) return b instanceof DeclaredType || b instanceof ArrayType || b instanceof Generic;
        if (b instanceof Intersection) {
            for (TypeMirror bound : ((Intersection)b).bounds) if (!isSubtype(a,bound)) return false;
            return true;
        }
        if (a instanceof Intersection) {
            for (TypeMirror bound : ((Intersection)a).bounds) if (isSubtype(bound,b)) return true;
            return false;
        }
        if (a instanceof Array && (b.toString().equals("java.lang.Cloneable") || b.toString().equals("java.io.Serializable"))) return true;
        if (a.getKind().isPrimitive()) {
            if (!b.getKind().isPrimitive()) return false;
            String widening="byte short int long float double";
            String from=a.toString();
            if (from.equals("char")) from="short";
            int i=widening.indexOf(from);
            return i>=0 && i<widening.indexOf(b.toString());
        }
        if (a instanceof ArrayType && b instanceof ArrayType) {
            TypeMirror x=((ArrayType)a).getComponentType(), y=((ArrayType)b).getComponentType();
            return !x.getKind().isPrimitive() && isSubtype(x,y);
        }
        if (a instanceof TypeVariable) return isSubtype(((TypeVariable)a).getUpperBound(),b);
        if (b.toString().equals("java.lang.Object") && (a instanceof ArrayType || a instanceof DeclaredType)) return true;
        if (!(a instanceof Ref) || !(b instanceof Ref)) return false;
        List<TypeMirror> pending=new ArrayList<>();
        Set<String> seen=new HashSet<>();
        pending.add(a);
        for (int i=0; i<pending.size(); i++) {
            TypeMirror t=pending.get(i);
            if (isSameType(t,b)) return true;
            if (t instanceof Ref && ((Ref)t).decl==((Ref)b).decl) {
                List<TypeMirror> actual=((Ref)t).args, expected=((Ref)b).args;
                if (expected.isEmpty()) return true;
                boolean ok=actual.size()==expected.size();
                for (int j=0;ok && j<actual.size();j++) ok=contains(expected.get(j),actual.get(j));
                if (ok) return true;
            }
            if (seen.add(t.toString())) pending.addAll(directSupertypes(t));
        }
        return false;
    }
    public boolean isAssignable(TypeMirror a,TypeMirror b) {
        if (isSubtype(a,b)) return true;
        if (a instanceof PrimitiveType && b instanceof DeclaredType)
            return isSubtype(boxedClass((PrimitiveType)a).asType(),b);
        if (b instanceof PrimitiveType && a instanceof DeclaredType) {
            try { return isSubtype(unboxedType(a),b); } catch (IllegalArgumentException e) { return false; }
        }
        return false;
    }
    public boolean contains(TypeMirror a,TypeMirror b) {
        if (!(a instanceof Wild)) return isSameType(a,b);
        Wild w=(Wild)a;
        if (w.upper==null && w.lower==null) return true;
        if (b instanceof Wild) {
            Wild other=(Wild)b;
            if (w.lower!=null) return other.lower!=null && isSubtype(w.lower,other.lower);
            return isSubtype(other.upper==null ? mirror("java.lang.Object") : other.upper,w.upper);
        }
        return w.lower!=null ? isSubtype(w.lower,b) : isSubtype(b,w.upper);
    }
    public boolean isSubsignature(ExecutableType a,ExecutableType b) {
        String params=join(a.getParameterTypes());
        return params.equals(join(b.getParameterTypes())) || params.equals(join(((ExecutableType)erasure(b)).getParameterTypes()));
    }
    public List<? extends TypeMirror> directSupertypes(TypeMirror t) {
        List<TypeMirror> result=new ArrayList<>();
        if (t instanceof DeclaredType) {
            TypeElement d=(TypeElement)asElement(t);
            TypeMirror parent=d.getSuperclass();
            Ref ref=(Ref)t;
            if (parent.getKind()!=TypeKind.NONE) result.add(adapt(parent,ref));
            for (TypeMirror iface : d.getInterfaces()) result.add(adapt(iface,ref));
            if (result.isEmpty() && d.getKind().isInterface()) result.add(mirror("java.lang.Object"));
        } else if (t instanceof TypeVariable) result.add(((TypeVariable)t).getUpperBound());
        else if (t instanceof ArrayType) {
            result.add(mirror("java.lang.Object"));
            result.add(mirror("java.lang.Cloneable"));
            result.add(mirror("java.io.Serializable"));
        }
        return result;
    }
    public TypeMirror erasure(TypeMirror t) {
        if (t instanceof Function) return transform(t,null);
        if (t instanceof Intersection) return erasure(((Intersection)t).bounds.get(0));
        if (t instanceof Ref) return new Ref(((Ref)t).decl,Collections.emptyList());
        if (t instanceof ArrayType) return new Array(erasure(((ArrayType)t).getComponentType()));
        if (t instanceof TypeVariable) return erasure(((TypeVariable)t).getUpperBound());
        return t;
    }
    static String wrapper(TypeKind k) {
        if (k==TypeKind.INT) return "java.lang.Integer";
        if (k==TypeKind.CHAR) return "java.lang.Character";
        return "java.lang."+k.name().substring(0,1)+k.name().substring(1).toLowerCase(Locale.ROOT);
    }
    public TypeElement boxedClass(PrimitiveType t) { return external(wrapper(t.getKind()),ElementKind.CLASS); }
    public PrimitiveType unboxedType(TypeMirror t) {
        for (TypeKind k : TypeKind.values())
            if (k.isPrimitive() && wrapper(k).equals(t.toString())) return new Primitive(k);
        throw new IllegalArgumentException(t.toString());
    }
    int nextCapture;
    public TypeMirror capture(TypeMirror t) {
        if (!(t instanceof Ref)) return t;
        Ref ref=(Ref)t;
        List<TypeMirror> args=new ArrayList<>(ref.args);
        Ref captured=new Ref(ref.decl,args);
        for (int i=0;i<args.size();i++) {
            TypeMirror arg=args.get(i);
            if (!(arg instanceof Wild)) continue;
            Param p=new Param(ref.decl,"capture#"+(++nextCapture)+" of "+arg);
            p.bounds.add(mirror("java.lang.Object"));
            args.set(i,p.asType());
        }
        for (int i=0;i<args.size();i++) {
            if (!(ref.args.get(i) instanceof Wild)) continue;
            Wild w=(Wild)ref.args.get(i);
            Param p=((Generic)args.get(i)).param;
            if (w.lower!=null) p.lower=w.lower;
            if (i<ref.decl.params.size()) {
                p.bounds.clear();
                for (TypeMirror bound : ref.decl.params.get(i).getBounds()) p.bounds.add(transform(bound,captured));
            }
            if (w.upper!=null) {
                if (isSubtype(w.upper,((Generic)args.get(i)).getUpperBound())) p.bounds.clear();
                p.bounds.add(w.upper);
            }
        }
        return new Ref(ref.decl,args);
    }
    public PrimitiveType getPrimitiveType(TypeKind k) {
        if (!k.isPrimitive()) throw new IllegalArgumentException();
        return new Primitive(k);
    }
    public NullType getNullType() { return new Null(); }
    public NoType getNoType(TypeKind k) {
        if (k==TypeKind.NONE) return new None(k,"none");
        if (k==TypeKind.VOID) return new None(k,"void");
        throw new IllegalArgumentException();
    }
    public ArrayType getArrayType(TypeMirror t) { return new Array(t); }
    public WildcardType getWildcardType(TypeMirror a,TypeMirror b) {
        if (a!=null && b!=null) throw new IllegalArgumentException();
        return new Wild(a,b);
    }
    public DeclaredType getDeclaredType(TypeElement t, TypeMirror... args) {
        return new Ref((Decl)t,Arrays.asList(args));
    }
    public DeclaredType getDeclaredType(DeclaredType owner,TypeElement t,TypeMirror... args) {
        return getDeclaredType(t,args);
    }
    TypeMirror adapt(TypeMirror t,Ref ref) {
        if (ref.args.isEmpty() && !ref.decl.params.isEmpty()) return erasure(t);
        return transform(t,ref);
    }
    List<TypeMirror> transformList(List<TypeMirror> types,Ref ref) {
        List<TypeMirror> result=new ArrayList<>();
        for (TypeMirror t : types) result.add(transform(t,ref));
        return result;
    }
    // A null substitution means erasure of an executable signature.
    TypeMirror transform(TypeMirror t,Ref ref) {
        if (t instanceof Function) {
            Function f=(Function)t;
            return new Function(f.method,transformList(f.args,ref),transform(f.result,ref),transformList(f.thrown,ref),ref==null);
        }
        if (ref==null) return erasure(t);
        if (t instanceof Generic) {
            int i=ref.decl.params.indexOf(((Generic)t).param);
            if (i>=0 && i<ref.args.size()) return ref.args.get(i);
        }
        if (t instanceof Array) return new Array(transform(((Array)t).component,ref));
        if (t instanceof Ref) return new Ref(((Ref)t).decl,transformList(((Ref)t).args,ref));
        if (t instanceof Wild) {
            Wild w=(Wild)t;
            return new Wild(w.upper==null ? null : transform(w.upper,ref),w.lower==null ? null : transform(w.lower,ref));
        }
        return t;
    }
    public TypeMirror asMemberOf(DeclaredType type,Element member) {
        List<TypeMirror> todo=new ArrayList<>();
        Set<Element> seen=new HashSet<>();
        todo.add(type);
        for (int i=0;i<todo.size();i++) {
            Ref ref=(Ref)todo.get(i);
            if (!seen.add(ref.decl)) continue;
            if (member.getEnclosingElement()==ref.decl) {
                if (member.getModifiers().contains(Modifier.STATIC)) return member.asType();
                return adapt(member.asType(),ref);
            }
            todo.addAll(directSupertypes(ref));
        }
        throw new IllegalArgumentException(member.toString());
    }
}
