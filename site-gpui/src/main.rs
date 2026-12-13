mod assets;
mod boids;
mod data;
mod profile;
mod theme;

#[cfg(target_family = "wasm")]
use std::rc::Rc;
use std::time::Duration;

use ely_charts::{BarChart, Series};
use ely_chat::CodeBlock;
use ely_core::{
    Assets as ElyAssets,
    buttons::{Button, ButtonVariant, IconButton, SegmentedControl},
    data_display::{Badge, Statistic, Tag, Tone, TrendIndicator},
    forms::{InputEvent, SearchInput, TextInput},
    layout::{Card, CardHeader, ScrollArea},
    primitives::{FocusScope, Icon, IconName},
    theme::{ActiveTheme, ControlSize, IconSize, Radius, TextSize},
    typography::{Caption, ExternalLink, Heading, Kbd, Overline, Paragraph},
};
use gpui::{
    App, Context, Entity, FocusHandle, FontWeight, KeyDownEvent, PathBuilder, ScrollHandle,
    Subscription, TaskExt as _, Window, WindowOptions, canvas, div, point, prelude::*, px, rems,
};

use crate::{
    boids::{BoidSim, FlockPreset},
    data::{EXPERIENCE_AREAS, Section, WORK_ITEMS, WorkCategory, WorkItem, filter_work},
    profile::{
        DISCORD_URL, GITHUB_URL, GitHubProfile, OBSERVATORY_URL, VELUM_CODE_REPO_URL,
        VELUM_CODE_SITE_URL, load_bookmarks, save_bookmarks,
    },
    theme::{ThemeId, apply_theme, load_saved_theme, save_theme},
};

struct PortfolioApp {
    focus: FocusHandle,
    theme_id: ThemeId,
    section: Section,
    sidebar_open: bool,
    scroll: ScrollHandle,
    gh: GitHubProfile,
    category: WorkCategory,
    search_input: Entity<TextInput>,
    selected_project_id: Option<&'static str>,
    bookmarks: Vec<String>,
    last_unbookmarked: Option<String>,
    boids: BoidSim,
    boids_running: bool,
    boids_timer_active: bool,
    _subs: Vec<Subscription>,
}

impl PortfolioApp {
    fn new(initial_theme: ThemeId, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);

        let search_input = cx.new(|cx| {
            TextInput::new(window, cx)
                .placeholder("Search projects, skills, engines, or languages…")
        });
        let sub = cx.subscribe(&search_input, |_this, _, ev: &InputEvent, cx| {
            if matches!(ev, InputEvent::Changed) {
                cx.notify();
            }
        });

        // Live public GitHub profile refresh (falls back gracefully to checked-in snapshot).
        cx.spawn(async move |this, cx| {
            if let Some(live) = profile::fetch_github_profile().await {
                let _ = this.update(cx, |app, cx| {
                    app.gh = live;
                    cx.notify();
                });
            }
        })
        .detach();

        Self {
            focus,
            theme_id: initial_theme,
            section: Section::Overview,
            sidebar_open: true,
            scroll: ScrollHandle::new(),
            gh: GitHubProfile::snapshot(),
            category: WorkCategory::All,
            search_input,
            selected_project_id: Some("velum-code-2"),
            bookmarks: load_bookmarks(),
            last_unbookmarked: None,
            boids: BoidSim::new(FlockPreset::CoralReef),
            boids_running: true,
            boids_timer_active: false,
            _subs: vec![sub],
        }
    }

    fn select_section(&mut self, next: Section, cx: &mut Context<Self>) {
        self.section = next;
        self.scroll.set_offset(point(px(0.), px(0.)));
        if next == Section::BoidsLab && self.boids_running {
            self.ensure_boids_timer(cx);
        }
        cx.notify();
    }

    fn ensure_boids_timer(&mut self, cx: &mut Context<Self>) {
        if self.boids_timer_active {
            return;
        }
        self.boids_timer_active = true;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(33))
                    .await;
                let keep_running = this
                    .update(cx, |app, cx| {
                        if app.section != Section::BoidsLab || !app.boids_running {
                            app.boids_timer_active = false;
                            return false;
                        }
                        app.boids.step(0.033);
                        cx.notify();
                        true
                    })
                    .unwrap_or(false);
                if !keep_running {
                    break;
                }
            }
        })
        .detach();
    }

    fn set_theme(&mut self, next: ThemeId, cx: &mut Context<Self>) {
        self.theme_id = next;
        apply_theme(next, cx);
        save_theme(next);
        cx.notify();
    }

    fn is_saved(&self, id: &str) -> bool {
        self.bookmarks.iter().any(|b| b == id)
    }

    fn toggle_bookmark(&mut self, id: &'static str, cx: &mut Context<Self>) {
        if let Some(pos) = self.bookmarks.iter().position(|b| b == id) {
            self.bookmarks.remove(pos);
            self.last_unbookmarked = Some(id.to_owned());
        } else {
            self.bookmarks.push(id.to_owned());
            self.last_unbookmarked = None;
        }
        save_bookmarks(&self.bookmarks);
        cx.notify();
    }

    fn undo_unbookmark(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.last_unbookmarked.take() {
            if !self.bookmarks.iter().any(|b| b == &id) {
                self.bookmarks.push(id);
                save_bookmarks(&self.bookmarks);
            }
            cx.notify();
        }
    }

    fn open_project(&mut self, id: &'static str, cx: &mut Context<Self>) {
        self.selected_project_id = Some(id);
        self.select_section(Section::Projects, cx);
    }

    fn handle_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.search_input.read(cx).focus().is_focused(window) {
            if event.keystroke.key == "escape" {
                self.search_input.update(cx, |inp, cx| inp.set_text("", cx));
                window.focus(&self.focus, cx);
                cx.notify();
            }
            return;
        }
        if event.keystroke.modifiers.control
            || event.keystroke.modifiers.alt
            || event.keystroke.modifiers.platform
        {
            return;
        }
        match event.keystroke.key.as_str() {
            "1" => self.select_section(Section::Overview, cx),
            "2" => self.select_section(Section::Projects, cx),
            "3" => self.select_section(Section::BoidsLab, cx),
            "4" => self.select_section(Section::Experience, cx),
            "5" => self.select_section(Section::OpenSource, cx),
            "6" => self.select_section(Section::Contact, cx),
            "t" => self.set_theme(self.theme_id.next(), cx),
            "[" => {
                self.sidebar_open = !self.sidebar_open;
                cx.notify();
            }
            "/" => {
                self.select_section(Section::Projects, cx);
                let focus = self.search_input.read(cx).focus().clone();
                window.focus(&focus, cx);
            }
            _ => {}
        }
    }

    fn render_header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors.clone();
        let app = cx.entity().downgrade();

        let mut theme_seg = SegmentedControl::new("portfolio-theme-seg", self.theme_id.id())
            .size(ControlSize::Sm)
            .on_change(move |val, _, cx| {
                if let Some(next) = ThemeId::from_id(val.as_ref()) {
                    let _ = app.update(cx, |this, cx| this.set_theme(next, cx));
                }
            });
        for tid in ThemeId::ALL {
            theme_seg = theme_seg.segment(tid.id(), tid.label(), None);
        }

        div()
            .w_full()
            .h(rems(3.5))
            .flex_none()
            .px_4()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .bg(colors.surface)
            .border_b_1()
            .border_color(colors.border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2p5()
                    .child(
                        IconButton::new("toggle-sidebar", IconName::PanelLeft)
                            .size(ControlSize::Sm)
                            .tooltip("Toggle sidebar ([)")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.sidebar_open = !this.sidebar_open;
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .id("brand-logo")
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_1p5()
                            .py_1()
                            .rounded(theme.radius(Radius::Md))
                            .hover(|s| s.bg(colors.hover))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.select_section(Section::Overview, cx);
                            }))
                            .child(
                                gpui::img("assets/logo-128.webp")
                                    .size_6()
                                    .rounded(theme.radius(Radius::Sm))
                                    .flex_none(),
                            )
                            .child(
                                div()
                                    .text_size(theme.text_size(TextSize::Md))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(colors.fg)
                                    .child("Velumix"),
                            ),
                    )
                    .child(Badge::new("GPUI Portfolio").tone(Tone::Accent)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(theme_seg)
                    .child(ExternalLink::new("hdr-gh", "GitHub", GITHUB_URL))
                    .child(
                        Button::new("hdr-velum-code", "VelumCode 2.0")
                            .primary()
                            .size(ControlSize::Sm)
                            .icon(IconName::ExternalLink)
                            .on_click(|_, _, cx| cx.open_url(VELUM_CODE_SITE_URL)),
                    ),
            )
    }

    fn render_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors.clone();
        let mut last_group = "";
        let mut items = Vec::new();

        for (ix, sec) in Section::ALL.iter().copied().enumerate() {
            let grp = sec.group();
            if grp != last_group {
                last_group = grp;
                items.push(
                    div()
                        .pt_3()
                        .pb_1()
                        .px_2p5()
                        .child(Overline::new(grp))
                        .into_any_element(),
                );
            }
            let selected = self.section == sec;
            items.push(
                div()
                    .id(("pnav", ix))
                    .w_full()
                    .px_2p5()
                    .py_2()
                    .rounded(theme.radius(Radius::Md))
                    .flex()
                    .items_center()
                    .gap_2p5()
                    .when(selected, |el| el.bg(colors.active))
                    .when(!selected, |el| el.hover(|s| s.bg(colors.hover)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.select_section(sec, cx);
                    }))
                    .child(
                        Icon::new(sec.icon())
                            .size(IconSize::Sm)
                            .color(if selected {
                                colors.accent
                            } else {
                                colors.fg_muted
                            }),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(theme.text_size(TextSize::Sm))
                            .when(selected, |d| d.font_weight(FontWeight::SEMIBOLD))
                            .text_color(if selected {
                                colors.fg
                            } else {
                                colors.fg_muted
                            })
                            .child(sec.label()),
                    )
                    .child(
                        div()
                            .font_family(theme.mono_family.clone())
                            .text_size(theme.text_size(TextSize::Xs))
                            .text_color(colors.fg_subtle)
                            .child(sec.key_hint()),
                    )
                    .into_any_element(),
            );
        }

        div()
            .w(rems(15.))
            .flex_none()
            .h_full()
            .px_2p5()
            .pb_3()
            .flex()
            .flex_col()
            .justify_between()
            .bg(colors.sunken)
            .border_r_1()
            .border_color(colors.border)
            .child(div().flex().flex_col().gap_0p5().children(items))
            .child(
                div()
                    .p_3()
                    .rounded(theme.radius(Radius::Lg))
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface)
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .text_size(theme.text_size(TextSize::Xs))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(colors.fg)
                            .child(div().size_2().rounded_full().bg(colors.success))
                            .child("GPUI WebAssembly"),
                    )
                    .child(Caption::new("Native Rust + Ely GPUI on WebGPU / WebGL2"))
                    .child(
                        div()
                            .pt_1()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(Caption::new("Search / Theme"))
                            .child(
                                div()
                                    .flex()
                                    .gap_1()
                                    .child(Kbd::new("/"))
                                    .child(Kbd::new("t")),
                            ),
                    ),
            )
    }

    fn render_overview(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors.clone();
        let featured_ids = ["velum-code-2", "aquatica", "samurai", "paint"];
        let featured: Vec<&'static WorkItem> = featured_ids
            .iter()
            .filter_map(|id| WORK_ITEMS.iter().find(|w| w.id == *id))
            .collect();

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_6()
            // Hero introduction
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .child(
                                Badge::new("Rendered natively in GPUI · WebGPU / WebGL2")
                                    .tone(Tone::Accent)
                                    .dot(),
                            )
                            .child(
                                Badge::new(format!("@{} · {} repos", self.gh.username, self.gh.public_repos))
                                    .tone(Tone::Info),
                            )
                            .child(Badge::new("Rust · C# · Go · TypeScript · Luau").tone(Tone::Neutral)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_4()
                            .child(
                                gpui::img("assets/logo-128.webp")
                                    .size_16()
                                    .rounded(theme.radius(Radius::Lg))
                                    .flex_none(),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(Heading::h1("Velumix"))
                                    .child(
                                        div()
                                            .text_size(theme.text_size(TextSize::Lg))
                                            .text_color(colors.fg_muted)
                                            .child("Software Engineer building Native GPUI Apps, Developer Tools & Living Game Systems"),
                                    ),
                            ),
                    )
                    .child(Paragraph::new(self.gh.bio.clone()))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2p5()
                            .child(
                                Button::new("ov-projects", "Explore all 15 projects")
                                    .primary()
                                    .icon(IconName::Folder)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.select_section(Section::Projects, cx);
                                    })),
                            )
                            .child(
                                Button::new("ov-boids", "Launch Aquatica Boids Lab")
                                    .variant(ButtonVariant::Outline)
                                    .icon(IconName::Sparkles)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.select_section(Section::BoidsLab, cx);
                                    })),
                            )
                            .child(ExternalLink::new("ov-vc2", "VelumCode 2.0", VELUM_CODE_SITE_URL))
                            .child(ExternalLink::new("ov-obs", "Observatory Docs", OBSERVATORY_URL)),
                    ),
            )
            // Rolling KPI Metrics
            .child(
                div()
                    .w_full()
                    .grid()
                    .grid_cols(4)
                    .gap_3()
                    .child(
                        Card::new().child(
                            Statistic::new("kpi-visits", "Team Game Visits", 162.1)
                                .decimals(1)
                                .suffix("M+")
                                .trend(TrendIndicator::new(0.24)),
                        ),
                    )
                    .child(
                        Card::new().child(
                            Statistic::new("kpi-work", "Catalogued Work", WORK_ITEMS.len() as f64)
                                .suffix(" items"),
                        ),
                    )
                    .child(
                        Card::new().child(
                            Statistic::new("kpi-repos", "GitHub Public Repos", self.gh.public_repos as f64)
                                .suffix(" repos"),
                        ),
                    )
                    .child(
                        Card::new().child(
                            Statistic::new("kpi-years", "Systems & Gameplay", 7.0)
                                .suffix("yrs+"),
                        ),
                    ),
            )
            // Featured Showcase Grid with real embedded WebP / SVG artwork
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(Overline::new("FEATURED WORK"))
                            .child(Caption::new(
                                "Experience visit totals reflect whole team titles; inspect any card for exact attribution",
                            )),
                    )
                    .child(
                        div()
                            .w_full()
                            .grid()
                            .grid_cols(2)
                            .gap_4()
                            .children(featured.into_iter().map(|item| {
                                let id = item.id;
                                Card::new()
                                    .header(
                                        CardHeader::new(item.name)
                                            .description(item.role)
                                            .action(
                                                Badge::new(item.metric.unwrap_or(item.discipline))
                                                    .tone(if item.id == "velum-code-2" {
                                                        Tone::Accent
                                                    } else {
                                                        Tone::Info
                                                    }),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap_3()
                                            .when_some(item.cover, |col, path| {
                                                let is_svg = path.ends_with(".svg");
                                                col.child(
                                                    div()
                                                        .w_full()
                                                        .h(px(164.))
                                                        .rounded(theme.radius(Radius::Md))
                                                        .border_1()
                                                        .border_color(colors.border)
                                                        .bg(colors.sunken)
                                                        .overflow_hidden()
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .child(if is_svg {
                                                            gpui::img(path).size_20().into_any_element()
                                                        } else {
                                                            gpui::img(path)
                                                                .w_full()
                                                                .h_full()
                                                                .object_fit(gpui::ObjectFit::Cover)
                                                                .into_any_element()
                                                        }),
                                                )
                                            })
                                            .child(Paragraph::new(item.summary)),
                                    )
                                    .footer(
                                        div()
                                            .w_full()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .child(
                                                Button::new(("inspect-feat", item.id.len()), "Inspect details")
                                                    .variant(ButtonVariant::Outline)
                                                    .size(ControlSize::Sm)
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        this.open_project(id, cx);
                                                    })),
                                            )
                                            .child(ExternalLink::new(
                                                ("feat-link", item.id.len() + 100),
                                                item.primary_label,
                                                item.primary_url,
                                            )),
                                    )
                            })),
                    ),
            )
    }

    fn render_projects(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors.clone();
        let query = self.search_input.read(cx).text().to_string();
        let items = filter_work(self.category, &query, &self.bookmarks);
        let selected = self
            .selected_project_id
            .and_then(|id| items.iter().copied().find(|w| w.id == id))
            .or_else(|| items.first().copied());
        let app = cx.entity().downgrade();

        let mut cat_seg = SegmentedControl::new("proj-cat-seg", self.category.id())
            .size(ControlSize::Sm)
            .on_change(move |val, _, cx| {
                if let Some(cat) = WorkCategory::from_id(val.as_ref()) {
                    let _ = app.update(cx, |this, cx| {
                        this.category = cat;
                        cx.notify();
                    });
                }
            });
        for cat in WorkCategory::ALL {
            let count = filter_work(*cat, "", &self.bookmarks).len();
            cat_seg = cat_seg.segment(cat.id(), format!("{} ({count})", cat.label()), None);
        }

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_5()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .child(Overline::new("PROJECT CATALOG & ATTRIBUTION INSPECTOR"))
                    .child(Heading::h1("Projects & Contributions"))
                    .child(Paragraph::new(
                        "Filter across native desktop apps, Roblox gameplay titles, web interfaces, merged open-source PRs, or device-saved bookmarks.",
                    )),
            )
            // Search + Category Filter + Undo Banner
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                div().flex_1().min_w_0().child(
                                    SearchInput::new("proj-search", &self.search_input)
                                        .history(["gpui", "rust", "luau", "stride", "mcp", "boids"]),
                                ),
                            )
                            .when(self.last_unbookmarked.is_some(), |row| {
                                row.child(
                                    Button::new("undo-bookmark", "Removed bookmark — Undo")
                                        .variant(ButtonVariant::Outline)
                                        .size(ControlSize::Sm)
                                        .icon(IconName::RotateCcw)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.undo_unbookmark(cx);
                                        })),
                                )
                            }),
                    )
                    .child(cat_seg),
            )
            // Master-Detail Split Layout (Desktop-native GPUI workflow!)
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_start()
                    .gap_4()
                    // Left: Compact selectable list
                    .child(
                        div()
                            .w(rems(22.))
                            .flex_none()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .when(items.is_empty(), |col| {
                                col.child(Card::new().child(Paragraph::new(
                                    "No matching projects. Clear search or switch back to All work.",
                                )))
                            })
                            .children(items.iter().copied().enumerate().map(|(ix, item)| {
                                let is_sel = selected.is_some_and(|s| s.id == item.id);
                                let saved = self.is_saved(item.id);
                                let id = item.id;
                                div()
                                    .id(("proj-row", ix))
                                    .w_full()
                                    .p_3()
                                    .rounded(theme.radius(Radius::Lg))
                                    .border_1()
                                    .border_color(if is_sel {
                                        colors.accent
                                    } else {
                                        colors.border
                                    })
                                    .bg(if is_sel {
                                        colors.active
                                    } else {
                                        colors.surface
                                    })
                                    .when(!is_sel, |d| d.hover(|s| s.bg(colors.hover)))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.selected_project_id = Some(id);
                                        cx.notify();
                                    }))
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .gap_2()
                                            .child(
                                                div()
                                                    .text_size(theme.text_size(TextSize::Sm))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(colors.fg)
                                                    .child(item.name),
                                            )
                                            .when(saved, |row| {
                                                row.child(
                                                    Icon::new(IconName::Bookmark)
                                                        .size(IconSize::Xs)
                                                        .color(colors.accent),
                                                )
                                            }),
                                    )
                                    .child(
                                        div()
                                            .text_size(theme.text_size(TextSize::Xs))
                                            .text_color(colors.fg_muted)
                                            .child(item.discipline),
                                    )
                                    .child(
                                        div()
                                            .pt_0p5()
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .child(Badge::new(item.role).tone(Tone::Neutral))
                                            .when_some(item.status, |r, st| {
                                                r.child(Badge::new(st).tone(if st == "Flagship" {
                                                    Tone::Accent
                                                } else {
                                                    Tone::Warning
                                                }))
                                            }),
                                    )
                            })),
                    )
                    // Right: Rich Detail Inspector Pane
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .when_some(selected, |slot, item| {
                                let saved = self.is_saved(item.id);
                                let id = item.id;
                                slot.child(
                                    Card::new()
                                        .header(
                                            CardHeader::new(item.name)
                                                .description(format!("{} · {}", item.role, item.discipline))
                                                .action(
                                                    Button::new(
                                                        ("save-btn", item.id.len()),
                                                        if saved { "Saved" } else { "Save" },
                                                    )
                                                    .variant(if saved {
                                                        ButtonVariant::Secondary
                                                    } else {
                                                        ButtonVariant::Outline
                                                    })
                                                    .size(ControlSize::Sm)
                                                    .icon(IconName::Bookmark)
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        this.toggle_bookmark(id, cx);
                                                    })),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .gap_4()
                                                .when_some(item.cover, |col, path| {
                                                    let is_svg = path.ends_with(".svg");
                                                    col.child(
                                                        div()
                                                            .w_full()
                                                            .h(if is_svg { px(124.) } else { px(195.) })
                                                            .rounded(theme.radius(Radius::Md))
                                                            .border_1()
                                                            .border_color(colors.border)
                                                            .bg(colors.sunken)
                                                            .overflow_hidden()
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            .child(if is_svg {
                                                                gpui::img(path)
                                                                    .size_20()
                                                                    .into_any_element()
                                                            } else {
                                                                gpui::img(path)
                                                                    .w_full()
                                                                    .h_full()
                                                                    .object_fit(gpui::ObjectFit::Cover)
                                                                    .into_any_element()
                                                            }),
                                                    )
                                                })
                                                .when_some(item.metric, |col, m| {
                                                    col.child(
                                                        div()
                                                            .flex()
                                                            .items_center()
                                                            .gap_2()
                                                            .child(Badge::new(m).tone(Tone::Accent))
                                                            .when(item.category == WorkCategory::Games, |r| {
                                                                r.child(Caption::new(
                                                                    "Whole-experience Roblox snapshot; see engineering highlights below",
                                                                ))
                                                            }),
                                                    )
                                                })
                                                .child(Paragraph::new(item.summary))
                                                .child(
                                                    div()
                                                        .flex()
                                                        .flex_col()
                                                        .gap_1p5()
                                                        .child(Overline::new("ENGINEERING HIGHLIGHTS"))
                                                        .children(item.highlights.iter().map(|h| {
                                                            div()
                                                                .w_full()
                                                                .min_w_0()
                                                                .flex()
                                                                .items_start()
                                                                .gap_2()
                                                                .text_size(theme.text_size(TextSize::Sm))
                                                                .text_color(colors.fg_muted)
                                                                .child(
                                                                    div().pt_0p5().flex_none().child(
                                                                        Icon::new(IconName::Check)
                                                                            .size(IconSize::Xs)
                                                                            .color(colors.success),
                                                                    ),
                                                                )
                                                                .child(div().flex_1().min_w_0().child(*h))
                                                        })),
                                                )
                                                .when_some(item.code_snippet, |col, snippet| {
                                                    col.child(
                                                        div()
                                                            .flex()
                                                            .flex_col()
                                                            .gap_1p5()
                                                            .when_some(item.code_title, |c, t| {
                                                                c.child(Overline::new(t))
                                                            })
                                                            .child(
                                                                CodeBlock::new(
                                                                    ("proj-code", item.id.len()),
                                                                    snippet,
                                                                )
                                                                .language(
                                                                    item.code_lang.unwrap_or("text"),
                                                                ),
                                                            ),
                                                    )
                                                })
                                                .child(
                                                    div()
                                                        .flex()
                                                        .flex_wrap()
                                                        .gap_1p5()
                                                        .children(item.tags.iter().enumerate().map(
                                                            |(ix, t)| Tag::new(("ptag", ix), *t),
                                                        )),
                                                ),
                                        )
                                        .footer(
                                            div()
                                                .flex()
                                                .flex_wrap()
                                                .items_center()
                                                .gap_3()
                                                .child(ExternalLink::new(
                                                    ("p-main", item.id.len()),
                                                    item.primary_label,
                                                    item.primary_url,
                                                ))
                                                .children(item.links.iter().enumerate().map(
                                                    |(ix, lnk)| {
                                                        ExternalLink::new(
                                                            ("p-extra", item.id.len() * 10 + ix),
                                                            lnk.label,
                                                            lnk.url,
                                                        )
                                                    },
                                                )),
                                        ),
                                )
                            }),
                    ),
            )
    }

    fn render_boids_lab(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors.clone();
        let app = cx.entity().downgrade();

        let mut preset_seg = SegmentedControl::new("boids-preset-seg", self.boids.preset.id())
            .size(ControlSize::Sm)
            .on_change(move |val, _, cx| {
                if let Some(p) = FlockPreset::from_id(val.as_ref()) {
                    let _ = app.update(cx, |this, cx| {
                        this.boids.reset(p);
                        cx.notify();
                    });
                }
            });
        for p in FlockPreset::ALL {
            preset_seg = preset_seg.segment(p.id(), p.label(), None);
        }

        // Snapshot boids for GPU canvas rendering
        let fish = self.boids.boids.clone();
        let scatter = self.boids.params.scatter_center;
        let c_fish = [colors.accent, colors.info, colors.success];
        let c_ring = colors.border_strong;
        let c_pred = colors.danger;
        let luau_code = self.boids.luau_export();

        let boid_canvas = canvas(
            |_bounds, _window, _cx| (),
            move |bounds, _, window, _cx| {
                let w = f32::from(bounds.size.width);
                let h = f32::from(bounds.size.height);
                if w <= 4.0 || h <= 4.0 {
                    return;
                }
                let cx_pt = bounds.origin.x + px(w * 0.5);
                let cy_pt = bounds.origin.y + px(h * 0.5);

                // Smooth depth radar ellipses around reef center
                for scale in [0.16f32, 0.34f32] {
                    let rx = w * scale;
                    let ry = h * scale;
                    let mut ring = PathBuilder::stroke(px(1.));
                    let segs = 64;
                    for s in 0..=segs {
                        let a = (s as f32 / segs as f32) * std::f32::consts::TAU;
                        let p = point(cx_pt + px(a.cos() * rx), cy_pt + px(a.sin() * ry));
                        if s == 0 {
                            ring.move_to(p);
                        } else {
                            ring.line_to(p);
                        }
                    }
                    if let Ok(path) = ring.build() {
                        window.paint_path(path, c_ring.opacity(0.45));
                    }
                }

                if scatter {
                    let mut hazard = PathBuilder::fill();
                    let r = 10.0f32;
                    for s in 0..=16 {
                        let a = (s as f32 / 16.0) * std::f32::consts::TAU;
                        let p = point(cx_pt + px(a.cos() * r), cy_pt + px(a.sin() * r));
                        if s == 0 {
                            hazard.move_to(p);
                        } else {
                            hazard.line_to(p);
                        }
                    }
                    if let Ok(path) = hazard.build() {
                        window.paint_path(path, c_pred.opacity(0.75));
                    }
                }

                // Paint every fish as a crisp directional GPU-vector boid
                for b in &fish {
                    let x = bounds.origin.x + px(b.x * w);
                    let y = bounds.origin.y + px(b.y * h);
                    let speed = (b.vx * b.vx + b.vy * b.vy).sqrt().max(1e-4);
                    let dx = b.vx / speed;
                    let dy = b.vy / speed;
                    let nx = -dy;
                    let ny = dx;

                    let nose = point(x + px(dx * 9.5), y + px(dy * 9.5));
                    let left = point(x - px(dx * 6.0 - nx * 4.2), y - px(dy * 6.0 - ny * 4.2));
                    let right = point(x - px(dx * 6.0 + nx * 4.2), y - px(dy * 6.0 + ny * 4.2));
                    let color = c_fish[(b.accent_group as usize) % c_fish.len()];

                    let mut body = PathBuilder::fill();
                    body.move_to(nose);
                    body.line_to(left);
                    body.line_to(right);
                    body.close();
                    if let Ok(path) = body.build() {
                        window.paint_path(path, color);
                    }
                }
            },
        )
        .w_full()
        .h(px(340.));

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_5()
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_end()
                    .justify_between()
                    .gap_4()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_1p5()
                            .child(Overline::new("LIVE GPU SYSTEMS LAB · AQUATICA FLOCKING"))
                            .child(Heading::h1("Aquatica Boids Lab (GPUI Canvas)"))
                            .child(Paragraph::new(
                                "Interactive Rust adaptation of Aquatica Observatory's fish schooling system running live via GPUI vector paths — adjust presets and parameters, then copy the generated Luau module.",
                            )),
                    )
                    .child(
                        div().flex_none().child(ExternalLink::new(
                            "lab-obs-docs",
                            "Observatory Docs",
                            OBSERVATORY_URL,
                        )),
                    ),
            )
            // Preset & Play/Reset Controls
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(preset_seg)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                Button::new(
                                    "boids-play-toggle",
                                    if self.boids_running { "Pause" } else { "Resume" },
                                )
                                .primary()
                                .size(ControlSize::Sm)
                                .icon(if self.boids_running {
                                    IconName::Pause
                                } else {
                                    IconName::Play
                                })
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.boids_running = !this.boids_running;
                                    if this.boids_running {
                                        this.ensure_boids_timer(cx);
                                    }
                                    cx.notify();
                                })),
                            )
                            .child(
                                Button::new("boids-reset", "Reset Flock")
                                    .variant(ButtonVariant::Outline)
                                    .size(ControlSize::Sm)
                                    .icon(IconName::RotateCcw)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let preset = this.boids.preset;
                                        this.boids.reset(preset);
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
            // Live GPU Canvas Tank + Telemetry
            .child(
                Card::new()
                    .header(
                        CardHeader::new(format!("Schooling Tank — {}", self.boids.preset.label()))
                            .description(format!(
                                "{} boids · avg velocity {:.2} · tick #{}",
                                self.boids.boids.len(),
                                self.boids.avg_speed(),
                                self.boids.ticks
                            ))
                            .action(
                                Badge::new(if self.boids_running { "Live 30 Hz" } else { "Paused (0% CPU)" })
                                    .tone(if self.boids_running {
                                        Tone::Success
                                    } else {
                                        Tone::Neutral
                                    })
                                    .dot(),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .rounded(theme.radius(Radius::Md))
                            .border_1()
                            .border_color(colors.border)
                            .bg(colors.sunken)
                            .overflow_hidden()
                            .child(boid_canvas),
                    ),
            )
            // Parameter Tuning + Live Luau Export
            .child(
                div()
                    .w_full()
                    .grid()
                    .grid_cols(2)
                    .gap_4()
                    .child(
                        Card::new()
                            .header(CardHeader::new("Tune Flocking Weights"))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_3()
                                    .child(self.param_row(
                                        "Separation",
                                        self.boids.params.separation,
                                        "sep",
                                        |p| p.separation = (p.separation - 0.15).max(0.2),
                                        |p| p.separation = (p.separation + 0.15).min(2.6),
                                        cx,
                                    ))
                                    .child(self.param_row(
                                        "Alignment",
                                        self.boids.params.alignment,
                                        "ali",
                                        |p| p.alignment = (p.alignment - 0.15).max(0.2),
                                        |p| p.alignment = (p.alignment + 0.15).min(2.6),
                                        cx,
                                    ))
                                    .child(self.param_row(
                                        "Cohesion",
                                        self.boids.params.cohesion,
                                        "coh",
                                        |p| p.cohesion = (p.cohesion - 0.15).max(0.2),
                                        |p| p.cohesion = (p.cohesion + 0.15).min(2.6),
                                        cx,
                                    ))
                                    .child(self.param_row(
                                        "Max Speed",
                                        self.boids.params.max_speed,
                                        "spd",
                                        |p| p.max_speed = (p.max_speed - 0.04).max(0.12),
                                        |p| p.max_speed = (p.max_speed + 0.04).min(0.60),
                                        cx,
                                    )),
                            ),
                    )
                    .child(
                        Card::new()
                            .header(
                                CardHeader::new("Export Luau Config")
                                    .description("Updates live as you tune weights"),
                            )
                            .child(CodeBlock::new("boids-luau-export", luau_code).language("lua")),
                    ),
            )
    }

    fn param_row(
        &self,
        label: &'static str,
        value: f32,
        key: &'static str,
        dec: fn(&mut boids::FlockParams),
        inc: fn(&mut boids::FlockParams),
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors.clone();
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .text_size(theme.text_size(TextSize::Sm))
                    .text_color(colors.fg)
                    .child(label),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        Button::new(("dec", key.as_ptr() as usize), "-")
                            .variant(ButtonVariant::Outline)
                            .size(ControlSize::Sm)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                dec(&mut this.boids.params);
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .w_12()
                            .text_center()
                            .font_family(theme.mono_family.clone())
                            .text_size(theme.text_size(TextSize::Sm))
                            .text_color(colors.accent)
                            .child(format!("{value:.2}")),
                    )
                    .child(
                        Button::new(("inc", key.as_ptr() as usize + 1), "+")
                            .variant(ButtonVariant::Outline)
                            .size(ControlSize::Sm)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                inc(&mut this.boids.params);
                                cx.notify();
                            })),
                    ),
            )
    }

    fn render_experience(&self, _cx: &mut Context<Self>) -> impl IntoElement {
        let visits_chart = BarChart::new(
            "exp-visits-chart",
            [
                "Paint And SEEK!",
                "Samurai DUELS",
                "Escape a Garden",
                "Aquatica",
                "Ranger Beta",
            ],
        )
        .series(Series::new(
            "Experience Visits (Millions)",
            [102.2, 37.7, 14.8, 7.0, 0.36],
        ))
        .horizontal()
        .h(px(230.));

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_6()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .child(Overline::new("ENGINEERING DISCIPLINES & SCALE"))
                    .child(Heading::h1("Experience & Impact"))
                    .child(Paragraph::new(
                        "Spanning native Rust/GPUI desktop tooling, AI agent runtimes, C# engines, and 7+ years shipping production multiplayer Roblox systems.",
                    )),
            )
            .child(
                div()
                    .w_full()
                    .grid()
                    .grid_cols(2)
                    .gap_4()
                    .children(EXPERIENCE_AREAS.iter().map(|area| {
                        Card::new()
                            .header(
                                CardHeader::new(area.title)
                                    .action(Badge::new(area.badge).tone(Tone::Accent)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_3()
                                    .child(Paragraph::new(area.detail))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_wrap()
                                            .gap_1p5()
                                            .children(area.stack.iter().enumerate().map(|(ix, s)| {
                                                Tag::new(("est", ix), *s)
                                            })),
                                    ),
                            )
                    })),
            )
            .child(
                Card::new()
                    .header(
                        CardHeader::new("Shipped Roblox Titles Scale (Team Experience Totals)")
                            .description("Dated Roblox API snapshot — metrics represent whole team experiences, not sole authorship"),
                    )
                    .child(visits_chart),
            )
    }

    fn render_open_source(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let oss: Vec<&'static WorkItem> = WORK_ITEMS
            .iter()
            .filter(|w| {
                w.category == WorkCategory::Contributions
                    || matches!(
                        w.id,
                        "velum-code-2" | "gojo" | "nerve" | "abraxius-lattice" | "abraxius-workspace"
                    )
            })
            .collect();

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_6()
            .child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1p5()
                            .child(Overline::new("PUBLIC REPOSITORIES & MERGED UPSTREAM WORK"))
                            .child(Heading::h1("Open Source"))
                            .child(Paragraph::new(
                                "Every item below distinguishes personal repositories, merged upstream pull requests, and published fork work transparently.",
                            )),
                    )
                    .child(ExternalLink::new("oss-gh", "github.com/velumix", GITHUB_URL)),
            )
            .child(
                div()
                    .w_full()
                    .grid()
                    .grid_cols(2)
                    .gap_4()
                    .children(oss.into_iter().map(|item| {
                        let id = item.id;
                        Card::new()
                            .header(
                                CardHeader::new(item.name)
                                    .description(item.discipline)
                                    .action(Badge::new(item.role).tone(
                                        if item.role == "Merged contribution" {
                                            Tone::Success
                                        } else if item.id == "velum-code-2" {
                                            Tone::Accent
                                        } else {
                                            Tone::Info
                                        },
                                    )),
                            )
                            .child(Paragraph::new(item.summary))
                            .footer(
                                div()
                                    .w_full()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        Button::new(("oss-open", item.id.len()), "Details")
                                            .variant(ButtonVariant::Ghost)
                                            .size(ControlSize::Sm)
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.open_project(id, cx);
                                            })),
                                    )
                                    .child(ExternalLink::new(
                                        ("oss-lnk", item.id.len() + 200),
                                        item.primary_label,
                                        item.primary_url,
                                    )),
                            )
                    })),
            )
    }

    fn render_contact(&self, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_6()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .child(Overline::new("PROFILES & ECOSYSTEM LINKS"))
                    .child(Heading::h1("Contact & Profiles"))
                    .child(Paragraph::new(
                        "Connect on GitHub or Discord, try VelumCode 2.0 on desktop or web, or dive into the Aquatica Observatory engineering documentation.",
                    )),
            )
            .child(
                div()
                    .w_full()
                    .grid()
                    .grid_cols(2)
                    .gap_4()
                    .child(
                        Card::new()
                            .header(
                                CardHeader::new(format!(
                                    "{} (@{})",
                                    self.gh.display_name, self.gh.username
                                ))
                                    .description(if self.gh.live {
                                        format!("Live GitHub API · {} followers", self.gh.followers)
                                    } else {
                                        format!("Verified GitHub profile · {} followers", self.gh.followers)
                                    })
                                    .action(
                                        Badge::new(format!("{} public repos", self.gh.public_repos))
                                            .tone(Tone::Success)
                                            .dot(),
                                    ),
                            )
                            .child(Paragraph::new(self.gh.bio.clone()))
                            .footer(ExternalLink::new("ct-gh", "Open GitHub Profile", GITHUB_URL)),
                    )
                    .child(
                        Card::new()
                            .header(
                                CardHeader::new("Discord")
                                    .description("Direct profile link")
                                    .action(Badge::new("velumix").tone(Tone::Info)),
                            )
                            .child(Paragraph::new(
                                "Reach out directly on Discord regarding systems engineering, native GPUI tooling, Roblox architecture, or collaborations.",
                            ))
                            .footer(ExternalLink::new("ct-dc", "Open Discord Profile", DISCORD_URL)),
                    )
                    .child(
                        Card::new()
                            .header(
                                CardHeader::new("VelumCode 2.0")
                                    .description("Flagship Native Rust/GPUI IDE")
                                    .action(Badge::new("GPUI + Ely").tone(Tone::Accent)),
                            )
                            .child(Paragraph::new(
                                "Explore the live GPUI WebAssembly showcase or download the signed Windows x64 installer.",
                            ))
                            .footer(
                                div()
                                    .flex()
                                    .gap_3()
                                    .child(ExternalLink::new("ct-vc-web", "GPUI Website", VELUM_CODE_SITE_URL))
                                    .child(ExternalLink::new("ct-vc-repo", "Source Repo", VELUM_CODE_REPO_URL)),
                            ),
                    )
                    .child(
                        Card::new()
                            .header(
                                CardHeader::new("Aquatica Observatory Docs")
                                    .description("Complete engineering & API documentation")
                                    .action(Badge::new("/observatory/").tone(Tone::Neutral)),
                            )
                            .child(Paragraph::new(
                                "Full technical documentation for Aquatica's underwater controllers, boids simulation, scanning, and server architecture.",
                            ))
                            .footer(ExternalLink::new("ct-obs", "Open Observatory Docs", OBSERVATORY_URL)),
                    ),
            )
    }

    fn render_footer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors.clone();
        div()
            .w_full()
            .h_8()
            .flex_none()
            .px_4()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .bg(colors.surface)
            .border_t_1()
            .border_color(colors.border)
            .text_size(theme.text_size(TextSize::Xs))
            .text_color(colors.fg_subtle)
            .child(format!(
                "Velumix · Rendered in GPUI + Ely · Theme: {}",
                self.theme_id.full_label()
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(ExternalLink::new("ft-vc", "VelumCode 2.0", VELUM_CODE_SITE_URL))
                    .child(ExternalLink::new("ft-gh", "GitHub", GITHUB_URL))
                    .child(ExternalLink::new("ft-obs", "Observatory", OBSERVATORY_URL))
                    .child(ExternalLink::new("ft-dc", "Discord", DISCORD_URL)),
            )
    }
}

impl Render for PortfolioApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors.clone();

        let body = match self.section {
            Section::Overview => self.render_overview(cx).into_any_element(),
            Section::Projects => self.render_projects(cx).into_any_element(),
            Section::BoidsLab => self.render_boids_lab(cx).into_any_element(),
            Section::Experience => self.render_experience(cx).into_any_element(),
            Section::OpenSource => self.render_open_source(cx).into_any_element(),
            Section::Contact => self.render_contact(cx).into_any_element(),
        };

        FocusScope::new(&self.focus)
            .root()
            .size_full()
            .child(
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .bg(colors.bg)
                    .text_color(colors.fg)
                    .on_key_down(cx.listener(Self::handle_key_down))
                    .child(self.render_header(cx))
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .w_full()
                            .flex()
                            .when(self.sidebar_open, |row| row.child(self.render_sidebar(cx)))
                            .child(
                                ScrollArea::new("portfolio-scroll")
                                    .vertical()
                                    .shadows()
                                    .track_scroll(&self.scroll)
                                    .flex_1()
                                    .min_w_0()
                                    .min_h_0()
                                    .child(
                                        div()
                                            .w_full()
                                            .px_8()
                                            .py_6()
                                            .child(
                                                div()
                                                    .w_full()
                                                    .max_w(px(1120.))
                                                    .mx_auto()
                                                    .pb_12()
                                                    .child(body),
                                            ),
                                    ),
                            ),
                    )
                    .child(self.render_footer(cx)),
            )
    }
}

#[cfg(target_family = "wasm")]
fn dismiss_boot_splash() {
    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
        if let Some(el) = doc.get_element_by_id("gpui-boot") {
            let _ = el.class_list().add_1("hidden");
        }
    }
}

fn main() {
    #[cfg(target_family = "wasm")]
    gpui_platform::web_init();

    #[cfg(target_family = "wasm")]
    let app = {
        let platform = Rc::new(gpui_web::WebPlatform::new_with_backend_and_font_fallback(
            false,
            gpui_web::WebBackendPreference::Auto,
            gpui_web::CanvasFontFallback::EmojiAndCjk,
        ));
        let http = std::sync::Arc::new(platform.fetch_http_client());
        gpui::Application::with_platform(platform).with_http_client(http)
    };
    #[cfg(not(target_family = "wasm"))]
    let app = gpui_platform::application();

    app.with_assets(ElyAssets::before(assets::PortfolioAssets))
        .run(|cx: &mut App| {
            ely_core::init(cx).expect("Ely GPUI core failed to initialize");
            let initial_theme = load_saved_theme();
            apply_theme(initial_theme, cx);

            cx.open_window(WindowOptions::default(), move |window, cx| {
                #[cfg(target_family = "wasm")]
                dismiss_boot_splash();
                cx.new(|cx| PortfolioApp::new(initial_theme, window, cx))
            })
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
