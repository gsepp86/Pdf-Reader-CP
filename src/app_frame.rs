use crate::*;
use crate::{settings::*,render::*,save_share_update::*,spooler::*,forms::*,dialogs::*,app_state::*,app_open::*,app_print::*,app_extra::*};

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _f: &mut eframe::Frame) {
        let before = self.st.clone();
        self.dlg_focus.frame_focused = ctx.memory(|m| m.focused());
        if self.form_edit.is_some() { self.form_window(ctx); }
        // Avvio finestra: su Windows/eframe lo stato puo' dire "ingrandita" mentre il rettangolo
        // resta quello ridotto e spostato in basso (succede soprattutto con with_active(false),
        // cioe' "secondo piano", e con la finestra senza bordi). Quindi non basta controllare
        // `maximized`: si verifica anche che la larghezza reale copra quasi tutto il monitor e,
        // se non e' cosi', si forza un ripristino+ingrandimento nei primi fotogrammi.
        // La dimensione minima si applica solo a finestra assestata: impostarla alla creazione,
        // insieme a with_maximized, e' una delle cause del rettangolo sbagliato.
        if self.boot < 3 {
            self.boot_frames += 1;
            ctx.request_repaint();
            let (maxed, inner_w, monitor_w) = ctx.input(|i| {
                let v = i.viewport();
                (v.maximized, v.inner_rect.map(|r| r.width()), v.monitor_size.map(|s| s.x))
            });
            let really_max = maxed == Some(true) && match (inner_w, monitor_w) {
                (Some(w), Some(m)) if m > 0.0 => w >= m * 0.92,
                _ => true,
            };
            if !self.st.start_max || really_max {
                if self.boot_frames >= 3 {
                    ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(egui::vec2(800.0, 500.0)));
                    self.boot = 3;
                }
            } else if self.boot == 0 && self.boot_frames >= 3 {
                if maxed == Some(true) {
                    // dice ingrandita ma il rettangolo e' quello ridotto: Maximized(true) da solo
                    // sarebbe un no-op, serve prima ripristinare
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
                    self.boot = 1;
                } else {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
                    self.boot = 2;
                }
                self.boot_frames = 0;
            } else if self.boot == 1 && self.boot_frames >= 2 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
                self.boot = 2;
                self.boot_frames = 0;
            } else if self.boot == 2 && self.boot_frames >= 5 {
                ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(egui::vec2(800.0, 500.0)));
                self.boot = 3;
            }
        }
        // PDF inviati da un secondo avvio del programma: si aprono qui, in nuove schede
        let msgs: Vec<Ipc> = self.ipc.as_ref().map(|r| r.try_iter().collect::<Vec<Ipc>>()).unwrap_or_default();
        if !msgs.is_empty() && !self.st.background { // in secondo piano: i file si aprono senza portare la finestra davanti
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        for m in msgs { if let Ipc::Open(p) = m { self.open(p); } }
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
        for p in dropped { self.open(p); }
        let dlg = self.dlg_open(); // con un dialogo aperto le scorciatoie sotto non agiscono
        let (mut o, mut pd, mut q, mut all, mut save_filled) = (false, false, false, false, false);
        ctx.input_mut(|i| {
            o |= i.consume_key(egui::Modifiers::COMMAND, egui::Key::O);
            q |= i.consume_key(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::P);
            pd |= i.consume_key(egui::Modifiers::COMMAND, egui::Key::P);
        });
        if dlg { o = false; pd = false; q = false; }
        if ctx.input(|i| i.key_pressed(egui::Key::F11)) { self.fs = !self.fs; ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fs)); }
        if self.fs && !dlg && self.dlg_focus.frame_focused.is_none() && !ctx.memory(|m| m.any_popup_open())
            && !self.task.iter().any(|t| t.quick && Instant::now() < t.start)
            && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.fs = false; ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
        }
        if let Tab::Doc(i) = self.tab {
            if !dlg && !ctx.wants_keyboard_input() {
                let (nx, pv, z) = ctx.input(|i| (i.key_pressed(egui::Key::PageDown) || i.key_pressed(egui::Key::ArrowRight), i.key_pressed(egui::Key::PageUp) || i.key_pressed(egui::Key::ArrowLeft), i.zoom_delta()));
                let step = if self.facing { 2 } else { 1 };
                if let Some(d) = self.docs.get_mut(i) {
                    if nx && d.cur + step < d.sizes.len() { d.cur += step; }
                    if pv && d.cur > 0 { d.cur = d.cur.saturating_sub(step); }
                    if z != 1.0 { d.zoom = (d.zoom * z).clamp(0.3, 4.0); }
                }
            }
        }

        // ---- UNICA barra = barra del titolo: [icona][File][schede ............][trascina][stampa][- o x] ----
        let (mut ctrl_w, mut next_t, mut prev_t) = (false, false, false);
        ctx.input_mut(|i| {
            prev_t = i.consume_key(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::Tab);
            next_t = i.consume_key(egui::Modifiers::COMMAND, egui::Key::Tab);
            ctrl_w = i.consume_key(egui::Modifiers::COMMAND, egui::Key::W);
        });
        if dlg { ctrl_w = false; next_t = false; prev_t = false; }
        let typing = ctx.wants_keyboard_input();
        let mut sel_all = false;
        let mut no_text = false;
        let (mut search_next, mut search_prev) = (false, false);
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::F)) { if !dlg { self.search_focus = true; } }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Comma)) { if !dlg { self.show_cfg = true; self.cfg = self.st.clone(); } }
        if !typing && !dlg {
            ctx.input_mut(|i| {
                if i.consume_key(egui::Modifiers::NONE, egui::Key::H) { self.pan = true; }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::T) { self.pan = false; }
            });
        }
        let mut copy_req = !typing && !dlg && ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Copy)));
        if !typing && !dlg { ctx.input_mut(|i| { sel_all = i.consume_key(egui::Modifiers::COMMAND, egui::Key::A); }); }
        let n_docs = self.docs.len();
        if n_docs > 0 {
            let i = if let Tab::Doc(i) = self.tab { i } else { 0 };
            if next_t { self.tab = Tab::Doc((i + 1) % n_docs); self.scroll_tab = true; }
            if prev_t { self.tab = Tab::Doc((i + n_docs - 1) % n_docs); self.scroll_tab = true; }
        }
        let has_docs = n_docs > 0;
        let cur_doc = if let Tab::Doc(i) = self.tab { Some(i) } else { None };
        let maxed = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let mut close: Option<usize> = None;
        let (mut tabs_w, mut tabs_avail) = (0.0_f32, 0.0_f32);
        let mut reorder: Option<(usize, usize)> = None;
        let (mut close_all, mut show_info, mut quit, mut fs_toggle) = (false, false, false, false);
        let mut share_act: Option<share::Act> = None;
        let mut quick_rect: Option<egui::Rect> = None;
        let want_scroll = std::mem::take(&mut self.scroll_tab);
        // totale delle copie calcolato al volo: basta fermare il mouse su STAMPA TUTTO
        let all_tip = if has_docs {
            let c = self.st.copies.max(1) as usize;
            let mut s = self.st.clone();
            s.sel = PageSel::All;
            let pagine: usize = self.docs.iter().map(|d| d.sizes.len()).sum();
            let fogli: usize = self.docs.iter().map(|d| sheets_for(&s, d.id, &(0..d.sizes.len()).collect::<Vec<_>>()).len()).sum();
            format!("STAMPA TUTTO: tutte le schede aperte, ognuna per intero\n{pagine} pagine in {} schede · {fogli} fogli per copia × {c} copie = {} fogli da stampare", self.docs.len(), fogli * c)
        } else { "STAMPA TUTTO: tutte le schede aperte, ognuna per intero".to_string() };
        egui::TopBottomPanel::top("top")
            .exact_height(if self.tabs_overflow { 52.0 } else { 38.0 })
            .frame(egui::Frame::none().fill(BAR).inner_margin(egui::Margin::symmetric(6.0, 3.0)))
            .show(ctx, |ui| {
                // tutta la barra e' una maniglia: trascinando negli spazi liberi si sposta la finestra; doppio clic = ingrandisci/ripristina
                let bar = ui.interact(ui.max_rect(), egui::Id::new("titlebar_drag"), sense_no_focus(true, true));
                if bar.drag_started() { ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag); }
                if bar.double_clicked() { ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maxed)); }
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icon_btn(ui, Ic::Close, "Chiudi", true) { quit = true; }
                        if icon_btn(ui, Ic::Max, if maxed { "Ripristina" } else { "Massimizza" }, true) { ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maxed)); }
                        if icon_btn(ui, Ic::Min, "Riduci a icona", true) { ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true)); }
                        ui.separator();
                        all |= icon_btn(ui, Ic::All, &all_tip, has_docs);
                        let (qk, qr) = icon_btn_rect(ui, Ic::Quick, "Stampa subito: scheda corrente, ultime impostazioni (Ctrl+Maiusc+P)", cur_doc.is_some(), false);
                        q |= qk; quick_rect = Some(qr);
                        pd |= icon_btn(ui, Ic::Preview, "Stampa… con anteprima (Ctrl+P)", cur_doc.is_some());
                        ui.separator();
                        if icon_btn_a(ui, Ic::Pan, "Sposta la pagina con il mouse (H)", cur_doc.is_some(), self.pan).0 { self.pan = true; }
                        if icon_btn_a(ui, Ic::Sel, "Seleziona testo (T)", cur_doc.is_some(), !self.pan).0 { self.pan = false; }
                        let (_, drag) = ui.allocate_exact_size(Vec2::new(56.0, 28.0), sense_no_focus(true, true));
                        if drag.drag_started() { ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag); }
                        if drag.double_clicked() { ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maxed)); }
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.image(egui::load::SizedTexture::new(self.logo.id(), Vec2::splat(24.0)));
                            ui.menu_button(RichText::new("File").strong().color(ACCENT), |ui| {
                                ui.set_min_width(260.0);
                                if mi(ui, "Apri…", "Ctrl+O", true) { o = true; }
                                if mi(ui, "Chiudi scheda", "Ctrl+W", cur_doc.is_some()) { ctrl_w = true; }
                                if mi(ui, "Chiudi tutte le schede", "", has_docs) { close_all = true; }
                                ui.separator();
                                if mi(ui, "Copia testo selezionato", "Ctrl+C", cur_doc.is_some()) { copy_req = true; }
                                if mi(ui, "Seleziona tutto il testo", "Ctrl+A", cur_doc.is_some()) { sel_all = true; }
                                ui.separator();
                                if mi(ui, tr(self.st.lang, "Salva copia compilata…", "Save filled copy…"), "", cur_doc.map(|i| !self.docs[i].form.is_empty()).unwrap_or(false)) { save_filled = true; }
                                if mi(ui, "Stampa…", "Ctrl+P", cur_doc.is_some()) { pd = true; }
                                if mi(ui, "Stampa subito", "Ctrl+Maiusc+P", cur_doc.is_some()) { q = true; }
                                if mi(ui, "STAMPA TUTTO", "", has_docs) { all = true; }
                                ui.add_enabled_ui(cur_doc.is_some(), |ui| {
                                    ui.menu_button("Condividi…", |ui| {
                                        ui.set_min_width(330.0);
                                        if mi(ui, "Copia file (incollalo in WhatsApp o e-mail)", "", true) { share_act = Some(share::Act::CopyFile); }
                                        if mi(ui, "Invia via e-mail…", "", true) { share_act = Some(share::Act::Mail); }
                                        if mi(ui, "Apri WhatsApp Web…", "", true) { share_act = Some(share::Act::WhatsApp); }
                                        ui.separator();
                                        if mi(ui, "Copia percorso", "", true) { share_act = Some(share::Act::CopyPath); }
                                        if mi(ui, "Mostra nella cartella", "", true) { share_act = Some(share::Act::Reveal); }
                                    });
                                });
                                ui.menu_button("Stampante", |ui| {
                                    for p in &self.printers {
                                        if ui.selectable_label(self.st.printer == *p, p.as_str()).clicked() { self.st.printer = p.clone(); ui.close_menu(); }
                                    }
                                });
                                ui.menu_button("Pagine per foglio", |ui| {
                                    for k in NUPS {
                                        if ui.selectable_label(self.st.nup == k, format!("{k} su 1")).clicked() { self.st.nup = k; ui.close_menu(); }
                                    }
                                });
                                ui.menu_button("Visualizzazione pagine", |ui| {
                                    ui.set_min_width(250.0);
                                    if ui.checkbox(&mut self.thumb_panel, "Mini anteprime sulla sinistra").changed() && self.thumb_panel { self.facing = false; }
                                    if ui.checkbox(&mut self.facing, "Pagine affiancate (2 per volta)").changed() && self.facing { self.thumb_panel = false; }
                                    ui.separator();
                                    ui.label(RichText::new("La vista predefinita all'avvio si sceglie in Impostazioni.").weak().small());
                                });
                                ui.separator();
                                if mi(ui, "Schermo intero", "F11", true) { fs_toggle = true; }
                                ui.checkbox(&mut self.st.background, "Apri sempre in secondo piano")
                                    .on_hover_text("Aprendo altri PDF la finestra del programma non passa davanti: non perdi il focus su quello che stai usando");
                                ui.separator();
                                if mi(ui, tr(self.st.lang, "Impostazioni…", "Settings…"), "Ctrl+,", true) { self.show_cfg = true; self.cfg = self.st.clone(); }
                                if mi(ui, "Info", "", true) { show_info = true; }
                                if mi(ui, "Esci", "", true) { quit = true; }
                            });
                            { // barra di scorrimento sotto le schede: compare solo quando servono, occupa 6 px e non le copre
                                let mut sc = egui::style::ScrollStyle::solid();
                                sc.bar_width = 5.0; sc.bar_inner_margin = 1.0; sc.bar_outer_margin = 0.0;
                                ui.spacing_mut().scroll = sc;
                                tabs_avail = ui.available_width();
                            }
                            egui::ScrollArea::horizontal().id_salt("tabs").drag_to_scroll(false).auto_shrink([false, false]).show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 2.0;
                                    let mut rects: Vec<egui::Rect> = vec![];
                                    for i in 0..self.docs.len() {
                                        let sel = self.tab == Tab::Doc(i);
                                        let (r, x) = tab_widget(ui, &short(&self.docs[i].name, 24), sel, &self.docs[i].name, if self.tabs_overflow { Some(i + 1) } else { None });
                                        if x || r.middle_clicked() { close = Some(i); } else if r.clicked() { self.tab = Tab::Doc(i); }
                                        rects.push(r.rect);
                                        if r.drag_started() { self.tab_drag = Some(i); }
                                        if sel && want_scroll { r.scroll_to_me(Some(egui::Align::Center)); }
                                    }
                                    // trascinamento di una scheda: segno di inserimento e spostamento al rilascio
                                    if let Some(from) = self.tab_drag {
                                        ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
                                        if let (Some(pp), false) = (ctx.input(|i| i.pointer.hover_pos().or(i.pointer.interact_pos())), rects.is_empty()) {
                                            let ins = rects.iter().filter(|r| r.center().x < pp.x).count();
                                            let x = if ins < rects.len() { rects[ins].left() - 1.0 } else { rects[rects.len() - 1].right() + 1.0 };
                                            let top = rects[0].top();
                                            ui.painter().line_segment([egui::pos2(x, top), egui::pos2(x, top + 26.0)], egui::Stroke::new(2.5_f32, ACCENT));
                                            if !ctx.input(|i| i.pointer.primary_down()) {
                                                let to = if ins > from { ins - 1 } else { ins };
                                                if to != from { reorder = Some((from, to)); }
                                                self.tab_drag = None;
                                            }
                                        } else { self.tab_drag = None; }
                                    }
                                    tabs_w = ui.min_rect().width();
                                });
                            });
                        });
                    });
                });
            });
        if let Some(r) = quick_rect { self.quick_rect = r; }
        if let Some(act) = share_act { self.share_current(act, ctx); }
        if save_filled { if let Some(i) = cur_doc { self.save_filled_copy(i); } }
        if quit { ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
        if fs_toggle { self.fs = !self.fs; ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fs)); }
        if show_info { self.show_info = true; }
        if ctrl_w { close = cur_doc; }
        if close_all { self.docs.clear(); self.tab = Tab::Home; self.show_print = false; self.pv = None; self.pv_raw = None; }
        if let Some((from, to)) = reorder { self.move_tab(from, to); }
        if tabs_w > 0.0 { // schede troppe per la barra: compaiono i numeri sotto le schede
            let ov = tabs_w > tabs_avail + 1.0;
            if ov != self.tabs_overflow { self.tabs_overflow = ov; ctx.request_repaint(); }
        }
        if let Some(i) = close.filter(|&i| i < self.docs.len()) {
            self.docs.remove(i);
            self.tab = match self.tab { Tab::Doc(j) if j == i => Tab::Home, Tab::Doc(j) if j > i => Tab::Doc(j - 1), t => t };
            self.show_print = false; self.pv = None; self.pv_raw = None;
        }

        // ---- testo selezionabile: carica i caratteri della pagina e gestisce "seleziona tutto" ----
        if close_all || close.is_some() { self.sel = None; }
        if let Tab::Doc(i) = self.tab {
            if i < self.docs.len() {
                let cur = self.docs[i].cur;
                if self.sel.as_ref().map_or(false, |s| s.doc != i || s.page != cur) { self.sel = None; }
                let searching = !self.search.is_empty();
                if sel_all || searching || ctx.input(|i| i.pointer.primary_pressed()) { self.ensure_chars(i, cur); } // il testo si legge solo quando serve
                if searching { self.ensure_ptext(i, cur); }
                if sel_all {
                    let boxed: Vec<usize> = self.docs[i].text[&cur].iter().enumerate().filter(|(_, c)| c.r[2] - c.r[0] > 0.01 && c.r[3] - c.r[1] > 0.01).map(|(k, _)| k).collect();
                    self.sel = match (boxed.first(), boxed.last()) { (Some(&a), Some(&b)) => Some(Sel { doc: i, page: cur, a, b }), _ => { no_text = true; None } };
                }
            }
        } else { self.sel = None; }

        // ---- mini anteprime delle pagine accanto al documento ----
        if self.thumb_panel && !self.facing {
            if let Tab::Doc(i) = self.tab { if i < self.docs.len() { self.thumbs_panel(ctx, i); } }
        }

        // ---- area documento: occupa tutto lo spazio rimasto ----
        egui::CentralPanel::default().frame(egui::Frame::none().fill(Color32::from_rgb(107, 114, 128))).show(ctx, |ui| match self.tab {
            Tab::Home => {
                egui::Frame::none().fill(Color32::WHITE).show(ui, |ui| {
                    ui.set_min_size(ui.available_size());
                    ui.vertical_centered(|ui| {
                        ui.add_space(80.0);
                        ui.image(egui::load::SizedTexture::new(self.logo.id(), Vec2::splat(96.0)));
                        ui.heading("PDF Reader CP");
                        ui.label("Trascina qui un PDF oppure premi Apri.");
                        if ui.button("Apri PDF…").clicked() { o = true; }
                    });
                });
            }
            Tab::Doc(i) => {
                if i >= self.docs.len() { return; }
                let (cur, zoom, fp) = (self.docs[i].cur, self.docs[i].zoom, self.docs[i].fitpage);
                let n_pages = self.docs[i].sizes.len();
                let pair = self.facing && cur + 1 < n_pages; // pagine affiancate: due per volta
                let gap = 10.0;
                let av = ui.available_size();
                let mut dims: Vec<(usize, f32, f32)> = Vec::with_capacity(2);
                for k in 0..if pair { 2 } else { 1 } {
                    let p = cur + k;
                    let (pw, ph) = self.docs[i].sizes[p];
                    let maxw = if pair { ((av.x - gap - 18.0) / 2.0).max(60.0) } else { (av.x - 16.0).max(60.0) };
                    let maxh = (av.y - 8.0).max(60.0);
                    let base = if fp || pair { maxw.min(maxh * pw / ph) } else { maxw };
                    let w = (base * zoom).max(50.0);
                    dims.push((p, w, w * ph / pw));
                }
                let sz = (dims.iter().map(|d| d.1).sum::<f32>() as i32, dims.iter().map(|d| d.2).fold(0.0_f32, f32::max) as i32);
                if sz != self.last_size { self.last_size = sz; self.last_change = Instant::now(); }
                // salto al risultato della ricerca: porta in vista il punto trovato (nella vista affiancata cambia gia' pagina)
                let target_y = if self.jump && !pair {
                    let (ph, h) = (self.docs[i].sizes[cur].1, dims[0].2);
                    self.docs[i].text.get(&cur).and_then(|c| self.search_hit.filter(|(p, _)| *p == cur).and_then(|(_, st)| c.get(st)).filter(|c| c.r[3] > c.r[1]).map(|c| ((ph - c.r[3]) / ph * h - 100.0).max(0.0)))
                } else { None };
                let mut sa = egui::ScrollArea::both().id_salt((i, cur, pair)).auto_shrink([false; 2]).drag_to_scroll(self.pan);
                if let Some(y) = target_y { sa = sa.vertical_scroll_offset(y); }
                else if let Some(bottom) = self.scroll_reset.take() { sa = sa.vertical_scroll_offset(if bottom { 1.0e9 } else { 0.0 }); }
                let out = sa.show(ui, |ui| {
                    ui.add_space(8.0);
                    if pair {
                        let total = dims[0].1 + gap + dims[1].1;
                        ui.horizontal(|ui| {
                            ui.add_space(((ui.available_width() - total) / 2.0).max(0.0));
                            for (k, &(p, w, h)) in dims.iter().enumerate() {
                                if k > 0 { ui.add_space(gap); }
                                let (n, c) = self.page_view(ui, ctx, i, p, w, h, false);
                                no_text |= n; copy_req |= c;
                            }
                        });
                    } else {
                        let (p, w, h) = dims[0];
                        let (n, c) = self.page_view(ui, ctx, i, p, w, h, true);
                        no_text |= n; copy_req |= c;
                    }
                });
                if target_y.is_some() { self.jump = false; }
                // scorrendo oltre il fondo (o l'inizio) della pagina con rotella, touchpad o mano si passa alla pagina successiva (o precedente)
                let step = if self.facing { 2 } else { 1 };
                let max_off = (out.content_size.y - out.inner_rect.height()).max(0.0);
                let dy = ctx.input(|i| i.raw_scroll_delta.y + if self.pan && i.pointer.primary_down() { i.pointer.delta().y } else { 0.0 });
                if dy != 0.0 {
                    if self.over_at.elapsed() > Duration::from_millis(450) { self.over_acc = 0.0; }
                    self.over_at = Instant::now();
                    if dy < 0.0 && self.edge.1 { self.over_acc += -dy; }
                    else if dy > 0.0 && self.edge.0 { self.over_acc -= dy; }
                    else { self.over_acc = 0.0; }
                }
                self.edge = (out.state.offset.y <= 0.5, out.state.offset.y >= max_off - 0.5);
                if self.over_acc >= 140.0 && cur + step < n_pages {
                    self.docs[i].cur = cur + step; self.over_acc = 0.0; self.edge = (true, false); ctx.request_repaint();
                } else if self.over_acc <= -140.0 && cur > 0 {
                    self.docs[i].cur = cur.saturating_sub(step); self.over_acc = 0.0; self.edge = (false, true); self.scroll_reset = Some(true); ctx.request_repaint();
                } else if self.over_acc.abs() >= 140.0 { self.over_acc = 0.0; }
            }
        });

        if no_text { self.toast("Questa pagina non contiene testo selezionabile (immagine scansionata?)".into()); }
        if copy_req {
            match self.selected_text() {
                Some(t) => { ctx.copy_text(t); self.toast("Testo copiato negli appunti".into()); }
                None => self.toast("Seleziona prima del testo: trascina il mouse sulla pagina".into()),
            }
        }

        // ---- comandi pagina/zoom: barra fluttuante in basso (non toglie spazio al documento) ----
        let kstep = if self.facing { 2 } else { 1 };
        if let Tab::Doc(i) = self.tab {
            if let Some(d) = self.docs.get_mut(i) {
                egui::Area::new(egui::Id::new("nav")).anchor(egui::Align2::CENTER_BOTTOM, [0.0, -14.0]).show(ctx, |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if ui.button("<").clicked() && d.cur > 0 { d.cur = d.cur.saturating_sub(kstep); }
                            ui.label(format!("{} / {}", d.cur + 1, d.sizes.len()));
                            if ui.button(">").clicked() && d.cur + kstep < d.sizes.len() { d.cur += kstep; }
                            ui.separator();
                            if ui.button("-").clicked() { d.zoom = (d.zoom - 0.1).max(0.3); }
                            ui.label(format!("{:.0}%", d.zoom * 100.0));
                            if ui.button("+").clicked() { d.zoom = (d.zoom + 0.1).min(4.0); }
                            if ui.button(if d.fitpage { "Pagina" } else { "Larghezza" }).on_hover_text("Adatta a larghezza / pagina intera").clicked() { d.fitpage = !d.fitpage; d.zoom = 1.0; }
                            ui.separator();
                            let r = ui.add(egui::TextEdit::singleline(&mut self.search).hint_text("Cerca nel PDF…").desired_width(170.0));
                            if self.search_focus { r.request_focus(); self.search_focus = false; }
                            if r.changed() { self.search_hit = None; }
                            if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !dlg {
                                if ui.input(|i| i.modifiers.shift) { search_prev = true; } else { search_next = true; }
                                r.request_focus();
                            }
                            if ui.button("Prec.").clicked() { search_prev = true; }
                            if ui.button("Succ.").clicked() { search_next = true; }
                            if !self.search.is_empty() {
                                let q: Vec<char> = self.search.chars().map(|c| c.to_lowercase().next().unwrap_or(c)).collect();
                                match d.ptext.get(&d.cur).map(|t| find_all(t, &q).len()) {
                                    Some(0) => { ui.label("nessun risultato in pagina"); }
                                    Some(k) => { ui.label(format!("{k} in pagina")); }
                                    None => {}
                                }
                            }
                        });
                    });
                });
            }
        }
        if search_next || search_prev {
            if let Tab::Doc(i) = self.tab { if i < self.docs.len() { self.search_step(i, search_next); ctx.request_repaint(); } }
        }
        if let Some(t) = self.msg_at {
            if t.elapsed().as_secs_f32() < 4.0 {
                egui::Area::new(egui::Id::new("toast")).anchor(egui::Align2::LEFT_BOTTOM, [14.0, -14.0]).show(ctx, |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| { ui.label(&self.msg); });
                });
                ctx.request_repaint_after(Duration::from_millis(500));
            } else { self.msg_at = None; }
        }

        // ---- azioni ----
        if o { self.pick(); }
        if let Some(i) = cur_doc.filter(|&i| i < self.docs.len()) {
            if pd { self.show_print = true; self.drv_sync = true; self.draft = self.st.clone(); self.prev = 0; self.pv = None; self.pv_raw = None; }
            if q { self.print_one(i); }
        }
        if all { self.print_all(); }
        // ---- stampa in corso: cerchio di caricamento e piccolo pulsante Annulla in basso a destra per ogni lavoro ----
        let mut cancel_print: Vec<usize> = vec![];
        if !self.task.is_empty() {
            let now = Instant::now();
            // solo «Stampa subito» aspetta 2 secondi: il suo riepilogo e' vicino al tasto, qui compare solo cio' che sta partendo
            if self.task.iter().any(|t| now >= t.start) {
            egui::Area::new(egui::Id::new("printing")).order(egui::Order::Foreground).anchor(egui::Align2::RIGHT_BOTTOM, [-16.0, -16.0]).show(ctx, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    for (k, t) in self.task.iter().enumerate() {
                        if now < t.start { continue; }
                        let testo = if t.pdf.is_some() { format!("Creazione del PDF…  {}/{} fogli", t.done.min(t.total), t.total) }
                            else if t.group { format!("Invio alla stampante…  {}/{} fogli · stampa a gruppo", t.done.min(t.total), t.total) }
                            else { format!("Invio alla stampante…  {}/{} fogli · scheda {}/{}", t.done.min(t.total), t.total, (t.di + 1).min(t.ids.len()), t.ids.len()) };
                        ui.horizontal(|ui| {
                            ui.add(egui::Spinner::new().size(16.0));
                            ui.label(RichText::new(testo).small());
                            if ui.small_button("Annulla").on_hover_text(if t.pdf.is_some() { "Annulla il salvataggio in PDF" } else { "Annulla questa stampa" }).clicked() { cancel_print.push(k); }
                        });
                    }
                });
            });
            }
        }
        for k in cancel_print { if let Some(t) = self.task.get_mut(k) { t.cancel = true; } }
        // ---- stampa subito: durante i 3 secondi di attesa, riepilogo ben visibile vicino al tasto per poter annullare ----
        let mut cancel_quick: Option<usize> = None;
        let mut skip_quick = false;
        let now_q = Instant::now();
        if let Some((k, t)) = self.task.iter().enumerate().find(|(_, t)| t.quick && t.pdf.is_none() && now_q < t.start) {
            let (nome, pagine) = self.docs.iter().find(|d| t.ids.first() == Some(&d.id))
                .map(|d| (d.name.clone(), pages_for(&t.st, d.cur, d.sizes.len()).len())).unwrap_or((String::new(), 0));
            let c = t.st.copies.max(1);
            let fogli = t.total / c as usize;
            let sec = (t.start - now_q).as_secs_f32().ceil() as u64;
            if !self.dlg_open() && !ctx.memory(|m| m.any_popup_open())
                && ctx.input(|i| i.key_pressed(egui::Key::Escape)) { cancel_quick = Some(k); }
            let r = self.quick_rect;
            let pos = if r.width() > 1.0 {
                egui::pos2((r.right() - 320.0).max(8.0), r.bottom() + 6.0)
            } else { egui::pos2(ctx.screen_rect().right() - 336.0, 46.0) };
            egui::Area::new(egui::Id::new("quick_pending")).order(egui::Order::Foreground).fixed_pos(pos).show(ctx, |ui| {
                egui::Frame::popup(ui.style()).fill(Color32::from_gray(255)).stroke(egui::Stroke::new(1.5_f32, ACCENT)).inner_margin(egui::Margin::symmetric(12.0, 10.0)).show(ui, |ui| {
                    ui.set_width(308.0);
                    ui.horizontal(|ui| {
                        ui.add(egui::Spinner::new().size(20.0));
                        ui.vertical(|ui| {
                            ui.label(RichText::new("STAMPA SUBITO").strong().size(14.5).color(ACCENT));
                            ui.label(RichText::new(if sec > 1 { format!("Puoi annullare tra {sec} secondi") } else { "Puoi annullare ancora per un istante".to_string() }).size(13.0));
                        });
                    });
                    ui.add_space(2.0);
                    ui.label(RichText::new(short(&nome, 40)).size(12.5));
                    ui.label(RichText::new(format!("{pagine} pagine · {fogli} fogli per copia × {c} {} = {} fogli", if c == 1 { "copia" } else { "copie" }, t.total)).small());
                    ui.label(RichText::new(format!("Sta inviando a «{}»", short(&t.st.printer, 36))).weak().small());
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if ui.add(Button::new(RichText::new("ANNULLA").strong().size(14.0).color(Color32::WHITE)).fill(ACCENT).min_size(Vec2::new(110.0, 32.0)))
                            .on_hover_text("Annulla la stampa: se il tasto è stato premuto per sbaglio").clicked() { cancel_quick = Some(k); }
                        if ui.add(Button::new(RichText::new("Non mostrare più").size(12.0)).min_size(Vec2::new(150.0, 24.0)))
                            .on_hover_text("La stampa subito partirà senza questa attesa (si riattiva in Impostazioni > Conferme)").clicked() { skip_quick = true; }
                    });
                });
            });
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        if let Some(k) = cancel_quick { if let Some(t) = self.task.get_mut(k) { t.cancel = true; } }
        if skip_quick {
            self.st.quick_wait = false;
            self.st.save();
            for t in self.task.iter_mut() { if t.quick && Instant::now() < t.start { t.start = Instant::now(); } } // i lavori in attesa partono subito
            self.toast("L'avviso della stampa subito non verrà più mostrato (si riattiva in Impostazioni > Conferme)".into());
        }
        if !self.task.is_empty() { self.print_step(ctx); }
        if let Some(rx) = &self.upd_rx {
            match rx.try_recv() {
                Ok(Ok(v)) => { self.upd = Upd::Ver(v); self.upd_rx = None; }
                Ok(Err(e)) => { self.upd = Upd::Err(e); self.upd_rx = None; }
                Err(std::sync::mpsc::TryRecvError::Empty) => { ctx.request_repaint_after(Duration::from_millis(250)); }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => { self.upd = Upd::Err("Controllo non riuscito".into()); self.upd_rx = None; }
            }
        }
        if let Some(rx) = &self.inst_rx {
            match rx.try_recv() {
                Ok(Ok(ver)) => {
                    self.inst_rx = None; self.inst = Inst::None;
                    self.toast(format!("Installer della versione {ver} avviato"));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close); // l'installer aggiorna il programma
                }
                Ok(Err(e)) => { self.inst = Inst::Err(e); self.inst_rx = None; }
                Err(std::sync::mpsc::TryRecvError::Empty) => { ctx.request_repaint_after(Duration::from_millis(250)); }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => { self.inst = Inst::Err("Download non riuscito".into()); self.inst_rx = None; }
            }
        }
        if self.pwd_req.is_some() { self.pwd_window(ctx); }
        if self.show_pall { self.pall_window(ctx); }
        if self.show_cfg { self.settings_window(ctx); }
        if !self.show_print { self.pa_mode = false; }
        if self.show_print { if let Tab::Doc(i) = self.tab { self.print_dialog(ctx, i); } else { self.show_print = false; } }
        if self.show_info {
            let keys = self.dlg_keys(ctx, Dlg::Info);
            let (mut open, mut check, mut install) = (true, false, false);
            let mut close_info = keys.enter || keys.esc;
            let (mut id_first, mut id_last) = (None, None);
            egui::Window::new("Informazioni").open(&mut open).collapsible(false).resizable(false).pivot(egui::Align2::CENTER_CENTER).default_pos(ctx.screen_rect().center()).show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.image(egui::load::SizedTexture::new(self.logo.id(), Vec2::splat(72.0)));
                    ui.heading("PDF Reader CP");
                    ui.label("Programma opensource progettato da Peppe CP con l'aiuto della IA.");
                    ui.label(RichText::new(format!("Versione {VERSION}")).weak());
                    ui.add_space(8.0);
                    ui.separator();
                    ui.scope(|ui| {
                        ui.set_max_width(430.0);
                        ui.label("Se vuoi contribuire al mio lavoro ti lascio in basso il pulsante per contribuire anche con una piccola donazione simbolica visto il tempo che ti farò risparmiare per stampare grossi quantitativi di pdf ;-)");
                    });
                    ui.add_space(6.0);
                    let r = ui.add(Button::new(RichText::new("Dona con PayPal").strong().color(Color32::WHITE)).fill(Color32::from_rgb(0, 112, 186)).min_size(Vec2::new(220.0, 38.0)));
                    id_first = Some(r.id);
                    if r.on_hover_text(DONATE_URL).clicked() {
                        ctx.output_mut(|o| o.open_url = Some(egui::OpenUrl::new_tab(DONATE_URL)));
                    }
                    ui.add_space(4.0);
                    ui.hyperlink_to("github.com/gsepp86/Pdf-Reader-CP", GITHUB_URL);
                    ui.add_space(6.0);
                    let busy = matches!(self.inst, Inst::Wait);
                    let label = if busy { "Download dell'installer…" } else { "Installa l'ultima versione" };
                    if ui.add_enabled(!busy, Button::new(RichText::new(label).strong().color(Color32::WHITE)).fill(ACCENT).min_size(Vec2::new(250.0, 36.0)))
                        .on_hover_text("Scarica l'installer dell'ultima versione e lo avvia: non serve aprire il sito GitHub")
                        .clicked() { install = true; }
                    if let Inst::Err(e) = &self.inst { ui.label(RichText::new(e.clone()).color(ACCENT)); }
                    ui.add_space(8.0);
                    match &self.upd {
                        Upd::None => {}
                        Upd::Wait => { ui.label(RichText::new("Controllo aggiornamenti…").weak()); }
                        Upd::Err(e) => { ui.label(RichText::new(e.clone()).color(ACCENT)); }
                        Upd::Ver(v) => {
                            if version_tuple(v) > version_tuple(VERSION) {
                                ui.label(RichText::new(format!("È disponibile la versione {v}")).strong().color(ACCENT));
                                if ui.add(Button::new(RichText::new(format!("Installa la versione {v}")).strong().color(Color32::WHITE)).fill(ACCENT).min_size(Vec2::new(240.0, 34.0))).clicked() {
                                    install = true;
                                }
                            } else {
                                ui.label(RichText::new("Hai già l'ultima versione.").weak());
                            }
                        }
                    }
                    ui.add_space(6.0);
                    if ui.add(Button::new("Cerca aggiornamenti").min_size(Vec2::new(220.0, 34.0))).clicked() { check = true; }
                    ui.add_space(6.0);
                    let r = ui.add(Button::new("Chiudi").min_size(Vec2::new(220.0, 34.0)));
                    id_last = Some(r.id);
                    if r.clicked() { close_info = true; }
                });
            });
            self.dlg_finish(ctx, Dlg::Info, &keys, id_first, id_last, id_last);
            if check { self.check_updates(ctx); }
            if install { self.install_update(ctx); }
            if close_info || !open { self.show_info = false; }
        }
        // contorno nero attorno alla finestra (la finestra non ha la cornice di Windows)
        ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("window_outline")))
            .rect_stroke(ctx.screen_rect().shrink(0.75), 0.0, egui::Stroke::new(1.5_f32, Color32::from_gray(75)));
        // la vista delle pagine scelta dal menu File resta memorizzata (serve con "Come al precedente avvio")
        if self.st.thumb_on != self.thumb_panel || self.st.facing != self.facing { self.st.thumb_on = self.thumb_panel; self.st.facing = self.facing; }
        if self.st != before { self.st.save(); } // stampante / "N su 1" scelti nella barra restano per "Stampa subito"
        self.protect_window(ctx); // sopra gli altri dialoghi: decide il salvataggio in attesa
        if !self.dlg_open() { self.dlg_focus.seen = None; self.dlg_focus.pending = None; }
    }
}

