//! The left panel: the chat list.

use egui::{Align, Frame, Layout, Margin, Rect, Sense, Vec2, pos2, vec2};

use crate::app::App;
use crate::model::{Action, Chat, ChatKind, ChatSection, Contact, Dialog, Message, Page};
use crate::settings::UiSkin;
use crate::theme::{self, Icon, Palette};

use super::widgets;

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette.for_sidebar();
    let panel = egui::Panel::left("chats")
        .resizable(true)
        .default_size(app.settings.sidebar_width)
        .size_range(260.0..=520.0)
        .show_separator_line(false)
        .frame(Frame::new().fill(palette.panel).inner_margin(Margin::ZERO));
    let response = panel.show(ui, |ui| {
        header(app, ui);
        list(app, ui);
    });
    let width = response.response.rect.width();
    if (width - app.settings.sidebar_width).abs() > 1.0 {
        app.settings.sidebar_width = width;
        app.actions.push(Action::SettingsChanged);
    }
    // Separate the panel from the conversation.
    let rect = response.response.rect;
    ui.painter().vline(
        rect.right(),
        rect.y_range(),
        egui::Stroke::new(1.0, palette.outline),
    );
}

fn header(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette.for_sidebar();
    Frame::new()
        .inner_margin(Margin {
            left: 14,
            right: 10,
            top: 12,
            bottom: 8,
        })
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                if app.show_archived {
                    if theme::icon_button(
                        ui,
                        Icon::ArrowLeft,
                        18.0,
                        palette.secondary,
                        palette.text,
                        "Back to chats",
                    )
                    .clicked()
                    {
                        app.show_archived = false;
                    }
                    theme::text(ui, "Archived", theme::bold(20.0), palette.text);
                } else {
                    let me = app.me.clone().unwrap_or_default();
                    let name = app.me_name.clone().unwrap_or_else(|| "You".to_owned());
                    let picture = app.avatar(&me);
                    let tooltip = match &app.me_about {
                        Some(about) => format!("{name}\n{about}"),
                        None => name.clone(),
                    };
                    let response =
                        widgets::avatar(ui, &palette, &name, &me, 34.0, picture.as_deref())
                            .interact(Sense::click())
                            .on_hover_text(tooltip)
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                    if response.clicked() {
                        app.actions.push(Action::Open(Page::Settings));
                    }
                    ui.add_space(2.0);
                    theme::text(ui, "Chats", theme::bold(20.0), palette.text);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if theme::icon_button(
                        ui,
                        Icon::Settings,
                        18.0,
                        palette.secondary,
                        palette.text,
                        "Settings (Ctrl+,)",
                    )
                    .clicked()
                    {
                        app.actions.push(Action::Open(Page::Settings));
                    }
                    if theme::icon_button(
                        ui,
                        Icon::SquarePen,
                        18.0,
                        palette.secondary,
                        palette.text,
                        "New contact",
                    )
                    .clicked()
                    {
                        app.actions
                            .push(Action::ShowDialog(crate::model::Dialog::NewContact));
                    }
                    if theme::icon_button(
                        ui,
                        Icon::PanelLeft,
                        18.0,
                        palette.secondary,
                        palette.text,
                        "Hide the chat list (Ctrl+B)",
                    )
                    .clicked()
                    {
                        app.actions.push(Action::ToggleSidebar);
                    }
                });
            });
            ui.add_space(6.0);
            let id = egui::Id::new("chat-search");
            let width = ui.available_width();
            let mut text = app.search.clone();
            let response = widgets::search_field(ui, &palette, id, &mut text, "Search", width);
            if text != app.search {
                app.actions.push(Action::Search(text));
            }
            if app.focus_search {
                app.focus_search = false;
                response.request_focus();
            }
        });
}

/// Dispatches to the sidebar renderer for the active skin.
fn list(app: &mut App, ui: &mut egui::Ui) {
    match app.settings.skin {
        UiSkin::WhatsApp => list_whatsapp(app, ui),
        UiSkin::Slack => list_slack(app, ui),
    }
}

fn list_whatsapp(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette.for_sidebar();
    if !app.search.trim().is_empty() {
        results(app, ui);
        return;
    }
    let chats: Vec<Chat> = app.visible_chats().into_iter().cloned().collect();
    let archived = app.archived_count();
    let show_archive_row = !app.show_archived && archived > 0;
    if chats.is_empty() && !show_archive_row {
        let (title, body) = if app.show_archived {
            ("Nothing archived", "Archived chats appear here.")
        } else if app.syncing {
            ("Loading your chats", "Receiving history from your phone.")
        } else {
            (
                "No chats yet",
                "New chats appear here. You can start one from your phone.",
            )
        };
        widgets::empty_state(ui, &palette, Icon::MessageCircle, title, body);
        return;
    }
    let row_height = theme::ROW_HEIGHT;
    let total = chats.len() + usize::from(show_archive_row);
    let mut scroll_area = egui::ScrollArea::vertical()
        .id_salt("chat-list")
        .auto_shrink([false, false]);
    let target_row = app.scroll_chat_into_view.as_ref().and_then(|target| {
        chats
            .iter()
            .position(|chat| chat.id == *target)
            .map(|index| index + usize::from(show_archive_row))
    });
    if let Some(target_row) = target_row {
        let id = ui.make_persistent_id(egui::IdSalt::new("chat-list"));
        let current = egui::scroll_area::State::load(ui.ctx(), id)
            .unwrap_or_default()
            .offset
            .y;
        let offset = row_scroll_offset(
            current,
            ui.available_height(),
            target_row,
            row_height,
            ui.spacing().item_spacing.y,
        );
        scroll_area = scroll_area.vertical_scroll_offset(offset);
        app.scroll_chat_into_view = None;
    }
    scroll_area.show_rows(ui, row_height, total, |ui, range| {
        for index in range {
            if show_archive_row && index == 0 {
                archive_row(app, ui, archived);
                continue;
            }
            let chat = &chats[index - usize::from(show_archive_row)];
            // Key by chat so an open menu survives list reordering.
            ui.push_id(("chat", &chat.id), |ui| row(app, ui, chat));
        }
    });
}

/// Slack-style sidebar: Starred / Channels / Direct Messages, each a
/// collapsible section of compact rows in one scroll area.
fn list_slack(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette.for_sidebar();
    if !app.search.trim().is_empty() {
        results(app, ui);
        return;
    }
    let archived = app.archived_count();
    let show_archive_row = !app.show_archived && archived > 0;
    // `slack_row`/`context_menu` never read `last` or `participants`, so
    // build a cheap per-row snapshot instead of a full deep clone: it skips
    // the whole `LastMessage` and the group member-id list, which is where
    // the real cost of cloning every visible `Chat` on each repaint came
    // from. This still ends the immutable borrow of `app` before the rows
    // take it mutably, without allocating anything unbounded.
    let groups: Vec<(ChatSection, Vec<Chat>)> = app
        .grouped_chats()
        .into_iter()
        .map(|(section, chats)| (section, chats.into_iter().map(slack_row_snapshot).collect()))
        .collect();
    let has_chats = groups.iter().any(|(_, chats)| !chats.is_empty());
    if !has_chats && !show_archive_row {
        let (title, body) = if app.show_archived {
            ("Nothing archived", "Archived chats appear here.")
        } else if app.syncing {
            ("Loading your chats", "Receiving history from your phone.")
        } else {
            (
                "No chats yet",
                "New chats appear here. You can start one from your phone.",
            )
        };
        widgets::empty_state(ui, &palette, Icon::MessageCircle, title, body);
        return;
    }
    let target = app.scroll_chat_into_view.clone();
    egui::ScrollArea::vertical()
        .id_salt("chat-list-slack")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if show_archive_row {
                archive_row(app, ui, archived);
            }
            for (section, chats) in &groups {
                if chats.is_empty() {
                    continue;
                }
                let label = section_label(*section);
                // Alt-navigation must be able to reveal a chat even if its
                // section is currently collapsed: a collapsed section skips
                // rendering its rows entirely, so `scroll_chat_into_view`
                // would never find its target row and never get cleared,
                // leaving the flag stuck and retried every frame. Force the
                // section open before reading its collapse state whenever it
                // holds the requested chat, so the row below always renders
                // and can consume the flag.
                if let Some(target_id) = target.as_deref()
                    && chats.iter().any(|chat| chat.id == target_id)
                {
                    let id = slack_section_open_id(label);
                    ui.data_mut(|data| data.insert_temp(id, true));
                }
                let open = slack_section_header(ui, &palette, label, chats.len());
                if !open {
                    continue;
                }
                for chat in chats {
                    let response = ui
                        .push_id(("chat", &chat.id), |ui| slack_row(app, ui, chat))
                        .inner;
                    if target.as_deref() == Some(chat.id.as_str()) {
                        // Section headers make rows non-uniform height, so the
                        // simple analytic offset used by the WhatsApp list
                        // (`row_scroll_offset`) does not apply here; ask egui
                        // to bring this exact row into view instead.
                        response.scroll_to_me(None);
                        app.scroll_chat_into_view = None;
                    }
                }
            }
        });
}

/// User-facing label for a chat-list section. This presentation copy lives
/// in the UI layer, not in `App::grouped_chats`, so the state layer stays
/// free of strings that would need localizing.
fn section_label(section: ChatSection) -> &'static str {
    match section {
        ChatSection::Starred => "Starred",
        ChatSection::Channels => "Channels",
        ChatSection::Direct => "Direct Messages",
    }
}

/// Builds the small, cheap-to-clone `Chat` used to render one Slack row.
/// `slack_row` and `context_menu` never read `last` or `participants`, so
/// those two fields — the ones that actually cost something to clone, since
/// one is a whole `LastMessage` and the other can hold every member id of a
/// large group — are left at their empty defaults instead of copied.
///
/// The compiler cannot enforce that: if either function ever starts reading
/// `last` or `participants`, it will silently see an empty value rather than
/// fail to build, so copy the field here at the same time.
fn slack_row_snapshot(chat: &Chat) -> Chat {
    Chat {
        id: chat.id.clone(),
        name: chat.name.clone(),
        kind: chat.kind,
        last_activity: chat.last_activity,
        unread: chat.unread,
        archived: chat.archived,
        pinned: chat.pinned,
        muted_until: chat.muted_until,
        last: None,
        participants: Vec::new(),
        read_only: chat.read_only,
    }
}

/// Id of the persisted open/closed flag for a Slack section header.
fn slack_section_open_id(label: &str) -> egui::Id {
    egui::Id::new(("chat-section-open", label))
}

/// Id of the interactive hit-region for a Slack section header.
fn slack_section_header_id(label: &str) -> egui::Id {
    egui::Id::new(("chat-section-header", label))
}

/// A collapsible Slack section header (e.g. "Starred"). Returns whether the
/// section is currently expanded. Collapse state lives in egui's own
/// temporary memory, keyed by the section label, not in `Settings`.
fn slack_section_header(ui: &mut egui::Ui, palette: &Palette, label: &str, count: usize) -> bool {
    // These ids are global (not derived from `ui.id()`): section labels are
    // fixed, unique constants for the lifetime of the sidebar, so there is
    // no collision risk, and a stable, ui-position-independent id lets
    // headless tests (and `list_slack`'s alt-navigation fix below) address
    // this exact header/state from outside the surrounding scroll area.
    let id = slack_section_open_id(label);
    let mut open = ui.data_mut(|data| *data.get_temp_mut_or_insert_with(id, || true));
    let rect = ui
        .allocate_space(vec2(ui.available_width(), theme::ROW_HEIGHT_COMPACT))
        .1;
    let response = ui.interact(rect, slack_section_header_id(label), Sense::click());
    if ui.is_rect_visible(rect) {
        if response.hovered() {
            ui.painter().rect_filled(rect, 0.0, palette.surface_hover);
        }
        let chevron = if open {
            Icon::ChevronDown
        } else {
            Icon::ChevronRight
        };
        let icon_rect =
            Rect::from_center_size(pos2(rect.left() + 18.0, rect.center().y), Vec2::splat(11.0));
        chevron
            .image(palette.secondary, 11.0)
            .paint_at(ui, icon_rect);
        ui.painter().text(
            pos2(rect.left() + 32.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label.to_uppercase(),
            theme::semibold(11.5),
            palette.secondary,
        );
        ui.painter().text(
            pos2(rect.right() - 14.0, rect.center().y),
            egui::Align2::RIGHT_CENTER,
            count.to_string(),
            theme::regular(11.0),
            palette.secondary,
        );
    }
    if response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
    {
        open = !open;
        ui.data_mut(|data| data.insert_temp(id, open));
    }
    open
}

/// A compact Slack-style chat row: `#` glyph for channels, presence dot plus
/// a small avatar for direct messages, single-line name, no preview text.
/// Unread renders as a bold name plus a right-aligned count badge.
fn slack_row(app: &mut App, ui: &mut egui::Ui, chat: &Chat) -> egui::Response {
    let palette = app.palette.for_sidebar();
    let title = app.chat_title(chat);
    let selected = app.open_chat.as_deref() == Some(chat.id.as_str());
    let unread = chat.unread > 0;
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), theme::ROW_HEIGHT_COMPACT),
        Sense::click(),
    );
    if ui.is_rect_visible(rect) {
        if selected {
            ui.painter().rect_filled(rect, 0.0, palette.surface_active);
        } else if response.hovered() {
            ui.painter().rect_filled(rect, 0.0, palette.surface_hover);
        }
        let text_color = if selected || unread {
            palette.text
        } else {
            palette.secondary
        };
        let is_channel = matches!(chat.kind, ChatKind::Group | ChatKind::Broadcast);
        let left = if is_channel {
            let icon_rect = Rect::from_center_size(
                pos2(rect.left() + 18.0, rect.center().y),
                Vec2::splat(14.0),
            );
            ui.painter().text(
                icon_rect.center(),
                egui::Align2::CENTER_CENTER,
                "#",
                theme::medium(14.0),
                text_color,
            );
            rect.left() + 34.0
        } else {
            let avatar_size = 18.0;
            let avatar_rect = Rect::from_center_size(
                pos2(rect.left() + 22.0, rect.center().y),
                Vec2::splat(avatar_size),
            );
            let picture = app.avatar(&chat.id);
            widgets::paint_avatar(
                ui,
                &palette,
                avatar_rect,
                &title,
                &chat.id,
                picture.as_deref(),
            );
            let online = app.presence.get(&chat.id).is_some_and(|p| p.online);
            if online {
                let dot_center = pos2(avatar_rect.right() - 2.0, avatar_rect.bottom() - 2.0);
                ui.painter().circle_filled(dot_center, 3.5, palette.accent);
            }
            rect.left() + 40.0
        };
        let right = rect.right() - 12.0;
        let mut name_width = right - left;
        if unread {
            let badge_width = widgets::badge(
                ui,
                &palette,
                pos2(right - 10.0, rect.center().y),
                chat.unread,
                false,
            );
            name_width -= badge_width + 6.0;
        }
        let name_font = if unread {
            theme::semibold(13.0)
        } else {
            theme::regular(13.0)
        };
        let name = widgets::line(ui, &title, name_font, text_color, name_width.max(0.0), 1);
        name.paint(
            ui,
            pos2(left, rect.center().y - name.size().y / 2.0),
            text_color,
        );
    }
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    if response.clicked() {
        app.actions.push(Action::OpenChat(chat.id.clone()));
    }
    let menu_palette = app.palette; // not sidebar-scoped: floating popup overlay
    egui::Popup::context_menu(&response)
        .frame(widgets::menu_frame(&menu_palette))
        .show(|ui| {
            ui.set_min_width(190.0);
            context_menu(app, ui, chat, &menu_palette);
        });
    response
}

/// Returns the smallest offset that fully reveals a fixed-height row.
fn row_scroll_offset(
    current: f32,
    viewport_height: f32,
    row: usize,
    row_height: f32,
    spacing: f32,
) -> f32 {
    let top = row as f32 * (row_height + spacing);
    let bottom = top + row_height;
    if top < current {
        top
    } else if bottom > current + viewport_height {
        (bottom - viewport_height).max(0.0)
    } else {
        current
    }
}

/// Search results grouped into chats, messages, and contacts.
fn results(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette.for_sidebar();
    let chats: Vec<Chat> = app.visible_chats().into_iter().cloned().collect();
    let hits: Vec<Message> = app.search_hits.clone();
    let contacts: Vec<Contact> = app.matching_contacts().into_iter().cloned().collect();
    if chats.is_empty() && hits.is_empty() && contacts.is_empty() {
        widgets::empty_state(
            ui,
            &palette,
            Icon::Search,
            "No results",
            "Try another name, number, or message text.",
        );
        return;
    }
    egui::ScrollArea::vertical()
        .id_salt("search-results")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if !chats.is_empty() {
                section(ui, &palette, "Chats");
                for chat in &chats {
                    let reveal = app.scroll_chat_into_view.as_deref() == Some(chat.id.as_str());
                    let response = ui
                        .push_id(("chat", &chat.id), |ui| row(app, ui, chat))
                        .inner;
                    if reveal {
                        response.scroll_to_me(None);
                        app.scroll_chat_into_view = None;
                    }
                }
            }
            if !hits.is_empty() {
                section(ui, &palette, "Messages");
                for hit in &hits {
                    ui.push_id(("hit", &hit.chat, &hit.id), |ui| hit_row(app, ui, hit));
                }
            }
            if !contacts.is_empty() {
                section(ui, &palette, "Contacts");
                for contact in &contacts {
                    ui.push_id(("contact", &contact.id), |ui| contact_row(app, ui, contact));
                }
            }
            ui.add_space(8.0);
        });
}

fn section(ui: &mut egui::Ui, palette: &Palette, label: &str) {
    ui.add_space(10.0);
    Frame::new()
        .inner_margin(Margin {
            left: 14,
            right: 14,
            top: 0,
            bottom: 4,
        })
        .show(ui, |ui| {
            theme::text(ui, label, theme::semibold(12.5), palette.accent);
        });
}

/// A message search result. Clicking it opens the chat at that message.
fn hit_row(app: &mut App, ui: &mut egui::Ui, hit: &Message) {
    let palette = app.palette.for_sidebar();
    let title = match app.chat(&hit.chat) {
        Some(chat) => app.chat_title(&chat.clone()),
        None => app.display_name_or(&hit.chat, None),
    };
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), theme::ROW_HEIGHT),
        Sense::click(),
    );
    if ui.is_rect_visible(rect) {
        if response.hovered() {
            ui.painter().rect_filled(rect, 0.0, palette.surface_hover);
        }
        let avatar_rect =
            Rect::from_center_size(pos2(rect.left() + 38.0, rect.center().y), Vec2::splat(48.0));
        let picture = app.avatar(&hit.chat);
        widgets::paint_avatar(
            ui,
            &palette,
            avatar_rect,
            &title,
            &hit.chat,
            picture.as_deref(),
        );
        let left = rect.left() + 76.0;
        let right = rect.right() - 14.0;
        let stamp_galley = ui.painter().layout_no_wrap(
            crate::util::chat_stamp(hit.timestamp),
            theme::regular(11.5),
            palette.dim,
        );
        let name_top = rect.top() + 14.0;
        ui.painter().galley(
            pos2(right - stamp_galley.size().x, name_top + 1.0),
            stamp_galley.clone(),
            palette.dim,
        );
        let name_width = (right - stamp_galley.size().x - 8.0 - left).max(0.0);
        let name = widgets::line(ui, &title, theme::medium(14.5), palette.text, name_width, 1);
        name.paint(ui, pos2(left, name_top), palette.text);
        // Show the sender for group messages.
        let line_y = rect.top() + 38.0;
        let mut x = left;
        if hit.from_me {
            let who = widgets::line(
                ui,
                "You: ",
                theme::regular(13.0),
                palette.dim,
                (right - x) * 0.5,
                1,
            );
            who.paint(ui, pos2(x, line_y), palette.dim);
            x += who.size().x;
        } else if crate::model::ChatKind::from_id(&hit.chat) == crate::model::ChatKind::Group {
            let sender = app.display_name_or(&hit.sender, hit.sender_name.as_deref());
            let first = sender.split_whitespace().next().unwrap_or(&sender);
            let who = widgets::line(
                ui,
                &format!("{first}: "),
                theme::regular(13.0),
                palette.dim,
                (right - x) * 0.5,
                1,
            );
            who.paint(ui, pos2(x, line_y), palette.dim);
            x += who.size().x;
        }
        let words = widgets::line(
            ui,
            &crate::markup::plain(&app.resolve_mention_tokens(&hit.summary()), &[]),
            theme::regular(13.0),
            palette.dim,
            (right - x).max(0.0),
            1,
        );
        words.paint(ui, pos2(x, line_y), palette.dim);
        ui.painter().hline(
            left..=rect.right(),
            rect.bottom() - 0.5,
            egui::Stroke::new(1.0, palette.outline),
        );
    }
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    if response.clicked() {
        app.actions.push(Action::OpenMessage {
            chat: hit.chat.clone(),
            message: hit.id.clone(),
        });
    }
}

/// A contact without a chat. Clicking starts one.
fn contact_row(app: &mut App, ui: &mut egui::Ui, contact: &Contact) {
    let palette = app.palette.for_sidebar();
    let name = contact
        .display_name()
        .map(str::to_owned)
        .unwrap_or_else(|| app.display_name_or(&contact.id, None));
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), theme::ROW_HEIGHT),
        Sense::click(),
    );
    if ui.is_rect_visible(rect) {
        if response.hovered() {
            ui.painter().rect_filled(rect, 0.0, palette.surface_hover);
        }
        let avatar_rect =
            Rect::from_center_size(pos2(rect.left() + 38.0, rect.center().y), Vec2::splat(48.0));
        let picture = app.avatar(&contact.id);
        widgets::paint_avatar(
            ui,
            &palette,
            avatar_rect,
            &name,
            &contact.id,
            picture.as_deref(),
        );
        let left = rect.left() + 76.0;
        let name_line = widgets::line(
            ui,
            &name,
            theme::medium(14.5),
            palette.text,
            rect.right() - 14.0 - left,
            1,
        );
        name_line.paint(ui, pos2(left, rect.top() + 14.0), palette.text);
        if let Some(phone) = crate::model::phone_of(&contact.id) {
            let phone_line = widgets::line(
                ui,
                &format!("+{phone}"),
                theme::regular(13.0),
                palette.dim,
                rect.right() - 14.0 - left,
                1,
            );
            phone_line.paint(ui, pos2(left, rect.top() + 38.0), palette.dim);
        }
        ui.painter().hline(
            left..=rect.right(),
            rect.bottom() - 0.5,
            egui::Stroke::new(1.0, palette.outline),
        );
    }
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    if response.clicked() {
        app.actions.push(Action::StartChat {
            id: contact.id.clone(),
            name,
        });
    }
}

/// Dispatches to the archive row for the active skin. The row sits at the
/// top of the chat list, so it has to match the rows beneath it: the tall
/// WhatsApp row looks wrong above the Slack skin's compact ones.
fn archive_row(app: &mut App, ui: &mut egui::Ui, count: usize) {
    match app.settings.skin {
        UiSkin::WhatsApp => archive_row_whatsapp(app, ui, count),
        UiSkin::Slack => archive_row_slack(app, ui, count),
    }
}

fn archive_row_whatsapp(app: &mut App, ui: &mut egui::Ui, count: usize) {
    let palette = app.palette.for_sidebar();
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), theme::ROW_HEIGHT),
        Sense::click(),
    );
    if ui.is_rect_visible(rect) {
        if response.hovered() {
            ui.painter().rect_filled(rect, 0.0, palette.surface_hover);
        }
        let icon_rect =
            Rect::from_center_size(pos2(rect.left() + 38.0, rect.center().y), Vec2::splat(22.0));
        Icon::Archive
            .image(palette.accent, 22.0)
            .paint_at(ui, icon_rect);
        ui.painter().text(
            pos2(rect.left() + 76.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            "Archived",
            theme::medium(14.5),
            palette.text,
        );
        ui.painter().text(
            pos2(rect.right() - 16.0, rect.center().y),
            egui::Align2::RIGHT_CENTER,
            count.to_string(),
            theme::regular(12.5),
            palette.accent,
        );
        ui.painter().hline(
            (rect.left() + 76.0)..=rect.right(),
            rect.bottom() - 0.5,
            egui::Stroke::new(1.0, palette.outline),
        );
    }
    if response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
    {
        app.show_archived = true;
    }
}

/// The archive row at the height and inset of a Slack chat row, so it reads
/// as one more entry in the list rather than a banner above it. The glyph,
/// label, and count line up with `slack_row` and `slack_section_header`.
fn archive_row_slack(app: &mut App, ui: &mut egui::Ui, count: usize) {
    let palette = app.palette.for_sidebar();
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), theme::ROW_HEIGHT_COMPACT),
        Sense::click(),
    );
    if ui.is_rect_visible(rect) {
        if response.hovered() {
            ui.painter().rect_filled(rect, 0.0, palette.surface_hover);
        }
        let icon_rect =
            Rect::from_center_size(pos2(rect.left() + 18.0, rect.center().y), Vec2::splat(13.0));
        Icon::Archive
            .image(palette.secondary, 13.0)
            .paint_at(ui, icon_rect);
        ui.painter().text(
            pos2(rect.left() + 34.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            "Archived",
            theme::regular(13.0),
            palette.secondary,
        );
        ui.painter().text(
            pos2(rect.right() - 14.0, rect.center().y),
            egui::Align2::RIGHT_CENTER,
            count.to_string(),
            theme::regular(11.0),
            palette.secondary,
        );
    }
    if response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
    {
        app.show_archived = true;
    }
}

fn row(app: &mut App, ui: &mut egui::Ui, chat: &Chat) -> egui::Response {
    let palette = app.palette.for_sidebar();
    let title = app.chat_title(chat);
    let selected = app.open_chat.as_deref() == Some(chat.id.as_str());
    let now = crate::util::now();
    let muted = chat.muted(now);
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), theme::ROW_HEIGHT),
        Sense::click(),
    );
    if ui.is_rect_visible(rect) {
        if selected {
            ui.painter().rect_filled(rect, 0.0, palette.surface_active);
        } else if response.hovered() {
            ui.painter().rect_filled(rect, 0.0, palette.surface_hover);
        }
        let avatar_rect =
            Rect::from_center_size(pos2(rect.left() + 38.0, rect.center().y), Vec2::splat(48.0));
        let picture = app.avatar(&chat.id);
        widgets::paint_avatar(
            ui,
            &palette,
            avatar_rect,
            &title,
            &chat.id,
            picture.as_deref(),
        );

        let left = rect.left() + 76.0;
        let right = rect.right() - 14.0;
        let stamp = if chat.last_activity > 0 {
            crate::util::chat_stamp(chat.last_activity)
        } else {
            String::new()
        };
        let unread = chat.unread > 0;
        let stamp_color = if unread && !muted {
            palette.accent
        } else {
            palette.dim
        };
        let stamp_galley = ui
            .painter()
            .layout_no_wrap(stamp, theme::regular(11.5), stamp_color);
        let name_top = rect.top() + 14.0;
        ui.painter().galley(
            pos2(right - stamp_galley.size().x, name_top + 1.0),
            stamp_galley.clone(),
            stamp_color,
        );
        let name_width = (right - stamp_galley.size().x - 8.0 - left).max(0.0);
        let name_font = if unread {
            theme::semibold(14.5)
        } else {
            theme::medium(14.5)
        };
        let name = widgets::line(ui, &title, name_font, palette.text, name_width, 1);
        name.paint(ui, pos2(left, name_top), palette.text);

        // Leave room for badges beside the latest-message preview.
        let mut badge_right = right;
        let line_y = rect.top() + 38.0;
        if unread {
            let width = widgets::badge(
                ui,
                &palette,
                pos2(badge_right - 10.0, line_y + 8.0),
                chat.unread,
                muted,
            );
            badge_right -= width + 6.0;
        }
        if muted {
            let icon_rect =
                Rect::from_center_size(pos2(badge_right - 8.0, line_y + 8.0), Vec2::splat(15.0));
            Icon::VolumeX
                .image(palette.dim, 15.0)
                .paint_at(ui, icon_rect);
            badge_right -= 20.0;
        }
        if chat.pinned {
            let icon_rect =
                Rect::from_center_size(pos2(badge_right - 8.0, line_y + 8.0), Vec2::splat(14.0));
            Icon::Pin.image(palette.dim, 14.0).paint_at(ui, icon_rect);
            badge_right -= 20.0;
        }
        let mut x = left;
        let typing = app.typing_in(&chat.id);
        let preview_color = if unread && !muted {
            palette.secondary
        } else {
            palette.dim
        };
        let preview = if !typing.is_empty() {
            let who = if chat.is_group() {
                format!("{} is typing…", typing[0].1.trim_start_matches('~'))
            } else {
                "typing…".to_owned()
            };
            widgets::line(
                ui,
                &who,
                theme::medium(13.0),
                palette.accent,
                badge_right - x,
                1,
            )
        } else if let Some(last) = &chat.last {
            if last.from_me {
                let tick_rect =
                    Rect::from_center_size(pos2(x + 8.0, line_y + 8.0), Vec2::splat(16.0));
                widgets::ticks(ui, &palette, tick_rect, last.status);
                x += 20.0;
            } else if chat.is_group() {
                let sender = app.display_name_or(&last.sender, last.sender_name.as_deref());
                let first = sender.split_whitespace().next().unwrap_or(&sender);
                let sender = widgets::line(
                    ui,
                    &format!("{first}: "),
                    theme::regular(13.0),
                    preview_color,
                    (badge_right - x) * 0.5,
                    1,
                );
                let width = sender.size().x;
                sender.paint(ui, pos2(x, line_y), preview_color);
                x += width;
            }
            widgets::line(
                ui,
                &crate::markup::plain(&app.resolve_mention_tokens(&last.summary), &[]),
                theme::regular(13.0),
                preview_color,
                (badge_right - x).max(0.0),
                1,
            )
        } else {
            widgets::line(ui, "", theme::regular(13.0), preview_color, 1.0, 1)
        };
        preview.paint(ui, pos2(x, line_y), preview_color);
        ui.painter().hline(
            left..=rect.right(),
            rect.bottom() - 0.5,
            egui::Stroke::new(1.0, palette.outline),
        );
    }
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    if response.clicked() {
        app.actions.push(Action::OpenChat(chat.id.clone()));
    }
    let menu_palette = app.palette; // not sidebar-scoped: floating popup overlay
    egui::Popup::context_menu(&response)
        .frame(widgets::menu_frame(&menu_palette))
        .show(|ui| {
            ui.set_min_width(190.0);
            context_menu(app, ui, chat, &menu_palette);
        });
    response
}

fn context_menu(app: &mut App, ui: &mut egui::Ui, chat: &Chat, palette: &Palette) {
    if chat.unread > 0 && widgets::menu_item(ui, palette, Some(Icon::CheckCheck), "Mark as read") {
        app.actions.push(Action::MarkRead(chat.id.clone()));
    }
    // Wording and icon follow the active skin; the action underneath is the
    // same `Action::SetPinned` either way. No Star icon asset ships in
    // `assets/icons`, so the Slack skin reuses the Pin/PinOff glyphs rather
    // than shipping a broken icon.
    let pin_label = match (app.settings.skin, chat.pinned) {
        (UiSkin::Slack, false) => "Star",
        (UiSkin::Slack, true) => "Remove from Starred",
        (UiSkin::WhatsApp, false) => "Pin to top",
        (UiSkin::WhatsApp, true) => "Unpin",
    };
    if widgets::menu_item(
        ui,
        palette,
        Some(if chat.pinned { Icon::PinOff } else { Icon::Pin }),
        pin_label,
    ) {
        app.actions
            .push(Action::SetPinned(chat.id.clone(), !chat.pinned));
    }
    if widgets::menu_item(
        ui,
        palette,
        Some(Icon::Archive),
        if chat.archived {
            "Unarchive"
        } else {
            "Archive"
        },
    ) {
        app.actions
            .push(Action::SetArchived(chat.id.clone(), !chat.archived));
    }
    let now = crate::util::now();
    if chat.muted(now) {
        if widgets::menu_item(ui, palette, Some(Icon::Bell), "Unmute") {
            app.actions.push(Action::SetMuted(chat.id.clone(), None));
        }
    } else {
        for (label, until) in [
            ("Mute for 8 hours", Some(now + 8 * 3600)),
            ("Mute for a week", Some(now + 7 * 86_400)),
            ("Mute indefinitely", Some(0)),
        ] {
            if widgets::menu_item(ui, palette, Some(Icon::BellOff), label) {
                app.actions.push(Action::SetMuted(chat.id.clone(), until));
            }
        }
    }
    widgets::menu_separator(ui, palette);
    if let Some(phone) = chat.phone()
        && widgets::menu_item(ui, palette, Some(Icon::Copy), "Copy number")
    {
        app.actions.push(Action::CopyText(format!("+{phone}")));
    }
    if widgets::menu_item(ui, palette, Some(Icon::Info), "Info") {
        app.actions
            .push(Action::ShowDialog(Dialog::ChatInfo(chat.id.clone())));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::AppDirs;
    use crate::settings::Settings;

    /// Guards the fix for the bug this module keeps re-introducing: a draw
    /// function that binds `app.palette` directly paints the sidebar with
    /// the message-pane tokens, which is invisible in the WhatsApp skin —
    /// where the two agree — and unreadable in the Slack skin, where the
    /// sidebar is aubergine. Neither the compiler nor a screenshot test
    /// catches that, so check the source: every binding in this file goes
    /// through `for_sidebar` unless it is explicitly marked as chrome that
    /// floats outside the sidebar.
    #[test]
    fn every_sidebar_palette_binding_is_scoped() {
        let source = include_str!("chats.rs");
        let production = &source[..source.find("#[cfg(test)]").expect("test module")];
        let offenders: Vec<&str> = production
            .lines()
            .map(str::trim)
            .filter(|line| line.contains("app.palette"))
            .filter(|line| !line.starts_with("//"))
            .filter(|line| {
                !line.contains("for_sidebar()") && !line.contains("not sidebar-scoped")
            })
            .collect();
        assert!(
            offenders.is_empty(),
            "unscoped sidebar palette bindings: {offenders:?}"
        );
    }

    #[test]
    fn alt_navigation_scrolls_the_destination_chat_into_view() {
        let root = std::env::temp_dir().join(format!(
            "fastsapp-chat-list-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let (mut app, _events) = App::headless(AppDirs::under(&root), Settings::default());
        let mut first = String::new();
        let mut last = String::new();
        for index in 0..24 {
            let id = format!("49170000{index:04}@s.whatsapp.net");
            let mut chat = Chat::new(id.clone(), format!("Chat {index:02}"));
            chat.last_activity = 100 - i64::from(index);
            if index == 0 {
                first.clone_from(&id);
            }
            last.clone_from(&id);
            app.chats.push(chat);
        }
        app.open_chat = Some(first);

        let ctx = egui::Context::default();
        app.attach(&ctx);
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(360.0, 240.0))),
            events: vec![egui::Event::Key {
                key: egui::Key::ArrowUp,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::ALT,
            }],
            ..Default::default()
        };
        let mut offset = 0.0;
        let mut output = ctx.run_ui(input, |ui| {
            super::super::keys::handle(&mut app, ui.ctx());
            let scroll_id = ui.make_persistent_id(egui::IdSalt::new("chat-list"));
            list(&mut app, ui);
            offset = egui::scroll_area::State::load(ui.ctx(), scroll_id)
                .expect("chat-list scroll state")
                .offset
                .y;
        });
        output.textures_delta.clear();

        assert!(
            app.actions.contains(&Action::OpenChat(last)),
            "Alt+Up wraps to the last visible chat"
        );
        assert!(app.scroll_chat_into_view.is_none(), "reveal was consumed");
        assert!(offset > 0.0, "the list moved down to reveal the last row");
    }

    #[test]
    fn alt_navigation_in_slack_skin_expands_a_collapsed_section() {
        let root = std::env::temp_dir().join(format!(
            "fastsapp-chat-list-slack-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let settings = Settings {
            skin: UiSkin::Slack,
            ..Settings::default()
        };
        let (mut app, _events) = App::headless(AppDirs::under(&root), settings);
        let mut first = String::new();
        let mut last = String::new();
        for index in 0..6 {
            let id = format!("49170000{index:04}@s.whatsapp.net");
            let mut chat = Chat::new(id.clone(), format!("Chat {index:02}"));
            chat.last_activity = 100 - i64::from(index);
            if index == 0 {
                first.clone_from(&id);
            }
            last.clone_from(&id);
            app.chats.push(chat);
        }
        app.open_chat = Some(first);

        // These are all plain direct chats (no pins, no groups), so
        // `grouped_chats` puts every one of them in the single "Direct
        // Messages" section, and its header is the first thing rendered.
        let screen_rect = Rect::from_min_size(egui::Pos2::ZERO, vec2(360.0, 480.0));
        let ctx = egui::Context::default();
        app.attach(&ctx);

        // Frame 1: render once to learn the header's on-screen rect.
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(screen_rect),
                ..Default::default()
            },
            |ui| list(&mut app, ui),
        );
        output.textures_delta.clear();
        let header_rect = ctx
            .read_response(slack_section_header_id("Direct Messages"))
            .expect("the Direct Messages header rendered")
            .rect;
        let header_pos = header_rect.center();

        // Frame 2: click the header to collapse the only section.
        let header_click = |pressed| egui::Event::PointerButton {
            pos: header_pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(screen_rect),
                events: vec![
                    egui::Event::PointerMoved(header_pos),
                    header_click(true),
                    header_click(false),
                ],
                ..Default::default()
            },
            |ui| list(&mut app, ui),
        );
        output.textures_delta.clear();
        assert!(
            !ctx.data(|data| {
                data.get_temp::<bool>(slack_section_open_id("Direct Messages"))
                    .expect("section state exists after rendering")
            }),
            "the click collapsed the Direct Messages section"
        );

        // Frame 3: Alt+Up must still find and reveal the destination chat,
        // even though its section is collapsed, and must expand that
        // section rather than leaving `scroll_chat_into_view` stuck.
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(screen_rect),
                events: vec![egui::Event::Key {
                    key: egui::Key::ArrowUp,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::ALT,
                }],
                ..Default::default()
            },
            |ui| {
                super::super::keys::handle(&mut app, ui.ctx());
                list(&mut app, ui);
            },
        );
        output.textures_delta.clear();

        assert!(
            app.actions.contains(&Action::OpenChat(last)),
            "Alt+Up wraps to the last visible chat"
        );
        assert!(
            app.scroll_chat_into_view.is_none(),
            "reveal was consumed even though the target's section was collapsed"
        );
        assert!(
            ctx.data(|data| {
                data.get_temp::<bool>(slack_section_open_id("Direct Messages"))
                    .expect("section state exists after rendering")
            }),
            "the section holding the target chat was expanded to reveal it"
        );
    }
}
