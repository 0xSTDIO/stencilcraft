//! App integrations around StencilCraft's shared document model.
//!
//! Native document types, validation, geometry helpers and `.stencilcraft` encoding are owned by
//! `craft-stencilcraft-document`. This crate keeps application library/recovery features, built-in
//! templates, and dispatch to other supported file formats.

pub mod library;
pub mod recovery;
pub mod templates;

pub use craft_stencilcraft_document::*;

pub use craft_stencilcraft_format::EXTENSION as FORMAT_EXTENSION;

/// Shorthand production intent used by app generators, templates, and importers
/// before mapping into [`OperationKind`] and [`OperationSettings`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CutStyle {
    /// Trace the closed outline with the cutting tool.
    Cut,
    /// Trace without cutting: scoring, engraving outlines, marking.
    Engrave,
}

fn one_pass() -> u32 {
    1
}

/// App-level tool specification used by shape generators before mapping into an
/// operation's [`OperationKind`] and [`OperationSettings`].
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "op", rename_all = "kebab-case")]
pub enum ToolOp {
    /// Crease along the path (scoring stylus/wheel).
    Score {
        #[serde(default)]
        tip: Tip,
        #[serde(default = "one_pass")]
        passes: u32,
    },
    /// Press the path into the material (emboss, or deboss from the other side).
    Emboss {
        #[serde(default)]
        tip: Tip,
        #[serde(default = "one_pass")]
        passes: u32,
        #[serde(default)]
        deboss: bool,
    },
    /// Rotary/power engraving tool following the path.
    PowerEngrave,
    /// Heat pen pressing foil along the path.
    HeatPen,
    /// One punch per contour, at the contour's bounds centre.
    Punch { diameter_mm: f64 },
}
