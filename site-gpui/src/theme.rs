//! Hermes Obsidian dark theme palette mapped directly onto Ely's `Theme` / `Palette`.
//! `velumix.github.io` stays locked to dark Hermes Obsidian — no light mode.
use ely_core::theme::{Mode, Palette, Theme};
use gpui::{App, Hsla, rgb, rgba};

pub fn hermes_obsidian_palette() -> Palette {
    let mut p = Palette::dark(false);
    let c = |hex: u32| -> Hsla { rgb(hex).into() };

    p.bg = c(0x121318);
    p.surface = c(0x181a21);
    p.sunken = c(0x0e0f14);
    p.overlay = c(0x1d2029);
    p.hover = c(0x222530);
    p.active = c(0x2c3040);
    p.border = c(0x242836);
    p.border_strong = c(0x34394c);
    p.fg = c(0xececf1);
    p.fg_muted = c(0xadb1c2);
    p.fg_subtle = c(0x9297ad);
    p.accent = c(0xe5a93c);
    p.accent_hover = c(0xf0bc58);
    p.on_accent = c(0x121318);
    p.focus = c(0xe5a93c);
    p.link = c(0xf0bc58);
    p.selection = rgba(0xe5a93c3d).into();
    p.success = c(0x7ec48c);
    p.warning = c(0xf0c068);
    p.danger = c(0xe06c75);
    p.info = c(0x74ade8);
    p.success_subtle = c(0x19291e);
    p.warning_subtle = c(0x2d2415);
    p.danger_subtle = c(0x2e191c);
    p.info_subtle = c(0x192330);
    p.chart[0] = c(0xe5a93c);
    p.chart[1] = c(0x74ade8);
    p.chart[2] = c(0x7ec48c);
    p.chart[3] = c(0xb892f0);
    p.chart[4] = c(0x68c7c1);
    p
}

/// Applies the dark Hermes Obsidian palette globally.
pub fn apply_hermes_obsidian(cx: &mut App) {
    Theme::set_palette(Mode::Dark, Some(hermes_obsidian_palette()), cx);
    Theme::set_mode_now(Mode::Dark, cx);
}
