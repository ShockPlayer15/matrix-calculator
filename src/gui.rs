use crate::matrix::Matrix;
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Frame, Layout, Margin, Pos2, RichText, Stroke,
    TextEdit, Vec2,
};
use std::sync::Arc;
use std::time::{Duration, Instant};

const MIN_DIM: usize = 1;
const MAX_DIM: usize = 8;

/// Matrix operation selected in the desktop GUI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Add,
    Sub,
    Mul,
    Scale,
    Transpose,
}

impl Operation {
    pub fn label(self) -> &'static str {
        match self {
            Operation::Add => "A + B",
            Operation::Sub => "A − B",
            Operation::Mul => "A × B",
            Operation::Scale => "k · A",
            Operation::Transpose => "Aᵀ",
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Operation::Add => "+",
            Operation::Sub => "−",
            Operation::Mul => "×",
            Operation::Scale => "·",
            Operation::Transpose => "ᵀ",
        }
    }
}

/// Identifies one of the two operand matrix slots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatrixSlot {
    A,
    B,
}

/// Editable string-backed grid for a `1..=8` matrix in the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditableMatrix {
    pub rows: usize,
    pub cols: usize,
    pub cells: Vec<String>,
}

impl EditableMatrix {
    /// Builds an `EditableMatrix` from an existing `Matrix` (clamped if needed).
    pub fn from_matrix(mat: &Matrix) -> Self {
        let rows = mat.rows().clamp(MIN_DIM, MAX_DIM);
        let cols = mat.cols().clamp(MIN_DIM, MAX_DIM);
        let mut cells = Vec::with_capacity(rows * cols);
        for r in 0..rows {
            for c in 0..cols {
                let v = mat.get(r, c).unwrap_or(0.0);
                cells.push(format_display_number(v));
            }
        }
        Self { rows, cols, cells }
    }

    /// Resizes the grid to `(new_rows, new_cols)` clamped to `1..=8`, preserving overlapping cells.
    pub fn resize(&mut self, new_rows: usize, new_cols: usize) {
        let rows = new_rows.clamp(MIN_DIM, MAX_DIM);
        let cols = new_cols.clamp(MIN_DIM, MAX_DIM);
        let mut next = Vec::with_capacity(rows * cols);
        for r in 0..rows {
            for c in 0..cols {
                if r < self.rows && c < self.cols {
                    next.push(self.cells[r * self.cols + c].clone());
                } else {
                    next.push("0".to_string());
                }
            }
        }
        self.rows = rows;
        self.cols = cols;
        self.cells = next;
    }

    /// Returns the text stored at `(r, c)`.
    pub fn get_text(&self, r: usize, c: usize) -> &str {
        if r >= self.rows || c >= self.cols {
            return "";
        }
        self.cells
            .get(r * self.cols + c)
            .map(String::as_str)
            .unwrap_or("")
    }

    /// Updates the text stored at `(r, c)`.
    pub fn set_text(&mut self, r: usize, c: usize, value: String) {
        if r >= self.rows || c >= self.cols {
            return;
        }
        if let Some(cell) = self.cells.get_mut(r * self.cols + c) {
            *cell = value;
        }
    }

    /// Returns whether cell `(r, c)` currently parses as a finite `f64` (empty counts as invalid while editing? No, empty parses as invalid unless blurred/filled).
    pub fn is_cell_valid(&self, r: usize, c: usize) -> bool {
        let raw = self.get_text(r, c).trim();
        if raw.is_empty() {
            return false;
        }
        raw.parse::<f64>().is_ok_and(f64::is_finite)
    }

    /// Converts all cells to a validated `Matrix`, returning an error string if any cell is invalid.
    pub fn to_matrix(&self) -> Result<Matrix, String> {
        let mut rows_vec = Vec::with_capacity(self.rows);
        for r in 0..self.rows {
            let mut row = Vec::with_capacity(self.cols);
            for c in 0..self.cols {
                let raw = self.get_text(r, c).trim();
                let val: f64 = raw.parse().map_err(|_| {
                    format!(
                        "Invalid number {:?} at row {}, column {}.",
                        raw,
                        r + 1,
                        c + 1
                    )
                })?;
                if !val.is_finite() {
                    return Err(format!(
                        "Non-finite value at row {}, column {}.",
                        r + 1,
                        c + 1
                    ));
                }
                row.push(if val == 0.0 { 0.0 } else { val });
            }
            rows_vec.push(row);
        }
        Matrix::from_rows(rows_vec).map_err(|e| e.to_string())
    }

    /// Fills all cells with `"0"`.
    pub fn fill_zero(&mut self) {
        for cell in &mut self.cells {
            *cell = "0".to_string();
        }
    }

    /// Fills the matrix with `1` on the main diagonal and `0` elsewhere.
    pub fn fill_identity(&mut self) {
        for r in 0..self.rows {
            for c in 0..self.cols {
                self.cells[r * self.cols + c] = if r == c { "1" } else { "0" }.to_string();
            }
        }
    }

    /// Fills the matrix with small deterministic-PRNG integers in `-9..=9`.
    pub fn fill_random(&mut self, rng_state: &mut u64) {
        for cell in &mut self.cells {
            // xorshift64*
            let mut x = *rng_state;
            if x == 0 {
                x = 0x9E37_79B9_7F4A_7C15;
            }
            x ^= x >> 12;
            x ^= x << 25;
            x ^= x >> 27;
            *rng_state = x;
            let val = ((x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32) % 19) as i64 - 9;
            *cell = val.to_string();
        }
    }
}

/// Snapshot of a completed calculation for quick recall.
#[derive(Debug, Clone, PartialEq)]
pub struct HistoryEntry {
    pub label: String,
    pub op: Operation,
    pub a: Matrix,
    pub b: Matrix,
    pub scalar: f64,
}

/// Stateful desktop Matrix Calculator application.
pub struct MatrixApp {
    pub op: Operation,
    pub a: EditableMatrix,
    pub b: EditableMatrix,
    pub scalar_text: String,
    pub result: Result<Matrix, String>,
    pub selected_cell: Option<(usize, usize)>,
    pub hovered_cell: Option<(usize, usize)>,
    pub paste_target: Option<MatrixSlot>,
    pub paste_text: String,
    pub paste_error: Option<String>,
    pub history: Vec<HistoryEntry>,
    pub dark_mode: bool,
    pub status_toast: Option<(String, Instant)>,
    pub rng_state: u64,
}

impl Default for MatrixApp {
    fn default() -> Self {
        Self::new()
    }
}

impl MatrixApp {
    /// Creates a new `MatrixApp` preloaded with sample `2x2` matrices and computed sum.
    pub fn new() -> Self {
        let a_init = Matrix::from_rows(vec![vec![1.0, 2.0], vec![3.0, 4.0]])
            .expect("valid default matrix A");
        let b_init = Matrix::from_rows(vec![vec![5.0, 6.0], vec![7.0, 8.0]])
            .expect("valid default matrix B");

        let mut app = Self {
            op: Operation::Add,
            a: EditableMatrix::from_matrix(&a_init),
            b: EditableMatrix::from_matrix(&b_init),
            scalar_text: "2".to_string(),
            result: Err("Not calculated yet".to_string()),
            selected_cell: None,
            hovered_cell: None,
            paste_target: None,
            paste_text: String::new(),
            paste_error: None,
            history: Vec::new(),
            dark_mode: false,
            status_toast: None,
            rng_state: 0x1234_5678_9ABC_DEF0,
        };
        app.recalculate(true);
        app
    }

    fn with_context(cc: &eframe::CreationContext<'_>) -> Self {
        let mut app = Self::new();
        app.dark_mode = cc.egui_ctx.style().visuals.dark_mode;
        app
    }

    /// Recomputes `self.result` from the current inputs, optionally pushing to `history`.
    pub fn recalculate(&mut self, record_history: bool) {
        let a_mat = match self.a.to_matrix() {
            Ok(m) => m,
            Err(err) => {
                self.result = Err(format!("Matrix A: {err}"));
                self.selected_cell = None;
                return;
            }
        };

        let mut scalar_used = 2.0;
        let b_for_history = self
            .b
            .to_matrix()
            .unwrap_or_else(|_| Matrix::zeros(self.b.rows, self.b.cols).expect("non-empty"));

        let computed = match self.op {
            Operation::Add => match self.b.to_matrix() {
                Ok(b_mat) => a_mat.add(&b_mat).map_err(|e| e.to_string()),
                Err(err) => Err(format!("Matrix B: {err}")),
            },
            Operation::Sub => match self.b.to_matrix() {
                Ok(b_mat) => a_mat.sub(&b_mat).map_err(|e| e.to_string()),
                Err(err) => Err(format!("Matrix B: {err}")),
            },
            Operation::Mul => match self.b.to_matrix() {
                Ok(b_mat) => a_mat.mul(&b_mat).map_err(|e| e.to_string()),
                Err(err) => Err(format!("Matrix B: {err}")),
            },
            Operation::Scale => match self.parse_scalar() {
                Ok(k) => {
                    scalar_used = k;
                    a_mat.scale(k).map_err(|e| e.to_string())
                }
                Err(err) => Err(err),
            },
            Operation::Transpose => Ok(a_mat.transpose()),
        };

        if let Ok(ref res) = computed {
            if let Some((sr, sc)) = self.selected_cell {
                if sr >= res.rows() || sc >= res.cols() {
                    self.selected_cell = None;
                }
            }
            if let Some((hr, hc)) = self.hovered_cell {
                if hr >= res.rows() || hc >= res.cols() {
                    self.hovered_cell = None;
                }
            }
            if record_history {
                let label = match self.op {
                    Operation::Add => format!(
                        "A({}×{}) + B({}×{}) → {}×{}",
                        a_mat.rows(),
                        a_mat.cols(),
                        b_for_history.rows(),
                        b_for_history.cols(),
                        res.rows(),
                        res.cols()
                    ),
                    Operation::Sub => format!(
                        "A({}×{}) − B({}×{}) → {}×{}",
                        a_mat.rows(),
                        a_mat.cols(),
                        b_for_history.rows(),
                        b_for_history.cols(),
                        res.rows(),
                        res.cols()
                    ),
                    Operation::Mul => format!(
                        "A({}×{}) × B({}×{}) → {}×{}",
                        a_mat.rows(),
                        a_mat.cols(),
                        b_for_history.rows(),
                        b_for_history.cols(),
                        res.rows(),
                        res.cols()
                    ),
                    Operation::Scale => format!(
                        "{} · A({}×{})",
                        format_display_number(scalar_used),
                        a_mat.rows(),
                        a_mat.cols()
                    ),
                    Operation::Transpose => format!(
                        "A({}×{})ᵀ → {}×{}",
                        a_mat.rows(),
                        a_mat.cols(),
                        res.rows(),
                        res.cols()
                    ),
                };

                self.history.insert(
                    0,
                    HistoryEntry {
                        label,
                        op: self.op,
                        a: a_mat,
                        b: b_for_history,
                        scalar: scalar_used,
                    },
                );
                if self.history.len() > 10 {
                    self.history.pop();
                }
            }
        } else {
            self.selected_cell = None;
            self.hovered_cell = None;
        }

        self.result = computed;
    }

    fn parse_scalar(&self) -> Result<f64, String> {
        let raw = self.scalar_text.trim();
        let val: f64 = raw
            .parse()
            .map_err(|_| format!("Invalid scalar {:?}: enter a finite number.", raw))?;
        if !val.is_finite() {
            return Err("Scalar k must be finite.".to_string());
        }
        Ok(if val == 0.0 { 0.0 } else { val })
    }

    fn slot_mut(&mut self, slot: MatrixSlot) -> &mut EditableMatrix {
        match slot {
            MatrixSlot::A => &mut self.a,
            MatrixSlot::B => &mut self.b,
        }
    }

    /// Resizes matrix `slot` and refreshes the calculation.
    pub fn resize(&mut self, slot: MatrixSlot, new_rows: usize, new_cols: usize) {
        self.hovered_cell = None;
        self.slot_mut(slot).resize(new_rows, new_cols);
        self.recalculate(false);
    }

    /// Fills matrix `slot` with an identity pattern.
    pub fn fill_identity(&mut self, slot: MatrixSlot) {
        self.slot_mut(slot).fill_identity();
        self.recalculate(true);
    }

    /// Fills matrix `slot` with zeros.
    pub fn fill_zero(&mut self, slot: MatrixSlot) {
        self.slot_mut(slot).fill_zero();
        self.recalculate(true);
    }

    /// Fills matrix `slot` with random integers in `-9..=9`.
    pub fn fill_random(&mut self, slot: MatrixSlot) {
        let mut rng = self.rng_state;
        self.slot_mut(slot).fill_random(&mut rng);
        self.rng_state = rng;
        self.recalculate(true);
    }

    /// Swaps Matrix A and Matrix B.
    pub fn swap_matrices(&mut self) {
        std::mem::swap(&mut self.a, &mut self.b);
        self.recalculate(true);
    }

    /// Resizes Matrix B so its dimensions match Matrix A for the active operation.
    pub fn match_dimensions(&mut self) {
        let ar = self.a.rows;
        let ac = self.a.cols;
        match self.op {
            Operation::Add | Operation::Sub => {
                self.b.resize(ar, ac);
            }
            Operation::Mul => {
                let bc = self.b.cols;
                self.b.resize(ac, bc);
            }
            Operation::Scale | Operation::Transpose => {}
        }
        self.recalculate(true);
    }

    /// Copies the current valid result matrix into operand `slot`.
    pub fn send_result_to(&mut self, slot: MatrixSlot) {
        if let Ok(ref res) = self.result {
            let editable = EditableMatrix::from_matrix(res);
            *self.slot_mut(slot) = editable;
            self.recalculate(false);
        }
    }

    /// Parses `self.paste_text` and applies it to `self.paste_target`, enforcing UI grid bounds.
    pub fn apply_paste(&mut self) -> Result<(), String> {
        let slot = self
            .paste_target
            .ok_or_else(|| "No target matrix selected for paste.".to_string())?;
        let parsed = Matrix::parse(&self.paste_text).map_err(|e| e.to_string())?;
        if parsed.rows() > MAX_DIM || parsed.cols() > MAX_DIM {
            return Err(format!(
                "Matrix is {}×{}; GUI grid supports up to {}×{}.",
                parsed.rows(),
                parsed.cols(),
                MAX_DIM,
                MAX_DIM
            ));
        }
        *self.slot_mut(slot) = EditableMatrix::from_matrix(&parsed);
        self.paste_target = None;
        self.paste_error = None;
        self.recalculate(true);
        Ok(())
    }

    /// Returns `(is_compatible, badge_text, optional_match_button_label)`.
    pub fn compatibility_info(&self) -> (bool, String, Option<String>) {
        let ar = self.a.rows;
        let ac = self.a.cols;
        let br = self.b.rows;
        let bc = self.b.cols;
        match self.op {
            Operation::Add => {
                if ar == br && ac == bc {
                    (true, format!("{ar}×{ac} + {br}×{bc} → {ar}×{ac}"), None)
                } else {
                    (
                        false,
                        format!("Mismatch: {ar}×{ac} vs {br}×{bc}"),
                        Some(format!("Match B → {ar}×{ac}")),
                    )
                }
            }
            Operation::Sub => {
                if ar == br && ac == bc {
                    (true, format!("{ar}×{ac} − {br}×{bc} → {ar}×{ac}"), None)
                } else {
                    (
                        false,
                        format!("Mismatch: {ar}×{ac} vs {br}×{bc}"),
                        Some(format!("Match B → {ar}×{ac}")),
                    )
                }
            }
            Operation::Mul => {
                if ac == br {
                    (true, format!("{ar}×{ac} × {br}×{bc} → {ar}×{bc}"), None)
                } else {
                    (
                        false,
                        format!("Mismatch: A cols ({ac}) ≠ B rows ({br})"),
                        Some(format!("Set B rows → {ac}")),
                    )
                }
            }
            Operation::Scale => (true, format!("k · ({ar}×{ac}) → {ar}×{ac}"), None),
            Operation::Transpose => (true, format!("({ar}×{ac})ᵀ → {ac}×{ar}"), None),
        }
    }

    /// Builds a step-by-step arithmetic breakdown string for result cell `(r, c)`.
    pub fn inspect_formula(&self, r: usize, c: usize) -> Option<String> {
        let res = self.result.as_ref().ok()?;
        let res_val = res.get(r, c).ok()?;
        let val_str = format_display_number(res_val);
        let a_mat = self.a.to_matrix().ok()?;

        match self.op {
            Operation::Add => {
                let b_mat = self.b.to_matrix().ok()?;
                let av = format_display_number(a_mat.get(r, c).ok()?);
                let bv = format_display_number(b_mat.get(r, c).ok()?);
                Some(format!(
                    "C[{},{}] = {} + {} = {}",
                    r + 1,
                    c + 1,
                    av,
                    bv,
                    val_str
                ))
            }
            Operation::Sub => {
                let b_mat = self.b.to_matrix().ok()?;
                let av = format_display_number(a_mat.get(r, c).ok()?);
                let bv = format_display_number(b_mat.get(r, c).ok()?);
                Some(format!(
                    "C[{},{}] = {} − {} = {}",
                    r + 1,
                    c + 1,
                    av,
                    bv,
                    val_str
                ))
            }
            Operation::Mul => {
                let b_mat = self.b.to_matrix().ok()?;
                let mut terms = Vec::with_capacity(a_mat.cols());
                for k in 0..a_mat.cols() {
                    let av = format_display_number(a_mat.get(r, k).ok()?);
                    let bv = format_display_number(b_mat.get(k, c).ok()?);
                    terms.push(format!("({av} × {bv})"));
                }
                Some(format!(
                    "C[{},{}] = {} = {}",
                    r + 1,
                    c + 1,
                    terms.join(" + "),
                    val_str
                ))
            }
            Operation::Scale => {
                let k = self.parse_scalar().ok()?;
                let av = format_display_number(a_mat.get(r, c).ok()?);
                Some(format!(
                    "C[{},{}] = {} × {} = {}",
                    r + 1,
                    c + 1,
                    format_display_number(k),
                    av,
                    val_str
                ))
            }
            Operation::Transpose => {
                let av = format_display_number(a_mat.get(c, r).ok()?);
                Some(format!(
                    "C[{},{}] = A[{},{}] = {}",
                    r + 1,
                    c + 1,
                    c + 1,
                    r + 1,
                    av
                ))
            }
        }
    }

    fn active_inspect_cell(&self) -> Option<(usize, usize)> {
        self.hovered_cell.or(self.selected_cell)
    }

    fn apply_history(&mut self, idx: usize) {
        if let Some(entry) = self.history.get(idx).cloned() {
            self.op = entry.op;
            self.a = EditableMatrix::from_matrix(&entry.a);
            self.b = EditableMatrix::from_matrix(&entry.b);
            self.scalar_text = format_display_number(entry.scalar);
            self.selected_cell = None;
            self.recalculate(false);
        }
    }
}

/// Formats numbers cleanly without `-0` or IEEE float tails like `0.30000000000000004`.
pub fn format_display_number(val: f64) -> String {
    if val == 0.0 {
        return "0".to_string();
    }
    let abs = val.abs();
    if val.fract() == 0.0 && abs < 1e15 {
        return format!("{val:.0}");
    }
    if (1e-4..1e12).contains(&abs) {
        let mut s = format!("{val:.6}");
        if s.contains('.') {
            while s.ends_with('0') {
                s.pop();
            }
            if s.ends_with('.') {
                s.pop();
            }
        }
        if s == "-0" {
            return "0".to_string();
        }
        s
    } else {
        format!("{val:.4e}")
    }
}

/// Launches the native desktop GUI window (blocking until the user closes it).
pub fn run_native() -> Result<(), String> {
    let icon = build_app_icon();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1020.0, 740.0])
            .with_min_inner_size([620.0, 500.0])
            .with_icon(Arc::new(icon)),
        ..Default::default()
    };

    eframe::run_native(
        "Matrix Calculator",
        options,
        Box::new(|cc| Ok(Box::new(MatrixApp::with_context(cc)))),
    )
    .map_err(|err| format!("failed to start desktop GUI: {err}"))
}

fn build_app_icon() -> egui::IconData {
    let size = 32usize;
    let mut rgba = vec![0u8; size * size * 4];
    let bg = [28u8, 55, 86, 255];
    let bracket = [236u8, 240, 245, 255];
    let cell = [125u8, 182, 226, 255];

    for y in 0..size {
        for x in 0..size {
            let idx = (y * size + x) * 4;
            let mut color = bg;

            // Left and right mathematical square brackets.
            let in_top_bottom_arm = (5..=9).contains(&y) || (22..=26).contains(&y);
            let left_bar = (5..=6).contains(&x) && (5..=26).contains(&y);
            let right_bar = (25..=26).contains(&x) && (5..=26).contains(&y);
            let left_cap = (5..=9).contains(&x) && ((5..=6).contains(&y) || (25..=26).contains(&y));
            let right_cap =
                (22..=26).contains(&x) && ((5..=6).contains(&y) || (25..=26).contains(&y));

            if left_bar || right_bar || left_cap || right_cap {
                let _ = in_top_bottom_arm;
                color = bracket;
            } else if ((10..=14).contains(&x) || (17..=21).contains(&x))
                && ((10..=14).contains(&y) || (17..=21).contains(&y))
            {
                color = cell;
            }

            rgba[idx..idx + 4].copy_from_slice(&color);
        }
    }

    egui::IconData {
        rgba,
        width: size as u32,
        height: size as u32,
    }
}

struct Palette {
    accent: Color32,
    accent_text: Color32,
    ok_bg: Color32,
    ok_fg: Color32,
    err_bg: Color32,
    err_fg: Color32,
    row_hl: Color32,
    col_hl: Color32,
    both_hl: Color32,
    bracket: Color32,
    cell_bg: Color32,
    muted: Color32,
}

impl Palette {
    fn for_theme(dark: bool) -> Self {
        if dark {
            Self {
                accent: Color32::from_rgb(76, 134, 191),
                accent_text: Color32::WHITE,
                ok_bg: Color32::from_rgba_unmultiplied(46, 139, 108, 45),
                ok_fg: Color32::from_rgb(104, 211, 174),
                err_bg: Color32::from_rgba_unmultiplied(190, 68, 60, 50),
                err_fg: Color32::from_rgb(240, 128, 120),
                row_hl: Color32::from_rgb(38, 64, 90),
                col_hl: Color32::from_rgb(35, 75, 63),
                both_hl: Color32::from_rgb(47, 81, 114),
                bracket: Color32::from_rgb(198, 200, 194),
                cell_bg: Color32::from_rgb(36, 38, 36),
                muted: Color32::from_rgb(156, 158, 152),
            }
        } else {
            Self {
                accent: Color32::from_rgb(31, 78, 120),
                accent_text: Color32::WHITE,
                ok_bg: Color32::from_rgb(225, 242, 236),
                ok_fg: Color32::from_rgb(22, 101, 77),
                err_bg: Color32::from_rgb(251, 231, 229),
                err_fg: Color32::from_rgb(169, 50, 38),
                row_hl: Color32::from_rgb(219, 232, 245),
                col_hl: Color32::from_rgb(218, 240, 231),
                both_hl: Color32::from_rgb(202, 223, 244),
                bracket: Color32::from_rgb(56, 56, 52),
                cell_bg: Color32::from_rgb(245, 244, 240),
                muted: Color32::from_rgb(98, 96, 88),
            }
        }
    }
}

impl eframe::App for MatrixApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.draw_ui(ctx);
    }
}

impl MatrixApp {
    /// Renders one frame of the Matrix Calculator UI into `ctx`.
    pub fn draw_ui(&mut self, ctx: &egui::Context) {
        ctx.set_visuals(if self.dark_mode {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        });
        let pal = Palette::for_theme(self.dark_mode);

        if let Some((_, created)) = self.status_toast {
            if created.elapsed() > Duration::from_secs(2) {
                self.status_toast = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(250));
            }
        }

        // Paste modal dialog.
        self.render_paste_modal(ctx, &pal);

        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.set_width(ui.available_width());

                // Header bar.
                ui.horizontal(|ui| {
                    ui.heading("Matrix Calculator");
                    ui.label(
                        RichText::new("Native Desktop Engine")
                            .monospace()
                            .size(12.0)
                            .color(pal.muted),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let theme_label = if self.dark_mode {
                            "Theme: Dark"
                        } else {
                            "Theme: Light"
                        };
                        if ui.button(theme_label).clicked() {
                            self.dark_mode = !self.dark_mode;
                        }
                        if let Some((ref msg, _)) = self.status_toast {
                            ui.label(RichText::new(msg).size(12.0).color(pal.ok_fg));
                        }
                    });
                });
                ui.add_space(4.0);
                ui.separator();
                ui.add_space(6.0);

                // Operation toolbar.
                self.render_toolbar(ui, &pal);
                ui.add_space(10.0);

                // Operand workspace.
                self.render_workspace(ui, &pal);
                ui.add_space(10.0);

                // Result panel.
                self.render_result_panel(ctx, ui, &pal);
                ui.add_space(10.0);

                // History panel.
                self.render_history_panel(ui, &pal);
            });
        });
    }

    fn render_toolbar(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        Frame::group(ui.style())
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let ops = [
                        Operation::Add,
                        Operation::Sub,
                        Operation::Mul,
                        Operation::Scale,
                        Operation::Transpose,
                    ];
                    for op in ops {
                        let active = self.op == op;
                        let text =
                            RichText::new(op.label())
                                .monospace()
                                .size(13.0)
                                .color(if active {
                                    pal.accent_text
                                } else {
                                    ui.visuals().text_color()
                                });
                        let btn = egui::Button::new(text).fill(if active {
                            pal.accent
                        } else {
                            pal.cell_bg
                        });
                        if ui.add(btn).clicked() {
                            self.op = op;
                            self.recalculate(true);
                        }
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let calc_btn = egui::Button::new(
                            RichText::new("Calculate").strong().color(pal.accent_text),
                        )
                        .fill(pal.accent);
                        if ui.add(calc_btn).clicked() {
                            self.recalculate(true);
                        }

                        let (ok, badge, match_label) = self.compatibility_info();
                        if let Some(label) = match_label {
                            if ui.button(label).clicked() {
                                self.match_dimensions();
                            }
                        }

                        Frame::new()
                            .fill(if ok { pal.ok_bg } else { pal.err_bg })
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(badge).monospace().size(12.0).color(if ok {
                                        pal.ok_fg
                                    } else {
                                        pal.err_fg
                                    }),
                                );
                            });
                    });
                });
            });
    }

    fn render_workspace(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let show_b = self.op != Operation::Transpose;
        let avail = ui.available_width();

        if !show_b {
            self.render_matrix_card(ui, MatrixSlot::A, pal, avail);
            return;
        }

        if avail >= 660.0 {
            let mid_w = 96.0;
            let card_w = ((avail - mid_w - 20.0) / 2.0).max(260.0);
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new(card_w, 0.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        self.render_matrix_card(ui, MatrixSlot::A, pal, card_w);
                    },
                );

                ui.allocate_ui_with_layout(
                    Vec2::new(mid_w, 120.0),
                    Layout::top_down(Align::Center),
                    |ui| {
                        ui.add_space(36.0);
                        ui.label(
                            RichText::new(self.op.symbol())
                                .monospace()
                                .size(24.0)
                                .color(pal.muted),
                        );
                        if self.op != Operation::Scale {
                            ui.add_space(6.0);
                            if ui.button("Swap A ⇄ B").clicked() {
                                self.swap_matrices();
                            }
                        }
                    },
                );

                ui.allocate_ui_with_layout(
                    Vec2::new(card_w, 0.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        if self.op == Operation::Scale {
                            self.render_scalar_card(ui, pal, card_w);
                        } else {
                            self.render_matrix_card(ui, MatrixSlot::B, pal, card_w);
                        }
                    },
                );
            });
        } else {
            self.render_matrix_card(ui, MatrixSlot::A, pal, avail);
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(self.op.symbol())
                        .monospace()
                        .size(20.0)
                        .color(pal.muted),
                );
                if self.op != Operation::Scale && ui.button("Swap A ⇄ B").clicked() {
                    self.swap_matrices();
                }
            });
            ui.add_space(6.0);
            if self.op == Operation::Scale {
                self.render_scalar_card(ui, pal, avail);
            } else {
                self.render_matrix_card(ui, MatrixSlot::B, pal, avail);
            }
        }
    }

    fn render_matrix_card(
        &mut self,
        ui: &mut egui::Ui,
        slot: MatrixSlot,
        pal: &Palette,
        card_width: f32,
    ) {
        let title = match slot {
            MatrixSlot::A => "Matrix A",
            MatrixSlot::B => "Matrix B",
        };
        let (header_rows, header_cols) = match slot {
            MatrixSlot::A => (self.a.rows, self.a.cols),
            MatrixSlot::B => (self.b.rows, self.b.cols),
        };
        let mut pending_resize: Option<(usize, usize)> = None;

        Frame::group(ui.style())
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.set_min_width((card_width - 26.0).max(200.0));

                // Title & dimension steppers.
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(title).strong().size(15.0));
                    ui.label(
                        RichText::new(format!("{header_rows}×{header_cols}"))
                            .monospace()
                            .size(12.0)
                            .color(pal.muted),
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        // Columns stepper.
                        if ui
                            .add_enabled(header_cols < MAX_DIM, egui::Button::new("+").small())
                            .clicked()
                        {
                            pending_resize = Some((header_rows, header_cols + 1));
                        }
                        ui.label(RichText::new(format!("{header_cols}")).monospace());
                        if ui
                            .add_enabled(header_cols > MIN_DIM, egui::Button::new("−").small())
                            .clicked()
                        {
                            pending_resize = Some((header_rows, header_cols.saturating_sub(1)));
                        }
                        ui.label(RichText::new("C:").size(12.0).color(pal.muted));

                        ui.add_space(6.0);

                        // Rows stepper.
                        if ui
                            .add_enabled(header_rows < MAX_DIM, egui::Button::new("+").small())
                            .clicked()
                        {
                            pending_resize = Some((header_rows + 1, header_cols));
                        }
                        ui.label(RichText::new(format!("{header_rows}")).monospace());
                        if ui
                            .add_enabled(header_rows > MIN_DIM, egui::Button::new("−").small())
                            .clicked()
                        {
                            pending_resize = Some((header_rows.saturating_sub(1), header_cols));
                        }
                        ui.label(RichText::new("R:").size(12.0).color(pal.muted));
                    });
                });

                if let Some((nr, nc)) = pending_resize {
                    self.resize(slot, nr, nc);
                }

                ui.add_space(6.0);

                // Preset buttons.
                ui.horizontal_wrapped(|ui| {
                    if ui.small_button("Identity").clicked() {
                        self.fill_identity(slot);
                    }
                    if ui.small_button("Random").clicked() {
                        self.fill_random(slot);
                    }
                    if ui.small_button("Zero").clicked() {
                        self.fill_zero(slot);
                    }
                    if ui.small_button("Paste...").clicked() {
                        self.paste_target = Some(slot);
                        self.paste_text.clear();
                        self.paste_error = None;
                    }
                });

                ui.add_space(8.0);

                // Re-read live dimensions after any resize/preset before rendering the cell grid.
                let (rows, cols) = match slot {
                    MatrixSlot::A => (self.a.rows, self.a.cols),
                    MatrixSlot::B => (self.b.rows, self.b.cols),
                };
                let inspect = self.active_inspect_cell();

                // Matrix input grid with painted mathematical brackets.
                egui::ScrollArea::horizontal()
                    .id_salt(("matrix_scroll", title))
                    .show(ui, |ui| {
                        let mut edited = false;
                        let mut enter_pressed = false;
                        let grid_resp = ui.horizontal(|ui| {
                            ui.add_space(10.0);
                            egui::Grid::new(("matrix_grid", title, rows, cols))
                                .spacing([6.0, 6.0])
                                .show(ui, |ui| {
                                    for r in 0..rows {
                                        for c in 0..cols {
                                            let hl = cell_highlight_color(
                                                self.op, slot, r, c, inspect, pal,
                                            );
                                            let valid = match slot {
                                                MatrixSlot::A => self.a.is_cell_valid(r, c),
                                                MatrixSlot::B => self.b.is_cell_valid(r, c),
                                            };

                                            let mut text = match slot {
                                                MatrixSlot::A => self.a.get_text(r, c).to_string(),
                                                MatrixSlot::B => self.b.get_text(r, c).to_string(),
                                            };

                                            let bg = if !valid {
                                                pal.err_bg
                                            } else if let Some(hl_c) = hl {
                                                hl_c
                                            } else {
                                                pal.cell_bg
                                            };

                                            let edit = TextEdit::singleline(&mut text)
                                                .id(ui.make_persistent_id(("cell", title, r, c)))
                                                .font(FontId::monospace(13.0))
                                                .horizontal_align(Align::Max)
                                                .desired_width(52.0)
                                                .background_color(bg);

                                            let resp = ui.add(edit);
                                            if resp.changed() {
                                                match slot {
                                                    MatrixSlot::A => self.a.set_text(r, c, text),
                                                    MatrixSlot::B => self.b.set_text(r, c, text),
                                                }
                                                edited = true;
                                            }
                                            if resp.lost_focus()
                                                && ui.input(|i| i.key_pressed(egui::Key::Enter))
                                            {
                                                enter_pressed = true;
                                            }
                                        }
                                        ui.end_row();
                                    }
                                });
                            ui.add_space(10.0);
                        });
                        paint_brackets(ui, grid_resp.response.rect, pal.bracket);

                        if enter_pressed {
                            self.recalculate(true);
                        } else if edited {
                            self.recalculate(false);
                        }
                    });
            });
    }

    fn render_scalar_card(&mut self, ui: &mut egui::Ui, pal: &Palette, card_width: f32) {
        Frame::group(ui.style())
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.set_min_width((card_width - 26.0).max(200.0));
                ui.label(RichText::new("Scalar k").strong().size(15.0));
                ui.add_space(8.0);
                ui.label(
                    RichText::new("Multiplier applied to every element of Matrix A:")
                        .size(12.0)
                        .color(pal.muted),
                );
                ui.add_space(8.0);

                let scalar_bg = if self.parse_scalar().is_ok() {
                    pal.cell_bg
                } else {
                    pal.err_bg
                };
                let edit = TextEdit::singleline(&mut self.scalar_text)
                    .font(FontId::monospace(15.0))
                    .desired_width(140.0)
                    .background_color(scalar_bg);
                let resp = ui.add(edit);
                if resp.changed() {
                    self.recalculate(false);
                }
                if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    self.recalculate(true);
                }

                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    for preset in ["-1", "0.5", "2", "10"] {
                        if ui.button(preset).clicked() {
                            self.scalar_text = preset.to_string();
                            self.recalculate(true);
                        }
                    }
                });
            });
    }

    fn render_result_panel(&mut self, ctx: &egui::Context, ui: &mut egui::Ui, pal: &Palette) {
        Frame::group(ui.style())
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());

                let has_ok = self.result.is_ok();
                let shape_text = match &self.result {
                    Ok(m) => format!("{}×{}", m.rows(), m.cols()),
                    Err(_) => "—".to_string(),
                };

                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Result").strong().size(15.0));
                    ui.label(
                        RichText::new(shape_text)
                            .monospace()
                            .size(12.0)
                            .color(pal.muted),
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.add_enabled(has_ok, egui::Button::new("Copy")).clicked() {
                            if let Ok(ref res) = self.result {
                                ctx.copy_text(res.to_string());
                                self.status_toast = Some((
                                    "Copied matrix to clipboard".to_string(),
                                    Instant::now(),
                                ));
                            }
                        }
                        if ui
                            .add_enabled(has_ok, egui::Button::new("Send → B"))
                            .clicked()
                        {
                            self.send_result_to(MatrixSlot::B);
                        }
                        if ui
                            .add_enabled(has_ok, egui::Button::new("Send → A"))
                            .clicked()
                        {
                            self.send_result_to(MatrixSlot::A);
                        }
                    });
                });

                ui.add_space(8.0);

                let mut next_hover = None;
                match self.result.clone() {
                    Ok(res) => {
                        let selected = self.selected_cell;
                        egui::ScrollArea::horizontal()
                            .id_salt("result_scroll")
                            .show(ui, |ui| {
                                let grid_resp = ui.horizontal(|ui| {
                                    ui.add_space(10.0);
                                    egui::Grid::new(("result_grid", res.rows(), res.cols()))
                                        .spacing([6.0, 6.0])
                                        .show(ui, |ui| {
                                            for r in 0..res.rows() {
                                                for c in 0..res.cols() {
                                                    let val = res.get(r, c).unwrap_or(0.0);
                                                    let text = format_display_number(val);
                                                    let is_sel = selected == Some((r, c));
                                                    let btn = egui::Button::new(
                                                        RichText::new(text).monospace().size(13.0),
                                                    )
                                                    .min_size(Vec2::new(58.0, 26.0))
                                                    .fill(if is_sel {
                                                        pal.both_hl
                                                    } else {
                                                        pal.cell_bg
                                                    });

                                                    let resp = ui.add(btn);
                                                    if resp.hovered() {
                                                        next_hover = Some((r, c));
                                                    }
                                                    if resp.clicked() {
                                                        self.selected_cell = if is_sel {
                                                            None
                                                        } else {
                                                            Some((r, c))
                                                        };
                                                    }
                                                }
                                                ui.end_row();
                                            }
                                        });
                                    ui.add_space(10.0);
                                });
                                paint_brackets(ui, grid_resp.response.rect, pal.bracket);
                            });
                    }
                    Err(err) => {
                        Frame::new()
                            .fill(pal.err_bg)
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(Margin::symmetric(10, 8))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    RichText::new(err).monospace().size(12.5).color(pal.err_fg),
                                );
                            });
                    }
                }
                self.hovered_cell = next_hover;

                ui.add_space(8.0);

                // Formula inspector bar.
                let inspector_text = match self.active_inspect_cell() {
                    Some((r, c)) => self.inspect_formula(r, c).unwrap_or_else(|| {
                        "Hover or click any result cell to inspect contributing terms.".to_string()
                    }),
                    None => {
                        "Hover or click any result cell to inspect contributing terms.".to_string()
                    }
                };
                Frame::new()
                    .fill(pal.cell_bg)
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(inspector_text).monospace().size(12.0).color(
                            if self.active_inspect_cell().is_some() {
                                ui.visuals().text_color()
                            } else {
                                pal.muted
                            },
                        ));
                    });
            });
    }

    fn render_history_panel(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        Frame::group(ui.style())
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Recent Calculations").strong().size(14.0));
                    ui.label(
                        RichText::new(format!("{}", self.history.len()))
                            .monospace()
                            .size(12.0)
                            .color(pal.muted),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.small_button("Clear").clicked() {
                            self.history.clear();
                        }
                    });
                });

                ui.add_space(6.0);
                if self.history.is_empty() {
                    ui.label(
                        RichText::new("No calculations recorded yet.")
                            .size(12.0)
                            .color(pal.muted),
                    );
                } else {
                    let mut chosen = None;
                    ui.horizontal_wrapped(|ui| {
                        for (idx, entry) in self.history.iter().enumerate() {
                            if ui
                                .button(RichText::new(&entry.label).monospace().size(12.0))
                                .clicked()
                            {
                                chosen = Some(idx);
                            }
                        }
                    });
                    if let Some(idx) = chosen {
                        self.apply_history(idx);
                    }
                }
            });
    }

    fn render_paste_modal(&mut self, ctx: &egui::Context, pal: &Palette) {
        let Some(slot) = self.paste_target else {
            return;
        };
        let title = match slot {
            MatrixSlot::A => "Paste Matrix A",
            MatrixSlot::B => "Paste Matrix B",
        };
        let mut open = true;
        let mut should_apply = false;
        let mut should_cancel = false;

        egui::Window::new(title)
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(380.0)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(
                        "Enter rows separated by ';' or newlines, and numbers by spaces or commas (max 8×8):",
                    )
                    .size(12.0)
                    .color(pal.muted),
                );
                ui.add_space(6.0);
                ui.add(
                    TextEdit::multiline(&mut self.paste_text)
                        .font(FontId::monospace(13.0))
                        .desired_rows(4)
                        .desired_width(f32::INFINITY)
                        .hint_text("1 2; 3 4"),
                );

                if let Some(ref err) = self.paste_error {
                    ui.add_space(4.0);
                    ui.label(RichText::new(err).size(12.0).color(pal.err_fg));
                }

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Apply").clicked() {
                        should_apply = true;
                    }
                    if ui.button("Cancel").clicked() {
                        should_cancel = true;
                    }
                });
            });

        if !open || should_cancel {
            self.paste_target = None;
            self.paste_error = None;
        } else if should_apply {
            if let Err(err) = self.apply_paste() {
                self.paste_error = Some(err);
            }
        }
    }
}

fn cell_highlight_color(
    op: Operation,
    slot: MatrixSlot,
    r: usize,
    c: usize,
    inspect: Option<(usize, usize)>,
    pal: &Palette,
) -> Option<Color32> {
    let (ir, ic) = inspect?;
    match op {
        Operation::Add | Operation::Sub => (r == ir && c == ic).then_some(pal.both_hl),
        Operation::Mul => match slot {
            MatrixSlot::A => (r == ir).then_some(pal.row_hl),
            MatrixSlot::B => (c == ic).then_some(pal.col_hl),
        },
        Operation::Scale => match slot {
            MatrixSlot::A => (r == ir && c == ic).then_some(pal.both_hl),
            MatrixSlot::B => None,
        },
        Operation::Transpose => match slot {
            MatrixSlot::A => (r == ic && c == ir).then_some(pal.both_hl),
            MatrixSlot::B => None,
        },
    }
}

fn paint_brackets(ui: &egui::Ui, rect: egui::Rect, color: Color32) {
    let stroke = Stroke::new(2.0_f32, color);
    let arm = 7.0_f32;
    let top = rect.top() - 2.0;
    let bottom = rect.bottom() + 2.0;
    let left = rect.left() + 2.0;
    let right = rect.right() - 2.0;
    let painter = ui.painter();

    // Left bracket: [
    painter.line_segment([Pos2::new(left + arm, top), Pos2::new(left, top)], stroke);
    painter.line_segment([Pos2::new(left, top), Pos2::new(left, bottom)], stroke);
    painter.line_segment(
        [Pos2::new(left, bottom), Pos2::new(left + arm, bottom)],
        stroke,
    );

    // Right bracket: ]
    painter.line_segment([Pos2::new(right - arm, top), Pos2::new(right, top)], stroke);
    painter.line_segment([Pos2::new(right, top), Pos2::new(right, bottom)], stroke);
    painter.line_segment(
        [Pos2::new(right, bottom), Pos2::new(right - arm, bottom)],
        stroke,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_initial_state_and_all_operations() {
        let mut app = MatrixApp::new();
        assert_eq!(app.op, Operation::Add);
        assert_eq!(
            app.result.as_ref().unwrap(),
            &Matrix::parse("6 8; 10 12").unwrap()
        );
        assert_eq!(app.history.len(), 1);

        app.op = Operation::Sub;
        app.recalculate(true);
        assert_eq!(
            app.result.as_ref().unwrap(),
            &Matrix::parse("-4 -4; -4 -4").unwrap()
        );

        app.op = Operation::Mul;
        app.recalculate(true);
        assert_eq!(
            app.result.as_ref().unwrap(),
            &Matrix::parse("19 22; 43 50").unwrap()
        );

        app.op = Operation::Scale;
        app.scalar_text = "3".to_string();
        app.recalculate(true);
        assert_eq!(
            app.result.as_ref().unwrap(),
            &Matrix::parse("3 6; 9 12").unwrap()
        );

        app.op = Operation::Transpose;
        app.recalculate(true);
        assert_eq!(
            app.result.as_ref().unwrap(),
            &Matrix::parse("1 3; 2 4").unwrap()
        );
    }

    #[test]
    fn resize_fills_swap_match_and_send_result() {
        let mut app = MatrixApp::new();
        app.resize(MatrixSlot::A, 3, 3);
        assert_eq!((app.a.rows, app.a.cols), (3, 3));
        assert!(app.result.is_err());

        app.match_dimensions();
        assert_eq!((app.b.rows, app.b.cols), (3, 3));
        assert!(app.result.is_ok());

        app.fill_identity(MatrixSlot::A);
        assert_eq!(app.a.to_matrix().unwrap(), Matrix::identity(3).unwrap());

        app.fill_zero(MatrixSlot::B);
        assert_eq!(app.b.to_matrix().unwrap(), Matrix::zeros(3, 3).unwrap());

        app.fill_random(MatrixSlot::B);
        assert!(app.b.to_matrix().is_ok());

        let before_a = app.a.clone();
        let before_b = app.b.clone();
        app.swap_matrices();
        assert_eq!(app.a, before_b);
        assert_eq!(app.b, before_a);

        app.op = Operation::Mul;
        app.resize(MatrixSlot::A, 2, 3);
        app.resize(MatrixSlot::B, 2, 4);
        assert!(!app.compatibility_info().0);
        app.match_dimensions();
        assert_eq!((app.b.rows, app.b.cols), (3, 4));
        assert!(app.compatibility_info().0);

        let expected = app.result.clone().unwrap();
        app.send_result_to(MatrixSlot::A);
        assert_eq!(app.a.to_matrix().unwrap(), expected);
    }

    #[test]
    fn paste_validation_and_bounds() {
        let mut app = MatrixApp::new();
        app.paste_target = Some(MatrixSlot::A);
        app.paste_text = "[1, 2, 3; 4, 5, 6]".to_string();
        assert!(app.apply_paste().is_ok());
        assert_eq!(
            app.a.to_matrix().unwrap(),
            Matrix::parse("1 2 3; 4 5 6").unwrap()
        );

        // Over 8 columns rejected.
        app.paste_target = Some(MatrixSlot::B);
        app.paste_text = "1 2 3 4 5 6 7 8 9".to_string();
        let err = app.apply_paste().unwrap_err();
        assert!(err.contains("up to 8×8"));

        // Malformed text rejected.
        app.paste_text = "1 abc".to_string();
        assert!(app.apply_paste().is_err());
    }

    #[test]
    fn formula_inspector_and_formatting() {
        let mut app = MatrixApp::new();
        assert_eq!(
            app.inspect_formula(0, 1).as_deref(),
            Some("C[1,2] = 2 + 6 = 8")
        );

        app.op = Operation::Sub;
        app.recalculate(false);
        assert_eq!(
            app.inspect_formula(1, 0).as_deref(),
            Some("C[2,1] = 3 − 7 = -4")
        );

        app.op = Operation::Mul;
        app.recalculate(false);
        assert_eq!(
            app.inspect_formula(0, 1).as_deref(),
            Some("C[1,2] = (1 × 6) + (2 × 8) = 22")
        );

        app.op = Operation::Scale;
        app.scalar_text = "0.5".to_string();
        app.recalculate(false);
        assert_eq!(
            app.inspect_formula(1, 1).as_deref(),
            Some("C[2,2] = 0.5 × 4 = 2")
        );

        app.op = Operation::Transpose;
        app.recalculate(false);
        assert_eq!(
            app.inspect_formula(0, 1).as_deref(),
            Some("C[1,2] = A[2,1] = 3")
        );

        assert_eq!(format_display_number(-0.0), "0");
        assert_eq!(format_display_number(0.1 + 0.2), "0.3");
    }

    fn collect_text_centers(shape: &egui::Shape, target: &str, out: &mut Vec<Pos2>) {
        match shape {
            egui::Shape::Text(text_shape) => {
                if text_shape.galley.text() == target {
                    out.push(text_shape.visual_bounding_rect().center());
                }
            }
            egui::Shape::Vec(shapes) => {
                for s in shapes {
                    collect_text_centers(s, target, out);
                }
            }
            _ => {}
        }
    }

    fn run_frame(ctx: &egui::Context, app: &mut MatrixApp, events: Vec<egui::Event>) -> Vec<Pos2> {
        let raw_input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(1024.0, 768.0),
            )),
            events,
            ..Default::default()
        };
        let output = ctx.run(raw_input, |ctx| app.draw_ui(ctx));
        let mut minus_centers = Vec::new();
        for clipped in &output.shapes {
            collect_text_centers(&clipped.shape, "−", &mut minus_centers);
        }
        minus_centers.sort_by(|a, b| a.x.total_cmp(&b.x));
        minus_centers
    }

    fn click_at(ctx: &egui::Context, app: &mut MatrixApp, pos: Pos2) -> Vec<Pos2> {
        let _ = run_frame(
            ctx,
            app,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        run_frame(
            ctx,
            app,
            vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
        )
    }

    #[test]
    fn headless_ui_row_and_col_reduction_does_not_panic() {
        let ctx = egui::Context::default();
        let mut app = MatrixApp::new();
        app.resize(MatrixSlot::A, 3, 3);
        app.resize(MatrixSlot::B, 3, 3);

        let _ = run_frame(&ctx, &mut app, vec![]);
        let centers = run_frame(&ctx, &mut app, vec![]);
        assert_eq!(centers.len(), 4, "expected 4 '−' stepper buttons");

        // Matrix A: centers[0] = R '−', centers[1] = C '−'.
        // Matrix B: centers[2] = R '−', centers[3] = C '−'.
        let centers = click_at(&ctx, &mut app, centers[0]);
        assert_eq!((app.a.rows, app.a.cols), (2, 3));

        let centers = click_at(&ctx, &mut app, centers[1]);
        assert_eq!((app.a.rows, app.a.cols), (2, 2));

        let centers = click_at(&ctx, &mut app, centers[0]);
        assert_eq!((app.a.rows, app.a.cols), (1, 2));

        let centers = click_at(&ctx, &mut app, centers[1]);
        assert_eq!((app.a.rows, app.a.cols), (1, 1));

        // Clicking disabled '−' at 1x1 must remain 1x1 and not panic.
        let centers = click_at(&ctx, &mut app, centers[0]);
        let centers = click_at(&ctx, &mut app, centers[1]);
        assert_eq!((app.a.rows, app.a.cols), (1, 1));

        // Shrink Matrix B from 3x3 down to 1x1 as well.
        let centers = click_at(&ctx, &mut app, centers[2]);
        assert_eq!((app.b.rows, app.b.cols), (2, 3));
        let centers = click_at(&ctx, &mut app, centers[3]);
        assert_eq!((app.b.rows, app.b.cols), (2, 2));
        let centers = click_at(&ctx, &mut app, centers[2]);
        assert_eq!((app.b.rows, app.b.cols), (1, 2));
        let _ = click_at(&ctx, &mut app, centers[3]);
        assert_eq!((app.b.rows, app.b.cols), (1, 1));
    }
}
