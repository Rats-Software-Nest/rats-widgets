//! Componentes básicos com estado e comportamento independentes de backend.
//!
//! Cada componente implementa [`crate::Widget`] e expõe uma visão com os
//! dados de apresentação. Os backends desenham essas visões com os temas do
//! núcleo. A aplicação decide o que fazer com as ações emitidas.

mod choice;
mod containers;
mod controls;
mod data;
mod display;
mod image;
mod interaction;
mod navigation;
mod number;
mod overlays;
mod rows;
mod specialized;
mod text;

pub use choice::{Select, SelectAction, SelectView};
pub use containers::{
    ButtonAction, Card, CardView, Icon, IconButton, IconButtonView, IconView, Orientation,
    ScrollAction, ScrollArea, ScrollView, SplitAction, SplitPane, SplitView,
};
pub use controls::{
    Checkbox, RadioAction, RadioGroup, RadioView, Range, Slider, SliderAction, SliderView, Switch,
    ToggleAction, ToggleView,
};
pub use data::{
    Column, ColumnWidth, DataGrid, GridAction, List, ListAction, ListView, Sort, Table,
    TableAction, TableView, Tree, TreeAction, TreeNode, TreePath, TreeRow, TreeView, VirtualList,
    layout_columns,
};
pub use display::{
    Badge, BadgeView, Label, Panel, PanelView, ProgressBar, ProgressView, Spinner, SpinnerView,
    Tone,
};
#[cfg(feature = "decode")]
pub use image::{DecodeError, DecodeLimits};
pub use image::{Image, ImageData, ImageFit, ImageView};
pub use interaction::{Gesture, Interaction};
pub use navigation::{
    Breadcrumb, BreadcrumbAction, BreadcrumbView, ContextMenu, ContextMenuView, Menu, MenuAction,
    MenuItem, MenuView, Sidebar, SidebarAction, SidebarItem, SidebarView, Tabs, TabsAction,
    TabsView, ToolItem, Toolbar, ToolbarAction, ToolbarView,
};
pub use number::{NumberAction, NumberInput, NumberView};
pub use overlays::{
    Anchor, Dialog, DialogAction, DialogView, Dropdown, DropdownView, Modal, ModalLayer,
    ModalStack, ModalView, Notification, NotificationAction, Notifications, NotificationsView,
    OverlayAction, Placement, Popover, PopoverView, Tooltip, TooltipView,
};
pub use rows::{RowsView, SelectionMode};
pub use specialized::{
    CommandAction, CommandInput, CommandView, Inspector, InspectorAction, InspectorView,
    OutputAction, OutputBuffer, OutputLine, OutputView, Property, ResultAction, ResultItem,
    ResultList, ResultListView,
};
pub use text::{
    Autocomplete, AutocompleteAction, AutocompleteView, CompositionView, SearchInput, TextAction,
    TextEdit, TextInput, TextView,
};
