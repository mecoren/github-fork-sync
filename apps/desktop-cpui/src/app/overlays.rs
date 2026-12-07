//! 覆盖层：表格菜单、Token 菜单、对话框、Toast。
//! 作为 app 的子模块实现，可直接读取应用状态；绘制用单块全窗口 Canvas，
//! 命中测试按面板矩形计算，避免 CPUI 内置菜单/对话框的不可覆盖样式。

use super::*;

struct MenuRow {
    label: String,
    icon: Option<gfs_state::Icon>,
    checked: bool,
    disabled: bool,
    separator: bool,
    hint: Option<String>,
    children: Vec<MenuRow>,
}

impl MenuRow {
    fn from(item: &gfs_state::TableMenuItem) -> Self {
        Self {
            label: item.label.clone(),
            icon: item.icon,
            checked: item.checked,
            disabled: item.disabled,
            separator: item.separator,
            hint: item.hint.clone(),
            children: item.children.iter().map(Self::from).collect(),
        }
    }
}

impl ForkSyncApp {
    pub(super) fn overlays_impl(&mut self, ui: &mut Ui<'_>) {
        self.table_menu_overlay(ui);
        self.token_menu_overlay(ui);
        self.dialog_overlay_impl(ui);
        self.toast_overlay_impl(ui);
        self.update_tooltip(ui);
        self.tooltip_overlay(ui);
    }

    fn table_menu_overlay(&mut self, ui: &mut Ui<'_>) {
        let viewport = self.viewport;
        let pointer = self.pointer;
        let palette = self.palette;
        let scale = self.state.settings.value.font_scale;
        let Some((position, open_sub, rows)) = self.state.table_menu.as_ref().map(|menu| {
            (
                menu.position,
                menu.open_sub,
                menu.items.iter().map(MenuRow::from).collect::<Vec<_>>(),
            )
        }) else {
            return;
        };
        let item_top = |index: usize| {
            4.0 + rows
                .iter()
                .take(index)
                .map(|item| if item.separator { 9.0 } else { 30.0 })
                .sum::<f32>()
        };
        let panel_height = 8.0
            + rows
                .iter()
                .map(|item| if item.separator { 9.0 } else { 30.0 })
                .sum::<f32>();
        let x = position.0.min(viewport.0 - 254.0).max(4.0);
        let y = position.1.min(viewport.1 - panel_height - 4.0).max(4.0);
        let hot = pointer.and_then(|(px, py)| {
            (0..rows.len()).find(|index| {
                let top = y + item_top(*index);
                px >= x
                    && px < x + 250.0
                    && py >= top
                    && py < top + if rows[*index].separator { 9.0 } else { 30.0 }
            })
        });
        if open_sub != hot {
            match hot {
                Some(index) => self.state.table_menu_hover(index, false),
                None => self.state.close_table_submenu(),
            }
        }
        ui.overlay(cpui::Place::Fill).children(|ui| {
            let response = ui.canvas(viewport.0, viewport.1).paint(|p| {
                let panel = Rect::new(x, y, 250.0, panel_height);
                p.rounded(panel, 8.0, theme::blend(palette.background, palette.flyout));
                ui::stroke_rounded(p, panel, 8.0, 1.0, palette.stroke_strong);
                for (index, item) in rows.iter().enumerate() {
                    let top = y + item_top(index);
                    if item.separator {
                        p.rect(Rect::new(x + 4.0, top + 4.0, 242.0, 1.0), palette.stroke);
                        continue;
                    }
                    let row = Rect::new(x + 4.0, top, 242.0, 30.0);
                    let hovered = pointer.is_some_and(|(px, py)| {
                        px >= row.x && px < row.right() && py >= row.y && py < row.bottom()
                    }) && !item.disabled;
                    if hovered {
                        p.rounded(row, 4.0, palette.hover);
                    }
                    let color = if item.disabled {
                        palette.faint
                    } else {
                        palette.ink
                    };
                    if item.checked {
                        icons::draw(
                            p,
                            Icon::Check,
                            Rect::new(x + 14.0, top + 7.0, 16.0, 16.0),
                            color,
                        );
                    } else if let Some(icon) = item.icon.and_then(icons::from_state) {
                        icons::draw(p, icon, Rect::new(x + 14.0, top + 7.0, 16.0, 16.0), color);
                    }
                    p.text(
                        Font::ui(13.0 * scale),
                        (x + 40.0, top + (30.0 - 13.0 * scale * ui::LINE) / 2.0),
                        item.label.clone(),
                        color,
                    );
                    if let Some(hint) = item.hint.as_deref() {
                        let width = p.measure(Font::ui(12.0 * scale), hint);
                        p.text(
                            Font::ui(12.0 * scale),
                            (
                                x + 236.0 - width,
                                top + (30.0 - 12.0 * scale * ui::LINE) / 2.0,
                            ),
                            hint,
                            palette.faint,
                        );
                    }
                    if !item.children.is_empty() {
                        icons::draw(
                            p,
                            Icon::ChevronRight,
                            Rect::new(x + 224.0, top + 9.0, 12.0, 12.0),
                            palette.faint,
                        );
                    }
                }
                if let Some(sub) = open_sub
                    && let Some(parent) = rows.get(sub)
                    && !parent.children.is_empty()
                {
                    let sub_x = x + 254.0;
                    let sub_y = y + item_top(sub);
                    let sub_height = 8.0 + parent.children.len() as f32 * 30.0;
                    p.rounded(
                        Rect::new(sub_x, sub_y, 250.0, sub_height),
                        8.0,
                        palette.flyout,
                    );
                    ui::stroke_rounded(
                        p,
                        Rect::new(sub_x, sub_y, 250.0, sub_height),
                        8.0,
                        1.0,
                        palette.stroke_strong,
                    );
                    for (index, item) in parent.children.iter().enumerate() {
                        let top = sub_y + 4.0 + index as f32 * 30.0;
                        let row = Rect::new(sub_x + 4.0, top, 242.0, 30.0);
                        let hovered = pointer.is_some_and(|(px, py)| {
                            px >= row.x && px < row.right() && py >= row.y && py < row.bottom()
                        }) && !item.disabled;
                        if hovered {
                            p.rounded(row, 4.0, palette.hover);
                        }
                        let color = if item.disabled {
                            palette.faint
                        } else {
                            palette.ink
                        };
                        if item.checked {
                            icons::draw(
                                p,
                                Icon::Check,
                                Rect::new(sub_x + 14.0, top + 7.0, 16.0, 16.0),
                                color,
                            );
                        } else if let Some(icon) = item.icon.and_then(icons::from_state) {
                            icons::draw(
                                p,
                                icon,
                                Rect::new(sub_x + 14.0, top + 7.0, 16.0, 16.0),
                                color,
                            );
                        }
                        p.text(
                            Font::ui(13.0 * scale),
                            (sub_x + 40.0, top + (30.0 - 13.0 * scale * ui::LINE) / 2.0),
                            item.label.clone(),
                            color,
                        );
                    }
                }
            });
            if response.clicked()
                && let Some((px, py)) = pointer
            {
                let in_main = px >= x && px < x + 250.0 && py >= y && py < y + panel_height;
                let sub_rect = open_sub.and_then(|sub| rows.get(sub)).map(|parent| {
                    let sub_y = y + item_top(open_sub.unwrap_or(0));
                    (
                        x + 254.0,
                        sub_y,
                        x + 504.0,
                        sub_y + 8.0 + parent.children.len() as f32 * 30.0,
                    )
                });
                if in_main {
                    for index in 0..rows.len() {
                        let top = y + item_top(index);
                        let height = if rows[index].separator { 9.0 } else { 30.0 };
                        if py >= top && py < top + height && !rows[index].separator {
                            self.state.table_menu_click(index, false);
                            break;
                        }
                    }
                } else if let Some((left, top, right, bottom)) = sub_rect
                    && px >= left
                    && px < right
                    && py >= top
                    && py < bottom
                {
                    let index = ((py - top - 4.0) / 30.0).floor() as usize;
                    self.state.table_menu_click(index, true);
                } else {
                    self.state.close_table_menu();
                }
            }
        });
    }

    fn token_menu_overlay(&mut self, ui: &mut Ui<'_>) {
        if !self.state.token_menu_open {
            return;
        }
        let viewport = self.viewport;
        let pointer = self.pointer;
        let palette = self.palette;
        let tokens: Vec<(String, bool)> = self
            .state
            .vault
            .tokens
            .iter()
            .map(|token| {
                (
                    token.name.clone(),
                    self.state.vault.active_id.as_deref() == Some(token.id.as_str()),
                )
            })
            .collect();
        let nav = self.nav_width();
        let panel_height = 8.0 + tokens.len() as f32 * 32.0;
        let x = 4.0;
        let y = viewport.1 - 8.0 - 36.0 - 4.0 - panel_height;
        let width = (nav - 8.0).max(160.0).min(280.0);
        ui.overlay(cpui::Place::Fill).children(|ui| {
            let response = ui.canvas(viewport.0, viewport.1).paint(move |p| {
                let panel = Rect::new(x, y, width, panel_height);
                p.rounded(panel, 8.0, theme::blend(palette.background, palette.flyout));
                ui::stroke_rounded(p, panel, 8.0, 1.0, palette.stroke_strong);
                for (index, (name, current)) in tokens.iter().enumerate() {
                    let top = y + 4.0 + index as f32 * 32.0;
                    let row = Rect::new(x + 4.0, top, width - 8.0, 32.0);
                    let hovered = pointer.is_some_and(|(px, py)| {
                        px >= row.x && px < row.right() && py >= row.y && py < row.bottom()
                    });
                    if hovered {
                        p.rounded(row, 4.0, palette.hover);
                    }
                    if *current {
                        p.rounded(Rect::new(x, top + 8.0, 3.0, 16.0), 2.0, palette.accent);
                    }
                    p.text(
                        Font::ui(13.0),
                        (x + 12.0, top + (32.0 - 13.0 * ui::LINE) / 2.0),
                        name.clone(),
                        if *current {
                            palette.accent
                        } else {
                            palette.ink
                        },
                    );
                }
            });
            if response.clicked()
                && let Some((px, py)) = pointer
            {
                if px >= x && px < x + width && py >= y && py < y + panel_height {
                    let index = ((py - y - 4.0) / 32.0).floor() as usize;
                    if let Some(token) = self.state.vault.tokens.get(index) {
                        let id = token.id.clone();
                        self.state.activate_token(&id);
                    }
                } else {
                    self.state.close_token_menu();
                }
            }
        });
    }

    pub(super) fn dialog_overlay_impl(&mut self, ui: &mut Ui<'_>) {
        let viewport = self.viewport;
        let palette = self.palette;
        let scale = self.state.settings.value.font_scale;
        let Some((title, body, confirm, danger)) =
            self.state.dialog.as_ref().map(|dialog| match &dialog.kind {
                gfs_state::DialogKind::SyncConfirm => (
                    "同步选中的 Fork".to_owned(),
                    format!(
                        "确定同步 {} 个 Fork？

将把它们的默认分支更新到上游最新；如果 Fork 有本地改动，可能产生合并提交或冲突。",
                        dialog.count
                    ),
                    "开始同步",
                    false,
                ),
                gfs_state::DialogKind::DeleteToken { name, .. } => (
                    "删除 Token".to_owned(),
                    format!("确定删除「{name}」？此操作无法撤销。"),
                    "删除",
                    true,
                ),
            })
        else {
            return;
        };
        // 第一层：全窗遮罩，吞掉点击。
        let scrim = ui.overlay(cpui::Place::Fill).children(|ui| {
            ui.canvas(viewport.0, viewport.1).paint(move |p| {
                p.rect(
                    Rect::new(0.0, 0.0, viewport.0, viewport.1),
                    Color::hex(0).alpha(0.28),
                );
            })
        });
        let _ = scrim;
        // 第二层：居中卡片，正文自动换行。
        ui.overlay(cpui::Place::Center).children(|ui| {
            ui.column()
                .w(440.0)
                .p(20.0)
                .gap(16.0)
                .rounded(8.0)
                .border(1.0, palette.stroke)
                .bg(palette.flyout.alpha(0.96))
                .children(|ui| {
                    ui.row().gap(8.0).items_center().children(|ui| {
                        icons::paint(
                            ui,
                            if danger {
                                Icon::TriangleAlert
                            } else {
                                Icon::GitFork
                            },
                            20.0,
                            if danger {
                                palette.danger
                            } else {
                                palette.accent
                            },
                        );
                        ui.text(title.clone())
                            .text_size(15.0 * scale)
                            .text_color(palette.ink);
                    });
                    ui.text(body.clone())
                        .text_size(12.5 * scale)
                        .line_height(20.0 * scale)
                        .text_color(palette.muted);
                    ui.row().w_fill().justify_end().gap(8.0).children(|ui| {
                        let cancel = ui::button(
                            ui,
                            &palette,
                            ButtonSpec {
                                label: "取消",
                                icon: None,
                                tone: Tone::Plain,
                                width: None,
                                busy: false,
                                size: 13.0 * scale,
                            },
                        );
                        if cancel.clicked() {
                            self.state.close_dialog();
                        }
                        let confirm_button = ui::button(
                            ui,
                            &palette,
                            ButtonSpec {
                                label: confirm,
                                icon: None,
                                tone: if danger { Tone::Danger } else { Tone::Accent },
                                width: None,
                                busy: false,
                                size: 13.0 * scale,
                            },
                        );
                        if confirm_button.clicked() {
                            self.state.confirm_dialog();
                        }
                    });
                });
        });
    }

    pub(super) fn toast_overlay_impl(&mut self, ui: &mut Ui<'_>) {
        let viewport = self.viewport;
        let palette = self.palette;
        let scale = self.state.settings.value.font_scale;
        let Some((toast_kind, toast_text)) = self
            .state
            .toast
            .as_ref()
            .map(|toast| (toast.kind, toast.text.clone()))
        else {
            return;
        };
        let color = match toast_kind {
            ToastKind::Info => palette.accent,
            ToastKind::Success => palette.success,
            ToastKind::Error => palette.danger,
        };
        let icon = match toast_kind {
            ToastKind::Info => Icon::Info,
            ToastKind::Success => Icon::Check,
            ToastKind::Error => Icon::CircleAlert,
        };
        let width = 360.0;
        let height = 54.0;
        ui.overlay(cpui::Place::At(
            viewport.0 - 20.0 - width,
            viewport.1 - 42.0 - height,
        ))
        .children(|ui| {
            ui.row()
                .w(width)
                .h(height)
                .p(12.0)
                .rounded(8.0)
                .border(1.0, palette.stroke)
                .bg(palette.tip)
                .gap(8.0)
                .items_center()
                .shadow(24.0, 12.0, Color::hex(0).alpha(0.18))
                .children(|ui| {
                    icons::paint(ui, icon, 16.0, color);
                    ui.text(toast_text.clone())
                        .text_size(12.0 * scale)
                        .text_color(palette.ink);
                });
        });
    }
}
