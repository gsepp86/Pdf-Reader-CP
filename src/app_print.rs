use crate::*;
use crate::{settings::*,render::*,save_share_update::*,spooler::*,forms::*,dialogs::*,app_state::*,app_open::*,app_extra::*,app_frame::*};

impl App {
    /// Solo «Stampa subito» (`quick`) aspetta `QUICK_SECS` secondi e mostra vicino al tasto un riepilogo con Annulla;
    /// Avvia la stampa delle schede indicate (nell'ordine dato). `all_pages` = true: tutte le pagine di ogni scheda (STAMPA TUTTO).
    pub(crate) fn print_docs(&mut self, idx: &[usize], all_pages: bool, quick: bool) {
        if self.st.printer.is_empty() { err("Nessuna stampante selezionata"); return; }
        let mut st = self.st.clone();
        if all_pages { st.sel = PageSel::All; }
        let ids: Vec<u64> = idx.iter().filter_map(|&i| self.docs.get(i).map(|d| d.id)).collect();
        if ids.is_empty() { return; }
        let c = st.copies.max(1) as usize;
        let total: usize = ids.iter().filter_map(|id| self.docs.iter().find(|d| d.id == *id))
            .map(|d| sheets_for(&st, d.id, &pages_for(&st, d.cur, d.sizes.len())).len() * c).sum();
        if total == 0 { err("Nessuna pagina da stampare con l'intervallo scelto"); return; }
        let start = if quick { st.quick_start() } else { Instant::now() };
        self.task.push(PrintTask { ids, items: vec![], group: false, st, di: 0, job: None, sheets: vec![], order: vec![], pos: 0, area: (595.0, 842.0, 72.0), last: None, total, done: 0, cancel: false, quick, start, pdf: None, pdf_dest: None, pdf_pages: vec![], jpgs: HashMap::new() });
    }

    /// SALVA IN PDF: compone gli stessi fogli della stampa (pagine, esclusioni, scala, colore, copie) e li
    /// scrive in un file PDF scelto dall'utente, senza inviare niente alla stampante e senza driver virtuali.
    pub(crate) fn save_pdf(&mut self, idx: &[usize], all_pages: bool) {
        let mut st = self.st.clone();
        if all_pages { st.sel = PageSel::All; }
        let ids: Vec<u64> = idx.iter().filter_map(|&i| self.docs.get(i).map(|d| d.id)).collect();
        if ids.is_empty() { return; }
        let (mut nome, mut dir) = ("PDF Reader CP".to_string(), None);
        if let Some(d) = idx.first().and_then(|&i| self.docs.get(i)) {
            nome = if all_pages { "PDF Reader CP - tutte le schede".to_string() } else {
                format!("{} (stampa)", d.path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| d.name.clone()))
            };
            dir = d.path.parent().map(|p| p.to_path_buf());
        }
        let mut dlg = rfd::FileDialog::new().set_title("Salva in PDF").set_file_name(format!("{nome}.pdf")).add_filter("PDF", &["pdf"]);
        if let Some(d) = dir { dlg = dlg.set_directory(d); }
        let Some(mut path) = dlg.save_file() else { return; };
        if path.extension().map(|e| e.to_string_lossy().to_lowercase()) != Some("pdf".to_string()) { path.set_extension("pdf"); }
        let c = st.copies.max(1) as usize;
        let total: usize = ids.iter().filter_map(|id| self.docs.iter().find(|d| d.id == *id))
            .map(|d| sheets_for(&st, d.id, &pages_for(&st, d.cur, d.sizes.len())).len() * c).sum();
        if total == 0 { err("Nessuna pagina da salvare con l'intervallo scelto"); return; }
        // testo selezionabile: le pagine originali vengono copiate nel nuovo PDF (nessuna rasterizzazione)
        if st.pdf_text && st.nup == 1 && st.poster < 2 && st.scale != ScaleMode::Custom {
            let tmp = pdfprotect::tmp_path(&path);
            match self.save_pdf_vector(idx, &st, &tmp) {
                Ok(np) => {
                    let nome = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                    self.queue_save(tmp, path, format!("PDF salvato con testo selezionabile: {nome} ({np} pagine)"), pdfprotect::AfterSave::None);
                }
                Err(e) => { let _ = std::fs::remove_file(&tmp); err(&e); }
            }
            return;
        }
        self.task.push(PrintTask { ids, items: vec![], group: false, st, di: 0, job: None, sheets: vec![], order: vec![], pos: 0, area: (self.paper.0, self.paper.1, 300.0), last: None, total, done: 0, cancel: false, quick: false, start: Instant::now(), pdf: Some(pdfprotect::tmp_path(&path)), pdf_dest: Some(path), pdf_pages: vec![], jpgs: HashMap::new() });
    }

    /// Salva in PDF copiando le pagine originali: testo selezionabile e ricercabile, file leggero.
    /// Rispetta intervallo, esclusioni, ordine e copie; le pagine restano come sono (niente scala o ritocchi).
    pub(crate) fn save_pdf_vector(&self, idx: &[usize], st: &Settings, path: &std::path::Path) -> Result<usize, String> {
        let mut dest = self.pdfium.create_new_pdf().map_err(|e| format!("Creazione del PDF non riuscita: {e}"))?;
        let c = st.copies.max(1) as usize;
        let mut jobs: Vec<(&Doc, usize)> = Vec::new(); // (documento, pagina)
        for &i in idx {
            let Some(d) = self.docs.get(i) else { continue };
            let pages = pages_for(st, d.cur, d.sizes.len());
            if pages.is_empty() { continue; }
            if st.collate { for _ in 0..c { for &p in &pages { jobs.push((d, p)); } } }
            else { for &p in &pages { for _ in 0..c { jobs.push((d, p)); } } }
        }
        if jobs.is_empty() { return Err("Nessuna pagina da salvare con l'intervallo scelto".into()); }
        let font = dest.fonts_mut().helvetica();
        for (d, p) in &jobs {
            let at = dest.pages().len();
            dest.pages_mut().copy_page_range_from_document(&d.pdf, *p as u16..=*p as u16, at)
                .map_err(|e| format!("Copia della pagina non riuscita: {e}"))?;
            if d.form_dirty {
                if let Ok(mut page) = dest.pages_mut().get(at) {
                    stamp_form_values(&mut page, &dest, font, &d.form, *p);
                }
            }
        }
        dest.save_to_file(path).map_err(|e| format!("Non riesco a scrivere «{}»: {e}", path.display()))?;
        Ok(jobs.len())
    }


    /// UNISCI IN PDF: le pagine scelte dalle varie schede (gruppo) in un nuovo PDF,
    /// un foglio composto per pagina, con le stesse impostazioni della stampa
    /// (N su 1, scala/spostamento personalizzati, colore). Le copie vengono ripetute
    /// come in stampa. Nessuna stampa viene inviata; scrittura atomica.
    pub(crate) fn save_group_pdf(&mut self, items: Vec<(u64, usize)>) {
        if items.is_empty() { err("Nessuna pagina scelta da unire in PDF"); return; }
        let st = self.st.clone();
        let ids: Vec<u64> = items.iter().map(|x| x.0).collect();
        let sheets = sheets_for_items(&st, &items);
        if sheets.is_empty() { return; }
        let total = sheets.len() * st.copies.max(1) as usize;
        let dir = items.first().and_then(|(id, _)| self.docs.iter().find(|d| d.id == *id)).and_then(|d| d.path.parent().map(|p| p.to_path_buf()));
        let mut dlg = rfd::FileDialog::new().set_title("Unisci le pagine scelte in un PDF")
            .set_file_name("Pagine unite (PDF Reader CP).pdf").add_filter("PDF", &["pdf"]);
        if let Some(d) = dir { dlg = dlg.set_directory(d); }
        let Some(mut path) = dlg.save_file() else { return };
        if path.extension().map(|e| e.to_string_lossy().to_lowercase()) != Some("pdf".to_string()) { path.set_extension("pdf"); }
        // testo selezionabile: pagine originali copiate, solo quando il foglio composto
        // coincide con la pagina originale (1 su 1, niente poster/scala/toni)
        let tone_on = st.bright != 0 || st.contrast != 0 || st.satur != 0 || st.invert || st.color == ColorMode::Bw;
        if st.pdf_text && st.nup == 1 && st.poster < 2 && st.scale != ScaleMode::Custom && !tone_on {
            let tmp = pdfprotect::tmp_path(&path);
            match self.save_group_pdf_vector(&items, &st, &tmp) {
                Ok(np) => {
                    let nome = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                    self.queue_save(tmp, path, format!("PDF unito salvato con testo selezionabile: {nome} ({np} pagine)"), pdfprotect::AfterSave::None);
                }
                Err(e) => { let _ = std::fs::remove_file(&tmp); err(&e); }
            }
            return;
        }
        self.task.push(PrintTask { ids: vec![], items, group: true, st, di: 0, job: None, sheets: vec![], order: vec![], pos: 0, area: (self.paper.0, self.paper.1, 300.0), last: None, total, done: 0, cancel: false, quick: false, start: Instant::now(), pdf: Some(pdfprotect::tmp_path(&path)), pdf_dest: Some(path), pdf_pages: vec![], jpgs: HashMap::new() });
        let _ = ids;
    }

    /// Unione vettoriale: copia le pagine originali scelte (anche da file diversi)
    /// nell'ordine del gruppo, ripetendo le copie come in stampa.
    pub(crate) fn save_group_pdf_vector(&self, items: &[(u64, usize)], st: &Settings, path: &std::path::Path) -> Result<usize, String> {
        let mut dest = self.pdfium.create_new_pdf().map_err(|e| format!("Creazione del PDF non riuscita: {e}"))?;
        let c = st.copies.max(1) as usize;
        let order: Vec<usize> = if st.collate { (0..c).flat_map(|_| 0..items.len()).collect() }
            else { (0..items.len()).flat_map(|i| std::iter::repeat(i).take(c)).collect() };
        if order.is_empty() { return Err("Nessuna pagina da unire".into()); }
        for &k in &order {
            let (id, p) = items[k];
            let Some(d) = self.docs.iter().find(|d| d.id == id) else { continue };
            let at = dest.pages().len();
            dest.pages_mut().copy_page_range_from_document(&d.pdf, p as u16..=p as u16, at)
                .map_err(|e| format!("Copia della pagina non riuscita: {e}"))?;
        }
        dest.save_to_file(path).map_err(|e| format!("Non riesco a scrivere «{}»: {e}", path.display()))?;
        Ok(order.len())
    }

    /// Anteprima reale del primo foglio composto del gruppo (finestra STAMPA TUTTO):
    /// si ricompone solo quando cambiano pagine scelte o impostazioni rilevanti.

    /// File da condividere per la scheda attiva e avviso da mostrare.
    /// In PDF Pro CP con modifiche non salvate si condivide una copia temporanea CON le
    /// modifiche (nome chiaro): l'originale vecchio non viene mai inviato di nascosto.
    pub(crate) fn share_target(&mut self, di: usize) -> Result<(PathBuf, String), String> {
        let d = self.docs.get(di).ok_or("Nessuna scheda aperta")?;
        
        Ok((d.path.clone(), String::new()))
    }

    /// Azione del menu File > Condividi… sulla scheda attiva.
    pub(crate) fn share_current(&mut self, act: share::Act, ctx: &egui::Context) {
        let Some(di) = (if let Tab::Doc(i) = self.tab { Some(i) } else { None }) else {
            self.toast("Apri prima un PDF da condividere".into()); return;
        };
        match self.share_target(di) {
            Ok((path, note)) => match share::run(act, &path, &note, ctx, self.st.lang == Lang::En) {
                Ok(m) => self.toast(m),
                Err(e) => err(&e),
            },
            Err(e) => err(&e),
        }
    }


    /// STAMPA A GRUPPO: le pagine scelte (anche da file diversi) vanno in un unico lavoro e vengono impaginate
    /// insieme, cosi' il 2 su 1 puo' affiancare per esempio pagina 1 del primo file e pagina 3 del secondo.
    pub(crate) fn print_group(&mut self, items: Vec<(u64, usize)>) {
        if self.st.printer.is_empty() { err("Nessuna stampante selezionata"); return; }
        if items.is_empty() { err("Nessuna pagina scelta per la stampa a gruppo".into()); return; }
        let st = self.st.clone();
        let sheets = sheets_for_items(&st, &items);
        if sheets.is_empty() { return; }
        let total = sheets.len() * st.copies.max(1) as usize;
        self.task.push(PrintTask { ids: vec![], items, group: true, st, di: 0, job: None, sheets: vec![], order: vec![], pos: 0, area: (595.0, 842.0, 72.0), last: None, total, done: 0, cancel: false, quick: false, start: Instant::now(), pdf: None, pdf_dest: None, pdf_pages: vec![], jpgs: HashMap::new() });
    }

    /// Elenco delle pagine scelte per la stampa a gruppo (documento + pagina, nell'ordine delle schede).
    pub(crate) fn group_items(&self) -> Vec<(u64, usize)> {
        let mut v = Vec::new();
        for (id, spec) in &self.grp_pages {
            let Some(d) = self.docs.iter().find(|d| d.id == *id) else { continue };
            let mut tmp = self.st.clone();
            tmp.sel = PageSel::Custom;
            tmp.custom = spec.clone();
            for p in pages_for(&tmp, d.cur, d.sizes.len()) { v.push((*id, p)); }
        }
        v
    }

    /// Riquadro della stampa a gruppo, usato dalle finestre di stampa: pagine scelte scheda per scheda
    /// (anche da file diversi) unite in un unico lavoro. Restituisce true quando si preme STAMPA A GRUPPO.
    /// Allinea l'elenco delle pagine scelte alle schede aperte (nuove schede: tutte le pagine).
    pub(crate) fn group_sync(&mut self) {
        let gp: Vec<(u64, String)> = self.docs.iter().map(|d| {
            let spec = self.grp_pages.iter().find(|(id, _)| *id == d.id).map(|x| x.1.clone()).unwrap_or_else(|| format!("1-{}", d.sizes.len()));
            (d.id, spec)
        }).collect();
        self.grp_pages = gp;
    }

    /// Sezione «Pagine da unire tra schede» della finestra Stampa normale: pagine scelte
    /// scheda per scheda (anche da file diversi) impaginate insieme in un unico lavoro.
    pub(crate) fn group_ui(&mut self, ui: &mut egui::Ui) {
        self.group_sync();
        let names: Vec<(String, usize)> = self.docs.iter().map(|d| (d.name.clone(), d.sizes.len())).collect();
        ui.checkbox(&mut self.grp_use, RichText::new("Usa le pagine scelte qui sotto (gruppo)").strong().size(13.5));
        ui.label(RichText::new("Es. «1» nella prima scheda e «4» nella seconda: con 2 su 1 finiscono sullo stesso foglio. «1-3, 5» · «2x3» = pagina 2 tre volte · vuoto = nessuna pagina.").weak().small());
        ui.add_enabled_ui(self.grp_use, |ui| {
            egui::ScrollArea::vertical().id_salt("grp_files").drag_to_scroll(false).max_height(96.0).auto_shrink([false, true]).show(ui, |ui| {
                for (i, (name, np)) in names.iter().enumerate() {
                    let Some((_, spec)) = self.grp_pages.get_mut(i) else { continue };
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("{}. {}", i + 1, short(name, 26))).size(13.0));
                        ui.label(RichText::new(format!("({np} pag.)")).weak().small());
                        ui.add(egui::TextEdit::singleline(spec).hint_text("pagine").desired_width(120.0).font(egui::FontId::proportional(14.0)));
                    });
                }
            });
        });
    }

    /// Compone un foglio del lavoro (con cache dell'ultimo foglio reso) e lo invia alla stampante oppure lo
    /// aggiunge al PDF che si sta salvando.
    pub(crate) fn send_sheet(&self, t: &mut PrintTask, s: usize) -> Result<(), String> {
        if t.last.as_ref().map(|l| l.0) != Some(s) {
            let (aw, ah, _) = t.area;
            let (w, h, mut b) = compose(&self.pdfium, &self.docs, &t.sheets[s].items, (aw, ah), &t.st, 300.0 / 72.0, true, t.sheets[s].tile).ok_or("Rendering della pagina non riuscito")?;
            if t.pdf.is_none() { for q in b.chunks_exact_mut(4) { q.swap(0, 2); } } // RGBA -> BGRA per GDI
            t.last = Some((s, w, h, b));
        }
        if t.pdf.is_some() { // salvataggio in PDF: ogni foglio diventa una pagina del file
            let jpeg = match t.jpgs.get(&s) {
                Some(j) => j.clone(),
                None => {
                    let Some(l) = t.last.as_ref() else { return Ok(()) };
                    let j = jpeg_rgb(&l.3, l.1, l.2)?;
                    t.jpgs.insert(s, j.clone()); j
                }
            };
            let (w, h) = t.last.as_ref().map(|l| (l.1, l.2)).unwrap_or((1, 1));
            t.pdf_pages.push(SavedPdfPage { jpeg, w: w as u32, h: h as u32, pw: t.area.0, ph: t.area.1 });
            return Ok(());
        }
        if let (Some(l), Some(job)) = (t.last.as_ref(), t.job.as_ref()) {
            let (aw, ah, dpi) = t.area;
            let f = dpi / 72.0;
            job.page(&l.3, l.1 as i32, l.2 as i32, 0, 0, (aw * f) as i32, (ah * f) as i32);
        }
        Ok(())
    }

    /// Un passo per ogni lavoro di stampa in corso (anche piu' lavori insieme). Quando un lavoro finisce,
    /// e' in coda nella stampante e il suo cerchio di caricamento sparisce.
    pub(crate) fn print_step(&mut self, ctx: &egui::Context) {
        if self.task.is_empty() { return; }
        let mut running = std::mem::take(&mut self.task);
        let mut kept: Vec<PrintTask> = Vec::with_capacity(running.len());
        let now = Instant::now();
        let mut wait = false;
        for mut t in running.drain(..) {
            if t.cancel {
                if let Some(j) = t.job.as_mut() { j.abort(); }
                if let Some(p) = t.pdf.as_ref() { let _ = std::fs::remove_file(p); }
                self.toast(if t.pdf.is_some() { "Salvataggio in PDF annullato".into() } else { "Stampa annullata".into() });
                continue;
            }
            if now < t.start { // attesa prima di iniziare: si puo' annullare o continuare a lavorare nel frattempo
                wait = true;
                kept.push(t);
                continue;
            }
            match self.advance(&mut t) {
                Ok(true) => kept.push(t),
                Ok(false) => {
                    if let Some(p) = t.pdf.as_ref() {
                        let dest = t.pdf_dest.clone().unwrap_or_else(|| p.clone());
                        let nome = dest.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                        self.queue_save(p.clone(), dest, format!("PDF salvato: {nome}"), pdfprotect::AfterSave::None);
                    } else {
                        let p = t.st.printer.clone();
                        let cosa = if t.group { format!("{} fogli in coda", t.sheets.len()) } else { format!("{} schede in coda", t.ids.len()) };
                        self.toast(format!("Lavoro inviato a «{p}» ({cosa})"));
                    }
                }
                Err(e) => { if let Some(j) = t.job.as_mut() { j.abort(); } if let Some(p) = t.pdf.as_ref() { let _ = std::fs::remove_file(p); } err(&e); }
            }
        }
        let busy = !kept.is_empty();
        self.task = kept;
        if wait { ctx.request_repaint_after(Duration::from_millis(100)); }
        else if busy { ctx.request_repaint(); }
    }

    /// Esegue un'unita' di lavoro: apre il lavoro di una scheda, oppure invia un foglio, oppure chiude il lavoro (che va in coda).
    pub(crate) fn advance(&self, t: &mut PrintTask) -> Result<bool, String> {
        if t.pdf.is_some() { return self.advance_pdf(t); } // salvataggio in PDF: un solo file con tutti i fogli
        if t.group { // stampa a gruppo: un solo lavoro con le pagine scelte da piu' file
            if t.job.is_none() {
                if t.pos >= t.order.len() && t.pos > 0 { return Ok(false); }
                let sheets = sheets_for_items(&t.st, &t.items);
                if sheets.is_empty() { return Err("Nessuna pagina da stampare".into()); }
                let (c, ns) = (t.st.copies.max(1) as usize, sheets.len());
                t.sheets = sheets;
                t.order = if t.st.collate { (0..c).flat_map(|_| 0..ns).collect() } else { (0..ns).flat_map(|s| std::iter::repeat(s).take(c)).collect() };
                let stored: Option<Vec<u8>> = if t.st.drv_printer == t.st.printer && !t.st.drv_mode.is_empty() { Some(from_hex(&t.st.drv_mode)) } else { None };
                let dm = spool::print_devmode(&t.st.printer, stored.as_deref(), t.st.duplex.devmode());
                let job = spool::Job::new(&t.st.printer, "PDF Reader CP - gruppo", dm.as_deref()).or_else(|e| if dm.is_some() { spool::Job::new(&t.st.printer, "PDF Reader CP - gruppo", None) } else { Err(e) })?;
                t.area = job.area(); t.pos = 0; t.last = None; t.job = Some(job);
                return Ok(true);
            }
            if t.pos < t.order.len() {
                self.send_sheet(t, t.order[t.pos])?;
                t.pos += 1; t.done += 1;
                return Ok(true);
            }
            t.job = None;
            return Ok(false);
        }
        if t.job.is_none() { // apri la scheda successiva
            if t.di >= t.ids.len() { return Ok(false); }
            let Some(d) = self.docs.iter().find(|d| d.id == t.ids[t.di]) else { t.di += 1; return Ok(true); }; // scheda chiusa nel frattempo
            let pages = pages_for(&t.st, d.cur, d.sizes.len());
            if pages.is_empty() { return Err(format!("Nessuna pagina da stampare in {}", d.name)); }
            t.sheets = sheets_for(&t.st, d.id, &pages);
            let (c, ns) = (t.st.copies.max(1) as usize, t.sheets.len());
            t.order = if t.st.collate { (0..c).flat_map(|_| 0..ns).collect() } else { (0..ns).flat_map(|s| std::iter::repeat(s).take(c)).collect() };
            let stored: Option<Vec<u8>> = if t.st.drv_printer == t.st.printer && !t.st.drv_mode.is_empty() { Some(from_hex(&t.st.drv_mode)) } else { None };
            let dm = spool::print_devmode(&t.st.printer, stored.as_deref(), t.st.duplex.devmode());
            let job = spool::Job::new(&t.st.printer, &d.name, dm.as_deref()).or_else(|e| if dm.is_some() { spool::Job::new(&t.st.printer, &d.name, None) } else { Err(e) })?;
            t.area = job.area(); t.pos = 0; t.last = None; t.job = Some(job);
            return Ok(true);
        }
        if t.pos < t.order.len() { // invia un foglio
            if !self.docs.iter().any(|d| d.id == t.ids[t.di]) { // scheda chiusa nel frattempo
                if let Some(j) = t.job.as_mut() { j.abort(); }
                t.job = None; t.di += 1; return Ok(true);
            }
            self.send_sheet(t, t.order[t.pos])?;
            t.pos += 1; t.done += 1;
            return Ok(true);
        }
        t.job = None; // chiude il lavoro: la scheda e' in coda nella stampante
        t.di += 1;
        Ok(true)
    }

    /// Un passo del salvataggio in PDF: compone un foglio per volta e alla fine scrive il file scelto,
    /// con tutti i fogli (anche di schede diverse) in un unico documento.
    pub(crate) fn advance_pdf(&self, t: &mut PrintTask) -> Result<bool, String> {
        if t.group { // UNISCI IN PDF: un solo file con i fogli del gruppo (copie ripetute)
            if t.sheets.is_empty() && t.di == 0 {
                let sheets = sheets_for_items(&t.st, &t.items);
                if sheets.is_empty() { return Err("Nessuna pagina da unire".into()); }
                let (c, ns) = (t.st.copies.max(1) as usize, sheets.len());
                t.sheets = sheets;
                t.order = if t.st.collate { (0..c).flat_map(|_| 0..ns).collect() } else { (0..ns).flat_map(|s| std::iter::repeat(s).take(c)).collect() };
                t.pos = 0; t.last = None; t.jpgs.clear(); t.di = 1;
                return Ok(true);
            }
            if t.pos < t.order.len() {
                self.send_sheet(t, t.order[t.pos])?;
                t.pos += 1; t.done += 1;
                return Ok(true);
            }
            let path = t.pdf.clone().ok_or("File di destinazione mancante")?;
            if t.pdf_pages.is_empty() { return Err("Nessuna pagina da unire".into()); }
            atomic_write(&path, &build_pdf(&t.pdf_pages))?;
            return Ok(false);
        }
        if t.sheets.is_empty() { // apre la scheda successiva
            if t.di >= t.ids.len() {
                let path = t.pdf.clone().ok_or("File di destinazione mancante")?;
                if t.pdf_pages.is_empty() { return Err("Nessuna pagina da salvare".into()); }
                atomic_write(&path, &build_pdf(&t.pdf_pages))?;
                return Ok(false);
            }
            let Some(d) = self.docs.iter().find(|d| d.id == t.ids[t.di]) else { t.di += 1; return Ok(true) }; // scheda chiusa nel frattempo
            let pages = pages_for(&t.st, d.cur, d.sizes.len());
            if pages.is_empty() { return Err(format!("Nessuna pagina da salvare in {}", d.name)); }
            t.sheets = sheets_for(&t.st, d.id, &pages);
            let (c, ns) = (t.st.copies.max(1) as usize, t.sheets.len());
            t.order = if t.st.collate { (0..c).flat_map(|_| 0..ns).collect() } else { (0..ns).flat_map(|s| std::iter::repeat(s).take(c)).collect() };
            t.pos = 0; t.last = None; t.jpgs.clear();
            return Ok(true);
        }
        if t.pos < t.order.len() { // aggiunge un foglio al PDF
            self.send_sheet(t, t.order[t.pos])?;
            t.pos += 1; t.done += 1;
            return Ok(true);
        }
        t.sheets.clear(); t.order.clear(); t.last = None; t.di += 1; // scheda finita: passa alla successiva
        Ok(true)
    }

    /// STAMPA TUTTO: tutte le schede aperte (ognuna per intero), in sequenza, con un solo messaggio di conferma.
    pub(crate) fn print_all(&mut self) {
        if !self.docs.is_empty() { self.show_pall = true; }
    }

    /// STAMPA TUTTO semplificata: copie in sezione separata e sobria, riepilogo breve, conferma.
    pub(crate) fn pall_window(&mut self, ctx: &egui::Context) {
        // Visione semplice e sobria (correzione Jos 24 dic): niente gruppo/unione qui,
        // quella sta nella finestra Stampa normale. Caratteri moderati, copie in una
        // sezione separata ma senza esagerare.
        let n = self.docs.len();
        if n == 0 { self.show_pall = false; return; }
        let keys = self.dlg_keys(ctx, Dlg::Pall);
        let (mut open, mut go, mut one, mut change, mut cancel) =
            (true, keys.enter, false, false, keys.esc);
        let (mut id_first, mut id_last, mut id_def) = (None, None, None);
        let scr = ctx.screen_rect();
        let win_w = (scr.width() - 16.0).clamp(560.0, 700.0);
        egui::Window::new("STAMPA TUTTO").open(&mut open).collapsible(false).resizable(true)
            .default_width(win_w).min_width(540.0)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            ui.set_min_width(win_w - 24.0);
            {
                let s = ui.style_mut();
                s.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(14.5));
                s.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(14.5));
                s.spacing.button_padding = Vec2::new(12.0, 6.0);
                s.spacing.interact_size.y = 28.0;
            }
            ui.spacing_mut().item_spacing.y = 6.0;
            // valori ricalcolati a ogni fotogramma: le copie aggiornano subito il totale
            let c = self.st.copies.max(1);
            let nup = self.st.nup.max(1) as usize;
            let pagine: usize = self.docs.iter().map(|d| d.sizes.len()).sum();
            let fogli: usize = self.docs.iter().map(|d| sheets_for(&self.st, d.id, &(0..d.sizes.len()).collect::<Vec<_>>()).len()).sum();
            let colore = match self.st.color { ColorMode::Color => "Colori", ColorMode::Auto => "Automatico", ColorMode::Bw => "Bianco e nero" };
            let stampante = if self.st.printer.is_empty() { "(nessuna)".to_string() } else { self.st.printer.clone() };
            let scala_txt = if self.st.poster >= 2 { format!("Poster {} × {}", self.st.poster, self.st.poster) }
                else { match self.st.scale {
                    ScaleMode::Fit => "Adatta alla pagina".to_string(),
                    ScaleMode::Actual => "Dimensioni reali (100%)".to_string(),
                    ScaleMode::Custom => format!("Personalizzata {}% · spostamento X {:+.0} mm, Y {:+.0} mm",
                        self.st.pct.clamp(10, 400), self.st.shift_x, self.st.shift_y),
                } };
            ui.label(RichText::new("Stampare tutte le schede aperte con le impostazioni attuali?").strong().size(17.0));
            // ===== Copie a sinistra, TOTALE FOGLI grande a destra (correzione Jos 19:00) =====
            egui::Frame::group(ui.style()).fill(Color32::from_rgb(253, 242, 242))
                .stroke(egui::Stroke::new(2.0_f32, ACCENT)).inner_margin(egui::Margin::same(10.0)).show(ui, |ui| {
                ui.set_min_width(win_w - 48.0);
                ui.horizontal_top(|ui| {
                    // ---- sinistra: numero di copie ----
                    ui.vertical(|ui| {
                        ui.set_width(372.0);
                        ui.label(RichText::new("COPIE CHE STANNO PER ESSERE STAMPATE").strong().size(15.0).color(ACCENT));
                        ui.horizontal(|ui| {
                            let r = ui.add(Button::new(RichText::new("−").strong().size(22.0)).min_size(Vec2::splat(44.0)));
                            id_first = Some(r.id);
                            if r.on_hover_text("Una copia in meno").clicked() {
                                self.st.copies = self.st.copies.saturating_sub(1).max(1); self.st.save();
                            }
                            ui.label(RichText::new(format!("{c}")).strong().size(32.0).color(ACCENT));
                            if ui.add(Button::new(RichText::new("+").strong().size(22.0)).min_size(Vec2::splat(44.0)))
                                .on_hover_text("Una copia in più").clicked() {
                                self.st.copies = (self.st.copies + 1).min(99); self.st.save();
                            }
                            ui.label(RichText::new(if c == 1 { "copia per ogni file" } else { "copie per ogni file" }).size(15.0));
                            let mut typed = self.st.copies;
                            if ui.add(egui::DragValue::new(&mut typed).range(1..=99)).changed() {
                                self.st.copies = typed.clamp(1, 99); self.st.save();
                            }
                        });
                        if c > 1 {
                            ui.label(RichText::new(format!("⚠ Attenzione: verranno stampate {c} copie di ogni file.")).strong().size(14.5).color(ACCENT));
                        }
                    });
                    // ---- destra: totale fogli, numero ben piu' grande ----
                    ui.vertical(|ui| {
                        ui.set_width(238.0);
                        ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                            ui.label(RichText::new("TOTALE FOGLI").strong().size(15.0).color(ACCENT));
                            ui.label(RichText::new(format!("{}", fogli * c as usize)).strong().size(46.0).color(ACCENT));
                            ui.label(RichText::new(format!("{fogli} fogli per copia × {c} {}", if c == 1 { "copia" } else { "copie" })).weak().size(13.5));
                        });
                    });
                });
            });
            // ===== Riepilogo breve =====
            ui.group(|ui| {
                ui.set_min_width(win_w - 44.0);
                ui.label(format!("Schede aperte: {n} · Pagine in tutte le schede: {pagine}"));
                if self.st.poster >= 2 {
                    ui.label(format!("Fogli per copia: {fogli} (poster {} × {})", self.st.poster, self.st.poster));
                } else {
                    ui.label(format!("Fogli per copia: {fogli} · {nup} {} per foglio", if nup == 1 { "pagina" } else { "pagine" }));
                }
                ui.label(format!("Stampante: {stampante}"));
                ui.label(format!("Colore: {colore}{}", if self.st.invert { " · colori invertiti (negativo)" } else { "" }));
                ui.label(format!("Ingrandimento: {scala_txt}"));
                ui.horizontal_wrapped(|ui| {
                    let two = self.st.nup == 2 && self.st.poster < 2;
                    let mut b = Button::new(RichText::new(if two { "Affiancate (2 su 1): attiva" } else { "Affianca 2 pagine (2 su 1)" }).size(14.5)
                        .color(if two { Color32::WHITE } else { Color32::from_gray(30) })).min_size(Vec2::new(230.0, 34.0));
                    if two { b = b.fill(ACCENT); }
                    if ui.add(b).on_hover_text("Mette due pagine per foglio (2 su 1); premilo di nuovo per tornare a una pagina per foglio").clicked() {
                        if two { self.st.nup = 1; } else { self.st.nup = 2; self.st.poster = 0; }
                        self.st.save();
                    }
                    if self.st.poster >= 2 { ui.label(RichText::new("Poster attivo: le pagine per foglio non vengono usate.").weak().size(13.5)); }
                });
                ui.label(RichText::new("Le schede vengono stampate nell'ordine in cui sono disposte. Per unire pagine di schede diverse usa la finestra Stampa.").weak().size(13.5));
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let r = ui.add(Button::new(RichText::new("STAMPA").strong().size(15.0).color(Color32::WHITE)).fill(ACCENT).min_size(Vec2::new(130.0, 38.0)));
                id_def = Some(r.id);
                if r.on_hover_text("Stampa tutte le schede aperte, ognuna per intero").clicked() { go = true; }
                if ui.add(Button::new(RichText::new("CAMBIA IMPOSTAZIONI").size(14.5)).min_size(Vec2::new(190.0, 38.0)))
                    .on_hover_text("Apre le impostazioni di stampa").clicked() { change = true; }
                if c > 1 && ui.add(Button::new(RichText::new("1 COPIA PER FILE").size(14.5)).min_size(Vec2::new(170.0, 38.0)))
                    .on_hover_text("Imposta 1 copia per file e stampa").clicked() { one = true; }
                let r = ui.add(Button::new(RichText::new("ANNULLA").size(14.5)).min_size(Vec2::new(110.0, 38.0)));
                id_last = Some(r.id);
                if r.on_hover_text("Chiude senza stampare").clicked() { cancel = true; }
            });
        });
        self.dlg_finish(ctx, Dlg::Pall, &keys, id_first, id_last, id_def);
        let all: Vec<usize> = (0..n).collect();
        if go { self.show_pall = false; self.print_docs(&all, true, false); }
        else if one { self.show_pall = false; self.st.copies = 1; self.st.save(); self.print_docs(&all, true, false); }
        else if change { // impostazioni di stampa: lì il pulsante principale stampa tutte le schede
            self.show_pall = false;
            if !matches!(self.tab, Tab::Doc(_)) { self.tab = Tab::Doc(0); }
            self.show_print = true; self.drv_sync = true; self.draft = self.st.clone(); self.prev = 0; self.pv = None; self.pv_raw = None; self.pa_mode = true;
        }
        else if cancel || !open { self.show_pall = false; }
    }

    /// Avvia in un thread il controllo della versione piu' recente: l'interfaccia non si blocca.
    pub(crate) fn check_updates(&mut self, ctx: &egui::Context) {
        if self.upd_rx.is_some() { return; }
        self.upd = Upd::Wait;
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || { let r = latest_version(); let _ = tx.send(r); ctx.request_repaint(); });
        self.upd_rx = Some(rx);
    }

    /// Scarica e avvia l'installer dell'ultima versione: il programma si chiude per aggiornare i file.
    pub(crate) fn install_update(&mut self, ctx: &egui::Context) {
        if self.inst_rx.is_some() { return; }
        let go = rfd::MessageDialog::new().set_title("Installa l'ultima versione")
            .set_description("Il programma scarica l'installer dell'ultima versione da GitHub e lo avvia.\nPDF Reader CP si chiuderà: salva il lavoro aperto prima di continuare.\n\nContinuare?")
            .set_buttons(rfd::MessageButtons::YesNo).show() == rfd::MessageDialogResult::Yes;
        if !go { return; }
        self.inst = Inst::Wait;
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || { let r = download_and_run(); let _ = tx.send(r); ctx.request_repaint(); });
        self.inst_rx = Some(rx);
    }

    /// Stampa subito la scheda indicata; con piu' di una copia chiede conferma.
    pub(crate) fn print_one(&mut self, di: usize) {
        // anche «Stampa subito» segue il fronte/retro del driver, come la finestra di stampa
        self.sync_duplex_from_driver();
        let c = self.st.copies;
        if c > 1 && self.st.ask_copies && !confirm("Stampa", &format!("Sicuro di voler stampare {c} copie del file?\n\n{}", self.docs[di].name)) { return; }
        self.print_docs(&[di], false, true);
    }

    /// Finestra Impostazioni: si modifica una copia e si applica/salva con "Salva".
    pub(crate) fn settings_window(&mut self, ctx: &egui::Context) {
        let keys = self.dlg_keys(ctx, Dlg::Cfg);
        let (mut open, mut save, mut cancel, mut reset) = (true, keys.enter, keys.esc, false);
        let (mut id_first, mut id_last, mut id_def) = (None, None, None);
        let (mut cfg_drv, mut take) = (false, false);
        let l = self.cfg.lang; // lingua scelta nella finestra: cambia subito, anche prima di "Salva"
        egui::Window::new(tr(l, "Impostazioni", "Settings")).open(&mut open).collapsible(false).resizable(false).pivot(egui::Align2::CENTER_CENTER).default_pos(ctx.screen_rect().center()).show(ctx, |ui| {
            ui.set_min_width(470.0);
            ui.horizontal(|ui| {
                for (i, n) in [tr(l, "Generale", "General"), tr(l, "Stampa", "Printing")].into_iter().enumerate() {
                    let r = ui.selectable_label(self.cfg_tab == i, RichText::new(n).size(16.0));
                    if i == 0 { id_first = Some(r.id); }
                    if r.clicked() { self.cfg_tab = i; }
                }
            });
            ui.separator();
            if self.cfg_tab == 0 {
                ui.group(|ui| {
                    ui.label(RichText::new(tr(l, "Lingua", "Language")).strong().color(ACCENT));
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut self.cfg.lang, Lang::It, "Italiano");
                        ui.radio_value(&mut self.cfg.lang, Lang::En, "English");
                    });
                    ui.label(RichText::new(tr(l, "La lingua vale per questa finestra e si salva con «Salva». Italiano resta la lingua predefinita del programma.", "The language applies to this window and is stored with “Save”. Italian remains the default language of the program.")).weak().small());
                });
                ui.group(|ui| {
                    ui.label(RichText::new(tr(l, "Avvio e finestre", "Startup and windows")).strong().color(ACCENT));
                    ui.checkbox(&mut self.cfg.background, tr(l, "Apri sempre la finestra in secondo piano (non ruba il focus)", "Always open the window in the background (it does not take focus)"));
                    ui.label(RichText::new(tr(l, "Aprendo altri PDF con il programma già aperto, restano nella sua finestra senza portarla davanti.", "When other PDFs are opened while the program is already running, they stay in its window without bringing it to the front.")).weak());
                    ui.checkbox(&mut self.cfg.start_max, tr(l, "Avvia sempre ingrandita", "Always start maximized"));
                });
                ui.group(|ui| {
                    ui.label(RichText::new(tr(l, "Visualizzazione", "View")).strong().color(ACCENT));
                    ui.horizontal(|ui| {
                        ui.label(tr(l, "Strumento iniziale:", "Initial tool:"));
                        ui.radio_value(&mut self.cfg.start_pan, false, tr(l, "Seleziona testo", "Select text"));
                        ui.radio_value(&mut self.cfg.start_pan, true, tr(l, "Sposta pagina", "Move page"));
                    });
                    ui.horizontal(|ui| {
                        ui.label(tr(l, "Vista iniziale:", "Initial view:"));
                        ui.radio_value(&mut self.cfg.fit_page, false, tr(l, "Larghezza", "Width"));
                        ui.radio_value(&mut self.cfg.fit_page, true, tr(l, "Pagina intera", "Whole page"));
                    });
                    ui.separator();
                    ui.label(RichText::new(tr(l, "Pagine all'avvio:", "Pages at startup:")).small());
                    ui.radio_value(&mut self.cfg.view, PageView::Thumbs, tr(l, "Mini anteprime sulla sinistra", "Thumbnails on the left"));
                    ui.radio_value(&mut self.cfg.view, PageView::Facing, tr(l, "Pagine affiancate (2 per volta)", "Facing pages (2 at a time)"));
                    ui.radio_value(&mut self.cfg.view, PageView::Last, tr(l, "Come al precedente avvio (salva le modifiche)", "As on the previous start (saves changes)"));
                    ui.label(RichText::new(tr(l, "Con l'ultima scelta la vista cambiata dal menu File > Visualizzazione pagine viene salvata a ogni modifica.", "With the last choice, the view changed from the File > Page view menu is saved on every change.")).weak().small());
                });
            } else {
                ui.group(|ui| {
                    ui.label(RichText::new(tr(l, "All'avvio del programma", "At program startup")).strong().color(ACCENT));
                    ui.radio_value(&mut self.cfg.start_mode, StartMode::Last, tr(l, "Usa le ultime impostazioni di stampa utilizzate", "Use the last print settings used"));
                    ui.radio_value(&mut self.cfg.start_mode, StartMode::Mine, tr(l, "Usa le mie impostazioni predefinite (qui sotto)", "Use my default settings (below)"));
                    ui.checkbox(&mut self.cfg.reset_std, tr(l, "Ripristina sempre la stampa standard (1 su 1, tutte le pagine)", "Always restore standard printing (1 per sheet, all pages)"));
                    ui.checkbox(&mut self.cfg.use_driver_defaults, tr(l, "Usa le impostazioni predefinite del driver (es. fronte/retro)", "Use the driver defaults (e.g. duplex)"));
                });
                ui.add_enabled_ui(self.cfg.start_mode == StartMode::Mine, |ui| {
                    ui.group(|ui| {
                        ui.label(RichText::new(tr(l, "Le mie impostazioni predefinite", "My default settings")).strong().color(ACCENT));
                        ui.horizontal(|ui| {
                            ui.label(tr(l, "Stampante:", "Printer:"));
                            egui::ComboBox::from_id_salt("cfg_pr").width(300.0).selected_text(self.cfg.mine.printer.clone()).show_ui(ui, |ui| {
                                for p in &self.printers { ui.selectable_value(&mut self.cfg.mine.printer, p.clone(), p); }
                            });
                        });
                        ui.horizontal(|ui| {
                            ui.label(tr(l, "Copie:", "Copies:"));
                            ui.add(egui::DragValue::new(&mut self.cfg.mine.copies).range(1..=99));
                        });
                        ui.horizontal(|ui| {
                            ui.label(tr(l, "Colore:", "Color:"));
                            ui.radio_value(&mut self.cfg.mine.color, ColorMode::Color, tr(l, "Colori", "Color"));
                            ui.radio_value(&mut self.cfg.mine.color, ColorMode::Auto, tr(l, "Automatico", "Automatic"));
                            ui.radio_value(&mut self.cfg.mine.color, ColorMode::Bw, tr(l, "Bianco e nero", "Black and white"));
                        });
                        ui.horizontal(|ui| {
                            ui.label(tr(l, "Fronte/retro:", "Duplex:"));
                            ui.radio_value(&mut self.cfg.mine.duplex, DuplexMode::Fronte, tr(l, "Fronte", "Front"));
                            ui.radio_value(&mut self.cfg.mine.duplex, DuplexMode::Vertical, tr(l, "Verticale", "Vertical"));
                            ui.radio_value(&mut self.cfg.mine.duplex, DuplexMode::Horizontal, tr(l, "Orizzontale", "Horizontal"));
                        });
                        ui.horizontal(|ui| {
                            if ui.add(Button::new(tr(l, "Impostazioni driver stampante…", "Printer driver settings…")).min_size(Vec2::new(250.0, 32.0))).clicked() { cfg_drv = true; }
                            if !self.cfg.mine.drv_mode.is_empty() { ui.label(RichText::new(tr(l, "attive", "active")).weak()); }
                        });
                        if ui.add(Button::new(tr(l, "Prendi le impostazioni di stampa attuali", "Take the current print settings")).min_size(Vec2::new(250.0, 32.0))).clicked() { take = true; }
                    });
                });
                ui.group(|ui| {
                    ui.label(RichText::new(tr(l, "Conferme", "Confirmations")).strong().color(ACCENT));
                    ui.checkbox(&mut self.cfg.ask_copies, tr(l, "Chiedi conferma quando stampo più di una copia", "Ask for confirmation when printing more than one copy"));
                    ui.checkbox(&mut self.cfg.quick_wait, tr(l, "Mostra l'avviso di annullamento per 3 secondi prima di «Stampa subito»", "Show the 3-second cancel notice before Quick print"))
                        .on_hover_text(tr(l, "Si può togliere anche con «Non mostrare più» nell'avviso; senza avviso la stampa subito parte subito", "It can also be turned off with 'Don't show again' in the notice; without the notice Quick print starts immediately"));
                });
            }
            ui.separator();
            ui.label(RichText::new(format!("{}: {}", tr(l, "Salvate in", "Saved in"), Settings::path().map(|p| p.display().to_string()).unwrap_or_default())).weak().small());
            ui.horizontal(|ui| {
                let r = ui.add(Button::new(RichText::new(tr(l, "Salva", "Save")).strong().color(Color32::WHITE)).fill(ACCENT).min_size(Vec2::new(110.0, 34.0)));
                id_def = Some(r.id);
                if r.clicked() { save = true; }
                if ui.add(Button::new(tr(l, "Annulla", "Cancel")).min_size(Vec2::new(90.0, 34.0))).clicked() { cancel = true; }
                let r = ui.add(Button::new(tr(l, "Ripristina predefinite", "Restore defaults")).min_size(Vec2::new(170.0, 34.0)));
                id_last = Some(r.id);
                if r.clicked() { reset = true; }
            });
        });
        self.dlg_finish(ctx, Dlg::Cfg, &keys, id_first, id_last, id_def);
        if reset { let p = self.cfg.printer.clone(); self.cfg = Settings::default(); self.cfg.printer = p; }
        if cfg_drv {
            if self.cfg.mine.printer.is_empty() { self.cfg.mine.printer = self.st.printer.clone(); }
            let cur = if self.cfg.mine.drv_printer == self.cfg.mine.printer && !self.cfg.mine.drv_mode.is_empty() { Some(from_hex(&self.cfg.mine.drv_mode)) } else { None };
            if let Some(dm) = spool::driver_dialog(&self.cfg.mine.printer, cur.as_deref()) {
                self.cfg.mine.drv_printer = self.cfg.mine.printer.clone();
                self.cfg.mine.drv_mode = to_hex(&dm);
            }
        }
        if take { self.cfg.mine = PrintPrefs::from_settings(&self.st); }
        if save {
            if self.cfg.view == PageView::Last { self.cfg.thumb_on = self.thumb_panel; self.cfg.facing = self.facing; }
            self.st = self.cfg.clone();
            self.st.save();
            match self.cfg.view {
                PageView::Thumbs => { self.thumb_panel = true; self.facing = false; }
                PageView::Facing => { self.thumb_panel = false; self.facing = true; }
                PageView::Last => { self.thumb_panel = self.cfg.thumb_on; self.facing = self.cfg.facing; }
            }
            self.show_cfg = false;
            self.toast(tr(self.st.lang, "Impostazioni salvate", "Settings saved").into());
        }
        if cancel || !open { self.show_cfg = false; }
    }

    /// DEVMODE salvato per la stampante scelta (solo se appartiene a quella stampante).
    pub(crate) fn saved_devmode(&self) -> Option<Vec<u8>> {
        if self.draft.drv_printer == self.draft.printer && !self.draft.drv_mode.is_empty() { Some(from_hex(&self.draft.drv_mode)) } else { None }
    }

    /// Rilegge le preferenze del driver: prima le impostazioni scelte in «Impostazioni driver stampante…»,
    /// poi quelle salvate da Windows per la stampante. Così fronte/retro e orientamento impostati nel driver
    /// si vedono subito nella finestra di stampa.
    pub(crate) fn refresh_driver(&mut self) {
        let dm = self.saved_devmode();
        self.drv_info = spool::driver_prefs(&self.draft.printer, dm.as_deref()).filter(|p| p.duplex != 0)
            .or_else(|| spool::driver_prefs(&self.draft.printer, None));
    }

    /// Allinea il fronte/retro alle impostazioni del driver (usato da «Stampa subito», che non apre la finestra).
    pub(crate) fn sync_duplex_from_driver(&mut self) {
        let dm = if self.st.drv_printer == self.st.printer && !self.st.drv_mode.is_empty() { Some(from_hex(&self.st.drv_mode)) } else { None };
        let p = spool::driver_prefs(&self.st.printer, dm.as_deref()).filter(|p| p.duplex != 0)
            .or_else(|| spool::driver_prefs(&self.st.printer, None));
        if let Some(d) = p.and_then(|p| DuplexMode::from_driver(p.duplex)) { self.st.duplex = d; }
    }

    /// Spunta Verticale oppure Orizzontale in base al fronte/retro salvato nel driver.
    pub(crate) fn duplex_from_driver(&mut self) {
        if let Some(d) = self.drv_info.and_then(|p| DuplexMode::from_driver(p.duplex)) { self.draft.duplex = d; }
    }

    pub(crate) fn print_dialog(&mut self, ctx: &egui::Context, di: usize) {
        let keys = self.dlg_keys(ctx, Dlg::Print);
        let (mut open, mut go, mut cancel, mut drv, mut drv_reset, mut pdf_go, mut grp_go, mut grp_pdf) = (true, keys.enter, keys.esc, false, false, false, false, false);
        let (mut id_first, mut id_last, mut id_def) = (None, None, None);
        let n = self.docs[di].sizes.len();
        // le impostazioni del driver valgono solo per la stampante per cui sono state fatte
        if self.draft.drv_printer != self.draft.printer { self.draft.drv_mode.clear(); }
        // a ogni apertura il fronte/retro riparte da come è impostato il driver (anche se è stato cambiato nel frattempo)
        if self.drv_sync {
            self.drv_sync = false;
            self.refresh_driver();
            self.duplex_from_driver();
        }
        // cambiando stampante le selezioni ripartono dalle preferenze salvate nel driver (colore/b/n, fronte/retro, copie)
        if self.drv_key != self.draft.printer {
            self.drv_key = self.draft.printer.clone();
            self.refresh_driver();
            if let Some(p) = self.drv_info {
                self.draft.color = if p.mono { ColorMode::Bw } else { ColorMode::Color };
                if p.copies > 1 { self.draft.copies = p.copies.clamp(1, 99); }
            }
            self.duplex_from_driver();
        }
        let pk = (self.draft.printer.clone(), self.draft.drv_mode.clone());
        if self.paper_key != pk {
            let dm = if pk.1.is_empty() { None } else { Some(from_hex(&pk.1)) };
            self.paper = spool::paper_pts(&pk.0, dm.as_deref()).unwrap_or(A4);
            self.paper_key = pk;
        }
        let nup = self.draft.nup.max(1) as usize;
        let pages = pages_for(&self.draft, self.docs[di].cur, n);
        // gruppo/unione tra schede (solo stampa normale, non nelle impostazioni STAMPA TUTTO):
        // con il gruppo attivo l'anteprima mostra i fogli composti delle pagine scelte
        self.group_sync();
        let g_items = if self.pa_mode { Vec::new() } else { self.group_items() };
        let grp_on = self.grp_use && !self.pa_mode && !g_items.is_empty();
        let g_sheets = sheets_for_items(&self.draft, &g_items).len();
        let list = if grp_on { sheets_for_items(&self.draft, &g_items) }
            else { sheets_for(&self.draft, self.docs[di].id, &pages) };
        let sheets = list.len();
        let prev = self.prev.min(sheets.saturating_sub(1));
        // anteprima: il foglio si ricompone solo se cambiano pagine/scala/carta; colore, chiaro/scuro e contrasto si applicano al volo.
        // Il foglio viene reso alla risoluzione mostrata sullo schermo (circa 1,5x i pixel del riquadro): testo piu' nitido e
        // nessun rimpicciolimento pesante della GPU, senza appesantire l'interfaccia (la texture e' anche piu' piccola).
        // Anteprima regolata sulle dimensioni del foglio composto (correzione Jos 19:00):
        // foglio orizzontale (2/6 su 1, pagina orizzontale, carta orizzontale) -> anteprima
        // orizzontale e dritta e finestra piu' larga; foglio verticale -> come prima.
        let first_size = list.get(prev).and_then(|sh| sh.items.first())
            .and_then(|&(id, p)| self.docs.iter().find(|d| d.id == id).and_then(|d| d.sizes.get(p).copied()))
            .unwrap_or_else(|| self.docs[di].sizes.get(self.docs[di].cur).copied().unwrap_or(A4));
        let sheet_land = sheet_landscape(first_size, nup, self.draft.poster >= 2, self.draft.rotate);
        let (disp_land, pv_rot) = preview_transform(sheet_land, self.paper, self.draft.duplex.horizontal());
        let drag_swap = preview_drag_swapped(sheet_land, self.paper, self.draft.duplex.horizontal());
        let (dw, dh) = if disp_land { (self.paper.0.max(self.paper.1), self.paper.0.min(self.paper.1)) }
            else { (self.paper.0.min(self.paper.1), self.paper.0.max(self.paper.1)) };
        let scr = ctx.screen_rect();
        let (box_w, box_h) = if disp_land {
            ((scr.width() - 530.0).clamp(260.0, 380.0), (scr.height() - 330.0).clamp(180.0, 280.0))
        } else {
            ((scr.width() - 530.0).clamp(220.0, 300.0), 360.0)
        };
        let boxk = (box_w / dw).min(box_h / dh);
        let ppp = (boxk * ctx.pixels_per_point() * 1.5).clamp(0.5, 4.0);
        let d0 = &self.draft;
        let rk = RawKey {
            di, prev, sel: d0.sel, custom: d0.custom.clone(), except: d0.except.clone(), nup: d0.nup, border: d0.border, scale: d0.scale, pct: d0.pct,
            shift: ((d0.shift_x * 10.0) as i32, (d0.shift_y * 10.0) as i32),
            rotate: d0.rotate, center: d0.center, paper: (self.paper.0 as i32, self.paper.1 as i32),
            poster: (d0.poster, d0.poster_overlap), duplex: d0.duplex, res: (ppp * 1000.0) as u32, grp: if grp_on { format!("{:?}", g_items) } else { String::new() },
        };
        if self.pv_raw.as_ref().map(|r| &r.0) != Some(&rk) {
            self.pv_gen += 1;
            self.pv_raw = list.get(prev)
                .and_then(|sh| compose(&self.pdfium, &self.docs, &sh.items, self.paper, &self.draft, ppp, false, sh.tile))
                .map(|(w, h, b)| match pv_rot {
                    1 => { let (w, h, b) = rot90(w, h, &b); (rk, w, h, b) }
                    -1 => { let (w, h, b) = rot90_inv(w, h, &b); (rk, w, h, b) }
                    _ => (rk, w, h, b),
                });
        }
        let tk: PvKey = (self.pv_gen, self.draft.color, self.draft.bright, self.draft.contrast, self.draft.satur, self.draft.invert);
        if self.pv.as_ref().map(|p| &p.0) != Some(&tk) {
            self.pv = self.pv_raw.as_ref().map(|(_, w, h, b)| {
                let mut t = b.clone();
                tone(&mut t, &self.draft);
                (tk, ctx.load_texture("pv", egui::ColorImage::from_rgba_unmultiplied([*w, *h], &t), egui::TextureOptions::LINEAR))
            });
        }
        let maxh = (ctx.screen_rect().height() - 190.0).max(360.0);
        egui::Window::new("Stampa").open(&mut open).collapsible(false).resizable(false).pivot(egui::Align2::CENTER_CENTER).default_pos(ctx.screen_rect().center()).show(ctx, |ui| {
            { // testi compatti: le impostazioni stanno in due colonne senza scendere troppo in basso
                let s = ui.style_mut();
                s.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(13.0));
                s.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(12.5));
                s.spacing.button_padding = Vec2::new(8.0, 3.0);
                s.spacing.interact_size.y = 22.0;
                s.spacing.item_spacing.y = 4.0;
                s.spacing.icon_width = 17.0;
                s.spacing.slider_width = 150.0;
            }
            if self.pa_mode {
                ui.label(RichText::new(format!("STAMPA TUTTO: LE IMPOSTAZIONI VALGONO PER TUTTE LE {} SCHEDE APERTE (TUTTE LE PAGINE DI OGNI SCHEDA)", self.docs.len())).strong().color(ACCENT));
                ui.add_space(2.0);
            }
            ui.spacing_mut().scroll = egui::style::ScrollStyle::solid(); // barra di scorrimento ben visibile se lo schermo è basso
            egui::ScrollArea::vertical().drag_to_scroll(false).max_height(maxh).auto_shrink([true, true]).show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(10.0, 5.0);
                    // ---- colonna sinistra: tutte le impostazioni, riquadri della stessa larghezza ----
                    ui.vertical(|ui| {
                        ui.set_width(430.0);
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.group(|ui| {
                            ui.set_min_width(410.0);
                            ui.label(RichText::new("Stampante").strong().color(ACCENT));
                            let r = egui::ComboBox::from_id_salt("pr").width(396.0).selected_text(self.draft.printer.clone()).show_ui(ui, |ui| {
                                for p in &self.printers { ui.selectable_value(&mut self.draft.printer, p.clone(), p); }
                            });
                            id_first = Some(r.response.id);
                            ui.horizontal(|ui| {
                                if ui.add(Button::new("Impostazioni driver stampante…").min_size(Vec2::new(262.0, 26.0)))
                                    .on_hover_text("Apre le proprietà del driver: fronte/retro, vassoio, qualità, colore, finitura...").clicked() { drv = true; }
                                if !self.draft.drv_mode.is_empty() && ui.add(Button::new("Azzera").min_size(Vec2::new(56.0, 26.0))).on_hover_text("Torna alle impostazioni predefinite del driver").clicked() { drv_reset = true; }
                            });
                            let mut stato = if self.draft.drv_mode.is_empty() { "Predefinite del driver".to_string() } else { "Impostazioni del driver attive".to_string() };
                            if let Some(p) = self.drv_info {
                                let mut v = vec![if p.mono { "B/N" } else { "COLORI" }];
                                v.push(match p.duplex { 2 => "FRONTE/RETRO VERTICALE", 3 => "FRONTE/RETRO ORIZZONTALE", _ => "SOLO FRONTE" });
                                if p.landscape { v.push("ORIZZONTALE"); }
                                stato.push_str(&format!(" · {}", v.join(" · ")));
                            }
                            ui.label(RichText::new(stato).weak().small());
                            ui.horizontal_wrapped(|ui| {
                                ui.label("Fronte/retro");
                                ui.radio_value(&mut self.draft.duplex, DuplexMode::Fronte, "Fronte")
                                    .on_hover_text("Come è impostato il driver: se non fa fronte/retro si stampa una sola facciata");
                                ui.radio_value(&mut self.draft.duplex, DuplexMode::Vertical, "Verticale")
                                    .on_hover_text("Fronte/retro verticale: la pagina si gira sul lato lungo, come un libro");
                                ui.radio_value(&mut self.draft.duplex, DuplexMode::Horizontal, "Orizzontale")
                                    .on_hover_text("Fronte/retro orizzontale: la pagina si gira sul lato corto, come un blocco a fisarmonica");
                            });
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Copie").strong().size(16.0)
                                    .color(if self.draft.copies > 1 { ACCENT } else { Color32::from_gray(30) }));
                                if ui.add(Button::new(RichText::new("-").strong().size(20.0)).min_size(Vec2::new(36.0, 32.0))).clicked() { self.draft.copies = self.draft.copies.saturating_sub(1).max(1); }
                                ui.add(egui::DragValue::new(&mut self.draft.copies).range(1..=99));
                                if ui.add(Button::new(RichText::new("+").strong().size(20.0)).min_size(Vec2::new(36.0, 32.0))).clicked() { self.draft.copies = (self.draft.copies + 1).min(99); }
                                if self.draft.copies > 1 {
                                    ui.label(RichText::new(format!("⚠ {} copie", self.draft.copies)).strong().size(15.0).color(ACCENT));
                                }
                                ui.checkbox(&mut self.draft.collate, "Fascicola");
                                ui.add_space(10.0);
                                ui.label(RichText::new(format!("{n} pagine")).weak());
                            });
                            ui.separator();
                            ui.horizontal_wrapped(|ui| {
                                ui.radio_value(&mut self.draft.sel, PageSel::All, "Tutto");
                                ui.radio_value(&mut self.draft.sel, PageSel::Current, "Corrente");
                                ui.radio_value(&mut self.draft.sel, PageSel::Custom, "Personalizzato");
                                ui.radio_value(&mut self.draft.sel, PageSel::Except, "Escludi")
                                    .on_hover_text("Stampa tutte le pagine tranne quelle indicate (es. tranne la 3 e la 4)");
                            });
                            if self.draft.sel == PageSel::Custom {
                                ui.horizontal(|ui| {
                                    ui.add(egui::TextEdit::singleline(&mut self.draft.custom).hint_text("1-3, 5").desired_width(180.0));
                                    ui.label(RichText::new("1-3, 5 · 2x3 = pagina 2 tre volte").weak().small());
                                });
                            }
                            if self.draft.sel == PageSel::Except {
                                ui.horizontal(|ui| {
                                    ui.label("Tranne le pagine");
                                    ui.add(egui::TextEdit::singleline(&mut self.draft.except).hint_text("3, 4").desired_width(110.0));
                                    let keep = pages_for(&self.draft, self.docs[di].cur, n).len();
                                    ui.label(RichText::new(format!("{keep} di {n} · vuoto = tutte")).weak().small());
                                });
                            }
                        });
                        ui.group(|ui| {
                            ui.set_min_width(410.0);
                            ui.label(RichText::new("Pagine per foglio e scala").strong().color(ACCENT));
                            ui.horizontal(|ui| {
                                ui.label("Pagine per foglio");
                                egui::ComboBox::from_id_salt("nu").width(80.0).selected_text(format!("{} su 1", self.draft.nup)).show_ui(ui, |ui| {
                                    for k in NUPS { ui.selectable_value(&mut self.draft.nup, k, format!("{k} su 1")); }
                                });
                                ui.add_enabled_ui(self.draft.nup > 1, |ui| ui.checkbox(&mut self.draft.border, "Bordo pagine"));
                            });
                            ui.add_enabled_ui(self.draft.poster < 2, |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    ui.radio_value(&mut self.draft.scale, ScaleMode::Fit, "Adatta alla pagina");
                                    ui.add_space(8.0);
                                    ui.radio_value(&mut self.draft.scale, ScaleMode::Actual, "Dimensioni reali (100%)");
                                });
                                ui.radio_value(&mut self.draft.scale, ScaleMode::Custom, "Ingrandimento / riduzione personalizzato (10-400%)");
                                if self.draft.scale == ScaleMode::Custom {
                                    ui.horizontal(|ui| {
                                        if ui.add(Button::new(RichText::new("−").strong().size(20.0)).min_size(Vec2::new(44.0, 36.0)))
                                            .on_hover_text("Riduci del 10%").clicked() {
                                            self.draft.pct = self.draft.pct.saturating_sub(10).clamp(10, 400);
                                        }
                                        ui.label(RichText::new(format!("{}%", self.draft.pct.clamp(10, 400))).strong().size(26.0).color(ACCENT));
                                        if ui.add(Button::new(RichText::new("+").strong().size(20.0)).min_size(Vec2::new(44.0, 36.0)))
                                            .on_hover_text("Ingrandisci del 10%").clicked() {
                                            self.draft.pct = (self.draft.pct + 10).clamp(10, 400);
                                        }
                                        ui.add(egui::DragValue::new(&mut self.draft.pct).range(10..=400).suffix(" %"));
                                    });
                                    ui.add(egui::Slider::new(&mut self.draft.pct, 10..=400).suffix(" %").text("ingrandimento"));
                                    ui.label(RichText::new(if self.draft.nup > 1 {
                                        "Con più pagine per foglio la percentuale è rispetto all'adattamento nella cella (100% = come sempre). Oltre il 100% le pagine escono dai margini e vengono ritagliate ai bordi del foglio."
                                    } else {
                                        "Oltre il 100% la pagina esce dai margini e viene ritagliata ai bordi del foglio: utile per ingrandire una parte della pagina."
                                    }).weak().small());
                                    ui.horizontal(|ui| {
                                        ui.label("Sposta");
                                        ui.add(egui::DragValue::new(&mut self.draft.shift_x).speed(0.5).range(-300.0..=300.0).prefix("X ").suffix(" mm"))
                                            .on_hover_text("Spostamento orizzontale: positivo a destra, negativo a sinistra");
                                        ui.add(egui::DragValue::new(&mut self.draft.shift_y).speed(0.5).range(-300.0..=300.0).prefix("Y ").suffix(" mm"))
                                            .on_hover_text("Spostamento verticale: positivo in basso, negativo in alto");
                                        if ui.add(Button::new("Centra / Azzera").min_size(Vec2::new(110.0, 28.0)))
                                            .on_hover_text("Riporta la pagina al centro del foglio (X 0, Y 0)").clicked() {
                                            self.draft.shift_x = 0.0; self.draft.shift_y = 0.0;
                                        }
                                    });
                                    ui.label(RichText::new("Trascina l'anteprima per spostare la pagina sul foglio, anche fuori dai margini.").weak().small());
                                }
                            });
                            ui.horizontal(|ui| {
                                ui.checkbox(&mut self.draft.rotate, "Ruota").on_hover_text("Ruota automaticamente la pagina se serve");
                                ui.add_space(10.0);
                                ui.checkbox(&mut self.draft.center, "Centra").on_hover_text("Centra automaticamente la pagina sul foglio");
                            });
                        });
                        egui::CollapsingHeader::new(RichText::new(tr(self.st.lang, "Impostazioni extra (unione schede, poster, colore, salva in PDF)", "Extra settings (merge tabs, poster, color, save as PDF)")).strong().color(ACCENT))
                            .id_salt("print_extra").default_open(self.grp_use || self.draft.poster >= 2).show(ui, |ui| {
                        if !self.pa_mode {
                        ui.group(|ui| {
                            ui.set_min_width(410.0);
                            ui.label(RichText::new("Pagine da unire tra schede").strong().color(ACCENT));
                            self.group_ui(ui);
                            if self.grp_use {
                                ui.label(RichText::new(format!("Gruppo: {} pagine · {} fogli per copia · {} totali con {} copie",
                                    g_items.len(), g_sheets, g_sheets * self.draft.copies.max(1) as usize, self.draft.copies.max(1))).strong().size(13.5));
                            } else {
                                ui.label(RichText::new("Attiva il gruppo per stampare o unire in un PDF pagine di schede diverse.").weak().small());
                            }
                            ui.label(RichText::new("«Stampa gruppo» e «Unisci in PDF» usano copie, pagine per foglio, ingrandimento e colore scelti qui. Nell'unione le copie vengono ripetute come in stampa.").weak().small());
                        });
                        }
                        ui.group(|ui| {
                            ui.set_min_width(410.0);
                            ui.label(RichText::new("Poster").strong().color(ACCENT));
                            ui.horizontal(|ui| {
                                ui.label("Ingrandisci su");
                                egui::ComboBox::from_id_salt("po").width(170.0)
                                    .selected_text(if self.draft.poster < 2 { "Disattivato".to_string() } else { format!("{} × {} ({} fogli)", self.draft.poster, self.draft.poster, self.draft.poster * self.draft.poster) })
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(&mut self.draft.poster, 0, "Disattivato");
                                        for g in [2u32, 3, 4] { ui.selectable_value(&mut self.draft.poster, g, format!("{g} × {g} ({} fogli)", g * g)); }
                                    });
                                if self.draft.poster >= 2 {
                                    ui.label("Sovrapposizione");
                                    ui.add(egui::DragValue::new(&mut self.draft.poster_overlap).range(0..=30).suffix(" mm"))
                                        .on_hover_text("Margine sovrapposto tra i fogli per ritagliare e incollare i bordi");
                                }
                            });
                            if self.draft.poster >= 2 {
                                ui.label(RichText::new("Ogni pagina su più fogli da unire; con il poster «pagine per foglio» e la scala non vengono usate.").weak().small());
                            }
                        });
                        ui.group(|ui| {
                            ui.set_min_width(410.0);
                            ui.label(RichText::new("Colore, luminosità, contrasto e inversione").strong().color(ACCENT));
                            ui.horizontal_wrapped(|ui| {
                                ui.radio_value(&mut self.draft.color, ColorMode::Color, "Colori");
                                ui.radio_value(&mut self.draft.color, ColorMode::Auto, "Automatico");
                                ui.radio_value(&mut self.draft.color, ColorMode::Bw, "Bianco e nero");
                            });
                            ui.horizontal(|ui| {
                                ui.label("Scuro");
                                ui.add(egui::Slider::new(&mut self.draft.bright, -100..=100).show_value(false));
                                ui.label("Chiaro");
                                if ui.add(Button::new("0").min_size(Vec2::new(26.0, 22.0))).on_hover_text("Azzera chiaro/scuro").clicked() { self.draft.bright = 0; }
                            });
                            ui.horizontal(|ui| {
                                ui.label("Contrasto");
                                ui.add(egui::Slider::new(&mut self.draft.contrast, -100..=100).show_value(false)).on_hover_text("Meno contrasto = grigi più tenui; più contrasto = neri più decisi, utile per scansioni sbiadite");
                                if ui.add(Button::new("0").min_size(Vec2::new(26.0, 22.0))).on_hover_text("Azzera contrasto").clicked() { self.draft.contrast = 0; }
                            });
                            // la regolazione dei colori vale solo con «Colori» e «Automatico»: il bianco e nero è già in scala di grigi
                            let colori = self.draft.color != ColorMode::Bw;
                            ui.horizontal(|ui| {
                                ui.add_enabled_ui(colori, |ui| {
                                    ui.label("Colori");
                                    ui.add(egui::Slider::new(&mut self.draft.satur, -100..=100).show_value(false))
                                        .on_hover_text("Meno colori = tinte più tenui, fino al grigio; più colori = tinte più vive. Vale con «Colori» e «Automatico»");
                                    ui.label("Vivi");
                                });
                                if ui.add_enabled(colori, Button::new("0").min_size(Vec2::new(26.0, 22.0))).on_hover_text("Azzera la regolazione dei colori").clicked() { self.draft.satur = 0; }
                            });
                            if !colori { ui.label(RichText::new("La regolazione dei colori vale con «Colori» e «Automatico».").weak().small()); }
                            ui.horizontal(|ui| {
                                ui.checkbox(&mut self.draft.invert, "Inverti i colori (negativo)")
                                    .on_hover_text("Stampa le pagine come un negativo: il bianco diventa nero e il nero diventa bianco. Vale anche per il bianco e nero");
                                if ui.add(Button::new("Azzera").min_size(Vec2::new(56.0, 22.0)))
                                    .on_hover_text("Azzera luminosità, contrasto, colori e inversione").clicked() {
                                    self.draft.bright = 0; self.draft.contrast = 0; self.draft.satur = 0; self.draft.invert = false;
                                }
                            });
                        });
                        ui.group(|ui| {
                            ui.set_min_width(410.0);
                            ui.label(RichText::new("Salva in PDF").strong().color(ACCENT));
                            ui.checkbox(&mut self.draft.pdf_text, "Testo selezionabile (pagine originali)")
                                .on_hover_text("Il PDF salvato copia le pagine originali così come sono: il testo resta selezionabile e ricercabile e il file è più leggero. Togliendo la spunta il PDF è un'immagine identica alla stampa.");
                            ui.label(RichText::new(if self.draft.nup > 1 || self.draft.poster >= 2 {
                                "Con più pagine per foglio o con il poster attivo il PDF viene salvato come immagine."
                            } else if self.draft.pdf_text {
                                "Pagine originali: scala, spostamento, luminosità, colori e inversione non si applicano al PDF."
                            } else {
                                "Immagine: usa scala, colore, luminosità, contrasto, colori e inversione della stampa."
                            }).weak().small());
                        });
                        });
                        ui.label(RichText::new("Le impostazioni valgono anche per «Stampa subito» e «Salva in PDF…».").weak().small());
                    });
                    // ---- colonna destra: anteprima del foglio, più bassa per non allungare la finestra ----
                    ui.vertical(|ui| {
                        let mm = |p: f32| (p / 72.0 * 25.4).round() as i32;
                        // riquadro come il foglio composto: orizzontale largo e dritto,
                        // verticale come prima (la finestra si allarga di conseguenza)
                        let (w, h) = (dw * boxk, dh * boxk);
                        let k = boxk;
                        ui.set_width(w.max(240.0));
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.label(RichText::new(format!("Carta: {} × {} mm ({})", mm(dw), mm(dh), if disp_land { "orizzontale" } else { "verticale" })).strong().color(ACCENT));
                        // con «Proporzione personalizzata» l'anteprima si trascina (o si clicca) per centrare la pagina sul foglio
                        let can_shift = self.draft.poster < 2 && self.draft.scale == ScaleMode::Custom; // anche con N su 1: si sposta tutto il foglio composto
                        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), if can_shift { sense_no_focus(true, true) } else { egui::Sense::hover() });
                        if can_shift {
                            if resp.dragged() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                                let d = ui.input(|i| i.pointer.delta());
                                // anteprima ruotata: assi scambiati; anteprima dritta: trascinamento diretto
                                let (dx, dy) = if drag_swap { (d.y, -d.x) } else { (d.x, d.y) };
                                self.draft.shift_x = (self.draft.shift_x + dx / k * 25.4 / 72.0).clamp(-300.0, 300.0);
                                self.draft.shift_y = (self.draft.shift_y + dy / k * 25.4 / 72.0).clamp(-300.0, 300.0);
                            } else if resp.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                            }
                            if resp.clicked() {
                                if let Some(pos) = resp.interact_pointer_pos() { // clic: la pagina si centra nel punto scelto
                                    let c = rect.center();
                                    let (dx, dy) = if drag_swap { (pos.y - c.y, -(pos.x - c.x)) } else { (pos.x - c.x, pos.y - c.y) };
                                    self.draft.shift_x = (dx / k * 25.4 / 72.0).clamp(-300.0, 300.0);
                                    self.draft.shift_y = (dy / k * 25.4 / 72.0).clamp(-300.0, 300.0);
                                }
                            }
                        }
                        ui.painter().rect_filled(rect, 0.0, Color32::WHITE);
                        if let Some((_, t)) = &self.pv {
                            ui.painter().image(t.id(), rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                        }
                        ui.painter().rect_stroke(rect, 0.0, (1.0, Color32::GRAY));
                        ui.label(RichText::new(if self.st.lang == Lang::En { format!("Sheets: {sheets} in total - tap a number for its preview") } else { format!("Fogli: {sheets} in tutto - tocca un numero per la sua anteprima") }).small().strong());
                            egui::ScrollArea::vertical().id_salt("sheet_numbers").max_height((ui.available_height() - 64.0).clamp(118.0, 460.0)).auto_shrink([false, true]).show(ui, |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    for p in 0..sheets { if ui.selectable_label(prev == p, (p + 1).to_string()).clicked() { self.prev = p; } }
                                });
                            });
                        if self.draft.poster >= 2 {
                            let (r, c) = list.get(prev).and_then(|s| s.tile).unwrap_or((0, 0));
                            ui.label(format!("Foglio {} di {} · poster {}×{} · riquadro {}, {}", prev + 1, sheets.max(1), self.draft.poster, self.draft.poster, r + 1, c + 1));
                        } else {
                            ui.label(RichText::new(if self.st.lang == Lang::En { format!("Total: {} sheets - sheet {} of {} - {} page(s) per sheet", sheets.max(1), prev + 1, sheets.max(1), nup) } else { format!("Totale: {} fogli · foglio {} di {} · {} pag. per foglio", sheets.max(1), prev + 1, sheets.max(1), nup) }).size(16.0).strong());
                        }
                        if grp_on {
                            ui.label(RichText::new(format!("Gruppo: {} pagine da {} schede", g_items.len(),
                                g_items.iter().map(|x| x.0).collect::<std::collections::HashSet<_>>().len())).strong().size(13.0).color(ACCENT));
                        }
                        if pv_rot == 1 {
                            ui.label(RichText::new("Anteprima ruotata: fronte/retro orizzontale (lato corto)").weak().small());
                        }
                        if can_shift {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Trascina l'anteprima per spostare la pagina · clic = centra lì").weak().small());
                                if ui.add(Button::new("Centra").min_size(Vec2::new(52.0, 22.0)))
                                    .on_hover_text("Riporta la pagina al centro del foglio (X 0, Y 0)").clicked() {
                                    self.draft.shift_x = 0.0; self.draft.shift_y = 0.0;
                                }
                            });
                        }
                    });
                });
            });
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                let r = ui.add(Button::new(RichText::new(if self.pa_mode { "STAMPA TUTTO" } else { "Stampa" }).size(15.0).strong().color(Color32::WHITE)).fill(ACCENT).min_size(Vec2::new(if self.pa_mode { 160.0 } else { 120.0 }, 38.0)));
                id_def = Some(r.id);
                if r.clicked() { go = true; }
                if ui.add(Button::new(RichText::new("Salva in PDF…").size(15.0)).min_size(Vec2::new(140.0, 38.0)))
                    .on_hover_text("Crea un file PDF con gli stessi fogli della stampa (pagine, esclusioni, scala, colore, copie) invece di inviare il lavoro alla stampante").clicked() { pdf_go = true; }
                if !self.pa_mode {
                    if ui.add_enabled(grp_on, Button::new(RichText::new("Stampa gruppo").size(15.0)).min_size(Vec2::new(140.0, 38.0)))
                        .on_hover_text("Stampa solo le pagine scelte nella sezione «Pagine da unire tra schede», impaginate insieme").clicked() { grp_go = true; }
                    if ui.add_enabled(grp_on, Button::new(RichText::new("Unisci in PDF").size(15.0)).min_size(Vec2::new(140.0, 38.0)))
                        .on_hover_text("Crea un nuovo PDF con le pagine scelte tra le schede, senza stampare").clicked() { grp_pdf = true; }
                }
                let r = ui.add(Button::new(RichText::new("Annulla").size(15.0)).min_size(Vec2::new(105.0, 38.0)));
                id_last = Some(r.id);
                if r.clicked() { cancel = true; }
            });
        });
        self.dlg_finish(ctx, Dlg::Print, &keys, id_first, id_last, id_def);
        if drv {
            let cur = self.saved_devmode();
            if let Some(dm) = spool::driver_dialog(&self.draft.printer, cur.as_deref()) {
                self.draft.drv_printer = self.draft.printer.clone();
                self.draft.drv_mode = to_hex(&dm);
                self.refresh_driver();
                self.duplex_from_driver();
            } else if !cfg!(windows) { self.toast("Le impostazioni del driver sono disponibili solo su Windows".into()); }
        }
        if drv_reset {
            self.draft.drv_mode.clear();
            self.refresh_driver();
            self.duplex_from_driver();
        }
        if go {
            let c = self.draft.copies;
            let testo = if self.pa_mode { format!("Sicuro di voler stampare {c} copie dei file aperti?") } else { format!("Sicuro di voler stampare {c} copie del file?

{}", self.docs[di].name) };
            if c > 1 && self.st.ask_copies && !confirm("Stampa", &testo) {
                // risposta "No": resta aperta la finestra di stampa
            } else {
                self.st = self.draft.clone(); self.st.save(); self.show_print = false;
                if self.pa_mode { self.pa_mode = false; let all: Vec<usize> = (0..self.docs.len()).collect(); self.print_docs(&all, true, false); }
                else { self.print_docs(&[di], false, false); }
            }
        }
        if pdf_go {
            self.st = self.draft.clone(); self.st.save(); self.show_print = false;
            if self.pa_mode { self.pa_mode = false; let all: Vec<usize> = (0..self.docs.len()).collect(); self.save_pdf(&all, true); }
            else { self.save_pdf(&[di], false); }
        }
        if grp_go {
            let c = self.draft.copies;
            if c > 1 && self.st.ask_copies && !confirm("Stampa", &format!("Sicuro di voler stampare {c} copie delle pagine unite?")) {
                // risposta "No": resta aperta la finestra di stampa
            } else {
                self.st = self.draft.clone(); self.st.save(); self.show_print = false;
                let items = self.group_items(); self.print_group(items);
            }
        }
        if grp_pdf {
            self.st = self.draft.clone(); self.st.save(); self.show_print = false;
            let items = self.group_items(); self.save_group_pdf(items);
        }
        if cancel || !open { self.show_print = false; self.pa_mode = false; }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Ic { Preview, Quick, All, Min, Max, Close, Pan, Sel }

pub(crate) fn icon_btn(ui: &mut egui::Ui, ic: Ic, tip: &str, enabled: bool) -> bool { icon_btn_a(ui, ic, tip, enabled, false).0 }

/// Come `icon_btn_a`, ma restituisce anche il rettangolo del pulsante (serve per l'avviso vicino al tasto).
pub(crate) fn icon_btn_rect(ui: &mut egui::Ui, ic: Ic, tip: &str, enabled: bool, active: bool) -> (bool, egui::Rect) { icon_btn_a(ui, ic, tip, enabled, active) }

/// Pulsante-icona disegnato a mano (nessun font di icone necessario). `active` = strumento attivo (sfondo evidenziato).
/// Restituisce (cliccato, rettangolo).
pub(crate) fn icon_btn_a(ui: &mut egui::Ui, ic: Ic, tip: &str, enabled: bool, active: bool) -> (bool, egui::Rect) {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(30.0), if enabled { egui::Sense::click() } else { egui::Sense::hover() });
    let hov = enabled && resp.hovered();
    let p = ui.painter();
    if active { p.rect_filled(rect, 4.0, Color32::from_rgb(250, 218, 218)); }
    if hov { p.rect_filled(rect, 4.0, if ic == Ic::Close { Color32::from_rgb(232, 17, 35) } else { Color32::from_gray(205) }); }
    let col = if !enabled { Color32::from_gray(160) } else if ic == Ic::Close && hov { Color32::WHITE } else if ic == Ic::All || active { ACCENT } else { Color32::from_gray(35) };
    let st = egui::Stroke::new(1.6_f32, col);
    let c = rect.center();
    let v = |x: f32, y: f32| c + Vec2::new(x, y);
    match ic {
        Ic::Sel => { // cursore a I: seleziona testo
            p.line_segment([v(0.0, -9.0), v(0.0, 9.0)], st);
            p.line_segment([v(-4.0, -9.0), v(4.0, -9.0)], st);
            p.line_segment([v(-4.0, 9.0), v(4.0, 9.0)], st);
        }
        Ic::Pan => { // quattro frecce: sposta la pagina
            p.line_segment([v(-9.0, 0.0), v(9.0, 0.0)], st);
            p.line_segment([v(0.0, -9.0), v(0.0, 9.0)], st);
            for (dx, dy) in [(1.0_f32, 0.0_f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                let (tx, ty, bx, by, px, py) = (dx * 11.0, dy * 11.0, dx * 6.0, dy * 6.0, -dy * 3.5, dx * 3.5);
                p.add(egui::Shape::convex_polygon(vec![v(tx, ty), v(bx + px, by + py), v(bx - px, by - py)], col, egui::Stroke::NONE));
            }
        }
        Ic::Min => { p.line_segment([v(-5.0, 4.0), v(5.0, 4.0)], st); }
        Ic::Max => { p.rect_stroke(egui::Rect::from_center_size(c, Vec2::splat(10.0)), 0.0, st); }
        Ic::Close => { p.line_segment([v(-5.0, -5.0), v(5.0, 5.0)], st); p.line_segment([v(-5.0, 5.0), v(5.0, -5.0)], st); }
        _ => {
            if ic == Ic::All { p.rect_stroke(egui::Rect::from_min_max(v(-2.0, -12.0), v(8.0, -4.0)), 0.0, st); } // pagine impilate
            p.rect_stroke(egui::Rect::from_min_max(v(-5.0, -9.0), v(5.0, -1.0)), 0.0, st);   // foglio in alto
            p.rect_stroke(egui::Rect::from_min_max(v(-10.0, -1.0), v(10.0, 7.0)), 2.0, st);  // corpo stampante
            let out = egui::Rect::from_min_max(v(-5.0, 4.0), v(5.0, 11.0));
            p.rect_filled(out, 0.0, BAR);
            p.rect_stroke(out, 0.0, st);                                                     // foglio in uscita
            match ic {
                Ic::Preview => { p.circle_stroke(v(8.0, 8.0), 3.5, st); p.line_segment([v(10.5, 10.5), v(13.0, 13.0)], st); }
                Ic::Quick => { p.add(egui::Shape::convex_polygon(vec![v(7.0, 3.0), v(7.0, 13.0), v(14.0, 8.0)], col, egui::Stroke::NONE)); }
                _ => {}
            }
        }
    }
    if enabled && resp.has_focus() { p.rect_stroke(rect.shrink(1.0), 4.0, egui::Stroke::new(2.5_f32, ACCENT)); }
    (resp.on_hover_text(tip).clicked(), rect)
}

/// Scheda con la "×" di chiusura integrata. Restituisce (risposta, chiusura_richiesta).
pub(crate) fn tab_widget(ui: &mut egui::Ui, text: &str, selected: bool, tip: &str, num: Option<usize>) -> (egui::Response, bool) {
    let col = if selected { Color32::from_gray(20) } else { Color32::from_gray(70) };
    let galley = ui.painter().layout_no_wrap(text.to_string(), egui::TextStyle::Button.resolve(ui.style()), col);
    let (pad, xw) = (10.0_f32, 18.0_f32);
    let extra = if num.is_some() { 13.0 } else { 0.0 };
    let (full, resp) = ui.allocate_exact_size(Vec2::new(pad + galley.size().x + 8.0 + xw + 4.0, 26.0 + extra), egui::Sense::click_and_drag());
    let rect = egui::Rect::from_min_size(full.min, Vec2::new(full.width(), 26.0));
    let xr = egui::Rect::from_center_size(egui::pos2(rect.right() - 4.0 - xw / 2.0, rect.center().y), Vec2::splat(xw));
    let hover_x = resp.hovered() && ui.input(|i| i.pointer.hover_pos()).map_or(false, |p| xr.contains(p));
    let close = resp.clicked() && resp.interact_pointer_pos().map_or(false, |p| xr.contains(p));
    let p = ui.painter();
    let bg = if selected { Color32::WHITE } else if resp.hovered() { Color32::from_gray(220) } else { Color32::from_gray(205) };
    p.rect_filled(rect, egui::Rounding { nw: 6.0, ne: 6.0, sw: 0.0, se: 0.0 }, bg);
    if selected { p.rect_filled(egui::Rect::from_min_size(rect.min, Vec2::new(rect.width(), 2.0)), 0.0, ACCENT); }
    p.galley(egui::pos2(rect.left() + pad, rect.center().y - galley.size().y / 2.0), galley.clone(), col);
    if hover_x { p.rect_filled(xr, 4.0, Color32::from_rgb(232, 17, 35)); }
    let st = egui::Stroke::new(1.4_f32, if hover_x { Color32::WHITE } else { Color32::from_gray(90) });
    let c = xr.center();
    p.line_segment([c + Vec2::new(-3.5, -3.5), c + Vec2::new(3.5, 3.5)], st);
    p.line_segment([c + Vec2::new(-3.5, 3.5), c + Vec2::new(3.5, -3.5)], st);
    if let Some(k) = num { p.text(egui::pos2(rect.center().x, rect.bottom() + 7.0), egui::Align2::CENTER_CENTER, k.to_string(), egui::FontId::proportional(10.0), Color32::from_gray(100)); }
    if resp.has_focus() { p.rect_stroke(rect.shrink(1.0), 4.0, egui::Stroke::new(2.5_f32, ACCENT)); }
    (resp.on_hover_text(tip), close)
}

/// Voce di menu: chiude il menu al clic.
pub(crate) fn mi(ui: &mut egui::Ui, text: &str, shortcut: &str, en: bool) -> bool {
    let c = ui.add_enabled(en, Button::new(text).shortcut_text(shortcut)).clicked();
    if c { ui.close_menu(); }
    c
}
