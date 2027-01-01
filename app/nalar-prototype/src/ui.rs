//! egui widget layer.  It emits intents; it does not perform host I/O or reduce state itself.

use egui::{
    Align2, Color32, Context, FontId, Id, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui,
    UiBuilder, Vec2, WidgetInfo, pos2, vec2,
};
#[cfg(not(target_os = "windows"))]
use egui::{ViewportBuilder, ViewportClass, ViewportId};

use crate::model::{
    AppState, CHART_POINTS, COLUMN_WIDTH, Cell, DialogKind, GridViewport, Intent, Locale,
    ROW_HEIGHT, RendererPreference, cell_text, chart_points, notice_text, tr, visible_range,
};
use crate::system::{Rgba, best_foreground};

#[derive(Clone, Debug, Default)]
pub struct UiDiagnostics {
    pub adapter: String,
    pub frame_count: u64,
    pub idle_frame_count: u64,
    pub last_callback_ms: f64,
    pub visible_cells: u64,
    pub repaint_causes: String,
    pub host_reports: Vec<String>,
}

fn t(locale: Locale, indonesian: &'static str, english: &'static str) -> &'static str {
    match locale {
        Locale::Id => indonesian,
        Locale::En => english,
    }
}

fn accent_color(state: &AppState) -> Color32 {
    Color32::from_rgb(state.accent[0], state.accent[1], state.accent[2])
}

fn rgba_color(color: Rgba) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r, color.g, color.b, color.a)
}

/// Custom painters must use the same complete pair as the host decision. In particular, never
/// paint a literal white/custom foreground over a system highlight background.
fn selection_colors(state: &AppState) -> (Color32, Color32) {
    if let Some(application) = &state.accent_application {
        return (
            rgba_color(application.selection_background),
            rgba_color(application.selection_foreground),
        );
    }
    let candidate = Rgba::rgb(state.accent[0], state.accent[1], state.accent[2]);
    (
        rgba_color(candidate),
        rgba_color(best_foreground(candidate)),
    )
}

fn contrast_theme(state: &AppState) -> bool {
    state
        .accent_application
        .as_ref()
        .is_some_and(|application| application.contrast_theme)
}

/// Builds the complete prototype UI.  The caller applies the returned intents in order.
pub fn show(
    root: &mut Ui,
    state: &AppState,
    diagnostics: &UiDiagnostics,
    intents: &mut Vec<Intent>,
) -> u64 {
    let ctx = root.ctx().clone();
    // AccessKit is needed for both the native adapter and egui_kittest's synthetic queries.
    ctx.enable_accesskit();
    let mut visible_cells = 0;
    show_menu(root, state, intents);
    show_controls(root, state, intents);
    egui::CentralPanel::default().show(root, |ui| {
        show_status(ui, state, diagnostics);
        show_document_drop(ui, &ctx, state, intents);
        ui.add_space(6.0);
        let available = ui.available_size();
        let grid_size = vec2(
            (available.x * 0.68).max(280.0),
            (available.y - 12.0).max(220.0),
        );
        let grid_position = ui.next_widget_position();
        let grid_rect = Rect::from_min_size(grid_position, grid_size);
        let grid_response = ui.allocate_rect(grid_rect, Sense::click_and_drag());
        visible_cells = show_grid(ui, &ctx, state, grid_response, intents);
        let chart_position = ui.next_widget_position();
        let chart_size = vec2((available.x - grid_size.x - 12.0).max(180.0), grid_size.y);
        let chart_rect = Rect::from_min_size(chart_position, chart_size);
        let chart_response = ui.allocate_rect(chart_rect, Sense::hover());
        show_chart(ui, state, chart_rect, chart_response);
        ui.add_space(4.0);
        ui.label(format!(
            "{} · {} · {:?}",
            t(state.locale, "Sel terlihat", "Visible cells"),
            visible_cells,
            state.viewport
        ));
    });
    show_dialog(&ctx, state, intents);
    show_second_window(&ctx, state, intents);
    visible_cells
}

fn show_menu(root: &mut Ui, state: &AppState, intents: &mut Vec<Intent>) {
    egui::Panel::top("nalar-menu").show(root, |ui| {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button(t(state.locale, "Berkas", "File"), |ui| {
                if ui.button(tr(state.locale, "open")).clicked() {
                    intents.push(Intent::OpenFileDialog);
                }
                if ui.button(tr(state.locale, "copy")).clicked() {
                    intents.push(Intent::CopyVisible);
                }
                if ui.button(tr(state.locale, "svg")).clicked() {
                    intents.push(Intent::ExportSvg);
                }
                if ui.button(tr(state.locale, "png")).clicked() {
                    intents.push(Intent::ExportPng);
                }
            });
            ui.menu_button(t(state.locale, "Tampilan", "View"), |ui| {
                if ui.button(tr(state.locale, "theme")).clicked() {
                    intents.push(Intent::ToggleTheme);
                }
                if ui.button(tr(state.locale, "second")).clicked() {
                    intents.push(if state.second_window {
                        Intent::CloseSecondWindow
                    } else {
                        Intent::OpenSecondWindow
                    });
                }
            });
            ui.menu_button(t(state.locale, "Bantuan", "Help"), |ui| {
                if ui.button(tr(state.locale, "about")).clicked() {
                    intents.push(Intent::OpenDialog(DialogKind::About));
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(tr(state.locale, "title"));
            });
        });
    });
}

fn show_controls(root: &mut Ui, state: &AppState, intents: &mut Vec<Intent>) {
    egui::Panel::top("nalar-controls").show(root, |ui| {
        ui.horizontal_wrapped(|ui| {
            if ui.button(t(state.locale, "EN / ID", "ID / EN")).clicked() {
                intents.push(Intent::SetLocale(state.locale.toggle()));
            }
            let mut query = state.query.clone();
            let query_response = ui.add(
                egui::TextEdit::singleline(&mut query)
                    .hint_text(tr(state.locale, "search"))
                    .desired_width(170.0),
            );
            let query_response = query_response.accessible_name(tr(state.locale, "search"));
            if query_response.changed() {
                intents.push(Intent::SetQuery(query));
            }
            if !state.ime_preedit.is_empty() {
                ui.label(format!("IME: {}", state.ime_preedit));
            }
            if ui.button(tr(state.locale, "copy")).clicked() {
                intents.push(Intent::CopyVisible);
            }
            if ui.button(tr(state.locale, "open")).clicked() {
                intents.push(Intent::OpenFileDialog);
            }
            if ui.button(tr(state.locale, "theme")).clicked() {
                intents.push(Intent::ToggleTheme);
            }
            let mut font_scale = state.font_scale;
            if ui
                .add(egui::Slider::new(&mut font_scale, 0.75..=2.5).text(tr(state.locale, "font")))
                .changed()
            {
                intents.push(Intent::SetFontScale(font_scale));
            }
            ui.label(tr(state.locale, "renderer"));
            egui::ComboBox::from_id_salt("renderer-preference")
                .selected_text(state.renderer.as_str())
                .show_ui(ui, |ui| {
                    for renderer in [
                        RendererPreference::Auto,
                        RendererPreference::Dx12,
                        RendererPreference::Vulkan,
                        RendererPreference::Software,
                    ] {
                        if ui
                            .selectable_label(state.renderer == renderer, renderer.as_str())
                            .clicked()
                        {
                            intents.push(Intent::SetRenderer(renderer));
                        }
                    }
                });
            for (label, accent) in [
                ("A", [35, 118, 171]),
                ("B", [164, 56, 75]),
                ("C", [35, 130, 92]),
            ] {
                if ui.button(label).clicked() {
                    intents.push(Intent::SetAccent(accent));
                }
            }
            if ui.button(tr(state.locale, "second")).clicked() {
                intents.push(if state.second_window {
                    Intent::CloseSecondWindow
                } else {
                    Intent::OpenSecondWindow
                });
            }
        });
    });
}

fn show_status(ui: &mut Ui, state: &AppState, diagnostics: &UiDiagnostics) {
    let label = t(state.locale, "Status aplikasi", "Application status");
    let status = ui.scope_builder(
        UiBuilder::new()
            .accessibility_role(Role::Status)
            .accessibility_label(label),
        |ui| {
            ui.label(notice_text(state));
        },
    );
    // A hover-only scope does not fill AccessKit bounds automatically. Publish its real rect so
    // UIA clients can locate the live region instead of receiving an empty 0×0 bounding box.
    status
        .response
        .widget_info(|| WidgetInfo::labeled(Role::Status, true, label));
    ui.ctx().accesskit_node_builder(status.response.id, |node| {
        node.set_live(egui::accesskit::Live::Polite);
        node.set_live_atomic();
    });
    ui.horizontal_wrapped(|ui| {
        ui.monospace(format!(
            "{} · {} · {:.2} ms · {} {}",
            t(state.locale, "Adapter", "Adapter"),
            if diagnostics.adapter.is_empty() {
                "pending"
            } else {
                &diagnostics.adapter
            },
            diagnostics.last_callback_ms,
            diagnostics.frame_count,
            t(
                state.locale,
                "callback UI (bukan FPS GPU)",
                "UI callbacks (not GPU FPS)"
            )
        ));
        if diagnostics.idle_frame_count != 0 {
            ui.label(format!("idle callbacks: {}", diagnostics.idle_frame_count));
        }
    });
    if !diagnostics.repaint_causes.is_empty() {
        ui.small(format!("repaint: {}", diagnostics.repaint_causes));
    }
    for report in diagnostics.host_reports.iter().rev().take(3) {
        ui.small(report);
    }
}

fn show_document_drop(ui: &mut Ui, ctx: &Context, state: &AppState, intents: &mut Vec<Intent>) {
    let (dropped, hovered) = ctx.input(|input| {
        (
            input
                .raw
                .dropped_files
                .iter()
                .map(|file| file.path().to_path_buf())
                .collect::<Vec<_>>(),
            input.raw.hovered_files.len(),
        )
    });
    if hovered != 0 {
        ui.label(t(
            state.locale,
            "Lepaskan berkas UTF-8 di sini",
            "Drop a UTF-8 file here",
        ));
    }
    for path in dropped {
        // The widget layer only forwards the path. Metadata, size limits, and bytes are handled by
        // HostServices on the worker; reading DroppedFile::bytes here would block the UI thread.
        intents.push(Intent::DropFile(path));
    }
    if let Some(document) = &state.document {
        ui.horizontal(|ui| {
            ui.label(t(state.locale, "Dokumen", "Document"));
            ui.monospace(&document.name);
            ui.small(format!("{} bytes", document.text.len()));
        });
    }
}

#[allow(clippy::too_many_lines)]
fn show_grid(
    ui: &mut Ui,
    ctx: &Context,
    state: &AppState,
    outer_response: Response,
    intents: &mut Vec<Intent>,
) -> u64 {
    let outer = outer_response.rect;
    let header = 26.0;
    let content = Rect::from_min_max(outer.min + vec2(header, header), outer.max);
    if content.width() <= 0.0 || content.height() <= 0.0 {
        return 0;
    }
    let viewport = GridViewport {
        width: f64::from(content.width()),
        height: f64::from(content.height()),
        ..state.viewport
    };
    if viewport != state.viewport {
        intents.push(Intent::SetViewport(viewport));
    }
    let range = visible_range(viewport);
    let zoom = f64::from(viewport.zoom);
    let row_height = ROW_HEIGHT * zoom;
    let column_width = COLUMN_WIDTH * zoom;
    let (selection_background, selection_foreground) = selection_colors(state);
    let text_color = ui.visuals().text_color();
    let faint = ui.visuals().faint_bg_color;
    let painter = ui.painter().with_clip_rect(outer);
    painter.rect_filled(outer, 0.0, ui.visuals().extreme_bg_color);
    outer_response.widget_info(|| WidgetInfo::labeled(Role::Table, true, tr(state.locale, "grid")));

    let pointer_over = ctx.input(|input| {
        input
            .pointer
            .hover_pos()
            .is_some_and(|position| outer.contains(position))
    });
    if pointer_over {
        let scroll = ctx.input(|input| input.smooth_scroll_delta());
        if scroll != Vec2::ZERO {
            intents.push(Intent::ScrollBy {
                x: -f64::from(scroll.x) * 32.0,
                y: -f64::from(scroll.y) * 32.0,
            });
            ctx.input_mut(|input| input.smooth_scroll_delta = Vec2::ZERO);
        }
        let zoom_delta = ctx.input(|input| input.zoom_delta());
        if (zoom_delta - 1.0).abs() > f32::EPSILON {
            intents.push(Intent::ZoomBy(zoom_delta));
        }
        let drag = ctx.input(|input| {
            (input.pointer.is_decidedly_dragging() && input.pointer.any_down())
                .then(|| input.pointer.delta())
        });
        if let Some(delta) = drag
            && delta != Vec2::ZERO
        {
            intents.push(Intent::ScrollBy {
                x: -f64::from(delta.x),
                y: -f64::from(delta.y),
            });
        }
    }

    // Fixed headers are separate widgets; only visible header labels are created.
    let corner = Rect::from_min_size(outer.min, vec2(header, header));
    painter.rect_filled(corner, 0.0, faint);
    for col in range.first_col..range.end_col {
        let x = content.min.x + (col as f64 * column_width - viewport.offset_x) as f32;
        let rect = Rect::from_min_size(pos2(x, outer.min.y), vec2(column_width as f32, header));
        if !rect.intersects(outer) {
            continue;
        }
        painter.rect_filled(rect, 0.0, faint);
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            format!("C{}", col + 1),
            FontId::monospace(11.0 * state.font_scale),
            text_color,
        );
        let response = ui.interact(rect, Id::unique(("column-header", col)), Sense::click());
        response
            .widget_info(|| WidgetInfo::labeled(Role::ColumnHeader, true, format!("C{}", col + 1)));
        if response.clicked() {
            intents.push(Intent::SelectCell(Cell {
                row: range.first_row,
                col,
            }));
        }
    }

    let mut focused_cell = None;
    let mut grid_has_focus = outer_response.has_focus();
    for row in range.first_row..range.end_row {
        let y = content.min.y + (row as f64 * row_height - viewport.offset_y) as f32;
        let row_rect = Rect::from_min_size(
            pos2(content.min.x, y),
            vec2(content.width(), row_height as f32),
        );
        if !row_rect.intersects(content) {
            continue;
        }
        let row_header = Rect::from_min_size(pos2(outer.min.x, y), vec2(header, row_height as f32));
        painter.rect_filled(row_header, 0.0, faint);
        painter.text(
            row_header.center(),
            Align2::CENTER_CENTER,
            format!("R{}", row + 1),
            FontId::monospace(10.0 * state.font_scale),
            text_color,
        );
        let row_header_response =
            ui.interact(row_header, Id::unique(("row-header", row)), Sense::click());
        row_header_response
            .widget_info(|| WidgetInfo::labeled(Role::RowHeader, true, format!("R{}", row + 1)));
        if row_header_response.clicked() {
            intents.push(Intent::SelectCell(Cell {
                row,
                col: range.first_col,
            }));
        }
        let row_response = ui.interact(row_rect, Id::unique(("row", row)), Sense::hover());
        row_response.widget_info(|| WidgetInfo::labeled(Role::Row, true, format!("R{}", row + 1)));

        for col in range.first_col..range.end_col {
            let x = content.min.x + (col as f64 * column_width - viewport.offset_x) as f32;
            let rect =
                Rect::from_min_size(pos2(x, y), vec2(column_width as f32, row_height as f32));
            if !rect.intersects(content) {
                continue;
            }
            let cell = Cell { row, col };
            let selected = state.selected == Some(cell);
            let cell_painter = ui.painter().with_clip_rect(content);
            cell_painter.rect_filled(
                rect,
                0.0,
                if selected {
                    selection_background
                } else {
                    Color32::TRANSPARENT
                },
            );
            let cell_stroke = if selected {
                ui.visuals().selection.stroke
            } else {
                ui.visuals().widgets.noninteractive.bg_stroke
            };
            cell_painter.rect_stroke(rect, 0.0, cell_stroke, StrokeKind::Inside);
            let value = cell_text(cell, state.locale);
            cell_painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                &value,
                FontId::monospace(12.0 * state.font_scale),
                if selected {
                    selection_foreground
                } else {
                    text_color
                },
            );
            let response = ui.interact(rect, Id::unique(("cell", row, col)), Sense::click());
            let label = format!("R{}C{} {value}", row + 1, col + 1);
            response.widget_info(|| WidgetInfo::labeled(Role::GridCell, true, label.clone()));
            if response.clicked() || response.gained_focus() {
                intents.push(Intent::SelectCell(cell));
            }
            if response.has_focus() {
                focused_cell = Some(cell);
                grid_has_focus = true;
            }
        }
    }

    if grid_has_focus {
        let direction = ctx.input(|input| {
            if input.key_pressed(egui::Key::ArrowDown) {
                Some((1_i64, 0_i64))
            } else if input.key_pressed(egui::Key::ArrowUp) {
                Some((-1_i64, 0_i64))
            } else if input.key_pressed(egui::Key::ArrowRight) {
                Some((0_i64, 1_i64))
            } else if input.key_pressed(egui::Key::ArrowLeft) {
                Some((0_i64, -1_i64))
            } else {
                None
            }
        });
        if let (Some((row_delta, col_delta)), Some(cell)) =
            (direction, focused_cell.or(state.selected))
        {
            let row =
                (cell.row as i64 + row_delta).clamp(0, crate::model::GRID_ROWS as i64 - 1) as u64;
            let col =
                (cell.col as i64 + col_delta).clamp(0, crate::model::GRID_COLS as i64 - 1) as u64;
            intents.push(Intent::SelectCell(Cell { row, col }));
        }
    }
    if !range.complete {
        painter.text(
            outer.center(),
            Align2::CENTER_CENTER,
            t(
                state.locale,
                "Budget node terlampaui",
                "Node budget exceeded",
            ),
            FontId::proportional(14.0),
            ui.visuals().error_fg_color,
        );
    }
    range.cell_count()
}

fn show_chart(ui: &mut Ui, state: &AppState, rect: Rect, response: Response) {
    let painter = ui.painter().with_clip_rect(rect);
    // Contrast themes use system foreground roles for custom chart strokes. The fixed red curve is
    // only an ordinary-theme probe; it must not be mixed into a system contrast surface.
    let contrast = contrast_theme(state);
    let chart_color = if contrast {
        ui.visuals().widgets.noninteractive.fg_stroke.color
    } else {
        accent_color(state)
    };
    let curve_color = if contrast {
        chart_color
    } else {
        Color32::from_rgb(196, 61, 75)
    };
    let chart_stroke = Stroke::new(if contrast { 2.0 } else { 1.0 }, chart_color);
    painter.rect_filled(rect, 4.0, ui.visuals().faint_bg_color);
    painter.rect_stroke(rect, 4.0, chart_stroke, StrokeKind::Inside);
    response.widget_info(|| WidgetInfo::labeled(Role::Image, true, tr(state.locale, "chart")));
    let title_pos = rect.min + vec2(10.0, 18.0);
    painter.text(
        title_pos,
        Align2::LEFT_TOP,
        tr(state.locale, "chart"),
        FontId::proportional(14.0 * state.font_scale),
        ui.visuals().text_color(),
    );
    let plot = Rect::from_min_max(rect.min + vec2(12.0, 38.0), rect.max - vec2(12.0, 12.0));
    if plot.width() <= 0.0 || plot.height() <= 0.0 {
        return;
    }
    let points = chart_points(CHART_POINTS)
        .iter()
        .map(|point| {
            pos2(
                plot.min.x + point.x as f32 * plot.width(),
                plot.min.y + (1.0 - point.y) as f32 * plot.height(),
            )
        })
        .collect::<Vec<_>>();
    painter.line(points, chart_stroke);
    // A real cubic Bezier shape exercises vector path tessellation in the same rendered frame.
    let curve = egui::epaint::CubicBezierShape::from_points_stroke(
        [
            plot.left_bottom(),
            plot.left_top() + vec2(plot.width() * 0.25, 0.0),
            plot.right_top() - vec2(plot.width() * 0.25, 0.0),
            plot.right_bottom(),
        ],
        false,
        Color32::TRANSPARENT,
        Stroke::new(if contrast { 2.0 } else { 1.5 }, curve_color),
    );
    painter.add(curve);
}

fn show_dialog(ctx: &Context, state: &AppState, intents: &mut Vec<Intent>) {
    let Some(dialog) = state.dialog else {
        return;
    };
    let title = match dialog {
        DialogKind::About => tr(state.locale, "about"),
        DialogKind::File => tr(state.locale, "open"),
    };
    let mut open = true;
    egui::Window::new(title)
        .open(&mut open)
        .resizable(false)
        .show(ctx, |ui| {
            ui.scope_builder(
                UiBuilder::new()
                    .accessibility_role(Role::Dialog)
                    .accessibility_label(title),
                |ui| match dialog {
                    DialogKind::About => {
                        ui.label("eframe 0.38.1 / egui 0.38.1 / wgpu 30.0.2");
                        ui.label(t(
                            state.locale,
                            "Prototipe kandidat; bukan persetujuan G1–G12.",
                            "Candidate prototype; not G1–G12 approval.",
                        ));
                        ui.label(t(
                            state.locale,
                            "Dialog native, HTML clipboard, UIA klien, DPI hidup, dan kinerja masih terbuka.",
                            "Native dialogs, HTML clipboard, Rust UIA client, live DPI, and performance remain open.",
                        ));
                    }
                    DialogKind::File => {
                        ui.label(t(
                            state.locale,
                            "Dialog native belum tersedia pada host ini. Letakkan berkas UTF-8 pada jendela.",
                            "Native dialog is unavailable in this host. Drop a UTF-8 file on the window.",
                        ));
                    }
                },
            );
            if ui.button(t(state.locale, "Tutup", "Close")).clicked() {
                intents.push(Intent::CloseDialog);
            }
        });
    if !open {
        intents.push(Intent::CloseDialog);
    }
}

#[cfg(not(target_os = "windows"))]
fn show_second_window(ctx: &Context, state: &AppState, intents: &mut Vec<Intent>) {
    if !state.second_window {
        return;
    }
    let viewport_id = ViewportId::from_hash_of("nalar-prototype-second-window");
    let title = t(
        state.locale,
        "Nalar — jendela kedua",
        "Nalar — second window",
    )
    .to_owned();
    let locale = state.locale;
    ctx.show_viewport_immediate(
        viewport_id,
        ViewportBuilder::default()
            .with_title(title.clone())
            .with_decorations(true)
            .with_inner_size(vec2(420.0, 260.0))
            .with_min_inner_size(vec2(280.0, 180.0)),
        |ui, class| {
            ui.heading(&title);
            let class_name = match class {
                ViewportClass::Root => "root",
                ViewportClass::Deferred => "deferred",
                ViewportClass::Immediate => "immediate",
                ViewportClass::EmbeddedWindow => "embedded",
            };
            ui.label(format!("ViewportClass: {class_name}"));
            ui.label(t(
                locale,
                "Feasibilitas jendela kedua; Snap Layouts dan state native belum diverifikasi.",
                "Second-window feasibility; Snap Layouts and native window state are unverified.",
            ));
            if ui.button(t(locale, "Tutup", "Close")).clicked() {
                intents.push(Intent::CloseSecondWindow);
            }
            if ui.ctx().input(|input| input.viewport().close_requested()) {
                intents.push(Intent::CloseSecondWindow);
            }
        },
    );
}

#[cfg(target_os = "windows")]
fn show_second_window(_ctx: &Context, _state: &AppState, _intents: &mut Vec<Intent>) {
    // Windows uses the native host worker because eframe 0.38.1 initializes AccessKit only for
    // the root viewport. Keeping an egui child viewport here too would create a second, unreadable
    // window with the same title and make native UIA evidence ambiguous.
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{AppState, GridRange};
    use egui_kittest::{
        Harness,
        kittest::{NodeT, Queryable},
    };

    #[derive(Debug)]
    struct PanicReadFile(std::path::PathBuf);

    impl egui::DroppedFile for PanicReadFile {
        fn path(&self) -> &std::path::Path {
            &self.0
        }

        fn bytes(&self) -> Result<Vec<u8>, String> {
            panic!("the UI thread must not read dropped-file bytes")
        }
    }

    #[test]
    fn synthetic_accesskit_names_roles_and_live_region_are_queryable() {
        let state = AppState::default();
        let mut harness = Harness::new_ui(|ui| {
            let mut intents = Vec::new();
            let diagnostics = UiDiagnostics::default();
            // Use the same status/grid building blocks without a native window.
            show_status(ui, &state, &diagnostics);
            let rect = Rect::from_min_size(pos2(0.0, 40.0), vec2(700.0, 400.0));
            let response = ui.allocate_rect(rect, Sense::click_and_drag());
            let ctx = ui.ctx().clone();
            show_grid(ui, &ctx, &state, response, &mut intents);
        });
        harness.run();
        harness.get_by_role(Role::Table);
        harness.get_by_role_and_label(Role::GridCell, "R1C1 1");
        harness.get_by_role(Role::Status);
        let status = harness.get_by_role(Role::Status);
        assert_eq!(
            status.accesskit_node().live(),
            egui::accesskit::Live::Polite
        );
        assert!(status.accesskit_node().is_live_atomic());
        let bounds = status
            .accesskit_node()
            .raw_bounds()
            .expect("status live region must expose its real bounds");
        assert!(bounds.x1 > bounds.x0 && bounds.y1 > bounds.y0);
    }

    #[test]
    fn drop_ui_emits_a_path_without_reading_file_bytes() {
        let path = std::env::temp_dir().join("nalar-ui-must-not-read.txt");
        let ctx = Context::default();
        let state = AppState::default();
        let mut intents = Vec::new();
        let mut input = egui::RawInput::default();
        input
            .dropped_files
            .push(std::sync::Arc::new(PanicReadFile(path.clone())));
        let mut output = ctx.run_ui(input, |ui| {
            show_document_drop(ui, &ctx, &state, &mut intents);
        });
        output.textures_delta.clear();
        assert_eq!(intents, vec![Intent::DropFile(path)]);
    }

    #[test]
    fn visible_range_used_by_widget_test_stays_bounded() {
        let range = GridRange {
            first_row: 0,
            end_row: 2,
            first_col: 0,
            end_col: 2,
            complete: true,
        };
        assert_eq!(range.cell_count(), 4);
    }
}
