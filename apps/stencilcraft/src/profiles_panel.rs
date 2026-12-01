use crate::StencilApp;
use crate::operations;
use craft_behavior::IconId;
use craft_theme::{ControlSize, Srgba, Variant};
use craft_ui::buttons::{Button, IconButton};
use craft_ui::choice::Swatch;
use craft_ui::contract::{Props as _, Show as _, ShowContainer as _};
use craft_ui::display::{Shade, Text};
use craft_ui::primitives::IconSpec;
use craft_ui::sections::{Panel, Section};
use eframe::egui;
use stencilcraft_engine::Command;
use stencilcraft_engine::document::DocumentCommand;

impl StencilApp {
    /// Operation profiles panel (OP-03): reusable kind+settings stored in the
    /// app preferences. Clicking the name (or Link) applies the profile to the
    /// selected operations; Unlink detaches without changing their settings;
    /// the cog edits the profile's parameters.
    pub fn profiles_panel(&mut self, ui: &mut egui::Ui) {
        let mut link: Option<usize> = None;
        let mut edit: Option<(usize, egui::Response)> = None;
        let mut recolor_click: Option<(usize, egui::Response)> = None;
        let mut extract = false;
        let mut import = false;
        let mut export = false;

        Panel::new("Profiles")
            .footer(|ui, _| {
                // Right to left, as the former panel footer: Extract sits at the edge.
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if IconButton::new(IconId::new("eyedropper"))
                        .label("Extract profiles")
                        .size(ControlSize::Sm)
                        .show(ui)
                        .response
                        .on_hover_text("Add a profile for each operation whose settings it lacks")
                        .clicked()
                    {
                        extract = true;
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        if IconButton::new(IconId::new("folder_open"))
                            .label("Import profiles")
                            .size(ControlSize::Sm)
                            .show(ui)
                            .response
                            .on_hover_text("Load profiles from a JSON file")
                            .clicked()
                        {
                            import = true;
                        }
                        if IconButton::new(IconId::new("open"))
                            .label("Export profiles")
                            .size(ControlSize::Sm)
                            .show(ui)
                            .response
                            .on_hover_text("Save the profile library to a JSON file")
                            .clicked()
                        {
                            export = true;
                        }
                    }
                });
            })
            .show(ui, |ui, _| {
                let _ = Section::fixed("Profiles")
                    .id_salt("profiles-header")
                    .show(ui, |ui, _| {
                        for (index, profile) in self.prefs.profiles.iter().enumerate() {
                            let name = profile.name.clone();
                            let count = operations::linked_count(
                                profile,
                                &self.engine.doc.operations,
                                &self.detached_ops,
                            );
                            let color = operations::profile_color(profile);
                            let summary = profile.summary();
                            ui.horizontal(|ui| {
                                let linked_label = if count == 0 {
                                    format!("No operations linked to Profile {name}")
                                } else {
                                    format!("{count} linked to Profile {name}")
                                };
                                // A mark, not a button: a dimly lit link while some operation
                                // uses the profile, and nothing (the room is kept) when none does.
                                ui.scope(|ui| {
                                    if count == 0 {
                                        ui.set_opacity(0.0);
                                    }
                                    let _ = craft_ui::display::Icon::new(IconSpec::svg(
                                        IconId::new("link"),
                                    ))
                                    .label(linked_label)
                                    .enabled(false)
                                    .show(ui);
                                });
                                let swatch = Swatch::new(
                                    format!("Profile colour {name}"),
                                    Srgba::from(color),
                                )
                                .show(ui);
                                if swatch.clicked {
                                    recolor_click = Some((index, swatch.response));
                                }
                                // Visible text is the bare name; the accessible name starts
                                // with it and names the control's role after.
                                if Button::new(format!("{name} profile"))
                                    .painted(name.clone())
                                    .variant(Variant::GHOST)
                                    .size(ControlSize::Sm)
                                    .room_for("Engrave")
                                    .show(ui)
                                    .response
                                    .on_hover_text(format!(
                                        "Apply the {name} profile to the selected operations"
                                    ))
                                    .clicked()
                                {
                                    link = Some(index);
                                }
                                // The cog keeps the right edge; the description takes the
                                // room left and is cut to one line, as in the former panel.
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let cog = IconButton::new(IconId::new("settings"))
                                            .label(format!("Profile settings {name}"))
                                            .size(ControlSize::Sm)
                                            .show(ui)
                                            .response
                                            .on_hover_text("Edit this profile's parameters");
                                        if cog.clicked() {
                                            edit = Some((index, cog));
                                        }
                                        Text::new(summary)
                                            .shade(Shade::Muted)
                                            .elide(craft_ui::display::Elide::End)
                                            .show(ui);
                                    },
                                );
                            });
                        }
                    });
            });

        if let Some((index, anchor)) = recolor_click {
            self.toggle_profile_colour_popup(index, anchor);
        }
        if extract {
            let found =
                operations::extract_profiles(&mut self.prefs.profiles, &self.engine.doc.operations);
            self.save_prefs();
            self.status = if found.ids_exhausted {
                format!(
                    "extracted {} profile(s); no profile id is left for more",
                    found.added
                )
            } else {
                format!("extracted {} profile(s)", found.added)
            };
        }
        if import {
            self.import_profiles();
        }
        if export {
            self.export_profiles();
        }
        if let Some(index) = link {
            self.request_profile_link(index);
        }
        if let Some((index, anchor)) = edit {
            self.profile_edit = Some((index, anchor));
            self.profile_edit_open = true;
        }
    }

    /// Apply a profile to the selected operations, asking first when any of
    /// them has a different kind or settings (OP-03).
    fn request_profile_link(&mut self, index: usize) {
        let Some(profile) = self.prefs.profiles.get(index) else {
            return;
        };
        let ids = self.selected_operation_ids();
        let name = profile.name.clone();
        if ids.is_empty() {
            self.status = format!("select an operation to link to Profile {name}");
            return;
        }
        let differing = ids
            .iter()
            .filter_map(|id| self.engine.doc.operations.iter().find(|op| op.id == *id))
            .filter(|op| operations::profile_differs(op, profile))
            .count();
        if differing > 0 {
            self.pending_profile_link = Some(index);
            self.profile_link_dialog_open = true;
        } else {
            self.apply_profile_to_selection(index, &ids);
        }
    }

    pub(crate) fn apply_profile_to_selection(&mut self, index: usize, ids: &[u64]) {
        let Some(profile) = self.prefs.profiles.get(index).cloned() else {
            return;
        };
        for id in ids {
            self.run_command(Command::Document(DocumentCommand::OperationSetKind {
                id: *id,
                kind: profile.kind,
            }));
            self.run_command(Command::Document(DocumentCommand::OperationSetSettings {
                id: *id,
                settings: profile.settings.clone(),
            }));
            self.run_command(Command::Document(DocumentCommand::OperationSetColor {
                id: *id,
                color: Some(profile.color.clone()),
            }));
            self.detached_ops.remove(id);
        }
        self.status = format!(
            "linked {} operation(s) to Profile {}",
            ids.len(),
            profile.name
        );
    }

    /// A click on profile `index`'s swatch: closes its popover when it is the open one,
    /// else opens it. A colour edit left in another popover is committed first.
    pub(crate) fn toggle_profile_colour_popup(&mut self, index: usize, anchor: egui::Response) {
        if self.prefs.profiles.get(index).is_none() {
            return;
        }
        let was_open = matches!(self.profile_color_popup, Some((open, _)) if open == index);
        self.commit_colour_edit();
        if !was_open {
            self.color_popup_value = operations::profile_color(&self.prefs.profiles[index]);
            self.color_popup_dirty = false;
            self.profile_color_open = true;
            self.profile_color_popup = Some((index, anchor));
        }
    }

    /// Commit an uncommitted colour edit of whichever colour popover is open, then close
    /// both. The popovers share one working colour, so opening another target without
    /// this would overwrite the edit.
    pub(crate) fn commit_colour_edit(&mut self) {
        if self.color_popup_dirty {
            if let Some((index, _)) = self.profile_color_popup {
                self.commit_profile_color(index);
            } else if let Some((id, _)) = self.color_popup {
                self.commit_operation_colour(id);
            }
        }
        self.profile_color_popup = None;
        self.color_popup = None;
        self.color_popup_dirty = false;
    }

    /// Write the working colour into profile `index`, persist it and repaint
    /// every linked operation.
    pub(crate) fn commit_profile_color(&mut self, index: usize) {
        let c = self.color_popup_value;
        let hex = stencilcraft_doc::canvas::format_hex_color([c.r(), c.g(), c.b()]);
        if let Some(profile) = self.prefs.profiles.get_mut(index) {
            profile.color = hex;
        }
        self.color_popup_dirty = false;
        self.save_prefs();
        self.recolor_linked_operations(index);
    }

    fn recolor_linked_operations(&mut self, index: usize) {
        let Some(profile) = self.prefs.profiles.get(index).cloned() else {
            return;
        };
        let ids: Vec<u64> = self
            .engine
            .doc
            .operations
            .iter()
            .filter(|op| {
                !self.detached_ops.contains(&op.id)
                    && op.kind == profile.kind
                    && op.settings == profile.settings
            })
            .map(|op| op.id)
            .collect();
        for id in ids {
            self.run_command(Command::Document(DocumentCommand::OperationSetColor {
                id,
                color: Some(profile.color.clone()),
            }));
        }
    }

    /// Write the profile library to a JSON file the user picks (OP-03).
    #[cfg(not(target_arch = "wasm32"))]
    fn export_profiles(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("profiles.json")
            .save_file()
        else {
            return;
        };
        let written = serde_json::to_string_pretty(&self.prefs.profiles)
            .ok()
            .and_then(|json| std::fs::write(&path, json).ok());
        self.status = match written {
            Some(()) => format!("exported profiles to {}", path.display()),
            None => "could not export profiles".to_string(),
        };
    }

    /// Merge profiles from a JSON file, skipping kinds+settings already present.
    #[cfg(not(target_arch = "wasm32"))]
    fn import_profiles(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Profiles", &["json"])
            .pick_file()
        else {
            return;
        };
        let parsed = std::fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str::<Vec<operations::Profile>>(&text).ok());
        match parsed {
            Some(profiles) => {
                let mut added = 0;
                let mut skipped = 0;
                for mut profile in profiles {
                    let key = operations::profile_key(profile.kind, &profile.settings);
                    if self
                        .prefs
                        .profiles
                        .iter()
                        .any(|p| operations::profile_key(p.kind, &p.settings) == key)
                    {
                        continue;
                    }
                    if profile.id == 0 || self.prefs.profiles.iter().any(|p| p.id == profile.id) {
                        let Some(id) = operations::next_profile_id(&self.prefs.profiles) else {
                            skipped += 1;
                            continue;
                        };
                        profile.id = id;
                    }
                    if profile.color.is_empty() {
                        profile.color = "#9aa0a6".to_string();
                    }
                    self.prefs.profiles.push(profile);
                    added += 1;
                }
                self.save_prefs();
                self.status = if skipped > 0 {
                    format!("imported {added} profile(s); {skipped} skipped, no profile id left")
                } else {
                    format!("imported {added} profile(s)")
                };
            }
            None => self.status = "could not import profiles".to_string(),
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn import_profiles(&mut self) {
        self.status = "importing profiles needs the desktop app".to_string();
    }

    #[cfg(target_arch = "wasm32")]
    fn export_profiles(&mut self) {
        self.status = "exporting profiles needs the desktop app".to_string();
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) const RED: egui::Color32 = egui::Color32::from_rgb(0xff, 0x00, 0x00);

    /// An app whose profile 0's colour popover is open with an uncommitted red edit,
    /// handed to `then` together with a response to anchor the next popover on.
    pub(crate) fn with_pending_profile_edit(then: impl FnOnce(&mut StencilApp, egui::Response)) {
        let ctx = egui::Context::default();
        crate::framework::install_headless(&ctx).unwrap();
        let mut app = StencilApp::new(None);
        let mut then = Some(then);
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let anchor = ui.label("anchor");
            app.profile_color_popup = Some((0, anchor.clone()));
            app.color_popup_value = RED;
            app.color_popup_dirty = true;
            if let Some(then) = then.take() {
                then(&mut app, anchor);
            }
        });
        output.textures_delta.clear();
    }

    #[test]
    fn opening_another_profile_swatch_commits_the_pending_colour_first() {
        with_pending_profile_edit(|app, anchor| {
            assert!(app.prefs.profiles.len() >= 2);
            app.toggle_profile_colour_popup(1, anchor);

            assert_eq!(app.prefs.profiles[0].color, "#ff0000");
            assert!(matches!(app.profile_color_popup, Some((1, _))));
            assert!(!app.color_popup_dirty);
            assert_ne!(app.color_popup_value, RED);
        });
    }
}
