use crate::*;
use crate::{settings::*,render::*,save_share_update::*,spooler::*,forms::*,dialogs::*,app_state::*,app_open::*,app_print::*,app_frame::*};

impl App {
    pub(crate) fn form_window(&mut self, ctx: &egui::Context) {
        let Some((di, fi, mut text, first)) = self.form_edit.take() else { return };
        if di >= self.docs.len() || fi >= self.docs[di].form.len() { return; }
        let fld = self.docs[di].form[fi].clone();
        let mut open = true;
        let mut done = false;
        let mut cancel = false;
        egui::Window::new(tr(self.st.lang, "Compila il campo", "Fill in the field")).open(&mut open).collapsible(false).resizable(false)
            .pivot(egui::Align2::CENTER_CENTER).default_pos(ctx.screen_rect().center()).show(ctx, |ui| {
            ui.set_min_width(340.0);
            if fld.kind == FormKind::Choice && !fld.options.is_empty() {
                for opt in &fld.options {
                    if ui.selectable_label(&text == opt, opt).clicked() { text = opt.clone(); }
                }
            }
            let r = ui.add(egui::TextEdit::singleline(&mut text).desired_width(340.0));
            if first { r.request_focus(); }
            ui.horizontal(|ui| {
                if ui.add(Button::new(RichText::new(tr(self.st.lang, "Conferma", "Confirm")).strong().color(Color32::WHITE)).fill(ACCENT).min_size(Vec2::new(120.0, 32.0))).clicked() { done = true; }
                if ui.add(Button::new(tr(self.st.lang, "Annulla", "Cancel")).min_size(Vec2::new(100.0, 32.0))).clicked() { cancel = true; }
            });
            if ui.input(|i| i.key_pressed(egui::Key::Enter)) { done = true; }
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) { cancel = true; }
        });
        if done {
            let d = &mut self.docs[di];
            d.form[fi].value = text;
            let f2 = d.form[fi].clone();
            apply_form_value(&mut d.pdf, &f2);
            d.form_dirty = true;
            let page = f2.page;
            d.tex.retain(|k, _| k.0 != page);
            self.pv = None; self.pv_raw = None;
        } else if open && !cancel {
            self.form_edit = Some((di, fi, text, false));
        }
    }
    pub(crate) fn save_filled_copy(&mut self, di: usize) {
        let d = &self.docs[di];
        let stem = d.path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "documento".into());
        let mut dlg = rfd::FileDialog::new().set_title(tr(self.st.lang, "Salva copia compilata", "Save filled copy"))
            .set_file_name(format!("{stem} (compilato).pdf")).add_filter("PDF", &["pdf"]);
        if let Some(dir) = d.path.parent() { dlg = dlg.set_directory(dir); }
        let Some(mut path) = dlg.save_file() else { return };
        if path.extension().map(|e| e.to_string_lossy().to_lowercase()) != Some("pdf".to_string()) { path.set_extension("pdf"); }
        if path == self.docs[di].path {
            self.msg = tr(self.st.lang, "Non sovrascrivo l'originale: scegli un altro nome.", "I will not overwrite the original: choose another name.").into();
            self.msg_at = Some(Instant::now());
            return;
        }
        let tmp = pdfprotect::tmp_path(&path);
        let saved = self.docs[di].pdf.save_to_file(&tmp);
        if saved.is_ok() { let _ = write_choice_values(&tmp, &self.docs[di].form); }
        match saved {
            Ok(_) => {
                let msg = if self.st.lang == Lang::En { format!("Filled copy saved: {}", path.display()) } else { format!("Copia compilata salvata: {}", path.display()) };
                self.queue_save(tmp, path, msg, pdfprotect::AfterSave::FilledCopy(di));
            }
            Err(e) => { let _ = std::fs::remove_file(&tmp); self.msg = format!("Salvataggio non riuscito: {e}"); self.msg_at = Some(Instant::now()); }
        }
    }
}
