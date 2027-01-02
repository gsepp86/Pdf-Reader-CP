use crate::*;
use crate::{settings::*,render::*,save_share_update::*,spooler::*,forms::*,dialogs::*,app_state::*,app_print::*,app_extra::*,app_frame::*};

impl App {
    pub(crate) fn new(cc: &eframe::CreationContext, listener: Option<std::net::TcpListener>, init: Vec<PathBuf>) -> Self {
        let exe = std::env::current_exe().ok().and_then(|p| p.parent().map(|p| p.to_path_buf())).unwrap_or_default();
        let lib = Pdfium::pdfium_platform_library_name_at_path(&exe);
        let bind = match Pdfium::bind_to_library(lib).or_else(|_| Pdfium::bind_to_system_library()) {
            Ok(b) => b,
            Err(_) => { err("Libreria pdfium.dll non trovata. Reinstalla il programma."); std::process::exit(1) }
        };
        let mut v = egui::Visuals::light();
        v.selection.bg_fill = ACCENT;
        // fuoco da tastiera (Tab) ben visibile: bordo scuro spesso, anche sul pulsante rosso principale
        v.selection.stroke = egui::Stroke::new(2.0_f32, Color32::from_gray(20));
        v.widgets.active.bg_stroke = egui::Stroke::new(2.5_f32, Color32::from_gray(20));
        v.widgets.active.expansion = 2.0;
        v.widgets.hovered.bg_stroke = egui::Stroke::new(1.5_f32, Color32::from_gray(80));
        cc.egui_ctx.set_visuals(v);
        let ic = eframe::icon_data::from_png_bytes(ICON).expect("icona");
        let logo = cc.egui_ctx.load_texture("logo", egui::ColorImage::from_rgba_unmultiplied([ic.width as usize, ic.height as usize], &ic.rgba), Default::default());
        let mut printers: Vec<String> = printers::get_printers().into_iter().map(|p| p.name).collect();
        printers.sort_by_key(|p| p.to_lowercase()); // ordine alfabetico
        printers.dedup();
        let mut st = Settings::load();
        st.apply_startup(&printers);
        // vista iniziale delle pagine: scelta nelle impostazioni o come l'ultima volta
        let (thumb_panel, facing) = match st.view {
            PageView::Thumbs => (true, false),
            PageView::Facing => (false, true),
            PageView::Last => (st.thumb_on, st.facing),
        };
        if !printers.contains(&st.printer) {
            st.printer = printers::get_default_printer().map(|p| p.name).or_else(|| printers.first().cloned()).unwrap_or_default();
        }
        let pdfium: &'static Pdfium = Box::leak(Box::new(Pdfium::new(bind))); // vive per tutto il programma: i PDF aperti restano in memoria
        detect_byte_order(pdfium);
        let start_pan = st.start_pan;
        let ipc = listener.map(|l| { let (tx, rx) = std::sync::mpsc::channel(); serve(l, tx, cc.egui_ctx.clone()); rx });
        let mut app = App { pdfium, docs: vec![], tab: Tab::Home, draft: st.clone(), st, printers, show_print: false, prev: 0, pv: None, msg: String::new(), msg_at: None, logo, fs: false, show_info: false, scroll_tab: false, ipc, boot: 0, boot_frames: 0, sel: None, paper: A4, paper_key: (String::new(), String::new()), pv_raw: None, pv_gen: 0, last_size: (0, 0), last_change: Instant::now(), pan: start_pan, search: String::new(), search_hit: None, search_focus: false, jump: false, show_cfg: false, cfg: Settings::default(), cfg_tab: 0, show_pall: false, pa_mode: false, dlg_focus: DlgFocus::default(), over_acc: 0.0, over_at: Instant::now(), edge: (true, false), scroll_reset: None, tabs_overflow: false, task: vec![], tab_drag: None, next_id: 1, quick_rect: egui::Rect::NOTHING, pwd_req: None, form_edit: None, pwd_queue: vec![], pending_save: vec![], upd: Upd::None, upd_rx: None, inst: Inst::None, inst_rx: None, drv_key: String::new(), drv_info: None, drv_sync: false, grp_use: false, grp_pages: vec![], thumb_panel, facing, thumbs: HashMap::new() };
        for a in init { app.open(a); }
        app
    }

    /// Sposta una scheda (trascinandola): STAMPA TUTTO stampa le schede nell'ordine in cui sono disposte.
    pub(crate) fn move_tab(&mut self, from: usize, to: usize) {
        if from >= self.docs.len() || to >= self.docs.len() { return; }
        let cur_id = if let Tab::Doc(i) = self.tab { self.docs.get(i).map(|d| d.id) } else { None };
        let d = self.docs.remove(from);
        self.docs.insert(to, d);
        if let Some(id) = cur_id { if let Some(i) = self.docs.iter().position(|d| d.id == id) { self.tab = Tab::Doc(i); } }
        self.sel = None; self.pv = None; self.pv_raw = None; self.show_print = false; self.scroll_tab = true;
    }

    pub(crate) fn toast(&mut self, s: String) { self.msg = s; self.msg_at = Some(Instant::now()); }

    /// Mette in coda un PDF gia' scritto sul temporaneo: la finestra con la spunta
    /// «Proteggi con password» decide poi salvataggio normale o cifrato.
    pub(crate) fn queue_save(&mut self, tmp: PathBuf, dest: PathBuf, success: String, after: pdfprotect::AfterSave) {
        self.pending_save.push(pdfprotect::PendingSave::new(tmp, dest, success, after, self.st.lang == Lang::En));
    }

    /// Piccola finestra discreta al salvataggio: spunta «Proteggi con password»
    /// non attiva di partenza, password solo se la si attiva.
    pub(crate) fn protect_window(&mut self, ctx: &egui::Context) {
        if self.pending_save.is_empty() { return; }
        let keys = self.dlg_keys(ctx, Dlg::Protect);
        let mut p = self.pending_save.remove(0);
        let (action, id_first, id_last, id_save) = pdfprotect::draw(ctx, &mut p, keys.enter, keys.esc, ACCENT);
        self.dlg_finish(ctx, Dlg::Protect, &keys, id_first, id_last, id_save);
        match action {
            pdfprotect::ProtectAction::None => self.pending_save.insert(0, p),
            pdfprotect::ProtectAction::Cancel => {
                p.discard();
                self.toast(if self.st.lang == Lang::En { "PDF save cancelled".into() } else { "Salvataggio in PDF annullato".into() });
            }
            pdfprotect::ProtectAction::Save => match p.finalize() {
                Ok(protected) => {
                    match p.after {
                        pdfprotect::AfterSave::EditedCopy(di) => if let Some(d) = self.docs.get_mut(di) { d.form_dirty = false; },
                        pdfprotect::AfterSave::FilledCopy(di) => if let Some(d) = self.docs.get_mut(di) { d.form_dirty = false; },
                        pdfprotect::AfterSave::None => {}
                    }
                    let suffix = if protected { if self.st.lang == Lang::En { " (password protected)" } else { " (protetto con password)" } } else { "" };
                    self.toast(format!("{}{suffix}", p.success));
                }
                Err(e) => { p.error = Some(e); self.pending_save.insert(0, p); }
            },
        }
    }

    pub(crate) fn ensure_chars(&mut self, di: usize, page: usize) {
        if di >= self.docs.len() || self.docs[di].text.contains_key(&page) { return; }
        let v = load_chars(&self.docs[di].pdf, page);
        let d = &mut self.docs[di];
        if d.text.len() >= 20 { d.text.clear(); }
        d.text.insert(page, v);
    }

    /// Testo (minuscolo) di una pagina, per la ricerca.
    pub(crate) fn ensure_ptext(&mut self, di: usize, page: usize) {
        if di >= self.docs.len() || self.docs[di].ptext.contains_key(&page) { return; }
        let v: Vec<char> = self.docs[di].pdf.pages().get(page as u16).ok()
            .and_then(|p| p.text().ok().map(|t| t.all().chars().map(|c| c.to_lowercase().next().unwrap_or(c)).collect::<Vec<char>>()))
            .unwrap_or_default();
        self.docs[di].ptext.insert(page, v);
    }

    /// Cerca il risultato successivo/precedente (anche in altre pagine) e porta li' la vista.
    pub(crate) fn search_step(&mut self, di: usize, forward: bool) {
        let q: Vec<char> = self.search.chars().map(|c| c.to_lowercase().next().unwrap_or(c)).collect();
        if q.is_empty() { return; }
        let n = self.docs[di].sizes.len();
        let p0 = self.docs[di].cur;
        let from = self.search_hit.filter(|(p, _)| *p == p0).map(|(_, s)| s);
        let mut found = None;
        for k in 0..=n {
            let p = if forward { (p0 + k) % n } else { (p0 + n - k % n) % n };
            self.ensure_ptext(di, p);
            let hits = find_all(&self.docs[di].ptext[&p], &q);
            let pick = if forward { hits.iter().copied().find(|&h| k > 0 || from.map_or(true, |f| h > f)) }
                       else { hits.iter().copied().rev().find(|&h| k > 0 || from.map_or(true, |f| h < f)) };
            if let Some(h) = pick { found = Some((p, h)); break; }
        }
        match found {
            Some((p, h)) => { self.docs[di].cur = p; self.search_hit = Some((p, h)); self.jump = true; }
            None => { let t = self.search.clone(); self.toast(format!("Nessun risultato per «{t}»")); }
        }
    }

    pub(crate) fn selected_text(&self) -> Option<String> {
        let s = self.sel.as_ref()?;
        let ch = self.docs.get(s.doc)?.text.get(&s.page)?;
        let (lo, hi) = (s.a.min(s.b), s.a.max(s.b));
        let t: String = ch.get(lo..=hi)?.iter().map(|c| c.c).filter(|c| *c >= ' ' || matches!(*c, '\n' | '\r' | '\t')).collect();
        if t.trim().is_empty() { None } else { Some(t) }
    }

    /// Apre un PDF (con la password, se serve). Se e' protetto da password e non e' stata data, restituisce Load::NeedPwd.
    pub(crate) fn open_with(&mut self, path: PathBuf, pwd: Option<&'static str>) -> Load { // pdfium-render lega la vita del documento a quella della password
        // gia' aperto: passa a quella scheda invece di duplicarla
        if let Some(i) = self.docs.iter().position(|d| d.path == path) { self.tab = Tab::Doc(i); self.scroll_tab = true; return Load::Ok; }
        let pdf = match self.pdfium.load_pdf_from_file(&path, pwd) {
            Ok(d) => d,
            Err(PdfiumError::PdfiumLibraryInternalError(PdfiumInternalError::PasswordError)) => return Load::NeedPwd,
            Err(e) => return Load::Fail(format!("{e:?}")),
        };
        let sizes: Vec<(f32, f32)> = pdf.pages().iter().map(|p| (p.width().value, p.height().value)).collect();
        if sizes.is_empty() { return Load::Fail("il documento non contiene pagine".into()); }
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let id = self.next_id; self.next_id += 1;
        let form = load_form_fields(&pdf);
                    self.docs.push(Doc { id, pdf, form, form_dirty: false, path, name, sizes, cur: 0, zoom: 1.0, fitpage: self.st.fit_page, tex: HashMap::new(), text: HashMap::new(), ptext: HashMap::new() });
        self.tab = Tab::Doc(self.docs.len() - 1);
        self.scroll_tab = true;
        Load::Ok
    }

    pub(crate) fn open(&mut self, path: PathBuf) {
        match self.open_with(path.clone(), None) {
            Load::Ok => {}
            Load::NeedPwd => { // chiede la password (se ce ne sono piu' di una, in coda)
                if self.pwd_req.is_some() { self.pwd_queue.push(path); }
                else { self.pwd_req = Some(PwdReq { path, text: String::new(), wrong: false, first: true }); }
            }
            Load::Fail(e) => err(&format!("Impossibile aprire il file:\n{}\n\nDettaglio: {e}", path.display())),
        }
    }

    pub(crate) fn next_pwd(&mut self) {
        self.pwd_req = if self.pwd_queue.is_empty() { None } else { Some(PwdReq { path: self.pwd_queue.remove(0), text: String::new(), wrong: false, first: true }) };
    }

    /// Finestra "PDF protetto da password".
    pub(crate) fn pwd_window(&mut self, ctx: &egui::Context) {
        let Some(mut req) = self.pwd_req.take() else { return };
        let keys = self.dlg_keys(ctx, Dlg::Pwd);
        let (mut ok, mut cancel, mut open) = (keys.enter, keys.esc, true);
        let (mut id_first, mut id_last) = (None, None);
        let name = req.path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        egui::Window::new("PDF protetto da password").open(&mut open).collapsible(false).resizable(false)
            .pivot(egui::Align2::CENTER_CENTER).default_pos(ctx.screen_rect().center()).show(ctx, |ui| {
            ui.set_min_width(380.0);
            ui.label(format!("Il file «{}» è protetto da password.", short(&name, 48)));
            if req.wrong { ui.label(RichText::new("Password errata, riprova.").strong().color(ACCENT)); }
            let r = ui.add(egui::TextEdit::singleline(&mut req.text).password(true).hint_text("Password").desired_width(320.0));
            if req.first { r.request_focus(); req.first = false; }
            id_first = Some(r.id);
            if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) { ok = true; }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.add(Button::new(RichText::new("Apri").strong().color(Color32::WHITE)).fill(ACCENT).min_size(Vec2::new(100.0, 32.0))).clicked() { ok = true; }
                let r = ui.add(Button::new("Annulla").min_size(Vec2::new(100.0, 32.0)));
                id_last = Some(r.id);
                if r.clicked() { cancel = true; }
            });
        });
        self.dlg_finish(ctx, Dlg::Pwd, &keys, id_first, id_last, None);
        if cancel || !open { self.next_pwd(); return; }
        if ok {
            // la password serve solo durante la lettura del file, ma pdfium-render la lega al documento:
            // la rendo 'static (pochi byte, una volta per apertura)
            let pwd: &'static str = Box::leak(req.text.clone().into_boxed_str());
            match self.open_with(req.path.clone(), Some(pwd)) {
                Load::Ok => { self.next_pwd(); return; }
                Load::NeedPwd => { req.wrong = true; req.text.clear(); req.first = true; }
                Load::Fail(e) => { err(&format!("Impossibile aprire il file:\n{}\n\nDettaglio: {e}", req.path.display())); self.next_pwd(); return; }
            }
        }
        self.pwd_req = Some(req);
    }

    pub(crate) fn pick(&mut self) {
        if let Some(v) = rfd::FileDialog::new().add_filter("PDF", &["pdf"]).set_title("Apri PDF").pick_files() {
            for p in v { self.open(p); }
        }
    }

    pub(crate) fn get_tex(&mut self, ctx: &egui::Context, di: usize, page: usize, width: i32) -> Option<egui::TextureHandle> {
        if let Some(t) = self.docs[di].tex.get(&(page, width)) { return Some(t.clone()); }
        // mentre ridimensioni o fai zoom mostro la versione gia' pronta (scalata) e rifaccio il rendering a riposo: niente blocchi
        if self.last_change.elapsed() < Duration::from_millis(180) {
            if let Some(t) = self.docs[di].tex.iter().filter(|(k, _)| k.0 == page).min_by_key(|(k, _)| (k.1 - width).abs()).map(|(_, t)| t.clone()) {
                ctx.request_repaint_after(Duration::from_millis(200));
                return Some(t);
            }
        }
        let (w, h, d) = render(&self.docs[di].pdf, page, width)?;
        let t = ctx.load_texture("page", egui::ColorImage::from_rgba_unmultiplied([w, h], &d), egui::TextureOptions::LINEAR);
        let doc = &mut self.docs[di];
        doc.tex.retain(|k, _| k.0 != page);
        if doc.tex.len() >= 6 { doc.tex.clear(); }
        doc.tex.insert((page, width), t.clone());
        Some(t)
    }

    /// Disegna una pagina nell'area documento e ne gestisce la selezione del testo.
    /// Restituisce (pagina senza testo selezionabile, copia richiesta).
    pub(crate) fn page_view(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, i: usize, page: usize, w: f32, h: f32, centered: bool) -> (bool, bool) {
        let (mut no_text, mut copy_req) = (false, false);
        let mut form_click: Option<usize> = None;
        let bucket = (((w * ctx.pixels_per_point()) as i32).clamp(800, 3200) + 399) / 400 * 400;
        let Some(t) = self.get_tex(ctx, i, page, bucket) else { return (false, false) };
        let (pw, ph) = self.docs[i].sizes[page];
        let empty: Vec<TCh> = Vec::new();
        let loaded = self.docs[i].text.contains_key(&page);
        let chars = self.docs[i].text.get(&page).unwrap_or(&empty);
        let ptext = self.docs[i].ptext.get(&page);
        let sel = &mut self.sel;
        let pan = self.pan;
        let shit = self.search_hit;
        let q: Vec<char> = self.search.chars().map(|c| c.to_lowercase().next().unwrap_or(c)).collect();
        let img = egui::Image::new(egui::load::SizedTexture::new(t.id(), Vec2::new(w, h))).sense(sense_no_focus(true, !pan));
        let resp = if centered { ui.vertical_centered(|ui| ui.add(img)).inner } else { ui.add(img) };
        let to_pt = |p: egui::Pos2| ((p.x - resp.rect.min.x) / w * pw, ph - (p.y - resp.rect.min.y) / h * ph);
        let rect_of = |c: &TCh| egui::Rect::from_min_max(
            egui::pos2(resp.rect.min.x + c.r[0] / pw * w, resp.rect.min.y + (ph - c.r[3]) / ph * h),
            egui::pos2(resp.rect.min.x + c.r[2] / pw * w, resp.rect.min.y + (ph - c.r[1]) / ph * h));
        if resp.hovered() {
            if pan { ctx.set_cursor_icon(if ui.input(|i| i.pointer.primary_down()) { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Grab }); }
            else if !loaded || !chars.is_empty() { ctx.set_cursor_icon(egui::CursorIcon::Text); }
        }
        if !pan {
            if resp.drag_started() {
                if loaded && chars.is_empty() { no_text = true; }
                *sel = resp.interact_pointer_pos().and_then(|p| { let (x, y) = to_pt(p); hit(chars, x, y) }).map(|k| Sel { doc: i, page, a: k, b: k });
            } else if resp.dragged() {
                if let (Some(p), Some(s)) = (resp.interact_pointer_pos(), sel.as_mut()) {
                    let (x, y) = to_pt(p);
                    if let Some(k) = hit(chars, x, y) { s.b = k; }
                }
            } else if resp.clicked() {
                *sel = None;
                if let Some(pos) = resp.interact_pointer_pos() {
                    let (x, y) = to_pt(pos);
                    if let Some(fi) = self.docs[i].form.iter().position(|f| f.page == page && x >= f.rect[0] && x <= f.rect[2] && y >= f.rect[1] && y <= f.rect[3]) {
                        form_click = Some(fi);
                    }
                }
            }
        }
        // risultati della ricerca (giallo; quello corrente arancione)
        if let (false, Some(tx)) = (q.is_empty(), ptext) {
            let cur_hit = shit.filter(|(p, _)| *p == page).map(|(_, st)| st);
            for st in find_all(tx, &q) {
                let col = if Some(st) == cur_hit { Color32::from_rgba_unmultiplied(255, 140, 0, 150) } else { Color32::from_rgba_unmultiplied(255, 214, 0, 110) };
                for c in chars.iter().skip(st).take(q.len()) { if c.r[2] - c.r[0] >= 0.01 { ui.painter().rect_filled(rect_of(c), 0.0, col); } }
            }
        }
        // testo selezionato
        if let Some(s) = sel.as_ref() {
            let (lo, hi) = (s.a.min(s.b), s.a.max(s.b));
            for c in chars.iter().skip(lo).take(hi + 1 - lo) { if c.r[2] - c.r[0] >= 0.01 { ui.painter().rect_filled(rect_of(c), 0.0, Color32::from_rgba_unmultiplied(51, 144, 255, 90)); } }
        }
        // campi modulo: bordo azzurro, X sulle checkbox compilate, valore scelte
        for fld in self.docs[i].form.iter().filter(|f| f.page == page) {
            let fr = egui::Rect::from_min_max(
                egui::pos2(resp.rect.min.x + fld.rect[0] / pw * w, resp.rect.min.y + (ph - fld.rect[3]) / ph * h),
                egui::pos2(resp.rect.min.x + fld.rect[2] / pw * w, resp.rect.min.y + (ph - fld.rect[1]) / ph * h));
            ui.painter().rect_stroke(fr, 0.0, egui::Stroke::new(1.2_f32, Color32::from_rgb(70, 140, 220)));
            if fld.checked && matches!(fld.kind, FormKind::Check | FormKind::Radio) {
                ui.painter().line_segment([fr.min + egui::vec2(2.0, 2.0), fr.max - egui::vec2(2.0, 2.0)], egui::Stroke::new(1.8_f32, Color32::BLACK));
                ui.painter().line_segment([egui::pos2(fr.min.x + 2.0, fr.max.y - 2.0), egui::pos2(fr.max.x - 2.0, fr.min.y + 2.0)], egui::Stroke::new(1.8_f32, Color32::BLACK));
            }
            if fld.kind == FormKind::Choice && !fld.value.is_empty() {
                let fs = (fr.height() * 0.62).clamp(8.0, 22.0);
                let galley = ui.painter().layout_no_wrap(fld.value.clone(), egui::FontId::proportional(fs), Color32::BLACK);
                ui.painter().galley(egui::pos2(fr.min.x + 3.0, fr.center().y - galley.size().y / 2.0), galley, Color32::BLACK);
            }
        }
        resp.context_menu(|ui| {
            if ui.button("Copia").clicked() { copy_req = true; ui.close_menu(); }
            if ui.button("Seleziona tutto").clicked() {
                let mut it = chars.iter().enumerate().filter(|(_, c)| c.r[2] - c.r[0] > 0.01 && c.r[3] - c.r[1] > 0.01).map(|(k, _)| k);
                if let Some(a) = it.next() { let b = it.last().unwrap_or(a); *sel = Some(Sel { doc: i, page, a, b }); }
                ui.close_menu();
            }
        });
        if let Some(fi) = form_click {
            let fld = self.docs[i].form[fi].clone();
            if matches!(fld.kind, FormKind::Check | FormKind::Radio) {
                let d = &mut self.docs[i];
                if fld.kind == FormKind::Radio { for f in d.form.iter_mut().filter(|f| f.kind == FormKind::Radio) { f.checked = false; } }
                d.form[fi].checked = !fld.checked || fld.kind == FormKind::Radio;
                let f2 = d.form[fi].clone();
                apply_form_value(&mut d.pdf, &f2);
                d.form_dirty = true;
                d.tex.retain(|k, _| k.0 != page);
                self.pv = None; self.pv_raw = None;
            } else {
                self.form_edit = Some((i, fi, fld.value.clone(), true));
            }
        }
        (no_text, copy_req)
    }

    /// Texture della miniatura di una pagina (resa a bassa risoluzione la prima volta che serve).
    pub(crate) fn thumb_tex(&mut self, ctx: &egui::Context, di: usize, page: usize) -> Option<egui::TextureHandle> {
        let id = self.docs.get(di)?.id;
        if let Some(t) = self.thumbs.get(&(id, page)) { return Some(t.clone()); }
        let (w, h, b) = render(&self.docs[di].pdf, page, 120)?;
        let t = ctx.load_texture("thumb", egui::ColorImage::from_rgba_unmultiplied([w, h], &b), egui::TextureOptions::LINEAR);
        if self.thumbs.len() > 240 { self.thumbs.clear(); }
        self.thumbs.insert((id, page), t.clone());
        Some(t)
    }

    /// Mini anteprime delle pagine accanto al documento: clic su una miniatura per saltare a quella pagina.
    pub(crate) fn thumbs_panel(&mut self, ctx: &egui::Context, di: usize) {
        let (n, cur) = { let d = &self.docs[di]; (d.sizes.len(), d.cur) };
        let mut go = None;
        egui::SidePanel::left("page_thumbs").resizable(false).exact_width(158.0)
            .frame(egui::Frame::none().fill(Color32::from_gray(232)).inner_margin(egui::Margin::symmetric(4.0, 4.0)))
            .show(ctx, |ui| {
                ui.label(RichText::new(format!("PAGINE · {n}")).strong().small().color(ACCENT));
                ui.add_space(2.0);
                let row_h = 152.0;
                egui::ScrollArea::vertical().auto_shrink([false, false]).show_rows(ui, row_h, n, |ui, range| {
                    for p in range {
                        let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), row_h - 8.0), egui::Sense::click());
                        if p == cur { ui.painter().rect_filled(rect.shrink(2.0), 4.0, Color32::from_rgb(250, 218, 218)); }
                        if resp.hovered() { ui.painter().rect_stroke(rect.shrink(2.0), 4.0, egui::Stroke::new(1.5_f32, ACCENT)); }
                        if resp.has_focus() { ui.painter().rect_stroke(rect.shrink(2.0), 4.0, egui::Stroke::new(2.5_f32, ACCENT)); }
                        if let Some(t) = self.thumb_tex(ctx, di, p) {
                            let sz = t.size_vec2();
                            let max = Vec2::new(rect.width() - 14.0, rect.height() - 24.0);
                            let k = (max.x / sz.x).min(max.y / sz.y);
                            let s = Vec2::new(sz.x * k, sz.y * k);
                            let r = egui::Rect::from_center_size(egui::pos2(rect.center().x, rect.center().y - 5.0), s);
                            ui.painter().image(t.id(), r, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                            ui.painter().rect_stroke(r, 0.0, egui::Stroke::new(1.0_f32, Color32::from_gray(150)));
                        }
                        ui.painter().text(egui::pos2(rect.center().x, rect.bottom() - 7.0), egui::Align2::CENTER_CENTER, (p + 1).to_string(), egui::FontId::proportional(11.0), Color32::from_gray(60));
                        if resp.clicked() { go = Some(p); }
                    }
                });
            });
        if let Some(p) = go { self.docs[di].cur = p; self.sel = None; self.jump = false; self.scroll_reset = Some(false); }
    }

}
