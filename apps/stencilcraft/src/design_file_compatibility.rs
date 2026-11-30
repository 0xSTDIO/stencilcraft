//! File compatibility reference only: no document, device or preference changes.
//! Sources and limitations are recorded in docs/formats/README.md.

use craft_theme::TypeRole;
use craft_ui::contract::{Bind, Entry, Props as _, Show as _, ShowContainer as _};
use craft_ui::dialog::Dialog;
use craft_ui::display::{Divider, Text};
use craft_ui::pickers::Select;
use craft_ui::sections::{DialogRole, FooterButton};
use eframe::egui;

use crate::{StencilApp, i18n};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReferenceVendor {
    #[default]
    Silhouette,
    Cricut,
    Brother,
}

impl ReferenceVendor {
    fn label(self) -> &'static str {
        match self {
            Self::Silhouette => "Silhouette",
            Self::Cricut => "Cricut",
            Self::Brother => "Brother",
        }
    }

    fn families(self) -> &'static str {
        match self {
            Self::Silhouette => "Cameo, Portrait, Curio — Silhouette Studio",
            Self::Cricut => "Joy, Explore, Maker, Venture — Design Space",
            Self::Brother => "ScanNCut CM, ScanNCut DX (SDX) — CanvasWorkspace",
        }
    }

    fn vendor_formats(self) -> &'static str {
        match self {
            Self::Silhouette => {
                "STUDIO, STUDIO3, DXF; SVG and PDF require an appropriate Studio edition."
            }
            Self::Cricut => {
                "SVG and DXF on desktop; common raster images. DXF is not supported on mobile."
            }
            Self::Brother => "SVG, DXF, FCM and CWPRJ in CanvasWorkspace.",
        }
    }

    fn native_files(self) -> &'static str {
        match self {
            Self::Silhouette => {
                "STUDIO and STUDIO3: partial import (outlines and page size); no export. Protected documents are not supported."
            }
            Self::Cricut => "Design Space cloud projects are not supported as native documents.",
            Self::Brother => "FCM and CWPRJ: no import or export in StencilCraft.",
        }
    }

    fn direct_integration(self) -> &'static str {
        match self {
            Self::Silhouette => {
                "Existing integration is preliminary; physical hardware compatibility is not fully verified."
            }
            Self::Cricut | Self::Brother => "Direct device integration is not available.",
        }
    }
}

const VENDORS: [ReferenceVendor; 3] = [
    ReferenceVendor::Silhouette,
    ReferenceVendor::Cricut,
    ReferenceVendor::Brother,
];

fn label(ui: &mut egui::Ui, heading: &str, description: &str) {
    let _ = Text::new(i18n::t(heading)).role(TypeRole::Label).show(ui);
    let _ = Text::new(i18n::t(description)).show(ui);
}

impl StencilApp {
    pub fn design_file_compatibility_dialog(&mut self, parent: &mut egui::Ui) {
        let Some(mut vendor) = self.design_file_reference else {
            return;
        };
        let mut open = true;
        let shown = Dialog::new(i18n::t("Design File Compatibility"))
            .id_salt("design-file-compatibility")
            .opened(Bind::bound(&mut open))
            .buttons([FooterButton::new(i18n::t("Close"), DialogRole::Cancel)])
            .show(parent, |ui, _| {
                let _ = Text::new(i18n::t("Reference only. This does not select or configure a device.")).show(ui);
                let entries = VENDORS.map(|item| Entry::new(item, item.label()));
                let _ = Select::new(i18n::t("Reference vendor"), Bind::bound(&mut vendor), &entries)
                    .id_salt("design-file-reference-vendor")
                    .show(ui);
                label(ui, "Vendor families and software", vendor.families());
                label(ui, "Vendor software file formats", vendor.vendor_formats());
                let _ = Divider::horizontal().show(ui);
                label(ui, "StencilCraft interchange", "SVG and DXF import and export are available for supported geometry. PNG and JPEG export are available; vector and raster content do not necessarily round trip.");
                label(ui, "Vendor project files in StencilCraft", vendor.native_files());
                label(ui, "Direct device integration", vendor.direct_integration());
                let _ = Text::new(i18n::t("Format support is not a guarantee of compatibility with every design or model.")).show(ui);
            });
        self.design_file_reference =
            if !open || shown.output.closed.is_some() || shown.output.picked.is_some() {
                None
            } else {
                Some(vendor)
            };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reference_lists_only_current_shared_design_interchange() {
        let formats = stencilcraft_import::FORMAT_CAPABILITIES;
        for ext in ["svg", "dxf", "png", "jpg"] {
            assert!(formats.iter().any(|item| item.extensions.contains(&ext)));
            assert!(
                formats
                    .iter()
                    .any(|item| item.write_extensions.contains(&ext))
            );
        }
        for ext in ["fcm", "cwprj"] {
            assert!(
                !formats
                    .iter()
                    .any(|item| item.extensions.contains(&ext)
                        || item.write_extensions.contains(&ext))
            );
        }
        for vendor in VENDORS {
            assert!(!vendor.families().is_empty());
            assert!(!vendor.vendor_formats().is_empty());
        }
        assert_eq!(
            ReferenceVendor::Cricut.direct_integration(),
            ReferenceVendor::Brother.direct_integration()
        );
    }

    #[test]
    fn opening_reference_does_not_edit_the_document() {
        let mut app = StencilApp::new(None);
        let before = app.engine.doc.clone();
        app.handle_menu_action(crate::TopMenuAction::HelpFileCompatibility);
        assert_eq!(app.design_file_reference, Some(ReferenceVendor::Silhouette));
        assert_eq!(app.engine.doc, before);
    }
}
