//! A multiplexing UI broadcasts calls to all delegates in registration
//! order. Only the primary delegate's return value reaches the application.
use super::*;
pub struct MultiUI<U: ?Sized> {
    primary: Rc<U>,
    auxiliary: Vec<Rc<U>>,
}
impl<U: ?Sized> MultiUI<U> {
    pub fn new(primary: Rc<U>, auxiliary: Vec<Rc<U>>) -> Self {
        Self { primary, auxiliary }
    }
    pub fn uis(&self) -> impl Iterator<Item = &Rc<U>> {
        std::iter::once(&self.primary).chain(&self.auxiliary)
    }
    pub fn dispatch<R>(&self, mut invoke: impl FnMut(&U) -> R) -> R {
        let value = invoke(&self.primary);
        for ui in &self.auxiliary {
            invoke(ui);
        }
        value
    }
}
pub struct MultiLookAndFeel;
impl MultiLookAndFeel {
    pub fn create_uis<U: ?Sized>(
        primary: Option<Rc<U>>,
        aux: impl IntoIterator<Item = Option<Rc<U>>>,
    ) -> Option<MultiUI<U>> {
        Some(MultiUI::new(primary?, aux.into_iter().flatten().collect()))
    }
    pub const UI_IDS: &[&str] = &[
        "ButtonUI",
        "CheckBoxUI",
        "CheckBoxMenuItemUI",
        "ColorChooserUI",
        "ComboBoxUI",
        "DesktopIconUI",
        "DesktopPaneUI",
        "EditorPaneUI",
        "FileChooserUI",
        "FormattedTextFieldUI",
        "InternalFrameUI",
        "LabelUI",
        "ListUI",
        "MenuUI",
        "MenuBarUI",
        "MenuItemUI",
        "OptionPaneUI",
        "PanelUI",
        "PasswordFieldUI",
        "PopupMenuUI",
        "PopupMenuSeparatorUI",
        "ProgressBarUI",
        "RadioButtonUI",
        "RadioButtonMenuItemUI",
        "RootPaneUI",
        "ScrollBarUI",
        "ScrollPaneUI",
        "SeparatorUI",
        "SliderUI",
        "SpinnerUI",
        "SplitPaneUI",
        "TabbedPaneUI",
        "TableUI",
        "TableHeaderUI",
        "TextAreaUI",
        "TextFieldUI",
        "TextPaneUI",
        "ToggleButtonUI",
        "ToolBarUI",
        "ToolBarSeparatorUI",
        "ToolTipUI",
        "TreeUI",
        "ViewportUI",
    ];
    pub fn delegate_class(id: &str) -> Option<String> {
        if !Self::UI_IDS.contains(&id) {
            return None;
        }
        let base = id.strip_suffix("UI")?;
        let ty = match base {
            "CheckBox" | "RadioButton" | "ToggleButton" => "Button",
            "Menu" | "CheckBoxMenuItem" | "RadioButtonMenuItem" => "MenuItem",
            "PopupMenuSeparator" | "ToolBarSeparator" => "Separator",
            "EditorPane" | "FormattedTextField" | "PasswordField" | "TextArea" | "TextField"
            | "TextPane" => "Text",
            _ => base,
        };
        Some(format!("javax.swing.plaf.multi.Multi{ty}UI"))
    }
}

impl crate::defaults::LookAndFeel for MultiLookAndFeel {
    fn theme(&self) -> crate::Theme {
        crate::Theme::Multi
    }
    fn is_supported(&self) -> bool {
        true
    }
    fn defaults(&self) -> crate::defaults::UIDefaults {
        let mut table = crate::defaults::UIDefaults::default();
        for &key in Self::UI_IDS {
            table.put(
                key,
                Self::delegate_class(key).map(crate::defaults::Value::Text),
            );
        }
        table
    }
}
macro_rules! forward{
 ($($name:ident($($p:ident:$t:ty),*) $(->$r:ty)?;)+)=>{$(
 fn $name(&self,$($p:$t),*)$(->$r)?{self.dispatch(|ui|ui.$name($($p),*))}
 )+}
}
impl<C: Component, U: ComponentUI<C> + ?Sized> ComponentUI<C> for MultiUI<U> {
    forward! {
    install_ui(c:&mut C);uninstall_ui(c:&mut C);paint(g:&mut dyn Graphics,c:&C);update(g:&mut dyn Graphics,c:&C);
    minimum_size(c:&C)->Option<Dimension>;maximum_size(c:&C)->Option<Dimension>;preferred_size(c:&C)->Option<Dimension>;
    contains(c:&C,x:i32,y:i32)->bool;accessible_children_count(c:&C)->usize;accessible_child(c:&C,index:usize)->Option<usize>;
    }
}
macro_rules! simple_delegates{
 ($($name:ident:$contract:ident),*)=>{$(
 pub type $name<C>=MultiUI<dyn $contract<C>>;
 impl<C:Component,U:$contract<C>+?Sized> $contract<C> for MultiUI<U>{}
 )*}
}
simple_delegates! {
 MultiButtonUI:ButtonUI,MultiColorChooserUI:ColorChooserUI,MultiDesktopIconUI:DesktopIconUI,MultiDesktopPaneUI:DesktopPaneUI,
 MultiInternalFrameUI:InternalFrameUI,MultiLabelUI:LabelUI,MultiMenuBarUI:MenuBarUI,MultiMenuItemUI:MenuItemUI,
 MultiPanelUI:PanelUI,MultiProgressBarUI:ProgressBarUI,MultiRootPaneUI:RootPaneUI,MultiScrollBarUI:ScrollBarUI,
 MultiScrollPaneUI:ScrollPaneUI,MultiSeparatorUI:SeparatorUI,MultiSliderUI:SliderUI,MultiSpinnerUI:SpinnerUI,
 MultiTableHeaderUI:TableHeaderUI,MultiTableUI:TableUI,MultiToolBarUI:ToolBarUI,MultiToolTipUI:ToolTipUI,MultiViewportUI:ViewportUI
}
pub type MultiComboBoxUI<C> = MultiUI<dyn ComboBoxUI<C>>;
impl<C: Component, U: ComboBoxUI<C> + ?Sized> ComboBoxUI<C> for MultiUI<U> {
    forward! {set_popup_visible(c:&mut C,b:bool);is_popup_visible(c:&C)->bool;is_focus_traversable(c:&C)->bool;}
}
pub type MultiFileChooserUI<C> = MultiUI<dyn FileChooserUI<C>>;
impl<C: Component, U: FileChooserUI<C> + ?Sized> FileChooserUI<C> for MultiUI<U> {
    forward! {accept_all_file_filter(c:&C)->Rc<dyn crate::filechooser::FileFilter>;file_view(c:&C)->Rc<dyn crate::filechooser::FileView>;
    approve_button_text(c:&C)->String;dialog_title(c:&C)->String;rescan_current_directory(c:&mut C);ensure_file_is_visible(c:&mut C,path:&Path);}
}
pub type MultiListUI<C> = MultiUI<dyn ListUI<C>>;
impl<C: Component, U: ListUI<C> + ?Sized> ListUI<C> for MultiUI<U> {
    forward! {location_to_index(c:&C,p:Point)->Option<usize>;index_to_location(c:&C,i:usize)->Option<Point>;cell_bounds(c:&C,a:usize,b:usize)->Option<Rectangle>;}
}
pub type MultiOptionPaneUI<C> = MultiUI<dyn OptionPaneUI<C>>;
impl<C: Component, U: OptionPaneUI<C> + ?Sized> OptionPaneUI<C> for MultiUI<U> {
    forward! {select_initial_value(c:&mut C);contains_custom_components(c:&C)->bool;}
}
pub type MultiPopupMenuUI<C> = MultiUI<dyn PopupMenuUI<C>>;
impl<C: Component, U: PopupMenuUI<C> + ?Sized> PopupMenuUI<C> for MultiUI<U> {
    forward! {is_popup_trigger(trigger:bool)->bool;popup(c:&C,p:Point)->usize;}
}
pub type MultiSplitPaneUI<C> = MultiUI<dyn SplitPaneUI<C>>;
impl<C: Component, U: SplitPaneUI<C> + ?Sized> SplitPaneUI<C> for MultiUI<U> {
    forward! {reset_to_preferred_sizes(c:&mut C);set_divider_location(c:&mut C,value:i32);divider_location(c:&C)->i32;
    minimum_divider_location(c:&C)->i32;maximum_divider_location(c:&C)->i32;finished_painting_children(c:&C,g:&mut dyn Graphics);}
}
pub type MultiTabbedPaneUI<C> = MultiUI<dyn TabbedPaneUI<C>>;
impl<C: Component, U: TabbedPaneUI<C> + ?Sized> TabbedPaneUI<C> for MultiUI<U> {
    forward! {tab_for_coordinate(c:&C,p:Point)->Option<usize>;tab_bounds(c:&C,i:usize)->Rectangle;tab_run_count(c:&C)->usize;}
}
pub type MultiTreeUI<C, P> = MultiUI<dyn TreeUI<C, P>>;
impl<C: Component, P, U: TreeUI<C, P> + ?Sized> TreeUI<C, P> for MultiUI<U> {
    forward! {path_bounds(c:&C,path:&P)->Option<Rectangle>;path_for_row(c:&C,row:usize)->Option<P>;row_for_path(c:&C,path:&P)->Option<usize>;
    row_count(c:&C)->usize;closest_path_for_location(c:&C,p:Point)->Option<P>;is_editing(c:&C)->bool;stop_editing(c:&mut C)->bool;
    cancel_editing(c:&mut C);start_editing_at_path(c:&mut C,path:&P);editing_path(c:&C)->Option<P>;}
}
pub type MultiTextUI<C> = MultiUI<dyn TextUI<C>>;
impl<C: Component, U: TextUI<C> + ?Sized> TextUI<C> for MultiUI<U> {
    forward! {model_to_view(c:&C,pos:usize,bias:Bias)->Option<Rectangle>;view_to_model(c:&C,point:Point)->Option<(usize,Bias)>;
    next_visual_position_from(c:&C,pos:usize,bias:Bias,direction:i32)->Option<(usize,Bias)>;
    damage_range(c:&mut C,start:usize,end:usize,a:Bias,b:Bias);editor_kit(c:&C)->usize;root_view(c:&C)->usize;tooltip_text(c:&C,point:Point)->Option<String>;}
}

/// Bridge to a caller-owned vector. Resolve and append one delegate at a
/// time so that a failing application callback leaves earlier entries intact.
pub trait DelegateSource {
    type Ui: Copy;
    type Error;
    fn primary(&mut self) -> Result<Option<Self::Ui>, Self::Error>;
    fn auxiliary_count(&mut self) -> Result<usize, Self::Error>;
    fn auxiliary(&mut self, index: usize) -> Result<Option<Self::Ui>, Self::Error>;
    fn append(&mut self, delegate: Self::Ui) -> Result<(), Self::Error>;
    fn count(&mut self) -> Result<usize, Self::Error>;
    fn first(&mut self) -> Result<Option<Self::Ui>, Self::Error>;
}
impl MultiLookAndFeel {
    pub fn populate<S: DelegateSource>(
        source: &mut S,
        wrapper: Option<S::Ui>,
    ) -> Result<Option<S::Ui>, S::Error> {
        let Some(primary) = source.primary()? else {
            return Ok(None);
        };
        source.append(primary)?;
        for i in 0..source.auxiliary_count()? {
            if let Some(ui) = source.auxiliary(i)? {
                source.append(ui)?
            }
        }
        if source.count()? == 1 {
            source.first()
        } else {
            Ok(wrapper)
        }
    }
}

/// Read the vector length again after each callback. A subclass may change
/// its protected vector during a call. Value-returning methods always query
/// element zero, including when a subclass has supplied an empty vector.
pub fn dispatch_live<C, R, E>(
    context: &mut C,
    returns_value: bool,
    mut count: impl FnMut(&mut C) -> Result<i32, E>,
    mut invoke: impl FnMut(&mut C, i32) -> Result<R, E>,
) -> Result<Option<R>, E> {
    let primary = returns_value.then(|| invoke(context, 0)).transpose()?;
    let mut index = i32::from(returns_value);
    while index < count(context)? {
        invoke(context, index)?;
        index += 1;
    }
    Ok(primary)
}
