use std::{
    cell::RefCell,
    collections::HashMap,
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

use gpui_kit::assets::IconName;
use gpui_kit::component::{
    input::{InputEvent, InputState},
    table::{TableEvent, TableState},
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use time::OffsetDateTime;

use gfs_model::StatusFilter;
use gfs_runtime::{AppEvent, AppRuntime};
use gfs_session::{Cli, Effect, Session, TableData, ToastKind, TokenFormScript, table};
use gfs_settings::{Page, SavedWindow, SettingsStore, SkinPref, ThemePref};
use gfs_vault::VaultStore;

use crate::{
    theme::{self, Palette},
    ui::{
        repo_table::RepoDelegate,
        table_menu::{LinkMenu, LinkMenuMode},
    },
};

pub struct ForkSyncApp {
    pub session: Session,
    pub table: Option<gpui_kit::Entity<TableState<RepoDelegate>>>,
    pub search_input: gpui_kit::Entity<InputState>,
    pub token_name_input: gpui_kit::Entity<InputState>,
    pub token_value_input: gpui_kit::Entity<InputState>,
    /// 每个表头格的窗口坐标（按列索引），表头绘制时回填，供列宽拖拽指示线使用。
    pub repo_header_bounds: Rc<RefCell<HashMap<usize, Bounds<Pixels>>>>,
    /// 指针停留的列右缘（列索引）；与 Argus 一样在边缘画主题色指示线。
    pub repo_edge_hover: Option<usize>,
    /// 正在拖拽的列右缘；拖动期间指示线保持并跟随列宽。
    pub repo_edge_drag: Option<usize>,
    /// 本机注册表登记的浏览器，启动时读一次，供链接的“打开方式”菜单使用。
    pub browsers: Vec<gfs_platform::browser::Browser>,
    /// 链接“打开方式”菜单；与表格右键菜单互斥。
    pub link_menu: Option<LinkMenu>,
    pub window_save_generation: u64,
    pub runtime: AppRuntime,
    _subscriptions: Vec<Subscription>,
    pushed_table_revision: u64,
    pushed_selection_revision: u64,
}

impl std::ops::Deref for ForkSyncApp {
    type Target = Session;

    fn deref(&self) -> &Session {
        &self.session
    }
}

impl std::ops::DerefMut for ForkSyncApp {
    fn deref_mut(&mut self) -> &mut Session {
        &mut self.session
    }
}

impl ForkSyncApp {
    pub fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        settings: SettingsStore,
        runtime: AppRuntime,
        rx: async_channel::Receiver<AppEvent>,
    ) -> Self {
        let (vault, vault_warning) = VaultStore::new().load();
        let cli = Cli::parse();
        let (session, pending) =
            Session::new(&cli, settings, vault, VaultStore::new(), vault_warning);
        // 占位文字由界面自行绘制（13 px、ink-3），输入框本身不再画一份。
        let search_input = cx.new(|cx| InputState::new(window, cx));
        let token_name_input = cx.new(|cx| InputState::new(window, cx));
        let token_value_input = cx.new(|cx| InputState::new(window, cx));
        token_value_input.update(cx, |state, cx| state.set_masked(true, window, cx));

        let search = search_input.clone();
        let search_subscription = cx.subscribe_in(
            &search_input,
            window,
            move |this, _, event: &InputEvent, _window, cx| match event {
                InputEvent::Change => {
                    let value = search.read(cx).value().to_string();
                    let effects = this.session.set_query(value);
                    this.after(effects, cx);
                }
                // 聚焦/失焦切换输入框的 2px accent 底边与白色层面。
                InputEvent::Focus | InputEvent::Blur => cx.notify(),
                _ => {}
            },
        );

        let mut this = Self {
            session,
            table: None,
            search_input,
            token_name_input,
            token_value_input,
            repo_header_bounds: Rc::new(RefCell::new(HashMap::new())),
            repo_edge_hover: None,
            repo_edge_drag: None,
            browsers: gfs_platform::browser::installed().to_vec(),
            link_menu: None,
            window_save_generation: 0,
            runtime,
            _subscriptions: vec![search_subscription],
            pushed_table_revision: 0,
            pushed_selection_revision: 0,
        };
        this.session
            .set_viewport_width(f32::from(window.viewport_size().width));
        this.run_effects(pending, None, cx);

        let weak = cx.entity().downgrade();
        cx.spawn(async move |_, cx| {
            loop {
                let Ok(first) = rx.recv().await else {
                    break;
                };
                let mut batch = vec![first];
                while let Ok(next) = rx.try_recv() {
                    batch.push(next);
                }
                if weak
                    .update(cx, |this, cx| this.apply_events(batch, cx))
                    .is_err()
                {
                    break;
                }
                cx.background_executor()
                    .timer(Duration::from_millis(16))
                    .await;
            }
        })
        .detach();
        this
    }

    pub fn attach_table(
        &mut self,
        table: gpui_kit::Entity<TableState<RepoDelegate>>,
        cx: &mut Context<Self>,
    ) {
        // 表格回报的列宽/列顺序写回设置；列顺序由 delegate 在 move_column
        // 中立即更新，这里只负责持久化。
        let subscription =
            cx.subscribe(
                &table,
                move |this, table, event: &TableEvent, cx| match event {
                    TableEvent::ColumnWidthsChanged(widths) => {
                        let layout =
                            table.update(cx, |state, _| state.delegate_mut().apply_widths(widths));
                        let effects = this.session.set_table_layout(layout);
                        this.apply_table_layout(cx);
                        this.after(effects, cx);
                    }
                    TableEvent::MoveColumn(_, _) => {
                        let layout = table.read(cx).delegate().layout().clone();
                        let effects = this.session.set_table_layout(layout);
                        this.after(effects, cx);
                    }
                    _ => {}
                },
            );
        self._subscriptions.push(subscription);
        self.table = Some(table);
        self.repo_header_bounds.borrow_mut().clear();
        self.push_table_data(cx);
        self.sync_table_selection(cx);
    }

    pub fn table_data(&self) -> Arc<TableData> {
        self.session.table_data()
    }

    pub fn install_fixture(&mut self, cx: &mut Context<Self>) {
        let effects = self.session.install_fixture();
        self.after(effects, cx);
    }

    fn apply_events(&mut self, events: Vec<AppEvent>, cx: &mut Context<Self>) {
        let effects = self.session.apply_events(events);
        self.after(effects, cx);
    }

    fn after(&mut self, effects: Vec<Effect>, cx: &mut Context<Self>) {
        self.after_with_window(effects, None, cx);
    }

    fn after_with_window(
        &mut self,
        effects: Vec<Effect>,
        window: Option<&mut Window>,
        cx: &mut Context<Self>,
    ) {
        self.apply_session_changes(cx);
        self.apply_table_layout(cx);
        self.run_effects(effects, window, cx);
        cx.notify();
    }

    /// 把会话里重建的表格数据/选中行/滚动目标同步给表格实体。
    fn apply_session_changes(&mut self, cx: &mut Context<Self>) {
        if self.pushed_table_revision != self.session.table_revision() {
            self.push_table_data(cx);
        }
        if self.pushed_selection_revision != self.session.selection_revision() {
            self.sync_table_selection(cx);
        }
        if let Some(index) = self.session.take_scroll_target()
            && let Some(table) = self.table.clone()
        {
            table.update(cx, |state, cx| {
                state.set_selected_row(index, cx);
                state.scroll_to_row(index, cx);
            });
        }
    }

    fn push_table_data(&mut self, cx: &mut Context<Self>) {
        if let Some(table) = &self.table {
            let data = self.session.table_data();
            table.update(cx, |state, cx| {
                state.delegate_mut().data = data;
                state.refresh(cx);
                cx.notify();
            });
        }
        self.pushed_table_revision = self.session.table_revision();
    }

    /// 用最近一次记录的表格宽度重算名称列并刷新表格。
    fn apply_table_layout(&mut self, cx: &mut Context<Self>) {
        let Some(table) = self.table.clone() else {
            return;
        };
        if self.session.table_width <= 0. {
            return;
        }
        let layout = self.session.settings.value.repo_table.clone();
        let name_width = self.session.table_name_width();
        let changed = table.update(cx, |state, cx| {
            let changed = state.delegate_mut().apply_layout(layout, name_width);
            if changed {
                state.refresh(cx);
                cx.notify();
            }
            changed
        });
        if changed {
            // 列集合变了（显示/隐藏/重排），旧表头坐标不再可用。
            self.repo_header_bounds.borrow_mut().clear();
        }
    }

    /// 让表格组件记录的选中行跟随详情选择。组件会据此跳过选中行的悬停
    /// 底色（与 Argus 一致），并让键盘/无障碍状态与界面一致。
    fn sync_table_selection(&mut self, cx: &mut Context<Self>) {
        let Some(table) = self.table.clone() else {
            return;
        };
        let index = self.session.selected_view_index();
        table.update(cx, |state, cx| match index {
            Some(index) => {
                if state.selected_row() != Some(index) {
                    state.set_selected_row(index, cx);
                }
            }
            None => {
                if state.selected_row().is_some() {
                    state.clear_selection(cx);
                }
            }
        });
        self.pushed_selection_revision = self.session.selection_revision();
    }

    fn run_effects(
        &mut self,
        effects: Vec<Effect>,
        mut window: Option<&mut Window>,
        cx: &mut Context<Self>,
    ) {
        let mut fit_column = None;
        for effect in effects {
            match effect {
                Effect::StartLoad {
                    session,
                    token,
                    concurrency,
                } => self.runtime.load_repos(session, token, concurrency),
                Effect::StartCheck {
                    session,
                    token,
                    rows,
                    concurrency,
                } => self.runtime.check_status(session, token, rows, concurrency),
                Effect::StartSync {
                    session,
                    token,
                    rows,
                    concurrency,
                } => self.runtime.sync(session, token, rows, concurrency),
                Effect::CopyText(text) => {
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                }
                Effect::OpenUrl(url) => {
                    self.open_url(&url, cx);
                }
                Effect::FocusSearch => {
                    if let Some(window) = window.as_deref_mut() {
                        self.search_input
                            .update(cx, |state, cx| state.focus(window, cx));
                    }
                }
                Effect::ToastShown(id) => {
                    let weak = cx.entity().downgrade();
                    cx.spawn(async move |_, cx| {
                        cx.background_executor().timer(Duration::from_secs(5)).await;
                        let _ = weak.update(cx, |this, cx| {
                            let effects = this.session.clear_toast(id);
                            this.after(effects, cx);
                        });
                    })
                    .detach();
                }
                Effect::FitColumn(key) => fit_column = Some(key),
            }
        }
        if let (Some(key), Some(window)) = (fit_column, window)
            && let Some(table) = self.table.clone()
        {
            let index = table.read(cx).delegate().column_index(&key);
            if let Some(index) = index {
                table.update(cx, |state, cx| {
                    state.fit_col(index, window, cx);
                });
            }
        }
    }

    fn sync_viewport(&mut self, window: &Window) {
        self.session
            .set_viewport_width(f32::from(window.viewport_size().width));
    }

    fn apply_form_script(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.session.take_form_script() {
            Some(TokenFormScript::Clear) => {
                self.token_name_input
                    .update(cx, |state, cx| state.set_value("", window, cx));
                self.token_value_input
                    .update(cx, |state, cx| state.set_value("", window, cx));
            }
            Some(TokenFormScript::Fill { name, value }) => {
                self.token_name_input
                    .update(cx, |state, cx| state.set_value(name, window, cx));
                self.token_value_input
                    .update(cx, |state, cx| state.set_value(value, window, cx));
            }
            None => {}
        }
    }

    // ---- 页面与导航 ----

    pub fn set_page(&mut self, page: Page, cx: &mut Context<Self>) {
        let effects = self.session.set_page(page);
        self.after(effects, cx);
    }

    pub fn toggle_nav(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.sync_viewport(window);
        let effects = self.session.toggle_nav();
        self.refresh_table_layout(window, cx);
        self.after(effects, cx);
    }

    // ---- 筛选/排序 ----

    pub fn set_filter(&mut self, filter: StatusFilter, cx: &mut Context<Self>) {
        let effects = self.session.set_filter(filter);
        self.after(effects, cx);
    }

    pub fn set_only_forks(&mut self, only_forks: bool, cx: &mut Context<Self>) {
        let effects = self.session.set_only_forks(only_forks);
        self.after(effects, cx);
    }

    pub fn set_sort(&mut self, key: gfs_model::SortKey, descending: bool, cx: &mut Context<Self>) {
        let effects = self.session.set_sort(key, descending);
        self.after(effects, cx);
    }

    // ---- 选择与详情 ----

    pub fn set_sync_selected(&mut self, id: u64, checked: bool, cx: &mut Context<Self>) {
        let effects = self.session.set_sync_selected(id, checked);
        if let Some(table) = &self.table {
            table.update(cx, |_, cx| cx.notify());
        }
        self.after(effects, cx);
    }

    pub fn select_all_visible(&mut self, checked: bool, cx: &mut Context<Self>) {
        let effects = self.session.select_all_visible(checked);
        if let Some(table) = &self.table {
            table.update(cx, |_, cx| cx.notify());
        }
        self.after(effects, cx);
    }

    /// 点击列表行：选择该行并弹出详情栏；再次点击同一行取消选择并收起详情栏。
    /// 详情栏已收起时，任意一次点击都会重新选择并展开。
    pub fn select_detail(&mut self, id: u64, window: &Window, cx: &mut Context<Self>) {
        self.sync_viewport(window);
        let effects = self.session.select_detail(id);
        self.after(effects, cx);
    }

    /// 选中并展开某行的详情，不因重复选择而收起（右键菜单与键盘使用）。
    pub fn show_detail(&mut self, id: u64, window: &Window, cx: &mut Context<Self>) {
        self.sync_viewport(window);
        let effects = self.session.show_detail(id);
        self.after(effects, cx);
    }

    pub fn move_detail(&mut self, delta: isize, window: &Window, cx: &mut Context<Self>) {
        self.sync_viewport(window);
        let effects = self.session.move_detail(delta);
        self.after(effects, cx);
    }

    pub fn select_detail_edge(&mut self, last: bool, window: &Window, cx: &mut Context<Self>) {
        self.sync_viewport(window);
        let effects = self.session.select_detail_edge(last);
        self.after(effects, cx);
    }

    pub fn toggle_detail_sync(&mut self, cx: &mut Context<Self>) {
        let effects = self.session.toggle_detail_sync();
        self.after(effects, cx);
    }

    pub fn toggle_revealed_token(&mut self, id: &str, cx: &mut Context<Self>) {
        let effects = self.session.toggle_revealed_token(id);
        self.after(effects, cx);
    }

    // ---- 详情栏宽度 ----

    pub fn toggle_details(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.sync_viewport(window);
        let effects = self.session.toggle_details();
        self.refresh_table_layout(window, cx);
        self.after(effects, cx);
    }

    pub fn begin_details_drag(&mut self, x: f32, cx: &mut Context<Self>) {
        let effects = self.session.begin_details_drag(x);
        self.after(effects, cx);
    }

    /// 拖动详情栏左缘：宽度跟随指针，松开前不重建表格列，避免每帧刷新 500 行。
    pub fn drag_details(&mut self, x: f32, window: &Window, cx: &mut Context<Self>) {
        self.sync_viewport(window);
        let effects = self.session.drag_details(x);
        self.after(effects, cx);
    }

    pub fn end_details_drag(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.sync_viewport(window);
        let effects = self.session.end_details_drag();
        self.refresh_table_layout(window, cx);
        self.after(effects, cx);
    }

    pub fn reset_details_width(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.sync_viewport(window);
        let effects = self.session.reset_details_width();
        self.refresh_table_layout(window, cx);
        self.after(effects, cx);
    }

    // ---- 列布局 ----

    pub fn toggle_repo_column(&mut self, key: &str, window: &Window, cx: &mut Context<Self>) {
        self.sync_viewport(window);
        let effects = self.session.toggle_repo_column(key);
        self.refresh_table_layout(window, cx);
        self.after(effects, cx);
    }

    pub fn toggle_repo_full_width(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.sync_viewport(window);
        let effects = self.session.toggle_repo_full_width();
        self.refresh_table_layout(window, cx);
        self.after(effects, cx);
    }

    pub fn reset_repo_columns(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.sync_viewport(window);
        let effects = self.session.reset_repo_columns();
        self.refresh_table_layout(window, cx);
        self.after(effects, cx);
    }

    pub fn set_repo_auto_width(&mut self, value: bool, window: &Window, cx: &mut Context<Self>) {
        self.sync_viewport(window);
        let effects = self.session.set_repo_auto_width(value);
        self.refresh_table_layout(window, cx);
        self.after(effects, cx);
    }

    pub fn refresh_table_layout(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.sync_viewport(window);
        self.apply_table_layout(cx);
    }

    // ---- 列缘拖拽指示线 ----

    /// 指针附近的列右缘：与 Argus 相同，命中边界两侧 4px，只在表头带内生效。
    pub fn track_repo_column_edge(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        if self.repo_edge_drag.is_some() {
            return;
        }
        let hover = {
            let bounds = self.repo_header_bounds.borrow();
            nearest_header_edge(&bounds, position)
        };
        if hover != self.repo_edge_hover {
            self.repo_edge_hover = hover;
            cx.notify();
        }
    }

    /// 在列缘按下左键：指示线固定在这条边上，直到松开。
    pub fn begin_repo_column_drag(&mut self, cx: &mut Context<Self>) {
        if self.repo_edge_hover.is_some() && self.repo_edge_drag != self.repo_edge_hover {
            self.repo_edge_drag = self.repo_edge_hover;
            cx.notify();
        }
    }

    /// 松开左键：结束拖动，并按松手位置重新判断指针是否仍停在列缘上。
    pub fn end_repo_column_drag(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        if self.repo_edge_drag.take().is_some() {
            let hover = {
                let bounds = self.repo_header_bounds.borrow();
                nearest_header_edge(&bounds, position)
            };
            self.repo_edge_hover = hover;
            cx.notify();
        }
    }

    // ---- 右键菜单 ----

    pub fn open_repo_header_menu(
        &mut self,
        key: &str,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        self.link_menu = None;
        let effects =
            self.session
                .open_repo_header_menu(key, f32::from(position.x), f32::from(position.y));
        self.after(effects, cx);
    }

    pub fn open_repo_row_menu(
        &mut self,
        row_ix: usize,
        column: Option<String>,
        position: Point<Pixels>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        self.link_menu = None;
        self.sync_viewport(window);
        let effects = self.session.open_repo_row_menu(
            row_ix,
            column,
            f32::from(position.x),
            f32::from(position.y),
        );
        self.after(effects, cx);
    }

    pub fn table_menu_hover(&mut self, index: usize, sub: bool, cx: &mut Context<Self>) {
        let effects = self.session.table_menu_hover(index, sub);
        self.after(effects, cx);
    }

    pub fn table_menu_click(
        &mut self,
        index: usize,
        sub: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.sync_viewport(window);
        let effects = self.session.table_menu_click(index, sub);
        self.after_with_window(effects, Some(window), cx);
    }

    // ---- 外部链接 ----

    /// 按设置打开外部链接；配置的浏览器已被卸载时退回系统默认浏览器。
    pub fn open_url(&mut self, url: &str, cx: &mut Context<Self>) {
        let browser = self
            .session
            .settings
            .value
            .open_browser
            .clone()
            .filter(|exe| std::path::Path::new(exe).is_file());
        self.open_url_with(browser.as_deref(), url, cx);
    }

    fn open_url_with(&self, browser: Option<&str>, url: &str, cx: &mut Context<Self>) {
        match browser {
            Some(exe) => gfs_platform::browser::open_url_in(exe, url),
            None => cx.open_url(url),
        }
    }

    /// 在指针位置打开“打开方式”菜单；`url` 为 `None` 时表示在设置页选择默认浏览器。
    pub fn open_link_menu(
        &mut self,
        url: Option<String>,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let effects = self.session.close_table_menu();
        self.link_menu = Some(LinkMenu {
            mode: LinkMenuMode::Browser(url),
            position: (f32::from(position.x), f32::from(position.y)),
            anchor: None,
        });
        self.after(effects, cx);
    }

    /// 在设置页触发按钮下方打开浏览器下拉菜单。
    pub fn open_browser_menu(&mut self, anchor: Bounds<Pixels>, cx: &mut Context<Self>) {
        let effects = self.session.close_table_menu();
        self.link_menu = Some(LinkMenu {
            mode: LinkMenuMode::Browser(None),
            position: (f32::from(anchor.left()), f32::from(anchor.bottom())),
            anchor: Some(anchor),
        });
        self.after(effects, cx);
    }

    /// 在设置页皮肤按钮下方打开皮肤下拉菜单；尚未拿到按钮坐标时退回指针位置。
    pub fn open_skin_menu(
        &mut self,
        anchor: Option<Bounds<Pixels>>,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let effects = self.session.close_table_menu();
        let (position, anchor) = match anchor {
            Some(anchor) => (
                (f32::from(anchor.left()), f32::from(anchor.bottom())),
                Some(anchor),
            ),
            None => ((f32::from(position.x), f32::from(position.y)), None),
        };
        self.link_menu = Some(LinkMenu {
            mode: LinkMenuMode::Skin,
            position,
            anchor,
        });
        self.after(effects, cx);
    }

    /// 关闭全部浮层菜单：点击菜单外或按 Esc 时调用。
    pub fn close_menus(&mut self, cx: &mut Context<Self>) {
        let effects = self.session.close_table_menu();
        self.link_menu = None;
        self.after(effects, cx);
    }

    /// 浏览器菜单第一项是系统默认，其余项与 `browsers` 同序。
    pub fn browser_menu_click(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(menu) = self.link_menu.take() else {
            return;
        };
        let LinkMenuMode::Browser(url) = menu.mode else {
            return;
        };
        let browser = index
            .checked_sub(1)
            .and_then(|browser| self.browsers.get(browser))
            .map(|browser| browser.exe.clone());
        match url {
            Some(url) => {
                self.open_url_with(browser.as_deref(), &url, cx);
                cx.notify();
            }
            None => {
                let effects = self.session.set_open_browser(browser);
                self.after(effects, cx);
            }
        }
    }

    /// 皮肤菜单按共享注册表顺序展示，点击后立即切换并保存。
    pub fn skin_menu_click(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.link_menu.take().is_none() {
            return;
        }
        let Some(spec) = gfs_skin::skins().get(index) else {
            cx.notify();
            return;
        };
        self.set_skin(SkinPref::new(spec.id), window, cx);
    }

    // ---- Token 快速切换 ----

    pub fn toggle_token_menu(&mut self, cx: &mut Context<Self>) {
        let effects = self.session.toggle_token_menu();
        self.after(effects, cx);
    }

    pub fn close_token_menu(&mut self, cx: &mut Context<Self>) {
        let effects = self.session.close_token_menu();
        self.after(effects, cx);
    }

    // ---- 主题/设置 ----

    pub fn set_theme(&mut self, theme: ThemePref, window: &mut Window, cx: &mut Context<Self>) {
        let effects = self.session.set_theme(theme);
        theme::apply(
            self.settings.value.skin.clone(),
            resolve_theme(theme, window),
            window,
            cx,
        );
        self.refresh_theme_views(cx);
        self.after(effects, cx);
    }

    pub fn set_skin(&mut self, skin: SkinPref, window: &mut Window, cx: &mut Context<Self>) {
        let effects = self.session.set_skin(skin.clone());
        theme::apply(
            skin,
            resolve_theme(self.settings.value.theme, window),
            window,
            cx,
        );
        self.refresh_theme_views(cx);
        self.after(effects, cx);
    }

    /// 表格与输入框是独立实体，切换主题/皮肤后显式通知它们按新令牌重绘。
    fn refresh_theme_views(&mut self, cx: &mut Context<Self>) {
        if let Some(table) = self.table.clone() {
            table.update(cx, |_, cx| cx.notify());
        }
        self.search_input.update(cx, |_, cx| cx.notify());
        self.token_name_input.update(cx, |_, cx| cx.notify());
        self.token_value_input.update(cx, |_, cx| cx.notify());
    }

    pub fn set_font_scale(&mut self, scale: f32, _window: &mut Window, cx: &mut Context<Self>) {
        let effects = self.session.set_font_scale(scale);
        theme::set_font_scale(scale);
        self.after(effects, cx);
    }

    pub fn set_concurrency(&mut self, amount: usize, cx: &mut Context<Self>) {
        let effects = self.session.set_concurrency(amount);
        self.after(effects, cx);
    }

    pub fn focus_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search_input
            .update(cx, |state, cx| state.focus(window, cx));
    }

    pub fn clear_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        let effects = self.session.clear_search();
        self.after(effects, cx);
    }

    // ---- 加载/检查/同步 ----

    pub fn load_repos(&mut self, cx: &mut Context<Self>) {
        let effects = self.session.load_repos();
        self.after(effects, cx);
    }

    pub fn check_status(&mut self, cx: &mut Context<Self>) {
        let effects = self.session.check_status();
        self.after(effects, cx);
    }

    pub fn check_single(&mut self, id: u64, cx: &mut Context<Self>) {
        let effects = self.session.check_single(id);
        self.after(effects, cx);
    }

    pub fn sync_single(&mut self, id: u64, cx: &mut Context<Self>) {
        let effects = self.session.sync_single(id);
        self.after(effects, cx);
    }

    pub fn request_sync(&mut self, cx: &mut Context<Self>) {
        let effects = self.session.request_sync();
        self.after(effects, cx);
    }

    pub fn confirm_sync(&mut self, cx: &mut Context<Self>) {
        let effects = self.session.confirm_sync();
        self.after(effects, cx);
    }

    // ---- Token ----

    pub fn save_token(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.token_name_input.read(cx).value().trim().to_owned();
        let value = self.token_value_input.read(cx).value().trim().to_owned();
        let effects = self.session.save_token(&name, &value);
        self.apply_form_script(window, cx);
        self.after(effects, cx);
    }

    pub fn edit_token(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let effects = self.session.begin_edit_token(id);
        self.apply_form_script(window, cx);
        self.after(effects, cx);
    }

    pub fn cancel_edit_token(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let effects = self.session.cancel_edit_token();
        self.apply_form_script(window, cx);
        self.after(effects, cx);
    }

    pub fn activate_token(&mut self, id: &str, cx: &mut Context<Self>) {
        let effects = self.session.activate_token(id);
        self.after(effects, cx);
    }

    pub fn delete_token(&mut self, id: &str, cx: &mut Context<Self>) {
        let effects = self.session.delete_token(id);
        self.after(effects, cx);
    }

    pub fn open_delete_token(&mut self, id: &str, cx: &mut Context<Self>) {
        let effects = self.session.open_delete_token(id);
        self.after(effects, cx);
    }

    // ---- 对话框 ----

    pub fn confirm_dialog(&mut self, cx: &mut Context<Self>) {
        let effects = self.session.confirm_dialog();
        self.after(effects, cx);
    }

    pub fn close_dialog(&mut self, cx: &mut Context<Self>) {
        let effects = self.session.close_dialog();
        self.after(effects, cx);
    }

    // ---- 复制 ----

    /// Ctrl+C 复制当前详情仓库的名称，Ctrl+Shift+C 复制分项详情。
    pub fn copy_detail(&mut self, details: bool, cx: &mut Context<Self>) {
        let effects = self.session.copy_detail(details);
        self.after(effects, cx);
    }

    // ---- 窗口 ----

    pub fn save_window_bounds(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.sync_viewport(window);
        let bounds = window.bounds();
        let effects = self.session.set_window_bounds(SavedWindow {
            x: f32::from(bounds.origin.x),
            y: f32::from(bounds.origin.y),
            width: f32::from(bounds.size.width),
            height: f32::from(bounds.size.height),
            maximized: window.is_maximized(),
        });
        self.refresh_table_layout(window, cx);
        self.window_save_generation = self.window_save_generation.wrapping_add(1);
        let generation = self.window_save_generation;
        let weak = cx.entity().downgrade();
        cx.spawn(async move |_, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(400))
                .await;
            let _ = weak.update(cx, |this, _cx| {
                if this.window_save_generation == generation {
                    this.session.save_settings();
                }
            });
        })
        .detach();
        self.run_effects(effects, None, cx);
    }

    // ---- 键盘 ----

    pub fn handle_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;
        if key == "escape" && self.token_menu_open {
            self.close_token_menu(cx);
            cx.stop_propagation();
            return;
        }
        if key == "escape" && (self.table_menu.is_some() || self.link_menu.is_some()) {
            self.close_menus(cx);
            cx.stop_propagation();
            return;
        }
        let typing = self
            .search_input
            .read(cx)
            .focus_handle(cx)
            .is_focused(window)
            || self
                .token_name_input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
            || self
                .token_value_input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window);
        if modifiers.control && key.eq_ignore_ascii_case("f") {
            self.focus_search(window, cx);
            cx.stop_propagation();
        } else if modifiers.control && key.eq_ignore_ascii_case("b") {
            self.toggle_nav(window, cx);
            cx.stop_propagation();
        } else if modifiers.control && key == "1" {
            self.set_page(Page::Repos, cx);
            cx.stop_propagation();
        } else if modifiers.control && key == "2" {
            self.set_page(Page::Tokens, cx);
            cx.stop_propagation();
        } else if modifiers.control && key == "3" {
            self.set_page(Page::Settings, cx);
            cx.stop_propagation();
        } else if modifiers.control && key.eq_ignore_ascii_case("a") {
            if !typing {
                self.select_all_visible(true, cx);
                cx.stop_propagation();
            }
        } else if modifiers.control && key.eq_ignore_ascii_case("c") {
            if !typing {
                self.copy_detail(modifiers.shift, cx);
                cx.stop_propagation();
            }
        } else if key == "escape" {
            if self.dialog.is_some() {
                self.close_dialog(cx);
            } else if !self.query.is_empty() {
                self.clear_search(window, cx);
            }
            cx.stop_propagation();
        } else if key == "/" && !modifiers.control && !modifiers.alt && !typing {
            self.focus_search(window, cx);
            cx.stop_propagation();
        } else if key == "space" && !typing {
            self.toggle_detail_sync(cx);
            cx.stop_propagation();
        } else if !typing
            && self.page == Page::Repos
            && self.dialog.is_none()
            && !modifiers.control
            && !modifiers.alt
        {
            match key {
                "up" => {
                    self.move_detail(-1, window, cx);
                    cx.stop_propagation();
                }
                "down" => {
                    self.move_detail(1, window, cx);
                    cx.stop_propagation();
                }
                "home" => {
                    self.select_detail_edge(false, window, cx);
                    cx.stop_propagation();
                }
                "end" => {
                    self.select_detail_edge(true, window, cx);
                    cx.stop_propagation();
                }
                "pageup" => {
                    self.move_detail(-10, window, cx);
                    cx.stop_propagation();
                }
                "pagedown" => {
                    self.move_detail(10, window, cx);
                    cx.stop_propagation();
                }
                _ => {}
            }
        }
    }

    pub fn push_toast(&mut self, kind: ToastKind, text: impl Into<String>, cx: &mut Context<Self>) {
        let effects = self.session.push_toast(kind, text);
        self.after(effects, cx);
    }
}

/// 详情栏宽度的上下限：不低于 300px，同时给表格至少保留固定列与最小名称列。
pub fn clamp_details_width(window: &Window, app: &ForkSyncApp, width: f32) -> f32 {
    table::clamp_details_width(
        f32::from(window.viewport_size().width),
        app.nav_expanded,
        width,
    )
}

/// 指针最近的表头列右缘：与 Argus 一样命中边界两侧 4px，且只认表头带内的点。
fn nearest_header_edge(
    bounds: &HashMap<usize, Bounds<Pixels>>,
    position: Point<Pixels>,
) -> Option<usize> {
    const EDGE_REACH: f32 = 4.;
    let x = f32::from(position.x);
    bounds
        .iter()
        .filter(|(_, bounds)| position.y >= bounds.top() && position.y <= bounds.bottom())
        .filter_map(|(index, bounds)| {
            let distance = (f32::from(bounds.right()) - x).abs();
            (distance <= EDGE_REACH).then_some((*index, distance))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(index, _)| index)
}

pub fn resolve_theme(preference: ThemePref, window: &Window) -> gpui_kit::component::ThemeMode {
    use gpui_kit::component::ThemeMode;
    match preference {
        ThemePref::Light => ThemeMode::Light,
        ThemePref::Dark => ThemeMode::Dark,
        ThemePref::System => match window.appearance() {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => ThemeMode::Dark,
            _ => ThemeMode::Light,
        },
    }
}

impl Render for ForkSyncApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // 图标悬浮动效跟随系统“减少动态效果”设置；记录根视图供悬浮探针请求重绘。
        self.session
            .set_viewport_width(f32::from(window.viewport_size().width));
        crate::ui::icon_motion::set_still(cx.reduce_motion());
        crate::ui::icon_motion::set_view(cx.entity_id());
        let palette = Palette::current(cx);
        let page = match self.page {
            Page::Repos => crate::ui::repo_page::render(self, window, cx),
            Page::Tokens => crate::ui::tokens_page::render(self, window, cx),
            Page::Settings => crate::ui::settings_page::render(self, window, cx),
        };
        div()
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .text_size(theme::font(theme::BASE_FONT))
            .line_height(theme::line_height())
            .when(palette.nomos.is_some(), |this| {
                this.line_height(gpui_kit::relative(1.45))
            })
            .when(palette.remarkable.is_some(), |this| {
                this.line_height(gpui_kit::relative(1.6))
            })
            .when(palette.ikea.is_some(), |this| {
                this.line_height(gpui_kit::relative(1.45))
            })
            .when(palette.monzo.is_some(), |this| {
                this.line_height(gpui_kit::relative(1.45))
            })
            .when(palette.playstation.is_some(), |this| {
                this.line_height(gpui_kit::relative(1.45))
            })
            .when(palette.procreate.is_some(), |this| {
                this.line_height(gpui_kit::relative(1.35))
            })
            .when(palette.tailscale.is_some(), |this| {
                this.line_height(gpui_kit::relative(1.45))
            })
            .text_color(palette.ink)
            // 始终铺画布底色，不由 Mica 透出桌面底色；Apple 在其上叠加空气网格光晕。
            .bg(palette.canvas)
            .when(palette.glass_effect, |this| {
                this.child(crate::ui::widgets::air_mesh(&palette))
            })
            .when(palette.feishu.is_some(), |this| {
                this.child(crate::ui::widgets::feishu_aura(&palette))
            })
            .when(palette.playstation.is_some(), |this| {
                this.child(crate::ui::playstation::beam_backdrop(&palette))
            })
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                this.handle_key(event, window, cx)
            }))
            .child(crate::ui::titlebar::render(self, window, cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .child(crate::ui::nav::render(self, window, cx))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .flex_1()
                                    .min_h_0()
                                    .relative()
                                    .overflow_hidden()
                                    .child({
                                        // 切换页面时做一次 160ms 的淡入上浮，与 Argus 的页面入场一致。
                                        let enter = page_enter(self.page, window, cx);
                                        div()
                                            .size_full()
                                            .opacity(0.4 + 0.6 * enter)
                                            .relative()
                                            .top(px((1. - enter) * 6.))
                                            .child(page)
                                    }),
                            )
                            .child(crate::ui::statusbar::render(self, cx)),
                    ),
            )
            .children(crate::ui::dialogs::render(self, window, cx))
            .children(crate::ui::toasts::render(self, cx))
            .children(crate::ui::nav::render_token_menu(self, window, cx))
            .children(crate::ui::table_menu::render(self, window, cx))
    }
}

/// 页面入场进度 0→1：页面变化时重置计时，渲染期间按需请求下一帧。
fn page_enter(page: Page, window: &mut Window, cx: &mut App) -> f32 {
    let state = window.use_keyed_state("page-enter", cx, |_, _| (page, Instant::now()));
    let (previous, started) = *state.read(cx);
    let started = if previous != page {
        let now = Instant::now();
        state.update(cx, |state, _| *state = (page, now));
        now
    } else {
        started
    };
    if cx.reduce_motion() {
        return 1.;
    }
    let progress = (Instant::now().duration_since(started).as_secs_f32() / 0.16).min(1.);
    if progress < 1. {
        window.request_animation_frame();
    }
    let remainder = 1. - progress;
    1. - remainder * remainder * remainder
}

pub fn relative(updated: OffsetDateTime) -> String {
    gfs_model::format::relative_time(updated, OffsetDateTime::now_utc())
}

pub fn page_label(page: Page) -> &'static str {
    match page {
        Page::Repos => "仓库",
        Page::Tokens => "令牌",
        Page::Settings => "设置",
    }
}

pub fn page_icon(page: Page) -> IconName {
    match page {
        Page::Repos => IconName::GitFork,
        Page::Tokens => IconName::KeyRound,
        Page::Settings => IconName::Settings,
    }
}
