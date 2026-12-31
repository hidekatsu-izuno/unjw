//! Shared Synth decoration and state resolution for Basic UI delegates.
use super::{
    ColorType, PaintPart, Region, SynthConstants as S, SynthContext, SynthPainter, SynthStyle,
};
use crate::{
    choice::{JComboBox, JList, JTabbedPane},
    colorchooser::{ColorSelectionModel, JColorChooser},
    controls::*,
    desktop::JRootPane,
    filechooser::JFileChooser,
    menu::{JMenu, JMenuBar, JMenuItem},
    panes::JScrollPane,
    plaf::{basic::*, *},
    spinner::{JSpinner, SpinnerModel},
    table_view::{JTable, JTableHeader},
    text::{
        components::{JPasswordField, JTextArea, JTextField},
        editor::{JEditorPane, JTextPane},
        formatter::JFormattedTextField,
    },
    tree_view::JTree,
    windows::JOptionPane,
};
pub trait SynthComponent: Component {
    fn component(&self) -> &JComponent;
    fn region(&self) -> Region;
    fn synth_state(&self) -> u32 {
        let c = self.component();
        if c.disabled { S::DISABLED } else { S::ENABLED }
    }
}
macro_rules! simple_component {
($ty:ty,$name:literal,$($field:ident).+)=>{
impl SynthComponent for $ty{
fn component(&self)->&JComponent{&self.$($field).+}
fn region(&self)->Region{Region::new($name)}
}
};
}
simple_component!(JPanel, "Panel", component);
simple_component!(JMenuBar, "MenuBar", component);
simple_component!(JToolBar, "ToolBar", component);
simple_component!(JToolTip, "ToolTip", component);
simple_component!(JSeparator, "Separator", component);
simple_component!(JProgressBar, "ProgressBar", component);
simple_component!(JSlider, "Slider", component);
simple_component!(JScrollBar, "ScrollBar", component);
simple_component!(JScrollPane, "ScrollPane", component);
simple_component!(JTableHeader, "TableHeader", component);
simple_component!(JTextField, "TextField", text.component);
simple_component!(JTextArea, "TextArea", text.component);
simple_component!(JPasswordField, "PasswordField", field.text.component);
simple_component!(JEditorPane, "EditorPane", text.component);
simple_component!(JTextPane, "TextPane", component);
simple_component!(JDesktopIcon, "DesktopIcon", component);
macro_rules! model_component{
($ty:ident,$name:literal $(,$bound:ident)?)=>{
impl<T $(:$bound)?> SynthComponent for $ty<T>{
fn component(&self)->&JComponent{&self.component}
fn region(&self)->Region{Region::new($name)}
}
}
}
model_component!(JList, "List");
model_component!(JComboBox, "ComboBox");
model_component!(JTabbedPane, "TabbedPane");
model_component!(JTable, "Table");
model_component!(JTree, "Tree");
model_component!(JColorChooser, "ColorChooser", ColorSelectionModel);
model_component!(JSpinner, "Spinner", SpinnerModel);
model_component!(JOptionPane, "OptionPane");
model_component!(JFileChooser, "FileChooser");
model_component!(JRootPane, "RootPane");
impl<T> SynthComponent for JFormattedTextField<T> {
    fn component(&self) -> &JComponent {
        &self.field.text.component
    }
    fn region(&self) -> Region {
        Region::new("FormattedTextField")
    }
}
impl SynthComponent for JMenuItem {
    fn component(&self) -> &JComponent {
        &self.button.label.component
    }
    fn region(&self) -> Region {
        Region::new("MenuItem")
    }
    fn synth_state(&self) -> u32 {
        let m = self.button.model.borrow().state();
        let state = if !m.enabled {
            S::DISABLED
        } else if m.armed {
            S::MOUSE_OVER
        } else {
            S::ENABLED
        };
        if m.selected {
            state | S::SELECTED
        } else {
            state
        }
    }
}
impl SynthComponent for JMenu {
    fn component(&self) -> &JComponent {
        self.item.component()
    }
    fn region(&self) -> Region {
        Region::new("Menu")
    }
    fn synth_state(&self) -> u32 {
        let m = self.item.button.model.borrow().state();
        if !m.enabled {
            S::DISABLED
        } else if m.selected {
            S::MOUSE_OVER | S::SELECTED
        } else {
            self.item.synth_state()
        }
    }
}
pub trait SynthUI<C: SynthComponent>: ComponentUI<C> {
    fn context<'a>(&'a self, c: &'a C) -> SynthContext<'a>;
    fn paint_border(&self, c: &C, g: &mut dyn Graphics, r: Rectangle);
}
pub struct SynthDelegate<'a, B> {
    pub base: B,
    pub style: &'a SynthStyle,
    pub painter: &'a dyn SynthPainter,
    pub focused: bool,
    pub rollover: bool,
    pub region_override: Option<Region>,
    pub paint_content: bool,
}
impl<'a, B> SynthDelegate<'a, B> {
    pub fn new(base: B, style: &'a SynthStyle, painter: &'a dyn SynthPainter) -> Self {
        Self {
            base,
            style,
            painter,
            focused: false,
            rollover: false,
            region_override: None,
            paint_content: true,
        }
    }
    fn resolve<'b, C: SynthComponent>(&'b self, c: &'b C) -> SynthContext<'b> {
        let mut state = c.synth_state();
        if self.focused {
            state |= S::FOCUSED
        }
        if self.rollover && state & S::DISABLED == 0 {
            state |= S::MOUSE_OVER
        }
        SynthContext {
            component: c.component(),
            style: self.style,
            state,
            region: self.region_override.clone().unwrap_or_else(|| c.region()),
        }
    }
    pub fn paint_region(
        &self,
        g: &mut dyn Graphics,
        c: &impl SynthComponent,
        name: &str,
        state: u32,
        r: Rectangle,
        part: PaintPart,
    ) {
        let ctx = SynthContext {
            component: c.component(),
            style: self.style,
            state,
            region: Region::new(name),
        };
        self.painter.paint(&ctx, part, g, r)
    }
}
impl<C: SynthComponent, B: ComponentUI<C>> ComponentUI<C> for SynthDelegate<'_, B> {
    fn install_ui(&self, c: &mut C) {
        self.base.install_ui(c)
    }
    fn uninstall_ui(&self, c: &mut C) {
        self.base.uninstall_ui(c)
    }
    fn paint(&self, g: &mut dyn Graphics, c: &C) {
        let s = c.size();
        let bounds = Rectangle::new(0, 0, s.width, s.height);
        let ctx = self.resolve(c);
        if self.style.opaque {
            if let Some(bg) = ctx.color(ColorType::Background) {
                g.fill(bg, bounds)
            }
        }
        self.painter.paint(&ctx, PaintPart::Background, g, bounds);
        if self.paint_content && ctx.region.name != "Panel" {
            self.base.paint(g, c)
        }
        self.painter.paint(&ctx, PaintPart::Border, g, bounds)
    }
    fn update(&self, g: &mut dyn Graphics, c: &C) {
        self.paint(g, c)
    }
    fn baseline(&self, c: &C, s: Dimension) -> Option<i32> {
        self.base.baseline(c, s)
    }
    fn preferred_size(&self, c: &C) -> Option<Dimension> {
        let ctx = self.resolve(c);
        if let Some(crate::defaults::Value::Dimension(size)) =
            ctx.get(&format!("{}.preferredSize", ctx.region.name))
        {
            return Some(*size);
        }
        self.base.preferred_size(c)
    }
    fn minimum_size(&self, c: &C) -> Option<Dimension> {
        self.base.minimum_size(c)
    }
    fn maximum_size(&self, c: &C) -> Option<Dimension> {
        self.base.maximum_size(c)
    }
    fn contains(&self, c: &C, x: i32, y: i32) -> bool {
        self.base.contains(c, x, y)
    }
}
impl<C: SynthComponent, B: ComponentUI<C>> SynthUI<C> for SynthDelegate<'_, B> {
    fn context<'a>(&'a self, c: &'a C) -> SynthContext<'a> {
        self.resolve(c)
    }
    fn paint_border(&self, c: &C, g: &mut dyn Graphics, r: Rectangle) {
        self.painter
            .paint(&self.resolve(c), PaintPart::Border, g, r)
    }
}
impl<C: SynthComponent, B: ComboBoxUI<C>> ComboBoxUI<C> for SynthDelegate<'_, B> {
    fn set_popup_visible(&self, c: &mut C, v: bool) {
        self.base.set_popup_visible(c, v)
    }
    fn is_popup_visible(&self, c: &C) -> bool {
        self.base.is_popup_visible(c)
    }
    fn is_focus_traversable(&self, c: &C) -> bool {
        self.base.is_focus_traversable(c)
    }
}
impl<C: SynthComponent, B: ListUI<C>> ListUI<C> for SynthDelegate<'_, B> {
    fn location_to_index(&self, c: &C, p: Point) -> Option<usize> {
        self.base.location_to_index(c, p)
    }
    fn index_to_location(&self, c: &C, i: usize) -> Option<Point> {
        self.base.index_to_location(c, i)
    }
    fn cell_bounds(&self, c: &C, a: usize, b: usize) -> Option<Rectangle> {
        self.base.cell_bounds(c, a, b)
    }
}
impl<C: SynthComponent, B: OptionPaneUI<C>> OptionPaneUI<C> for SynthDelegate<'_, B> {
    fn select_initial_value(&self, c: &mut C) {
        self.base.select_initial_value(c)
    }
    fn contains_custom_components(&self, c: &C) -> bool {
        self.base.contains_custom_components(c)
    }
}
impl<C: SynthComponent, B: TabbedPaneUI<C>> TabbedPaneUI<C> for SynthDelegate<'_, B> {
    fn tab_for_coordinate(&self, c: &C, p: Point) -> Option<usize> {
        self.base.tab_for_coordinate(c, p)
    }
    fn tab_bounds(&self, c: &C, i: usize) -> Rectangle {
        self.base.tab_bounds(c, i)
    }
    fn tab_run_count(&self, c: &C) -> usize {
        self.base.tab_run_count(c)
    }
}
impl<C: SynthComponent, B: TextUI<C>> TextUI<C> for SynthDelegate<'_, B> {
    fn model_to_view(&self, c: &C, pos: usize, b: Bias) -> Option<Rectangle> {
        self.base.model_to_view(c, pos, b)
    }
    fn view_to_model(&self, c: &C, p: Point) -> Option<(usize, Bias)> {
        self.base.view_to_model(c, p)
    }
    fn next_visual_position_from(
        &self,
        c: &C,
        pos: usize,
        b: Bias,
        d: i32,
    ) -> Option<(usize, Bias)> {
        self.base.next_visual_position_from(c, pos, b, d)
    }
    fn damage_range(&self, c: &mut C, start: usize, end: usize, a: Bias, b: Bias) {
        self.base.damage_range(c, start, end, a, b)
    }
    fn editor_kit(&self, c: &C) -> usize {
        self.base.editor_kit(c)
    }
    fn root_view(&self, c: &C) -> usize {
        self.base.root_view(c)
    }
    fn tooltip_text(&self, c: &C, p: Point) -> Option<String> {
        self.base.tooltip_text(c, p)
    }
}
use crate::{
    desktop::{JDesktopPane, JInternalFrame},
    menu::JPopupMenu,
    panes::{JSplitPane, JViewport},
};
simple_component!(JDesktopPane, "DesktopPane", component);
simple_component!(JPopupMenu, "PopupMenu", component);
simple_component!(JViewport, "Viewport", component);
model_component!(JSplitPane, "SplitPane");
impl SynthComponent for JInternalFrame {
    fn component(&self) -> &JComponent {
        &self.component
    }
    fn region(&self) -> Region {
        Region::new("InternalFrame")
    }
    fn synth_state(&self) -> u32 {
        let state = if self.component.disabled {
            S::DISABLED
        } else {
            S::ENABLED
        };
        if self.is_selected() {
            state | S::SELECTED
        } else {
            state
        }
    }
}
impl<C: SynthComponent, B: PopupMenuUI<C>> PopupMenuUI<C> for SynthDelegate<'_, B> {
    fn is_popup_trigger(&self, b: bool) -> bool {
        self.base.is_popup_trigger(b)
    }
    fn popup(&self, c: &C, p: Point) -> usize {
        self.base.popup(c, p)
    }
}
impl<C: SynthComponent, B: SplitPaneUI<C>> SplitPaneUI<C> for SynthDelegate<'_, B> {
    fn reset_to_preferred_sizes(&self, c: &mut C) {
        self.base.reset_to_preferred_sizes(c)
    }
    fn set_divider_location(&self, c: &mut C, v: i32) {
        self.base.set_divider_location(c, v)
    }
    fn divider_location(&self, c: &C) -> i32 {
        self.base.divider_location(c)
    }
    fn minimum_divider_location(&self, c: &C) -> i32 {
        self.base.minimum_divider_location(c)
    }
    fn maximum_divider_location(&self, c: &C) -> i32 {
        self.base.maximum_divider_location(c)
    }
    fn finished_painting_children(&self, c: &C, g: &mut dyn Graphics) {
        self.base.finished_painting_children(c, g)
    }
}
impl<C: SynthComponent, P, B: TreeUI<C, P>> TreeUI<C, P> for SynthDelegate<'_, B> {
    fn path_bounds(&self, c: &C, p: &P) -> Option<Rectangle> {
        self.base.path_bounds(c, p)
    }
    fn path_for_row(&self, c: &C, i: usize) -> Option<P> {
        self.base.path_for_row(c, i)
    }
    fn row_for_path(&self, c: &C, p: &P) -> Option<usize> {
        self.base.row_for_path(c, p)
    }
    fn row_count(&self, c: &C) -> usize {
        self.base.row_count(c)
    }
    fn closest_path_for_location(&self, c: &C, p: Point) -> Option<P> {
        self.base.closest_path_for_location(c, p)
    }
    fn is_editing(&self, c: &C) -> bool {
        self.base.is_editing(c)
    }
    fn stop_editing(&self, c: &mut C) -> bool {
        self.base.stop_editing(c)
    }
    fn cancel_editing(&self, c: &mut C) {
        self.base.cancel_editing(c)
    }
    fn start_editing_at_path(&self, c: &mut C, p: &P) {
        self.base.start_editing_at_path(c, p)
    }
    fn editing_path(&self, c: &C) -> Option<P> {
        self.base.editing_path(c)
    }
}
impl<C: SynthComponent, B: FileChooserUI<C>> FileChooserUI<C> for SynthDelegate<'_, B> {
    fn accept_all_file_filter(&self, c: &C) -> Rc<dyn crate::filechooser::FileFilter> {
        self.base.accept_all_file_filter(c)
    }
    fn file_view(&self, c: &C) -> Rc<dyn crate::filechooser::FileView> {
        self.base.file_view(c)
    }
    fn approve_button_text(&self, c: &C) -> String {
        self.base.approve_button_text(c)
    }
    fn dialog_title(&self, c: &C) -> String {
        self.base.dialog_title(c)
    }
    fn rescan_current_directory(&self, c: &mut C) {
        self.base.rescan_current_directory(c)
    }
    fn ensure_file_is_visible(&self, c: &mut C, p: &Path) {
        self.base.ensure_file_is_visible(c, p)
    }
    fn default_button(&self, c: &C) -> Option<usize> {
        self.base.default_button(c)
    }
}
macro_rules! component_contracts{
($($ui:ident),*)=>{$(
impl<C:SynthComponent,B:$ui<C>> $ui<C> for SynthDelegate<'_,B>{}
)*}
}
component_contracts!(
    PanelUI,
    MenuBarUI,
    ButtonUI,
    MenuItemUI,
    DesktopIconUI,
    DesktopPaneUI,
    InternalFrameUI,
    RootPaneUI,
    ColorChooserUI,
    ScrollPaneUI,
    SpinnerUI,
    TableHeaderUI,
    TableUI,
    ToolBarUI,
    ToolTipUI,
    ViewportUI
);
pub type SynthPanelUI<'a> = SynthDelegate<'a, BasicPanelUI>;
pub type SynthMenuBarUI<'a> = SynthDelegate<'a, BasicMenuBarUI<'a>>;
pub type SynthMenuItemUI<'a> = SynthDelegate<'a, BasicMenuItemUI<'a>>;
pub type SynthMenuUI<'a> = SynthDelegate<'a, BasicMenuUI<'a>>;
pub type SynthPopupMenuUI<'a> = SynthDelegate<'a, BasicPopupMenuUI>;
pub type SynthListUI<'a> = SynthDelegate<'a, BasicListUI<'a>>;
pub type SynthComboBoxUI<'a> = SynthDelegate<'a, BasicComboBoxUI<'a>>;
pub type SynthEditorPaneUI<'a> = SynthDelegate<'a, BasicEditorPaneUI<'a>>;
pub type SynthTextPaneUI<'a> = SynthDelegate<'a, BasicTextPaneUI<'a>>;
pub type SynthTextAreaUI<'a> = SynthDelegate<'a, BasicTextAreaUI<'a>>;
pub type SynthTextFieldUI<'a> = SynthDelegate<'a, BasicTextFieldUI<'a>>;
pub type SynthPasswordFieldUI<'a> = SynthDelegate<'a, BasicPasswordFieldUI<'a>>;
pub type SynthFormattedTextFieldUI<'a> = SynthDelegate<'a, BasicFormattedTextFieldUI<'a>>;
pub type SynthTreeUI<'a> = SynthDelegate<'a, BasicTreeUI<'a>>;
pub type SynthTableUI<'a> = SynthDelegate<'a, BasicTableUI>;
pub type SynthTableHeaderUI<'a, T> = SynthDelegate<'a, BasicTableHeaderUI<'a, T>>;
pub type SynthRootPaneUI<'a> = SynthDelegate<'a, BasicRootPaneUI>;
pub type SynthDesktopIconUI<'a> = SynthDelegate<'a, BasicDesktopIconUI<'a>>;
pub type SynthInternalFrameUI<'a> = SynthDelegate<'a, BasicInternalFrameUI<'a>>;
pub type SynthDesktopPaneUI<'a> = SynthDelegate<'a, BasicDesktopPaneUI>;
pub type SynthColorChooserUI<'a> = SynthDelegate<'a, BasicColorChooserUI>;
pub type SynthFileChooserUI<'a> = SynthDelegate<'a, BasicFileChooserUI>;
pub type SynthOptionPaneUI<'a> = SynthDelegate<'a, BasicOptionPaneUI<'a>>;
pub type SynthToolTipUI<'a> = SynthDelegate<'a, BasicToolTipUI<'a>>;
pub type SynthToolBarUI<'a> = SynthDelegate<'a, BasicToolBarUI>;
pub type SynthScrollPaneUI<'a> = SynthDelegate<'a, BasicScrollPaneUI>;
pub type SynthViewportUI<'a> = SynthDelegate<'a, BasicViewportUI>;
pub type SynthTabbedPaneUI<'a> = SynthDelegate<'a, BasicTabbedPaneUI<'a>>;
pub type SynthSplitPaneUI<'a> = SynthDelegate<'a, BasicSplitPaneUI>;
pub type SynthSpinnerUI<'a> = SynthDelegate<'a, BasicSpinnerUI<'a>>;

impl FileChooserTheme for FileChooserColors {
    fn default_theme() -> Self {
        Self {
            foreground: 0xff000000,
            background: 0xffffffff,
            selection: 0xff39698a,
            outline: 0xff808080,
        }
    }
    fn chooser_colors(&self) -> FileChooserColors {
        Self { ..*self }
    }
}
pub type SynthFileChooserUIImpl<'a> = SynthDelegate<'a, FileChooserPanel<FileChooserColors>>;
impl<'a> SynthFileChooserUIImpl<'a> {
    pub fn file_chooser(style: &'a SynthStyle, painter: &'a dyn SynthPainter) -> Self {
        let mut panel = FileChooserPanel::<FileChooserColors>::default();
        let t = &mut panel.theme;
        for (state, key, slot) in [
            (S::ENABLED, ColorType::TextForeground, &mut t.foreground),
            (S::ENABLED, ColorType::TextBackground, &mut t.background),
            (S::SELECTED, ColorType::TextBackground, &mut t.selection),
            (S::ENABLED, ColorType::Foreground, &mut t.outline),
        ] {
            if let Some(color) = style.color_for_state(state, key) {
                *slot = color;
            }
        }
        Self::new(panel, style, painter)
    }
}
