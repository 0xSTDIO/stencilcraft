//! Select by text attributes or path geometry using the shared document model.
//! Querying selection does not modify the document or add an undo entry.

use crate::StencilApp;
use kurbo::{BezPath, PathEl};
use stencilcraft_doc::Shape;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionMatch {
    FontFamily,
    FontFamilyStyle,
    FontFamilyStyleSize,
    FontSize,
    TextFill,
    TextStroke,
    OpenPaths,
    TextObjects,
}

impl SelectionMatch {
    /// Attribute matching starts from the last selected live text, not an unrelated path.
    fn matches(self, shape: &Shape, reference: Option<&Shape>) -> bool {
        match self {
            Self::OpenPaths => has_open_contour(&shape.path),
            Self::TextObjects => shape.text.is_some(),
            _ => {
                let Some(reference) = reference else {
                    return false;
                };
                let (Some(a), Some(b)) = (&shape.text, &reference.text) else {
                    return false;
                };
                let family = a.font.family.eq_ignore_ascii_case(&b.font.family);
                let style = a.font.style.eq_ignore_ascii_case(&b.font.style);
                match self {
                    Self::FontFamily => family,
                    Self::FontFamilyStyle => family && style,
                    Self::FontFamilyStyleSize => family && style && a.size == b.size,
                    Self::FontSize => a.size == b.size,
                    Self::TextFill => same_colour(
                        &shape.production.fill_color,
                        &reference.production.fill_color,
                    ),
                    Self::TextStroke => same_colour(
                        &shape.production.line_color,
                        &reference.production.line_color,
                    ),
                    Self::OpenPaths | Self::TextObjects => false,
                }
            }
        }
    }
}

fn same_colour(a: &Option<String>, b: &Option<String>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => a.eq_ignore_ascii_case(b),
        (None, None) => true,
        _ => false,
    }
}

/// A compound path can have both closed and open contours; isolated move points are not
/// open drawing paths. Recognize actual drawing segments rather than testing the final element.
fn has_open_contour(path: &BezPath) -> bool {
    let mut drawing = false;
    for el in path.elements() {
        match el {
            PathEl::MoveTo(_) => {
                if drawing {
                    return true;
                }
            }
            PathEl::ClosePath => drawing = false,
            PathEl::LineTo(_) | PathEl::QuadTo(_, _) | PathEl::CurveTo(_, _, _) => drawing = true,
        }
    }
    drawing
}

impl StencilApp {
    pub(crate) fn select_matching(&mut self, kind: SelectionMatch) {
        let reference = self.selected_shapes.iter().rev().find_map(|id| {
            self.engine
                .doc
                .get_shape(*id)
                .filter(|shape| shape.text.is_some())
        });
        let ids: Vec<u64> = self
            .engine
            .doc
            .layers
            .iter()
            .filter(|layer| layer.visible && !layer.locked)
            .flat_map(|layer| layer.members.iter())
            .filter_map(|id| self.engine.doc.get_shape(*id))
            .filter(|shape| {
                stencilcraft_ui_egui::is_selectable(shape) && kind.matches(shape, reference)
            })
            .map(|shape| shape.id)
            .collect();
        self.set_selection(ids);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TopMenuAction;
    use stencilcraft_engine::Command;

    #[test]
    fn open_contours_are_detected_in_compound_paths() {
        let mut path = BezPath::new();
        path.move_to((0.0, 0.0));
        path.line_to((1.0, 1.0));
        path.close_path();
        assert!(!has_open_contour(&path));
        path.move_to((3.0, 3.0));
        assert!(!has_open_contour(&path));
        path.line_to((4.0, 4.0));
        assert!(has_open_contour(&path));
        path.close_path();
        assert!(!has_open_contour(&path));
    }

    #[test]
    fn menu_selects_open_paths_without_selecting_hidden_or_closed_shapes() {
        let mut app = StencilApp::new(None);
        app.run_command(Command::ShapeAddRect {
            x: 0.0,
            y: 0.0,
            width: 10.0,
            height: 10.0,
        });
        let mut path = BezPath::new();
        path.move_to((20.0, 20.0));
        path.line_to((30.0, 30.0));
        for _ in 0..2 {
            app.run_command(Command::ShapeAddPath {
                path: path.clone(),
                style: stencilcraft_doc::CutStyle::Cut,
            });
        }
        let ids = app.engine.doc.layers[0].members.clone();
        app.run_command(Command::ShapesSetHidden {
            ids: vec![ids[2]],
            hidden: true,
        });
        let before = app.engine.doc.clone();
        app.handle_menu_action(TopMenuAction::SelectMatching(SelectionMatch::OpenPaths));
        assert_eq!(app.selected_shapes, vec![ids[1]]);
        assert_eq!(app.engine.doc, before);
    }

    #[test]
    fn font_and_text_selection_uses_live_attributes_only() {
        let mut app = StencilApp::new(None);
        app.text_family = stencilcraft_engine::text::SINGLE_LINE_FAMILY.to_string();
        for x in [20.0, 40.0, 60.0] {
            app.begin_text_at(stencilcraft_geom::Point::new(x, 40.0));
            app.text_insert("Hi");
            app.end_text_session();
        }
        let ids: Vec<u64> = app
            .engine
            .doc
            .shapes()
            .filter(|shape| shape.text.is_some())
            .map(|shape| shape.id)
            .collect();
        assert_eq!(ids.len(), 3);
        app.engine
            .doc
            .get_shape_mut(ids[1])
            .unwrap()
            .text
            .as_mut()
            .unwrap()
            .size += 1.0;
        app.run_command(Command::ShapesSetLocked {
            ids: vec![ids[2]],
            locked: true,
        });
        app.set_selection([ids[0]]);
        app.handle_menu_action(TopMenuAction::SelectMatching(
            SelectionMatch::FontFamilyStyleSize,
        ));
        assert_eq!(app.selected_shapes, vec![ids[0]]);
        app.handle_menu_action(TopMenuAction::SelectMatching(SelectionMatch::TextObjects));
        assert_eq!(app.selected_shapes, vec![ids[0], ids[1]]);
    }
}
