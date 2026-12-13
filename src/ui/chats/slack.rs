//! Presentation for the optional Slack-style Chats sidebar.
//!
//! It only rearranges and repaints what ZapFast already lists: the chats,
//! their order within a section, their actions and their accessibility all
//! come from the standard list.

use egui::{Color32, Rect, Sense, Vec2, pos2, vec2};

use crate::app::App;
use crate::i18n::{Locale, gettext};
use crate::model::{Chat, ChatKind, Page};
use crate::settings::SidebarStyle;
use crate::theme::{self, BubbleStyle, Icon, Palette};

use crate::ui::widgets;

use super::{RowHead, row_layout};

/// One row: a heading or a chat, so the list keeps a single row height for
/// virtualization and for revealing a chat.
pub(super) const ROW_HEIGHT: f32 = 32.0;
const AVATAR: f32 = 20.0;
const AVATAR_CENTER: f32 = 26.0;
const TEXT_LEFT: f32 = 44.0;
const NAME_SIZE: f32 = 15.0;

/// Whether the sidebar draws the Slack chat list. It follows `body`: the
/// chat list also stays beside Settings and other pages in a wide window,
/// so the choice shows there at once.
pub(super) fn active(app: &App) -> bool {
    app.settings.sidebar_style == SidebarStyle::Slack
        && !matches!(app.page, Page::Calls | Page::Updates | Page::Communities)
        && !app.show_archived
        && !app.show_all_unread
        && !app.show_starred
        && !app.locked_folder
        && app.search.trim().is_empty()
}

/// Only the main Chats sidebar takes these colours, not the rail, menus,
/// conversation or the selected application theme.
pub(super) fn palette(app: &App) -> Palette {
    if !active(app) {
        return app.palette;
    }
    Palette {
        dark: true,
        panel: Color32::from_rgb(63, 14, 64),
        surface: Color32::from_rgb(81, 38, 83),
        surface_hover: Color32::from_rgb(89, 36, 91),
        surface_active: Color32::from_rgb(11, 82, 136),
        outline: Color32::from_rgb(109, 71, 110),
        text: Color32::WHITE,
        secondary: Color32::from_rgb(243, 223, 243),
        dim: Color32::from_rgb(230, 213, 230),
        accent: Color32::from_rgb(182, 233, 255),
        on_accent: Color32::from_rgb(18, 45, 59),
        read: Color32::from_rgb(148, 216, 255),
        bubbles: BubbleStyle::WhatsApp,
        ..app.palette
    }
}

/// The sidebar's sections, in the order they are drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Section {
    Pinned,
    /// Groups, WhatsApp channels and broadcast lists.
    Channels,
    /// One-to-one chats.
    Direct,
}

const SECTIONS: [Section; 3] = [Section::Pinned, Section::Channels, Section::Direct];

fn section_of(chat: &Chat) -> Section {
    if chat.pinned {
        Section::Pinned
    } else if chat.kind == ChatKind::Direct && !chat.is_channel() {
        Section::Direct
    } else {
        Section::Channels
    }
}

/// Sorts ZapFast's visible order into the sections, keeping its order
/// within each, and counts them.
pub(super) fn arrange(app: &App, mut order: Vec<usize>) -> (Vec<usize>, Sections) {
    order.sort_by_key(|&index| {
        let section = section_of(&app.chats[index]);
        SECTIONS.iter().position(|&each| each == section)
    });
    let mut counts = [0; 3];
    for &index in &order {
        let section = section_of(&app.chats[index]);
        counts[SECTIONS
            .iter()
            .position(|&each| each == section)
            .unwrap_or(0)] += 1;
    }
    (order, Sections { counts })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Slot {
    Heading(Section),
    /// A position in the arranged order.
    Chat(usize),
}

/// Virtual rows: a heading before each non-empty section, then its chats.
pub(super) struct Sections {
    counts: [usize; 3],
}

impl Sections {
    pub(super) fn len(&self) -> usize {
        self.counts
            .iter()
            .map(|&count| count + usize::from(count > 0))
            .sum()
    }

    pub(super) fn slot(&self, row: usize) -> Slot {
        let mut start = 0;
        let mut chats = 0;
        for (section, &count) in SECTIONS.iter().zip(&self.counts) {
            if count == 0 {
                continue;
            }
            if row == start {
                return Slot::Heading(*section);
            }
            if row <= start + count {
                return Slot::Chat(chats + row - start - 1);
            }
            start += count + 1;
            chats += count;
        }
        Slot::Chat(chats.saturating_sub(1))
    }

    /// The row of the chat at `position` in the arranged order.
    pub(super) fn chat_row(&self, position: usize) -> usize {
        let mut headings = 0;
        let mut chats = 0;
        for &count in &self.counts {
            if count == 0 {
                continue;
            }
            headings += 1;
            chats += count;
            if position < chats {
                break;
            }
        }
        position + headings
    }
}

pub(super) fn heading(ui: &mut egui::Ui, palette: &Palette, locale: Locale, section: Section) {
    let title = match section {
        Section::Pinned => gettext(locale, "Pinned"),
        Section::Channels => gettext(locale, "Channels"),
        Section::Direct => gettext(locale, "Direct messages"),
    };
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), &title));
    if ui.is_rect_visible(rect) {
        let line = widgets::line(
            ui,
            &title,
            theme::semibold(13.0),
            palette.secondary,
            (rect.width() - 28.0).max(0.0),
            1,
        );
        line.paint(
            ui,
            pos2(rect.left() + 16.0, rect.bottom() - 7.0 - line.size().y),
            palette.secondary,
        );
    }
}

/// Paints `chat` as a Slack row in `rect`. The caller keeps the row's
/// click, menu and accessibility, as for a standard row.
pub(super) fn paint_chat(
    app: &mut App,
    ui: &egui::Ui,
    palette: &Palette,
    rect: Rect,
    chat: &Chat,
    selected: bool,
    hovered: bool,
) {
    let title = app.chat_title(chat);
    let picture = app.avatar(&chat.id);
    let head = RowHead {
        selected,
        hovered,
        title: &title,
        id: &chat.id,
        picture: picture.as_deref(),
        disappearing: chat.disappearing_timer().is_some(),
        last_activity: chat.last_activity,
        unread: chat.looks_unread(),
        count: chat.unread,
        marked_unread: chat.marked_unread,
        // A mention calls even in a muted chat, as on WhatsApp.
        mention: chat.unread > 0 && chat.unread_mention.is_some(),
        community: None,
        muted: chat.muted(crate::util::now()),
        pinned: chat.pinned,
    };
    paint_row(ui, palette, rect, &head);
}

/// A Slack row: a small avatar and the name, bold while unread, with the
/// unread, mention and muted marks on the right. No preview or time.
fn paint_row(ui: &egui::Ui, palette: &Palette, rect: Rect, head: &RowHead<'_>) {
    let highlight = if head.selected {
        Some(palette.surface_active)
    } else if head.hovered {
        Some(palette.surface_hover)
    } else {
        None
    };
    if let Some(color) = highlight {
        ui.painter()
            .rect_filled(rect.shrink2(vec2(7.0, 1.0)), 5.0, color);
    }
    let avatar = Rect::from_center_size(
        pos2(rect.left() + AVATAR_CENTER, rect.center().y),
        Vec2::splat(AVATAR),
    );
    widgets::paint_avatar(ui, palette, avatar, head.title, head.id, head.picture);

    let center = rect.center().y;
    let mut right = rect.right() - row_layout::RIGHT_INSET;
    if head.unread {
        let width = widgets::unread_indicator(
            ui,
            palette,
            pos2(right - 10.0, center),
            head.count,
            head.marked_unread,
            head.muted,
        );
        right -= width + 6.0;
    }
    if head.mention {
        let width = widgets::mention_badge(ui, palette, pos2(right - 10.0, center));
        right -= width + 6.0;
    }
    if head.muted {
        let icon = Rect::from_center_size(pos2(right - 8.0, center), Vec2::splat(14.0));
        Icon::VolumeX.image(palette.dim, 14.0).paint_at(ui, icon);
        right -= 20.0;
    }
    let left = rect.left() + TEXT_LEFT;
    let (font, color) = if head.unread && !head.muted {
        (theme::bold(NAME_SIZE), palette.text)
    } else {
        (theme::regular(NAME_SIZE), palette.secondary)
    };
    let name = widgets::line(
        ui,
        head.title,
        font,
        color,
        (right - 8.0 - left).max(0.0),
        1,
    );
    name.paint(ui, pos2(left, center - name.size().y / 2.0), color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slack_sections_insert_only_nonempty_headings_and_keep_every_chat_in_order() {
        for counts in [
            [0, 0, 0],
            [2, 0, 0],
            [0, 3, 0],
            [0, 0, 1],
            [1, 2, 3],
            [2, 0, 2],
        ] {
            let sections = Sections { counts };
            let slots: Vec<_> = (0..sections.len()).map(|row| sections.slot(row)).collect();
            let mut expected = Vec::new();
            let mut position = 0;
            for (section, count) in SECTIONS.iter().zip(counts) {
                if count > 0 {
                    expected.push(Slot::Heading(*section));
                    expected.extend((position..position + count).map(Slot::Chat));
                    position += count;
                }
            }
            assert_eq!(slots, expected, "{counts:?}");
            for chat in 0..position {
                assert_eq!(
                    slots[sections.chat_row(chat)],
                    Slot::Chat(chat),
                    "{counts:?}"
                );
            }
        }
    }

    #[test]
    fn slack_puts_groups_and_channels_apart_from_direct_messages() {
        let chat = |id: &str, pinned: bool| {
            let mut chat = Chat::new(id.to_owned(), id.to_owned());
            chat.kind = ChatKind::from_id(id);
            chat.pinned = pinned;
            chat
        };
        assert_eq!(
            section_of(&chat("1@s.whatsapp.net", false)),
            Section::Direct
        );
        assert_eq!(section_of(&chat("1@g.us", false)), Section::Channels);
        assert_eq!(section_of(&chat("1@newsletter", false)), Section::Channels);
        assert_eq!(section_of(&chat("1@g.us", true)), Section::Pinned);
        assert_eq!(section_of(&chat("1@s.whatsapp.net", true)), Section::Pinned);
    }
}
