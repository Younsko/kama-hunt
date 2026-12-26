use crate::api::{ApiCommand, ApiEvent, ApiWorker};
use crate::chrono::{
    format_duration, format_kamas, format_kamas_short, parse_kamas, ChronoTracker, KamasInputMode,
    ACTIVITIES,
};
use crate::clues::{
    normalize_fr, parse_coords, ClueDatabase, Coord, DbiExportFile, Direction, HuntStep,
    SolverMatch, UserClueOverride, MAX_CLUE_DISTANCE,
};
use crate::storage::{self, AppSettings};
use arboard::Clipboard;
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Frame, Key, Layout, Margin, Pos2, RichText,
    ScrollArea, Stroke, TextEdit, Vec2, ViewportCommand, WindowLevel,
};
use std::fs;
use std::time::{Duration, Instant};

const EXPANDED_SIZE: [f32; 2] = [356.0, 640.0];
const COMPACT_SIZE: [f32; 2] = [320.0, 64.0];

// Dark Dofus/Draconiros palette
const BG_BASE: Color32 = Color32::from_rgb(18, 20, 26);
const BG_PANEL: Color32 = Color32::from_rgb(26, 29, 38);
const BG_CARD: Color32 = Color32::from_rgb(33, 37, 49);
const BG_CARD_HOVER: Color32 = Color32::from_rgb(43, 49, 65);
const BORDER_SUBTLE: Color32 = Color32::from_rgb(52, 58, 76);
const ACCENT_GOLD: Color32 = Color32::from_rgb(238, 185, 68);
const ACCENT_EMERALD: Color32 = Color32::from_rgb(58, 204, 138);
const ACCENT_BLUE: Color32 = Color32::from_rgb(92, 165, 255);
const ACCENT_RED: Color32 = Color32::from_rgb(235, 92, 92);
const TEXT_PRIMARY: Color32 = Color32::from_rgb(240, 243, 250);
const TEXT_MUTED: Color32 = Color32::from_rgb(148, 157, 178);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveTab {
    TreasureHunt,
    ChronoKamas,
    Settings,
}

pub struct DracoHuntApp {
    tab: ActiveTab,
    compact_mode: bool,
    settings: AppSettings,
    db: ClueDatabase,
    api: ApiWorker,
    syncing: bool,
    wg_pending: bool,
    clipboard: Option<Clipboard>,

    // Treasure Hunt state
    coord: Coord,
    x_input: String,
    y_input: String,
    direction: Direction,
    clue_query: String,
    phorreur_mode: bool,
    focus_search_next_frame: bool,
    steps: Vec<HuntStep>,
    last_travel: String,
    show_add_override: bool,
    override_query: String,
    import_path_input: String,

    // Toast notification
    toast: Option<(String, Color32, Instant)>,

    // Chrono Kamas/h
    chrono: ChronoTracker,

    // First-frame setup
    did_initial_dock: bool,
}

impl DracoHuntApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        apply_dark_theme(&cc.egui_ctx);

        let settings = storage::load_settings();
        let overrides = load_user_overrides();
        let db = load_cached_db(overrides);
        let api = ApiWorker::spawn();

        let should_auto_sync = !db.has_map_data();
        if should_auto_sync {
            api.send(ApiCommand::SyncCluesExport {
                api_base_url: settings.api_base_url.clone(),
            });
        }

        let clipboard = Clipboard::new().ok();
        let coord = Coord::new(0, 0);

        let mut app = Self {
            tab: ActiveTab::TreasureHunt,
            compact_mode: false,
            settings,
            db,
            api,
            syncing: should_auto_sync,
            wg_pending: false,
            clipboard,
            coord,
            x_input: "0".to_string(),
            y_input: "0".to_string(),
            direction: Direction::North,
            clue_query: String::new(),
            phorreur_mode: false,
            focus_search_next_frame: true,
            steps: Vec::new(),
            last_travel: coord.travel_command(),
            show_add_override: false,
            override_query: String::new(),
            import_path_input: String::new(),
            toast: None,
            chrono: ChronoTracker::load(),
            did_initial_dock: false,
        };

        if app.settings.always_on_top {
            cc.egui_ctx
                .send_viewport_cmd(ViewportCommand::WindowLevel(WindowLevel::AlwaysOnTop));
        }

        if !app.db.has_map_data() {
            app.set_toast("Synchronisation des indices DBI...", ACCENT_BLUE);
        }

        app
    }

    fn set_toast(&mut self, msg: impl Into<String>, color: Color32) {
        self.toast = Some((msg.into(), color, Instant::now()));
    }

    fn copy_text(&mut self, text: &str) -> bool {
        if self.clipboard.is_none() {
            self.clipboard = Clipboard::new().ok();
        }
        if let Some(cb) = self.clipboard.as_mut() {
            if cb.set_text(text.to_string()).is_ok() {
                return true;
            }
        }
        false
    }

    fn set_coord(&mut self, new_coord: Coord, copy_travel: bool) {
        self.coord = new_coord;
        self.x_input = new_coord.x.to_string();
        self.y_input = new_coord.y.to_string();
        self.last_travel = new_coord.travel_command();
        if copy_travel && self.settings.auto_copy_travel {
            if self.copy_text(&self.last_travel.clone()) {
                self.set_toast(format!("Copié : {}", self.last_travel), ACCENT_EMERALD);
            }
        }
    }

    fn apply_step(&mut self, clue_label: String, target: Coord, distance: i32) {
        let step = HuntStep {
            from: self.coord,
            direction: self.direction,
            clue_label,
            to: target,
            distance,
        };
        self.steps.push(step);
        self.set_coord(target, true);
        self.clue_query.clear();
        self.phorreur_mode = false;
        self.focus_search_next_frame = true;
    }

    fn undo_step(&mut self) {
        if let Some(prev) = self.steps.pop() {
            self.set_coord(prev.from, false);
            self.direction = prev.direction;
            self.set_toast(
                format!("Retour à {}", prev.from.display_bracket()),
                ACCENT_GOLD,
            );
        }
    }

    fn paste_coords_from_clipboard(&mut self) {
        if self.clipboard.is_none() {
            self.clipboard = Clipboard::new().ok();
        }
        if let Some(cb) = self.clipboard.as_mut() {
            if let Ok(text) = cb.get_text() {
                if let Some(c) = parse_coords(&text) {
                    self.set_coord(c, false);
                    self.steps.clear();
                    self.set_toast(
                        format!("Position collée : {}", c.display_bracket()),
                        ACCENT_EMERALD,
                    );
                    self.focus_search_next_frame = true;
                    return;
                }
            }
        }
        self.set_toast("Aucune coordonnée détectée dans le presse-papiers", ACCENT_RED);
    }

    fn dock_window(&self, ctx: &egui::Context, right_side: bool) {
        let monitor = ctx.input(|i| i.viewport().monitor_size);
        let win_size = ctx
            .input(|i| i.viewport().outer_rect.map(|r| r.size()))
            .unwrap_or_else(|| Vec2::from(EXPANDED_SIZE));
        let margin = self.settings.dock_margin_px;

        if let Some(mon) = monitor {
            let x = if right_side {
                (mon.x - win_size.x - margin).max(0.0)
            } else {
                margin
            };
            let y = ((mon.y - win_size.y) * 0.35).max(margin);
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(Pos2::new(x, y)));
        }
    }

    fn toggle_compact(&mut self, ctx: &egui::Context) {
        self.compact_mode = !self.compact_mode;
        let size = if self.compact_mode {
            Vec2::from(COMPACT_SIZE)
        } else {
            Vec2::from(EXPANDED_SIZE)
        };
        ctx.send_viewport_cmd(ViewportCommand::InnerSize(size));
    }

    fn trigger_sync(&mut self) {
        if self.syncing {
            return;
        }
        self.syncing = true;
        self.set_toast("Téléchargement base indices DBI...", ACCENT_BLUE);
        self.api.send(ApiCommand::SyncCluesExport {
            api_base_url: self.settings.api_base_url.clone(),
        });
    }

    fn process_api_events(&mut self) {
        for evt in self.api.poll_events() {
            match evt {
                ApiEvent::SyncStarted => {
                    self.syncing = true;
                }
                ApiEvent::SyncSucceeded { export } => {
                    self.syncing = false;
                    let overrides = self.db.user_overrides.clone();
                    self.db = ClueDatabase::from_dbi_export(
                        export,
                        "DBI API (MIT)",
                        overrides,
                    );
                    self.set_toast(
                        format!(
                            "Base synchronisée : {} indices / {} maps",
                            self.db.clues.len(),
                            self.db.total_map_records
                        ),
                        ACCENT_EMERALD,
                    );
                }
                ApiEvent::SyncFailed { error } => {
                    self.syncing = false;
                    self.set_toast(error, ACCENT_RED);
                }
                ApiEvent::WorldGraphResult {
                    clue_name_fr,
                    direction,
                    start,
                    found,
                    target,
                    distance,
                } => {
                    self.wg_pending = false;
                    if start != self.coord || direction != self.direction {
                        continue;
                    }
                    if found {
                        if let Some(pos) = target {
                            let dist = distance.unwrap_or(1);
                            self.apply_step(format!("{} (WG)", clue_name_fr), pos, dist);
                        }
                    } else {
                        self.set_toast(
                            format!("WorldGraph : « {} » non trouvé dans cette direction", clue_name_fr),
                            ACCENT_GOLD,
                        );
                    }
                }
                ApiEvent::WorldGraphError { error } => {
                    self.wg_pending = false;
                    self.set_toast(error, ACCENT_RED);
                }
            }
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let mut dir_pressed = None;
        let mut undo_pressed = false;
        ctx.input(|i| {
            if i.modifiers.alt || i.modifiers.ctrl {
                if i.key_pressed(Key::ArrowUp) {
                    dir_pressed = Some(Direction::North);
                } else if i.key_pressed(Key::ArrowDown) {
                    dir_pressed = Some(Direction::South);
                } else if i.key_pressed(Key::ArrowLeft) {
                    dir_pressed = Some(Direction::West);
                } else if i.key_pressed(Key::ArrowRight) {
                    dir_pressed = Some(Direction::East);
                }
            }
            if i.modifiers.ctrl && i.key_pressed(Key::Z) && !ctx.wants_keyboard_input() {
                undo_pressed = true;
            }
        });

        if let Some(d) = dir_pressed {
            self.direction = d;
            self.focus_search_next_frame = true;
        }
        if undo_pressed {
            self.undo_step();
        }
    }

    fn render_titlebar(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        let bar_rect = ui
            .allocate_exact_size(Vec2::new(ui.available_width(), 30.0), egui::Sense::click_and_drag())
            .0;

        // Paint titlebar background
        ui.painter().rect_filled(
            bar_rect,
            CornerRadius {
                nw: 8,
                ne: 8,
                sw: 0,
                se: 0,
            },
            BG_PANEL,
        );

        // Drag area on the left portion of the bar
        let drag_rect = egui::Rect::from_min_max(
            bar_rect.min,
            Pos2::new(bar_rect.max.x - 142.0, bar_rect.max.y),
        );
        let drag_resp = ui.interact(drag_rect, ui.id().with("title_drag"), egui::Sense::drag());
        if drag_resp.drag_started() {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }

        // Title + live badge
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(bar_rect.shrink2(Vec2::new(8.0, 2.0)))
                .layout(Layout::left_to_right(Align::Center)),
        );
        child.label(
            RichText::new("⚔ DracoHunt")
                .strong()
                .size(13.0)
                .color(ACCENT_GOLD),
        );
        if self.chrono.running {
            child.label(
                RichText::new(format!(
                    "• {}",
                    format_kamas_short(self.chrono.kamas_per_hour())
                ))
                .size(11.0)
                .color(ACCENT_EMERALD),
            );
        }

        // Right-aligned window controls
        child.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 3.0;

            if icon_btn(ui, "✕", "Fermer", Some(ACCENT_RED), false).clicked() {
                storage::save_settings(&self.settings);
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }

            let compact_icon = if self.compact_mode { "▸" } else { "▾" };
            if icon_btn(ui, compact_icon, "Mode compact / déplier", None, self.compact_mode).clicked() {
                self.toggle_compact(ctx);
            }

            if icon_btn(ui, "⇥", "Ancrer à droite de l'écran", None, false).clicked() {
                self.dock_window(ctx, true);
            }

            if icon_btn(ui, "⇤", "Ancrer à gauche de l'écran", None, false).clicked() {
                self.dock_window(ctx, false);
            }

            let pinned = self.settings.always_on_top;
            if icon_btn(
                ui,
                "📌",
                if pinned {
                    "Épinglé au-dessus (cliquer pour détacher)"
                } else {
                    "Épingler au-dessus de Dofus"
                },
                if pinned { Some(ACCENT_GOLD) } else { None },
                pinned,
            )
            .clicked()
            {
                self.settings.always_on_top = !self.settings.always_on_top;
                let level = if self.settings.always_on_top {
                    WindowLevel::AlwaysOnTop
                } else {
                    WindowLevel::Normal
                };
                ctx.send_viewport_cmd(ViewportCommand::WindowLevel(level));
                storage::save_settings(&self.settings);
            }
        });
    }

    fn render_compact_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(self.coord.display_bracket())
                    .strong()
                    .color(ACCENT_GOLD),
            );
            if ui
                .button(RichText::new(&self.last_travel).size(11.5).monospace())
                .on_hover_text("Copier /travel")
                .clicked()
            {
                let cmd = self.last_travel.clone();
                if self.copy_text(&cmd) {
                    self.set_toast(format!("Copié : {}", cmd), ACCENT_EMERALD);
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let play_lbl = if self.chrono.running { "⏸" } else { "▶" };
                if ui.small_button(play_lbl).clicked() {
                    self.chrono.toggle_run();
                }
                ui.label(
                    RichText::new(format_duration(self.chrono.elapsed()))
                        .monospace()
                        .size(11.5)
                        .color(TEXT_MUTED),
                );
            });
        });
    }

    fn render_tabs(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let w = (ui.available_width() - 44.0) / 2.0;

            if tab_pill(ui, "🗺 Chasse", self.tab == ActiveTab::TreasureHunt, w).clicked() {
                self.tab = ActiveTab::TreasureHunt;
            }
            let chrono_label = if self.chrono.running {
                format!("⏱ {}", format_duration(self.chrono.elapsed()))
            } else {
                "⏱ Chrono K/h".to_string()
            };
            if tab_pill(ui, &chrono_label, self.tab == ActiveTab::ChronoKamas, w).clicked() {
                self.tab = ActiveTab::ChronoKamas;
            }
            if tab_pill(ui, "⚙", self.tab == ActiveTab::Settings, 32.0).clicked() {
                self.tab = if self.tab == ActiveTab::Settings {
                    ActiveTab::TreasureHunt
                } else {
                    ActiveTab::Settings
                };
            }
        });
    }

    fn render_treasure_hunt(&mut self, ui: &mut egui::Ui) {
        // --- 1. Coordinates Card ---
        card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Pos").size(12.0).color(TEXT_MUTED));

                let x_resp = ui.add(
                    TextEdit::singleline(&mut self.x_input)
                        .desired_width(42.0)
                        .hint_text("X")
                        .horizontal_align(Align::Center),
                );
                ui.label(RichText::new(",").color(TEXT_MUTED));
                let y_resp = ui.add(
                    TextEdit::singleline(&mut self.y_input)
                        .desired_width(42.0)
                        .hint_text("Y")
                        .horizontal_align(Align::Center),
                );

                if x_resp.changed() || y_resp.changed() {
                    if let (Ok(x), Ok(y)) = (
                        self.x_input.trim().parse::<i32>(),
                        self.y_input.trim().parse::<i32>(),
                    ) {
                        self.coord = Coord::new(x, y);
                        self.last_travel = self.coord.travel_command();
                    }
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    if ui
                        .button(RichText::new("✓ Fin").size(11.5).color(ACCENT_EMERALD))
                        .on_hover_text("Marquer chasse terminée (+1 dans Chrono K/h) et réinitialiser l'historique")
                        .clicked()
                    {
                        self.chrono.ensure_started();
                        self.chrono.hunts_completed += 1;
                        self.steps.clear();
                        self.clue_query.clear();
                        self.set_toast(
                            format!(
                                "Chasse #{} validée ! ({:.1} chasses/h)",
                                self.chrono.hunts_completed,
                                self.chrono.hunts_per_hour()
                            ),
                            ACCENT_EMERALD,
                        );
                    }
                    if ui
                        .button(RichText::new("↺").size(12.0))
                        .on_hover_text("Nouvelle chasse (vider étapes)")
                        .clicked()
                    {
                        self.steps.clear();
                        self.clue_query.clear();
                        self.phorreur_mode = false;
                        self.set_toast("Nouvelle chasse prête", ACCENT_GOLD);
                    }
                    if ui
                        .button(RichText::new("📋").size(12.0))
                        .on_hover_text("Coller coordonnées depuis le presse-papiers ([4,-12], /travel...)")
                        .clicked()
                    {
                        self.paste_coords_from_clipboard();
                    }
                });
            });

            ui.add_space(4.0);

            // Quick /travel bar + Undo
            ui.horizontal(|ui| {
                let travel_btn = egui::Button::new(
                    RichText::new(format!("📋 {}", self.last_travel))
                        .monospace()
                        .size(12.0)
                        .color(ACCENT_GOLD),
                )
                .fill(BG_PANEL)
                .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                .corner_radius(CornerRadius::same(6));

                if ui
                    .add(travel_btn)
                    .on_hover_text("Cliquer pour copier la commande /travel")
                    .clicked()
                {
                    let cmd = self.last_travel.clone();
                    if self.copy_text(&cmd) {
                        self.set_toast(format!("Copié : {}", cmd), ACCENT_EMERALD);
                    }
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if !self.steps.is_empty() {
                        if ui
                            .small_button("↶ Annuler")
                            .on_hover_text("Revenir à l'étape précédente (Ctrl+Z)")
                            .clicked()
                        {
                            self.undo_step();
                        }
                    }
                    if ui
                        .selectable_label(
                            self.phorreur_mode,
                            RichText::new("🐾 Phorreur").size(11.5),
                        )
                        .on_hover_text("Saut rapide +1 à +10 maps dans la direction pour les Phorreurs")
                        .clicked()
                    {
                        self.phorreur_mode = !self.phorreur_mode;
                    }
                });
            });
        });

        ui.add_space(6.0);

        // --- 2. Direction Selector (Compact D-Pad + 4 inline buttons) ---
        card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let w = (ui.available_width() - 15.0) / 4.0;
                for dir in [
                    Direction::North,
                    Direction::South,
                    Direction::West,
                    Direction::East,
                ] {
                    let active = self.direction == dir;
                    let fill = if active {
                        Color32::from_rgb(46, 74, 62)
                    } else {
                        BG_PANEL
                    };
                    let stroke = if active {
                        Stroke::new(1.5_f32, ACCENT_EMERALD)
                    } else {
                        Stroke::new(1.0_f32, BORDER_SUBTLE)
                    };
                    let text_col = if active { ACCENT_EMERALD } else { TEXT_PRIMARY };
                    let btn = egui::Button::new(
                        RichText::new(format!("{} {}", dir.arrow(), dir.label_fr()))
                            .strong()
                            .size(12.5)
                            .color(text_col),
                    )
                    .min_size(Vec2::new(w, 30.0))
                    .fill(fill)
                    .stroke(stroke)
                    .corner_radius(CornerRadius::same(6));

                    if ui.add(btn).clicked() {
                        self.direction = dir;
                        self.focus_search_next_frame = true;
                    }
                }
            });

            ui.add_space(6.0);

            // Search box
            ui.horizontal(|ui| {
                let search_id = ui.id().with("clue_search");
                let search = ui.add(
                    TextEdit::singleline(&mut self.clue_query)
                        .id(search_id)
                        .desired_width(ui.available_width() - 28.0)
                        .hint_text("🔍 Indice (ex: epou, pelle, char...) — Entrée = valider"),
                );
                if self.focus_search_next_frame {
                    search.request_focus();
                    self.focus_search_next_frame = false;
                }

                if ui
                    .add_enabled(!self.clue_query.is_empty(), egui::Button::new("✕"))
                    .clicked()
                {
                    self.clue_query.clear();
                    self.focus_search_next_frame = true;
                }
            });
        });

        ui.add_space(6.0);

        // --- 3. Phorreur Quick Jump OR Clue Matches ---
        let is_phorreur_query =
            self.phorreur_mode || normalize_fr(&self.clue_query).contains("phoro");

        if is_phorreur_query {
            card_frame().show(ui, |ui| {
                ui.label(
                    RichText::new(format!(
                        "🐾 Saut Phorreur vers {} ({})",
                        self.direction.label_fr(),
                        self.direction.arrow()
                    ))
                    .strong()
                    .color(ACCENT_GOLD),
                );
                ui.label(
                    RichText::new("Les Phorreurs apparaissent aléatoirement (1 à 10 maps). Clique pour sauter & copier /travel :")
                        .size(11.0)
                        .color(TEXT_MUTED),
                );
                ui.add_space(4.0);
                egui::Grid::new("phorreur_grid")
                    .num_columns(2)
                    .spacing([6.0, 5.0])
                    .show(ui, |ui| {
                        for d in 1..=MAX_CLUE_DISTANCE {
                            let target = self.coord.step(self.direction, d);
                            let btn = egui::Button::new(
                                RichText::new(format!(
                                    "+{} map{}  →  {}",
                                    d,
                                    if d > 1 { "s" } else { "" },
                                    target.display_bracket()
                                ))
                                .size(11.5),
                            )
                            .min_size(Vec2::new(150.0, 26.0))
                            .fill(BG_PANEL)
                            .corner_radius(CornerRadius::same(5));

                            if ui.add(btn).clicked() {
                                self.apply_step("Phorreur".to_string(), target, d);
                            }
                            if d % 2 == 0 {
                                ui.end_row();
                            }
                        }
                    });
            });
        } else {
            // Compute local matches in direction (1..=10 maps)
            let dir_matches =
                self.db
                    .find_clues_in_direction(self.coord, self.direction, &self.clue_query);

            // Enter key validates top match immediately
            let enter_pressed = ui.input(|i| i.key_pressed(Key::Enter));
            if enter_pressed && !self.clue_query.trim().is_empty() {
                if let Some(first) = dir_matches.first() {
                    self.apply_step(first.clue_name_fr.clone(), first.target, first.distance);
                    return;
                } else if self.settings.live_worldgraph_check {
                    let top_clue = self
                        .db
                        .search_all_clues(&self.clue_query, 1)
                        .into_iter()
                        .next()
                        .cloned();
                    if let Some(c) = top_clue {
                        if c.id > 0 {
                            self.wg_pending = true;
                            self.api.send(ApiCommand::WorldGraphSolve {
                                api_base_url: self.settings.api_base_url.clone(),
                                start: self.coord,
                                direction: self.direction,
                                clue_id: c.id,
                                clue_name_fr: c.name_fr,
                            });
                        }
                    }
                }
            }

            // Results list
            let list_height = (ui.available_height() - 125.0).max(160.0);
            card_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    let heading = if self.db.has_map_data() {
                        format!(
                            "Indices vers {} {} ({})",
                            self.direction.label_fr(),
                            self.direction.arrow(),
                            dir_matches.len()
                        )
                    } else {
                        "Base positions non synchronisée".to_string()
                    };
                    ui.label(RichText::new(heading).size(11.5).strong().color(TEXT_MUTED));

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .small_button("+ Indice ici")
                            .on_hover_text("Ajouter un indice manquant à ta position actuelle")
                            .clicked()
                        {
                            self.show_add_override = !self.show_add_override;
                        }
                    });
                });

                if self.show_add_override {
                    ui.add_space(4.0);
                    self.render_add_override_box(ui);
                }

                ui.add_space(4.0);

                if !self.db.has_map_data() {
                    ui.vertical_centered(|ui| {
                        ui.add_space(12.0);
                        ui.label(
                            RichText::new("Synchronise la base communautaire DBI (MIT) pour activer la détection instantanée sur toute la carte.")
                                .size(11.5)
                                .color(TEXT_MUTED),
                        );
                        ui.add_space(6.0);
                        let sync_lbl = if self.syncing {
                            "⟳ Synchronisation en cours..."
                        } else {
                            "⟳ Synchroniser les indices DBI"
                        };
                        if ui
                            .add_enabled(!self.syncing, egui::Button::new(sync_lbl))
                            .clicked()
                        {
                            self.trigger_sync();
                        }
                        ui.add_space(8.0);
                    });
                }

                let mut clicked_match: Option<SolverMatch> = None;
                let mut wg_request: Option<(i32, String)> = None;

                ScrollArea::vertical()
                    .id_salt("clue_results_scroll")
                    .max_height(list_height)
                    .show(ui, |ui| {
                        if !dir_matches.is_empty() {
                            for (idx, m) in dir_matches.iter().enumerate() {
                                let is_top = idx == 0 && !self.clue_query.trim().is_empty();
                                let row_fill = if is_top {
                                    Color32::from_rgb(38, 56, 48)
                                } else {
                                    BG_PANEL
                                };
                                let row_stroke = if is_top {
                                    Stroke::new(1.0_f32, ACCENT_EMERALD)
                                } else {
                                    Stroke::new(1.0_f32, Color32::from_rgb(40, 45, 58))
                                };

                                let frame_resp = Frame::new()
                                    .fill(row_fill)
                                    .stroke(row_stroke)
                                    .corner_radius(CornerRadius::same(6))
                                    .inner_margin(Margin::symmetric(8, 5))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            let star = if m.from_user_override { "★ " } else { "" };
                                            ui.label(
                                                RichText::new(format!("{}{}", star, m.clue_name_fr))
                                                    .size(12.5)
                                                    .color(TEXT_PRIMARY),
                                            );
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    ui.label(
                                                        RichText::new(format!("{}m", m.distance))
                                                            .size(11.0)
                                                            .strong()
                                                            .color(ACCENT_EMERALD),
                                                    );
                                                    ui.label(
                                                        RichText::new(m.target.display_bracket())
                                                            .monospace()
                                                            .size(11.5)
                                                            .color(ACCENT_GOLD),
                                                    );
                                                },
                                            );
                                        });
                                    });

                                let interact = ui.interact(
                                    frame_resp.response.rect,
                                    ui.id().with(("match_row", m.clue_id, idx)),
                                    egui::Sense::click(),
                                );
                                if interact.hovered() {
                                    ui.painter().rect_stroke(
                                        frame_resp.response.rect,
                                        CornerRadius::same(6),
                                        Stroke::new(1.2_f32, ACCENT_GOLD),
                                        egui::StrokeKind::Inside,
                                    );
                                    ctx_cursor_pointer(ui);
                                }
                                if interact.clicked() {
                                    clicked_match = Some(m.clone());
                                }
                                ui.add_space(3.0);
                            }
                        } else if !self.clue_query.trim().is_empty() {
                            ui.label(
                                RichText::new("Aucun indice local trouvé dans les 10 maps.")
                                    .size(11.5)
                                    .color(TEXT_MUTED),
                            );
                            if self.settings.live_worldgraph_check {
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new("Tester en live via WorldGraph DBI :")
                                        .size(11.0)
                                        .color(ACCENT_BLUE),
                                );
                                let fallback_clues: Vec<(i32, String)> = self
                                    .db
                                    .search_all_clues(&self.clue_query, 6)
                                    .into_iter()
                                    .filter(|c| c.id > 0)
                                    .map(|c| (c.id, c.name_fr.clone()))
                                    .collect();
                                for (cid, cname) in fallback_clues {
                                    if ui
                                        .add_enabled(
                                            !self.wg_pending,
                                            egui::Button::new(format!("🌐 {}", cname)),
                                        )
                                        .clicked()
                                    {
                                        wg_request = Some((cid, cname));
                                    }
                                }
                            }
                        } else if self.db.has_map_data() {
                            ui.label(
                                RichText::new(
                                    "Aucun indice répertorié dans les 10 maps de cette direction. Vérifie ta position [X, Y] ou la direction.",
                                )
                                .size(11.5)
                                .color(TEXT_MUTED),
                            );
                        }
                    });

                if let Some(m) = clicked_match {
                    self.apply_step(m.clue_name_fr, m.target, m.distance);
                }
                if let Some((cid, cname)) = wg_request {
                    self.wg_pending = true;
                    self.set_toast(format!("Recherche WorldGraph : {}...", cname), ACCENT_BLUE);
                    self.api.send(ApiCommand::WorldGraphSolve {
                        api_base_url: self.settings.api_base_url.clone(),
                        start: self.coord,
                        direction: self.direction,
                        clue_id: cid,
                        clue_name_fr: cname,
                    });
                }
            });
        }

        ui.add_space(6.0);

        // --- 4. Recent steps mini-history ---
        if !self.steps.is_empty() {
            card_frame().show(ui, |ui| {
                ui.label(
                    RichText::new(format!("Étapes ({})", self.steps.len()))
                        .size(11.0)
                        .strong()
                        .color(TEXT_MUTED),
                );
                ScrollArea::vertical()
                    .id_salt("steps_scroll")
                    .max_height(68.0)
                    .show(ui, |ui| {
                        for (i, s) in self.steps.iter().enumerate().rev() {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!("#{}", i + 1))
                                        .size(10.5)
                                        .color(TEXT_MUTED),
                                );
                                ui.label(
                                    RichText::new(format!("{} {}", s.direction.arrow(), s.clue_label))
                                        .size(11.0)
                                        .color(TEXT_PRIMARY),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(format!(
                                            "{} ({}m)",
                                            s.to.display_bracket(),
                                            s.distance
                                        ))
                                        .monospace()
                                        .size(10.5)
                                        .color(ACCENT_GOLD),
                                    );
                                });
                            });
                        }
                    });
            });
        }

        // --- 5. Footer sync bar ---
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let status = if self.syncing {
                "⟳ Sync DBI en cours...".to_string()
            } else if self.db.has_map_data() {
                format!(
                    "DBI : {} indices • {} maps ({})",
                    self.db.clues.len(),
                    self.db.total_map_records,
                    self.db.last_updated
                )
            } else {
                "Hors-ligne (non synchronisé)".to_string()
            };
            ui.label(RichText::new(status).size(10.0).color(TEXT_MUTED));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .add_enabled(!self.syncing, egui::Button::new(RichText::new("⟳").size(11.0)))
                    .on_hover_text("Rafraîchir les indices depuis l'API DBI (MIT)")
                    .clicked()
                {
                    self.trigger_sync();
                }
            });
        });
    }

    fn render_add_override_box(&mut self, ui: &mut egui::Ui) {
        Frame::new()
            .fill(BG_PANEL)
            .stroke(Stroke::new(1.0_f32, ACCENT_GOLD))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::same(6))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(format!(
                        "Ajouter un indice local à {}",
                        self.coord.display_bracket()
                    ))
                    .size(11.0)
                    .color(ACCENT_GOLD),
                );
                ui.add(
                    TextEdit::singleline(&mut self.override_query)
                        .desired_width(ui.available_width())
                        .hint_text("Nom de l'indice sur cette map..."),
                );
                let suggestions: Vec<(i32, String)> = self
                    .db
                    .search_all_clues(&self.override_query, 4)
                    .into_iter()
                    .map(|c| (c.id, c.name_fr.clone()))
                    .collect();

                ui.horizontal_wrapped(|ui| {
                    for (cid, cname) in suggestions {
                        if ui.small_button(&cname).clicked() {
                            let ov = UserClueOverride {
                                coord: self.coord,
                                clue_id: cid,
                                clue_name_fr: cname.clone(),
                            };
                            self.db.apply_user_override(ov);
                            save_user_overrides(&self.db.user_overrides);
                            self.override_query.clear();
                            self.show_add_override = false;
                            self.set_toast(
                                format!(
                                    "Indice « {} » enregistré en {}",
                                    cname,
                                    self.coord.display_bracket()
                                ),
                                ACCENT_EMERALD,
                            );
                        }
                    }
                });
            });
    }

    fn render_chrono_tab(&mut self, ui: &mut egui::Ui) {
        // --- 1. Big Timer & Controls ---
        card_frame().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new(format_duration(self.chrono.elapsed()))
                        .monospace()
                        .size(28.0)
                        .strong()
                        .color(if self.chrono.running {
                            ACCENT_EMERALD
                        } else {
                            TEXT_PRIMARY
                        }),
                );
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let btn_w = (ui.available_width() - 12.0) / 3.0;
                let (play_txt, play_col) = if self.chrono.running {
                    ("⏸ Pause", ACCENT_GOLD)
                } else {
                    ("▶ Start", ACCENT_EMERALD)
                };
                if ui
                    .add(
                        egui::Button::new(RichText::new(play_txt).strong().color(play_col))
                            .min_size(Vec2::new(btn_w, 28.0))
                            .fill(BG_PANEL),
                    )
                    .clicked()
                {
                    self.chrono.toggle_run();
                }

                if ui
                    .add(
                        egui::Button::new(RichText::new("💾 Sauver").color(ACCENT_BLUE))
                            .min_size(Vec2::new(btn_w, 28.0))
                            .fill(BG_PANEL),
                    )
                    .clicked()
                {
                    if let Some(rec) = self.chrono.save_current_session() {
                        self.set_toast(
                            format!(
                                "Session sauvée : {}",
                                format_kamas_short(rec.kamas_per_hour())
                            ),
                            ACCENT_EMERALD,
                        );
                    }
                }

                if ui
                    .add(
                        egui::Button::new(RichText::new("↺ Reset").color(ACCENT_RED))
                            .min_size(Vec2::new(btn_w, 28.0))
                            .fill(BG_PANEL),
                    )
                    .clicked()
                {
                    self.chrono.reset_current();
                }
            });
        });

        ui.add_space(6.0);

        // --- 2. Live KPI Card ---
        card_frame().show(ui, |ui| {
            let net = self.chrono.net_kamas();
            let kph = self.chrono.kamas_per_hour();
            ui.columns(2, |cols| {
                cols[0].vertical_centered(|ui| {
                    ui.label(RichText::new("KAMAS NET / HEURE").size(10.0).color(TEXT_MUTED));
                    ui.label(
                        RichText::new(format_kamas_short(kph))
                            .size(18.0)
                            .strong()
                            .color(if kph >= 0.0 { ACCENT_GOLD } else { ACCENT_RED }),
                    );
                });
                cols[1].vertical_centered(|ui| {
                    ui.label(RichText::new("NET SESSION").size(10.0).color(TEXT_MUTED));
                    ui.label(
                        RichText::new(format_kamas(net))
                            .size(15.0)
                            .strong()
                            .color(if net >= 0 { ACCENT_EMERALD } else { ACCENT_RED }),
                    );
                });
            });

            if self.chrono.hunts_completed > 0 {
                ui.add_space(4.0);
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "🗺 {} chasse(s) • {:.1}/h",
                            self.chrono.hunts_completed,
                            self.chrono.hunts_per_hour()
                        ))
                        .size(11.5)
                        .color(TEXT_PRIMARY),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!(
                                "Moy: {}/chasse",
                                format_kamas(self.chrono.kamas_per_hunt().round() as i64)
                            ))
                            .size(11.0)
                            .color(ACCENT_GOLD),
                        );
                    });
                });
            }
        });

        ui.add_space(6.0);

        // --- 3. Activity & Kamas Inputs ---
        card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Activité").size(11.5).color(TEXT_MUTED));
                egui::ComboBox::from_id_salt("activity_combo")
                    .selected_text(self.chrono.activity_name())
                    .width(150.0)
                    .show_ui(ui, |ui| {
                        for (idx, &act) in ACTIVITIES.iter().enumerate() {
                            ui.selectable_value(&mut self.chrono.activity_idx, idx, act);
                        }
                    });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .small_button(format!("🗺 +1 ({})", self.chrono.hunts_completed))
                        .on_hover_text("Incrémenter le compteur de chasses")
                        .clicked()
                    {
                        self.chrono.ensure_started();
                        self.chrono.hunts_completed += 1;
                    }
                });
            });

            ui.add_space(5.0);

            ui.horizontal(|ui| {
                ui.selectable_value(
                    &mut self.chrono.mode,
                    KamasInputMode::QuickGains,
                    "Gains rapides",
                );
                ui.selectable_value(
                    &mut self.chrono.mode,
                    KamasInputMode::BalanceDelta,
                    "Solde Début → Fin",
                );
            });

            ui.add_space(4.0);

            match self.chrono.mode {
                KamasInputMode::QuickGains => {
                    ui.horizontal(|ui| {
                        for (lbl, val) in [
                            ("+25kk", 25_000i64),
                            ("+50kk", 50_000),
                            ("+100kk", 100_000),
                            ("+250kk", 250_000),
                        ] {
                            if ui.small_button(lbl).clicked() {
                                self.chrono.ensure_started();
                                self.chrono.quick_gross_kamas += val;
                            }
                        }
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.add(
                            TextEdit::singleline(&mut self.chrono.quick_add_input)
                                .desired_width(140.0)
                                .hint_text("Gain (ex: 120kk, 1.2m)"),
                        );
                        if ui.button("+ Ajouter").clicked() {
                            if let Some(v) = parse_kamas(&self.chrono.quick_add_input) {
                                self.chrono.ensure_started();
                                self.chrono.quick_gross_kamas += v;
                                self.chrono.quick_add_input.clear();
                            }
                        }
                    });
                }
                KamasInputMode::BalanceDelta => {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Début").size(11.0).color(TEXT_MUTED));
                        ui.add(
                            TextEdit::singleline(&mut self.chrono.start_kamas_input)
                                .desired_width(100.0)
                                .hint_text("ex: 5.2m"),
                        );
                        ui.label(RichText::new("Fin").size(11.0).color(TEXT_MUTED));
                        ui.add(
                            TextEdit::singleline(&mut self.chrono.end_kamas_input)
                                .desired_width(100.0)
                                .hint_text("ex: 5.8m"),
                        );
                    });
                }
            }

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Coûts").size(11.0).color(TEXT_MUTED));
                ui.add(
                    TextEdit::singleline(&mut self.chrono.costs_input)
                        .desired_width(115.0)
                        .hint_text("pain/clés (15kk)"),
                );
                if ui.small_button("- Déduire").clicked() {
                    if let Some(v) = parse_kamas(&self.chrono.costs_input) {
                        self.chrono.costs_kamas += v.abs();
                        self.chrono.costs_input.clear();
                    }
                }
                if self.chrono.costs_kamas > 0 {
                    ui.label(
                        RichText::new(format!("-{}", format_kamas(self.chrono.costs_kamas)))
                            .size(10.5)
                            .color(ACCENT_RED),
                    );
                }
            });
        });

        ui.add_space(6.0);

        // --- 4. Leaderboard & History ---
        card_frame().show(ui, |ui| {
            let board = self.chrono.activity_leaderboard();
            if !board.is_empty() {
                ui.label(
                    RichText::new("🏆 Ton Top Activités (Draconiros)")
                        .size(11.5)
                        .strong()
                        .color(ACCENT_GOLD),
                );
                for (act, kph, _secs, count) in board.iter().take(4) {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("{} ({}x)", act, count))
                                .size(11.0)
                                .color(TEXT_PRIMARY),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format_kamas_short(*kph))
                                    .strong()
                                    .size(11.5)
                                    .color(ACCENT_EMERALD),
                            );
                        });
                    });
                }
                ui.separator();
            }

            ui.label(
                RichText::new(format!("Historique ({})", self.chrono.history.len()))
                    .size(11.0)
                    .color(TEXT_MUTED),
            );
            let mut to_delete = None;
            ScrollArea::vertical()
                .id_salt("chrono_history_scroll")
                .max_height(115.0)
                .show(ui, |ui| {
                    if self.chrono.history.is_empty() {
                        ui.label(
                            RichText::new("Aucune session enregistrée. Lance le chrono puis clique « Sauver ».")
                                .size(11.0)
                                .color(TEXT_MUTED),
                        );
                    }
                    for s in &self.chrono.history {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "{} • {}",
                                    s.activity,
                                    format_duration(Duration::from_secs(s.duration_secs))
                                ))
                                .size(11.0)
                                .color(TEXT_PRIMARY),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.small_button("✕").clicked() {
                                    to_delete = Some(s.id);
                                }
                                ui.label(
                                    RichText::new(format_kamas_short(s.kamas_per_hour()))
                                        .size(11.0)
                                        .color(ACCENT_GOLD),
                                );
                            });
                        });
                    }
                });
            if let Some(id) = to_delete {
                self.chrono.delete_session(id);
            }
        });
    }

    fn render_settings_tab(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        let mut changed = false;
        card_frame().show(ui, |ui| {
            ui.label(
                RichText::new("⚙ Paramètres Overlay")
                    .strong()
                    .color(ACCENT_GOLD),
            );
            ui.add_space(4.0);

            if ui
                .checkbox(&mut self.settings.always_on_top, "Toujours au premier plan (Pin)")
                .changed()
            {
                let level = if self.settings.always_on_top {
                    WindowLevel::AlwaysOnTop
                } else {
                    WindowLevel::Normal
                };
                ctx.send_viewport_cmd(ViewportCommand::WindowLevel(level));
                changed = true;
            }
            if ui
                .checkbox(
                    &mut self.settings.auto_copy_travel,
                    "Copier automatiquement /travel X,Y au clic",
                )
                .changed()
            {
                changed = true;
            }
            if ui
                .checkbox(
                    &mut self.settings.live_worldgraph_check,
                    "Activer le secours live WorldGraph DBI",
                )
                .changed()
            {
                changed = true;
            }

            ui.add_space(6.0);
            ui.label(RichText::new("URL API DBI (open-source MIT)").size(11.0).color(TEXT_MUTED));
            if ui
                .add(
                    TextEdit::singleline(&mut self.settings.api_base_url)
                        .desired_width(ui.available_width()),
                )
                .changed()
            {
                changed = true;
            }

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(!self.syncing, egui::Button::new("⟳ Sync DBI maintenant"))
                    .clicked()
                {
                    self.trigger_sync();
                }
                if ui.button("⇥ Ancrer droite").clicked() {
                    self.dock_window(ctx, true);
                }
            });
        });

        ui.add_space(6.0);

        // Local JSON import
        card_frame().show(ui, |ui| {
            ui.label(
                RichText::new("📂 Importer un fichier clues export JSON local")
                    .strong()
                    .size(11.5)
                    .color(TEXT_PRIMARY),
            );
            ui.add(
                TextEdit::singleline(&mut self.import_path_input)
                    .desired_width(ui.available_width())
                    .hint_text("Chemin vers clues_export.json..."),
            );
            if ui.button("Importer JSON").clicked() {
                let p = self.import_path_input.trim().to_string();
                match fs::read_to_string(&p)
                    .ok()
                    .and_then(|s| serde_json::from_str::<DbiExportFile>(&s).ok())
                {
                    Some(export) => {
                        let _ = fs::copy(&p, storage::clues_cache_path());
                        let ov = self.db.user_overrides.clone();
                        self.db = ClueDatabase::from_dbi_export(export, "Import JSON local", ov);
                        self.set_toast(
                            format!(
                                "Import réussi : {} indices / {} maps",
                                self.db.clues.len(),
                                self.db.total_map_records
                            ),
                            ACCENT_EMERALD,
                        );
                    }
                    None => {
                        self.set_toast("Fichier JSON introuvable ou format invalide", ACCENT_RED);
                    }
                }
            }
        });

        ui.add_space(6.0);

        card_frame().show(ui, |ui| {
            ui.label(RichText::new("⌨ Raccourcis clavier").strong().size(11.5).color(ACCENT_GOLD));
            ui.label(RichText::new("• Alt + Flèches : changer de direction + focus recherche").size(11.0).color(TEXT_MUTED));
            ui.label(RichText::new("• Entrée : valider le 1er indice + copier /travel").size(11.0).color(TEXT_MUTED));
            ui.label(RichText::new("• Ctrl + Z : annuler la dernière étape").size(11.0).color(TEXT_MUTED));
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!(
                    "Cache local : {}",
                    storage::data_dir().display()
                ))
                .size(10.0)
                .color(TEXT_MUTED),
            );
            ui.label(
                RichText::new(format!("Source active : {}", self.db.source_label))
                    .size(10.0)
                    .color(TEXT_MUTED),
            );
            ui.label(
                RichText::new("Données communautaires : Dofus Batteries Included (DBI API, licence MIT). 100% passif, zéro lecture mémoire/paquets.")
                    .size(10.0)
                    .color(TEXT_MUTED),
            );
        });

        if changed {
            storage::save_settings(&self.settings);
        }
    }
}

impl eframe::App for DracoHuntApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.process_api_events();
        self.handle_shortcuts(ctx);

        // Snap to right edge automatically on first frame if monitor size is known
        if !self.did_initial_dock {
            if ctx.input(|i| i.viewport().monitor_size).is_some() {
                self.dock_window(ctx, true);
                self.did_initial_dock = true;
            }
        }

        // Keep timer ticking smoothly when running
        if self.chrono.running || self.syncing || self.wg_pending {
            ctx.request_repaint_after(Duration::from_millis(250));
        }

        // Expire toast after 3.2s
        if let Some((_, _, t)) = &self.toast {
            if t.elapsed() > Duration::from_secs_f32(3.2) {
                self.toast = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(300));
            }
        }

        let outer_frame = Frame::new()
            .fill(BG_BASE)
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::same(0));

        egui::CentralPanel::default()
            .frame(outer_frame)
            .show(ctx, |ui| {
                self.render_titlebar(ctx, ui);

                Frame::new()
                    .inner_margin(Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        if self.compact_mode {
                            self.render_compact_bar(ui);
                        } else {
                            self.render_tabs(ui);
                            ui.add_space(6.0);

                            // Toast banner if active
                            if let Some((msg, col, _)) = &self.toast {
                                Frame::new()
                                    .fill(BG_PANEL)
                                    .stroke(Stroke::new(1.0_f32, *col))
                                    .corner_radius(CornerRadius::same(5))
                                    .inner_margin(Margin::symmetric(8, 4))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(RichText::new(msg).size(11.0).color(*col));
                                    });
                                ui.add_space(5.0);
                            }

                            match self.tab {
                                ActiveTab::TreasureHunt => self.render_treasure_hunt(ui),
                                ActiveTab::ChronoKamas => self.render_chrono_tab(ui),
                                ActiveTab::Settings => self.render_settings_tab(ctx, ui),
                            }
                        }
                    });

                // Subtle bottom-right resize handle for frameless window
                if !self.compact_mode {
                    let screen = ui.max_rect();
                    let grip = egui::Rect::from_min_max(
                        Pos2::new(screen.max.x - 14.0, screen.max.y - 14.0),
                        screen.max,
                    );
                    let resp = ui.interact(grip, ui.id().with("resize_se"), egui::Sense::drag());
                    if resp.hovered() {
                        ctx.set_cursor_icon(egui::CursorIcon::ResizeNwSe);
                    }
                    if resp.drag_started() {
                        ctx.send_viewport_cmd(ViewportCommand::BeginResize(
                            egui::ResizeDirection::SouthEast,
                        ));
                    }
                    ui.painter().line_segment(
                        [
                            Pos2::new(screen.max.x - 9.0, screen.max.y - 3.0),
                            Pos2::new(screen.max.x - 3.0, screen.max.y - 9.0),
                        ],
                        Stroke::new(1.2_f32, BORDER_SUBTLE),
                    );
                }
            });
    }
}

fn card_frame() -> Frame {
    Frame::new()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(7))
        .inner_margin(Margin::same(8))
}

fn icon_btn(
    ui: &mut egui::Ui,
    icon: &str,
    tooltip: &str,
    color: Option<Color32>,
    active: bool,
) -> egui::Response {
    let btn = egui::Button::new(
        RichText::new(icon)
            .size(12.0)
            .color(color.unwrap_or(TEXT_PRIMARY)),
    )
    .min_size(Vec2::new(24.0, 22.0))
    .fill(if active { BG_CARD_HOVER } else { Color32::TRANSPARENT })
    .stroke(Stroke::NONE)
    .corner_radius(CornerRadius::same(4));
    ui.add(btn).on_hover_text(tooltip)
}

fn tab_pill(ui: &mut egui::Ui, label: &str, active: bool, width: f32) -> egui::Response {
    let btn = egui::Button::new(
        RichText::new(label)
            .strong()
            .size(12.0)
            .color(if active { ACCENT_GOLD } else { TEXT_MUTED }),
    )
    .min_size(Vec2::new(width, 26.0))
    .fill(if active { BG_CARD } else { BG_PANEL })
    .stroke(if active {
        Stroke::new(1.0_f32, ACCENT_GOLD)
    } else {
        Stroke::new(1.0_f32, BORDER_SUBTLE)
    })
    .corner_radius(CornerRadius::same(6));
    ui.add(btn)
}

fn ctx_cursor_pointer(ui: &egui::Ui) {
    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
}

fn apply_dark_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = BG_BASE;
    visuals.panel_fill = BG_BASE;
    visuals.extreme_bg_color = BG_PANEL;
    visuals.widgets.noninteractive.bg_fill = BG_PANEL;
    visuals.widgets.inactive.bg_fill = BG_PANEL;
    visuals.widgets.hovered.bg_fill = BG_CARD_HOVER;
    visuals.widgets.active.bg_fill = Color32::from_rgb(54, 62, 82);
    visuals.selection.bg_fill = Color32::from_rgb(58, 120, 96);
    visuals.override_text_color = Some(TEXT_PRIMARY);
    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.text_styles.insert(
        egui::TextStyle::Body,
        FontId::proportional(12.5),
    );
    style.text_styles.insert(
        egui::TextStyle::Button,
        FontId::proportional(12.0),
    );
    ctx.set_style(style);
}

fn load_cached_db(overrides: Vec<UserClueOverride>) -> ClueDatabase {
    let path = storage::clues_cache_path();
    if let Ok(content) = fs::read_to_string(&path) {
        if let Ok(export) = serde_json::from_str::<DbiExportFile>(&content) {
            return ClueDatabase::from_dbi_export(export, "Cache local DBI (MIT)", overrides);
        }
    }
    let mut db = ClueDatabase::bootstrap();
    for ov in overrides {
        db.apply_user_override(ov);
    }
    db
}

fn load_user_overrides() -> Vec<UserClueOverride> {
    let path = storage::custom_clues_path();
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_user_overrides(overrides: &[UserClueOverride]) {
    let path = storage::custom_clues_path();
    if let Ok(json) = serde_json::to_string_pretty(overrides) {
        let _ = fs::write(path, json);
    }
}
