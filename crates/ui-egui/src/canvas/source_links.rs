// Added by Socratics, 2026: source links. See MODIFICATIONS.md.
//! Source links (an embedding host's, `Chrome::sources`): a field run of type `socratics-link-<id>` on the current
//! slide gets a dotted accent underline, and a plain click that puts the caret in one goes to the host
//! (`Services::source_click`) with the link's id and where it is on screen.

use deckcraft_engine::DocState;
use deckcraft_geom::Point;
use deckcraft_model::text::RunKind;
use egui::{Color32, Pos2, Rect, pos2, vec2};

use super::Xf;
use super::squiggles::Tag;

/// The field type that makes a run a source link: the link's id follows it.
pub const FIELD_PREFIX: &str = "socratics-link-";

/// Every source link on the current slide: (id, its paragraph, first char, end char).
pub fn ranges(st: &DocState) -> Vec<(String, Tag, usize, usize)> {
    let mut out = vec![];
    let Some(slide) = st.doc.slides.get(st.selection.slide) else { return out };
    let mut add = |tag: Tag, p: &deckcraft_model::text::Paragraph| {
        let mut at = 0;
        for run in &p.runs {
            let len = run.char_len();
            if let RunKind::Field { field } = &run.kind
                && let Some(id) = field.strip_prefix(FIELD_PREFIX)
            {
                out.push((id.to_string(), tag, at, at + len));
            }
            at += len;
        }
    };
    deckcraft_model::walk(&slide.shapes, &mut |sh, _| {
        if let Some(t) = &sh.text {
            for (i, p) in t.paragraphs.iter().enumerate() {
                add(Tag::Shape { id: sh.id, para: i }, p);
            }
        }
        if let deckcraft_model::ShapeKind::Table(tb) = &sh.kind {
            for (r, row) in tb.rows.iter().enumerate() {
                for (c, cell) in row.cells.iter().enumerate().filter(|(_, cell)| !cell.is_covered()) {
                    for (i, p) in cell.text.paragraphs.iter().enumerate() {
                        add(Tag::Cell { id: sh.id, row: r, col: c, para: i }, p);
                    }
                }
            }
        }
    });
    out
}

/// The underline of chars `a..b` of the paragraph at `tag`, a segment per line, in slide points.
fn lines(st: &DocState, tag: Tag, a: usize, b: usize) -> Vec<(Point, Point)> {
    match tag {
        Tag::Shape { id, para } => deckcraft_engine::cmd::text::range_underlines(st, id, &[(para, a, b)]),
        Tag::Cell { id, row, col, para } => deckcraft_engine::cmd::text::cell_range_underlines(st, id, row, col, &[(para, a, b)]),
        Tag::Notes { .. } => vec![],
    }
}

/// Every source link's underline on the current slide, in slide points: each text box laid out once, each table
/// measured once, however many links they hold.
fn slide_lines(st: &DocState) -> Vec<(Point, Point)> {
    let mut boxes: Vec<(deckcraft_model::ShapeId, Vec<(usize, usize, usize)>)> = vec![];
    let mut tables: Vec<(deckcraft_model::ShapeId, Vec<(usize, usize, usize, usize, usize)>)> = vec![];
    for (_, tag, a, b) in ranges(st) {
        match tag {
            Tag::Shape { id, para } => match boxes.iter_mut().find(|(i, _)| *i == id) {
                Some((_, v)) => v.push((para, a, b)),
                None => boxes.push((id, vec![(para, a, b)])),
            },
            Tag::Cell { id, row, col, para } => match tables.iter_mut().find(|(i, _)| *i == id) {
                Some((_, v)) => v.push((row, col, para, a, b)),
                None => tables.push((id, vec![(row, col, para, a, b)])),
            },
            Tag::Notes { .. } => {}
        }
    }
    let mut out = vec![];
    for (id, v) in &boxes {
        out.extend(deckcraft_engine::cmd::text::range_underlines(st, *id, v));
    }
    for (id, v) in &tables {
        out.extend(deckcraft_engine::cmd::text::table_range_underlines(st, *id, v).into_iter().flatten());
    }
    out
}

/// Every source link's underline on screen, measured afresh (the canvas uses [`LinkLines`]).
#[cfg(test)]
pub fn underlines(st: &DocState, xf: Xf) -> Vec<(Pos2, Pos2)> {
    slide_lines(st).into_iter().map(|(p, q)| (xf.to_screen(p), xf.to_screen(q))).collect()
}

/// The current slide's underlines, kept between frames: measuring them lays text out, too slow to repeat every
/// frame on a slide with many links. Measured again when the presentation, the selection (which slide, which
/// tree) or the loaded fonts change; panning and zooming only move them.
#[derive(Default)]
pub struct LinkLines {
    key: Option<(u64, u64, usize, deckcraft_engine::Target, usize)>,
    lines: Vec<(Point, Point)>,
}

impl LinkLines {
    /// Every source link's underline on screen, measured only if something it depends on changed.
    pub fn on_screen(&mut self, st: &DocState, xf: Xf) -> Vec<(Pos2, Pos2)> {
        let fonts = || deckcraft_fonts::FontDb::global().face_count();
        let key = |faces| (st.uid, st.revision, st.selection.slide, st.selection.target, faces);
        if self.key != Some(key(fonts())) {
            self.lines = slide_lines(st);
            // Read after measuring: laying the text out can load the fonts it uses.
            self.key = Some(key(fonts()));
        }
        self.lines.iter().map(|&(p, q)| (xf.to_screen(p), xf.to_screen(q))).collect()
    }
}

/// A 1 px dotted line from `a` to `b`, a dot every 3 px.
pub fn paint(painter: &egui::Painter, a: Pos2, b: Pos2, color: Color32) {
    let along = b - a;
    let length = along.length();
    if length < 1.0 {
        return;
    }
    let step = along / length * 3.0;
    let mut at = a;
    for _ in 0..=(length / 3.0) as usize {
        painter.rect_filled(Rect::from_center_size(at, vec2(1.0, 1.0)), 0.0, color);
        at += step;
    }
}

/// The source link the text caret is in, with its first line on screen (`[x, y, w, h]`, a line of the link's
/// text: 1 em tall, sitting on the underline).
pub fn at_caret(st: &DocState, xf: Xf) -> Option<(String, [f32; 4])> {
    let caret = st.selection.text.as_ref().filter(|t| !t.notes)?;
    let (para, ch) = caret.caret;
    let (id, tag, a, b) = ranges(st).into_iter().find(|(_, tag, a, b)| {
        let here = match *tag {
            Tag::Shape { id, para: p } => caret.cell.is_none() && id == caret.shape && p == para,
            Tag::Cell { id, row, col, para: p } => caret.cell == Some((row, col)) && id == caret.shape && p == para,
            Tag::Notes { .. } => false,
        };
        here && *a <= ch && ch <= *b
    })?;
    let (p, q) = lines(st, tag, a, b).into_iter().next()?;
    let (p, q) = (xf.to_screen(p), xf.to_screen(q));
    let em = em_points(st, tag) * xf.scale;
    let line = Rect::from_two_pos(pos2(p.x.min(q.x), p.y.min(q.y) - em), pos2(p.x.max(q.x), p.y.max(q.y)));
    Some((id, [line.min.x, line.min.y, line.width(), line.height()]))
}

/// The link's type size in points (its first run with one set), 18 when it has none.
fn em_points(st: &DocState, tag: Tag) -> f32 {
    let size = match tag {
        Tag::Shape { id, para } => st.shape(id).and_then(|sh| sh.text.as_ref()).and_then(|t| t.paragraphs.get(para)).map(|p| p.runs.clone()),
        Tag::Cell { id, row, col, para } => st.shape(id).and_then(|sh| match &sh.kind {
            deckcraft_model::ShapeKind::Table(tb) => tb.rows.get(row)?.cells.get(col)?.text.paragraphs.get(para).map(|p| p.runs.clone()),
            _ => None,
        }),
        Tag::Notes { .. } => None,
    }
    .and_then(|runs| runs.iter().find(|r| matches!(&r.kind, RunKind::Field { field } if field.starts_with(FIELD_PREFIX))).and_then(|r| r.props.size));
    size.unwrap_or(18.0) as f32
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use std::cell::RefCell;
    use std::rc::Rc;

    use deckcraft_engine::Session;
    use egui::{Event, PointerButton};
    use egui_kittest::Harness;
    use serde_json::json;

    use super::*;
    use crate::{Services, SlideApp};

    /// A deck whose one text box reads "Revenue grew to $12.3m." with the figure a source link (`abc`); the ids
    /// `source_click` got are in the second value.
    fn harness(on: bool) -> (Harness<'static, SlideApp>, Rc<RefCell<Vec<String>>>) {
        let mut s = Session::with_new();
        let made = s.execute("insert.textBox", &json!({"rect": [100.0, 100.0, 500.0, 80.0], "text": "Revenue grew to $12.3m."})).unwrap();
        let made = deckcraft_model::ShapeId(made["id"].as_u64().expect("the text box's id") as u32);
        {
            let st = s.active_mut().unwrap();
            let mut doc = (*st.doc).clone();
            let slide = std::sync::Arc::make_mut(&mut doc.slides[st.selection.slide]);
            let shape = slide.shapes.iter_mut().find(|sh| sh.id == made).expect("the text box is on the slide");
            let p = &mut shape.text.as_mut().unwrap().paragraphs[0];
            let run = p.runs[0].clone();
            let text = run.text.clone();
            let (head, rest) = text.split_at(text.find('$').unwrap());
            let (figure, tail) = rest.split_at(rest.len() - 1);
            let mut field = run.clone();
            field.text = figure.to_string();
            field.kind = RunKind::Field { field: format!("{FIELD_PREFIX}abc") };
            let mut first = run.clone();
            first.text = head.to_string();
            let mut last = run;
            last.text = tail.to_string();
            p.runs = vec![first, field, last];
            st.doc = std::sync::Arc::new(doc);
            st.revision += 1;
            st.selection.shapes.clear();
            st.selection.text = None;
        }
        let clicked = Rc::new(RefCell::new(Vec::new()));
        let sink = clicked.clone();
        let services = Services { source_click: Some(Box::new(move |id: &str, _| sink.borrow_mut().push(id.to_string()))), ..Default::default() };
        let mut app = SlideApp::new(s, services);
        app.chrome.sources = on;
        let mut h = Harness::builder()
            .with_context_setup(crate::framework::install_headless)
            .with_size(egui::vec2(1400.0, 900.0))
            .with_step_dt(1.0 / 60.0)
            .build_ui_state(
                |ui, app: &mut SlideApp| {
                    let ctx = ui.ctx().clone();
                    app.logic(&ctx);
                    app.ui(ui);
                },
                app,
            );
        for _ in 0..6 {
            h.step();
        }
        (h, clicked)
    }

    /// The figure's underline on screen, from the last frame's transform.
    fn figure_line(h: &Harness<'static, SlideApp>) -> (Pos2, Pos2) {
        let app = h.state();
        let xf = Xf { origin: app.slide_rect.expect("the slide was drawn").min, scale: app.canvas_scale };
        let st = app.session.active().unwrap();
        *underlines(st, xf).first().expect("the figure has an underline")
    }

    fn click(h: &mut Harness<'static, SlideApp>, at: Pos2) {
        h.event(Event::PointerMoved(at));
        h.event(Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers: Default::default() });
        h.step();
        h.event(Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: false, modifiers: Default::default() });
        for _ in 0..3 {
            h.step();
        }
    }

    /// Clicks the figure until the caret is in it (a first click may select the box), then reports the clicks.
    fn click_figure(h: &mut Harness<'static, SlideApp>) {
        let (a, b) = figure_line(h);
        let at = pos2((a.x + b.x) / 2.0, a.y - 6.0);
        click(h, at);
        if h.state().session.active().unwrap().selection.text.is_none() {
            // Past the double-click window, so the second click is a click of its own.
            for _ in 0..40 {
                h.step();
            }
            click(h, at);
        }
    }

    #[test]
    fn finds_the_link_field_on_the_slide() {
        let (h, _) = harness(true);
        let st = h.state().session.active().unwrap();
        let found: Vec<(String, usize, usize)> = ranges(st).into_iter().map(|(id, _, a, b)| (id, a, b)).collect();
        assert_eq!(found, vec![("abc".to_string(), 16, 22)]);
    }

    #[test]
    fn a_click_in_a_source_link_goes_to_the_host() {
        let (mut h, clicked) = harness(true);
        click_figure(&mut h);
        assert!(h.state().session.active().unwrap().selection.text.is_some(), "the caret is in the text");
        assert_eq!(*clicked.borrow(), vec!["abc".to_string()]);
    }

    #[test]
    fn with_source_links_off_a_click_in_one_is_plain_text() {
        let (mut h, clicked) = harness(false);
        click_figure(&mut h);
        assert!(h.state().session.active().unwrap().selection.text.is_some(), "the caret is in the text");
        assert!(clicked.borrow().is_empty());
    }

    #[test]
    fn the_underline_is_drawn_under_the_figure_only_when_on() {
        let dots_on = |h: &Harness<'static, SlideApp>, (a, b): (Pos2, Pos2)| {
            h.output()
                .shapes
                .iter()
                .filter(|c| {
                    matches!(&c.shape, egui::Shape::Rect(r) if r.rect.width() <= 1.01 && (r.rect.center().y - a.y).abs() < 0.6
                    && r.rect.center().x >= a.x - 1.0 && r.rect.center().x <= b.x + 1.0)
                })
                .count()
        };
        let (h, _) = harness(true);
        let line = figure_line(&h);
        assert!(dots_on(&h, line) >= 3, "the figure is underlined");
        let (h, _) = harness(false);
        let line = figure_line(&h);
        assert_eq!(dots_on(&h, line), 0, "no underline with source links off");
    }

    /// A slide with a 12 × 4 table whose every cell is a linked figure.
    fn linked_table() -> Session {
        let mut s = Session::with_new();
        let data: Vec<Vec<String>> = (0..12).map(|r| (0..4).map(|c| format!("{},{:03}.{:02}", r + 1, c * 111, r + c)).collect()).collect();
        let made = s.execute("insert.table", &json!({"rows": 12, "cols": 4, "rect": [60.0, 60.0, 800.0, 400.0], "data": data})).unwrap();
        let id = deckcraft_model::ShapeId(made["id"].as_u64().expect("the table's id") as u32);
        let st = s.active_mut().unwrap();
        let mut doc = (*st.doc).clone();
        let slide = std::sync::Arc::make_mut(&mut doc.slides[st.selection.slide]);
        let shape = slide.shapes.iter_mut().find(|sh| sh.id == id).expect("the table is on the slide");
        let deckcraft_model::ShapeKind::Table(tb) = &mut shape.kind else { panic!("not a table") };
        for r in 0..12 {
            for c in 0..4 {
                let run = &mut tb.cell_mut(r, c).expect("a cell").text.paragraphs[0].runs[0];
                run.kind = RunKind::Field { field: format!("{FIELD_PREFIX}r{r}c{c}") };
            }
        }
        st.doc = std::sync::Arc::new(doc);
        st.revision += 1;
        st.selection.shapes.clear();
        st.selection.text = None;
        s
    }

    #[test]
    fn a_table_of_links_is_measured_as_each_link_alone_would_be() {
        let s = linked_table();
        let st = s.active().unwrap();
        assert_eq!(ranges(st).len(), 48);
        let one_by_one: Vec<(Point, Point)> = ranges(st).into_iter().flat_map(|(_, tag, a, b)| lines(st, tag, a, b)).collect();
        let started = std::time::Instant::now();
        let together = slide_lines(st);
        let together_took = started.elapsed();
        assert_eq!(together.len(), 48, "a line under each figure");
        assert_eq!(together, one_by_one);
        let started = std::time::Instant::now();
        let _ = ranges(st).into_iter().flat_map(|(_, tag, a, b)| lines(st, tag, a, b)).count();
        eprintln!("48 linked cells: one by one {:?}, together {together_took:?}", started.elapsed());
    }

    #[test]
    fn underlines_are_measured_again_only_when_something_changes() {
        let mut s = linked_table();
        let xf = Xf { origin: pos2(10.0, 20.0), scale: 0.5 };
        let mut cache = LinkLines::default();
        let first = cache.on_screen(s.active().unwrap(), xf);
        assert_eq!(first, underlines(s.active().unwrap(), xf));
        let key = cache.key;
        let moved = Xf { origin: pos2(30.0, 40.0), scale: 1.0 };
        assert_eq!(cache.on_screen(s.active().unwrap(), moved), underlines(s.active().unwrap(), moved), "panning and zooming only move them");
        assert_eq!(cache.key, key, "nothing was measured again");
        s.execute("insert.textBox", &json!({"rect": [100.0, 480.0, 300.0, 40.0], "text": "x"})).unwrap();
        cache.on_screen(s.active().unwrap(), xf);
        assert_ne!(cache.key, key, "an edit measures them again");
    }

    #[test]
    fn the_sources_switch_shows_only_for_a_host_that_keeps_it() {
        use egui_kittest::kittest::Queryable;
        let (h, _) = harness(true);
        assert!(h.query_by_label("Sources").is_none(), "no host callback, no switch");
    }

    #[test]
    fn the_sources_switch_turns_links_off_and_tells_the_host() {
        use egui_kittest::kittest::Queryable;
        let (mut h, _) = harness(true);
        let reported = Rc::new(RefCell::new(Vec::new()));
        let sink = reported.clone();
        h.state_mut().services.sources_switch = Some(Box::new(move |on| sink.borrow_mut().push(on)));
        h.step();
        h.get_by_label("Sources").click();
        for _ in 0..3 {
            h.step();
        }
        assert!(!h.state().chrome.sources);
        assert_eq!(*reported.borrow(), vec![false]);
    }
}
