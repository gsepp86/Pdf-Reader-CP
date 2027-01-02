use crate::*;
use crate::{settings::*,render::*,save_share_update::*,spooler::*,dialogs::*,app_state::*,app_open::*,app_print::*,app_extra::*,app_frame::*};

// ---------- applicazione ----------
// ---------- compilazione moduli PDF (AcroForm) ----------
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum FormKind { Text, Check, Radio, Choice }
#[derive(Clone)]
pub(crate) struct FormField { pub(crate) page: usize, pub(crate) rect: [f32; 4], pub(crate) kind: FormKind, pub(crate) value: String, pub(crate) checked: bool, pub(crate) options: Vec<String>, pub(crate) name: String }
pub(crate) fn load_form_fields(pdf: &PdfDocument) -> Vec<FormField> {
    let mut out = Vec::new();
    for p in 0..pdf.pages().len() {
        let Ok(page) = pdf.pages().get(p) else { continue };
        for a in page.annotations().iter() {
            let Some(w) = a.as_widget_annotation() else { continue };
            let Some(f) = w.form_field() else { continue };
            let Ok(b) = a.bounds() else { continue };
            let rect = [b.left().value, b.bottom().value, b.right().value, b.top().value];
            let (kind, value, checked, options) = match f.field_type() {
                PdfFormFieldType::Text => (FormKind::Text, f.as_text_field().and_then(|t| t.value()).unwrap_or_default(), false, Vec::new()),
                PdfFormFieldType::Checkbox => (FormKind::Check, String::new(), f.as_checkbox_field().and_then(|c| c.is_checked().ok()).unwrap_or(false), Vec::new()),
                PdfFormFieldType::RadioButton => (FormKind::Radio, String::new(), f.as_radio_button_field().and_then(|c| c.is_checked().ok()).unwrap_or(false), Vec::new()),
                PdfFormFieldType::ComboBox => (FormKind::Choice, f.as_combo_box_field().and_then(|c| c.value()).unwrap_or_default(), false,
                    f.as_combo_box_field().map(|c| c.options().iter().filter_map(|o| o.label().cloned()).collect()).unwrap_or_default()),
                PdfFormFieldType::ListBox => (FormKind::Choice, f.as_list_box_field().and_then(|c| c.value()).unwrap_or_default(), false,
                    f.as_list_box_field().map(|c| c.options().iter().filter_map(|o| o.label().cloned()).collect()).unwrap_or_default()),
                _ => continue,
            };
            out.push(FormField { page: p as usize, rect, kind, value, checked, options, name: f.name().unwrap_or_default() });
        }
    }
    out
}
/// Scrive il valore nel campo vero del documento in memoria (testo/checkbox/radio);
/// combo/list non hanno set in pdfium-render: restano materializzati in stampa/copia.
pub(crate) fn apply_form_value(pdf: &mut PdfDocument, fld: &FormField) {
    let Ok(mut page) = pdf.pages_mut().get(fld.page as u16) else { return };
    for mut a in page.annotations_mut().iter() {
        let Ok(b) = a.bounds() else { continue };
        if (b.left().value - fld.rect[0]).abs() > 1.0 || (b.bottom().value - fld.rect[1]).abs() > 1.0 { continue; }
        if let Some(w) = a.as_widget_annotation_mut() {
            if let Some(f) = w.form_field_mut() {
                match fld.kind {
                    FormKind::Text => { if let Some(t) = f.as_text_field_mut() { let _ = t.set_value(&fld.value); } }
                    FormKind::Check => { if let Some(c) = f.as_checkbox_field_mut() { let _ = c.set_checked(fld.checked); } }
                    FormKind::Radio => { if fld.checked { if let Some(c) = f.as_radio_button_field_mut() { let _ = c.set_checked(); } } }
                    FormKind::Choice => {}
                }
            }
        }
    }
}
/// Scrive i valori combo/list nel campo vero (/V e /I) con un aggiornamento
/// incrementale sul file salvato: pdfium-render non ha un setter per questi
/// campi, ma cosi' il valore e' leggibile anche dai sistemi automatici, come
/// con Adobe. Imposta anche NeedAppearances per rigenerare l'aspetto.
pub(crate) fn write_choice_values(path: &std::path::Path, fields: &[FormField]) -> Result<usize, String> {
    let choices: Vec<&FormField> = fields.iter().filter(|f| f.kind == FormKind::Choice && !f.value.trim().is_empty() && !f.name.is_empty()).collect();
    if choices.is_empty() { return Ok(0); }
    let data = std::fs::read(path).map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&data).into_owned();
    // oggetti indiretti non compressi: "N G obj ... endobj"
    let mut objects: Vec<(u32, u32, String)> = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() { i += 1; }
            let num: u32 = text[start..i].parse().unwrap_or(0);
            let save = i;
            while i < bytes.len() && bytes[i] == b' ' { i += 1; }
            let gstart = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() { i += 1; }
            if gstart < i && text[i..].starts_with(" obj") {
                let gen: u32 = text[gstart..i].parse().unwrap_or(0);
                let body_start = i + 4;
                if let Some(end) = text[body_start..].find("endobj") {
                    let body = &text[body_start..body_start + end];
                    if !body.contains("stream") { objects.push((num, gen, body.trim().to_string())); }
                    i = body_start + end + 6;
                    continue;
                }
            }
            i = save.max(start + 1);
        } else { i += 1; }
    }
    pub(crate) fn pdf_escape(s: &str) -> String { s.replace('\\', "\\\\").replace('(', "\\(").replace(')', "\\)") }
    pub(crate) fn strip_key(dict: &str, key: &str) -> String {
        // rimuove "/V (...)" "/V <..>" "/V [..]" "/I [..]" semplici
        let mut out = dict.to_string();
        loop {
            let Some(pos) = out.find(key) else { break };
            let after = &out[pos + key.len()..];
            if !after.starts_with([' ', '\t', '\n', '\r', '(', '<', '[']) { break; }
            let mut j = pos + key.len();
            let b = out.as_bytes();
            while j < b.len() && b[j].is_ascii_whitespace() { j += 1; }
            if j >= b.len() { break; }
            let end = match b[j] {
                b'(' => { let mut d = 0i32; let mut k = j; while k < b.len() { match b[k] { b'\\' => k += 1, b'(' => d += 1, b')' => { d -= 1; if d == 0 { break; } } _ => {} } k += 1; } (k + 1).min(b.len()) }
                b'<' if b.get(j + 1) == Some(&b'<') => break,
                b'<' => out[j..].find('>').map(|p| j + p + 1).unwrap_or(b.len()),
                b'[' => out[j..].find(']').map(|p| j + p + 1).unwrap_or(b.len()),
                _ => { let mut k = j; while k < b.len() && !b[k].is_ascii_whitespace() && b[k] != b'/' && b[k] != b'>' { k += 1; } k }
            };
            out.replace_range(pos..end, "");
        }
        out
    }
    let mut updated: Vec<(u32, u32, String)> = Vec::new();
    for fld in &choices {
        let needle = format!("/T ({})", pdf_escape(&fld.name));
        let needle_hex = format!("/T <{}>", [0xFEu8,0xFF].into_iter().chain(fld.name.encode_utf16().flat_map(|u| u.to_be_bytes())).map(|b| format!("{b:02X}")).collect::<String>());
        let needle2 = format!("/T({})", pdf_escape(&fld.name));
        let Some((num, gen, body)) = objects.iter().rev().find(|(_, _, b)| (b.contains("/FT /Ch") || b.contains("/FT/Ch")) && (b.contains(&needle) || b.contains(&needle2) || b.contains(&needle_hex.to_lowercase()) || b.contains(&needle_hex))) else { continue };
        let mut dict = strip_key(&strip_key(body, "/V"), "/I");
        let idx = fld.options.iter().position(|o| o == &fld.value);
        let insert = match idx { Some(ix) => format!(" /V ({}) /I [{ix}] ", pdf_escape(&fld.value)), None => format!(" /V ({}) ", pdf_escape(&fld.value)) };
        if let Some(pos) = dict.rfind(">>") { dict.insert_str(pos, &insert); } else { continue; }
        updated.retain(|(n, _, _)| n != num);
        updated.push((*num, *gen, dict));
    }
    if updated.is_empty() { return Err("campo a tendina non trovato nel file salvato".into()); }
    // NeedAppearances true nell'AcroForm (catalogo o oggetto AcroForm)
    if let Some((num, gen, body)) = objects.iter().rev().find(|(_, _, b)| b.contains("/AcroForm")).cloned() {
        if !updated.iter().any(|(n, _, _)| *n == num) {
            let mut dict = body.clone();
            if dict.contains("/NeedAppearances") {
                dict = dict.replace("/NeedAppearances false", "/NeedAppearances true");
            } else if let Some(pos) = dict.find("/AcroForm") {
                if let Some(open) = dict[pos..].find("<<") { dict.insert_str(pos + open + 2, " /NeedAppearances true "); }
            }
            if dict != body { updated.push((num, gen, dict)); }
        }
    }
    let prev: usize = text.rsplit("startxref").next().and_then(|s| s.split_whitespace().next()).and_then(|s| s.parse().ok()).ok_or("startxref non trovato")?;
    let root = text.rsplit("/Root").next().and_then(|s| { let mut it = s.split_whitespace(); Some(format!("{} {} R", it.next()?, it.next()?)) }).ok_or("Root non trovato")?;
    let size = text.rsplit("/Size").next().and_then(|s| s.split_whitespace().next()).and_then(|s| s.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse::<u32>().ok()).unwrap_or(0).max(updated.iter().map(|(n, _, _)| n + 1).max().unwrap_or(0));
    let mut out = data.clone();
    if !out.ends_with(b"\n") { out.push(b'\n'); }
    let mut offsets: Vec<(u32, u32, usize)> = Vec::new();
    for (num, gen, body) in &updated {
        offsets.push((*num, *gen, out.len()));
        out.extend_from_slice(format!("{num} {gen} obj\n{body}\nendobj\n").as_bytes());
    }
    let xref = out.len();
    offsets.sort();
    out.extend_from_slice(b"xref\n");
    for (num, gen, off) in &offsets {
        out.extend_from_slice(format!("{num} 1\n{off:010} {gen:05} n \n").as_bytes());
    }
    out.extend_from_slice(format!("trailer\n<< /Size {size} /Root {root} /Prev {prev} >>\nstartxref\n{xref}\n%%EOF\n").as_bytes());
    std::fs::write(path, out).map_err(|e| e.to_string())?;
    Ok(choices.len())
}
/// Materializza i valori compilati come testo/X su una pagina copiata (stampa su PDF/copia con modifiche).
pub(crate) fn stamp_form_values(page: &mut pdfium_render::prelude::PdfPage, doc: &PdfDocument, font: PdfFontToken, fields: &[FormField], page_idx: usize) {
    for fld in fields.iter().filter(|f| f.page == page_idx) {
        let bounds = PdfRect::new_from_values(fld.rect[1], fld.rect[0], fld.rect[3], fld.rect[2]);
        if matches!(fld.kind, FormKind::Check | FormKind::Radio) {
            if !fld.checked { continue; }
            if let Ok(mut a) = page.annotations_mut().create_stamp_annotation() {
                let _ = a.set_bounds(bounds);
                let _ = a.objects_mut().create_path_object_line(
                    PdfPoints::new(fld.rect[0] + 2.0), PdfPoints::new(fld.rect[1] + 2.0),
                    PdfPoints::new(fld.rect[2] - 2.0), PdfPoints::new(fld.rect[3] - 2.0),
                    PdfColor::new(0, 0, 0, 255), PdfPoints::new(1.8));
                let _ = a.objects_mut().create_path_object_line(
                    PdfPoints::new(fld.rect[0] + 2.0), PdfPoints::new(fld.rect[3] - 2.0),
                    PdfPoints::new(fld.rect[2] - 2.0), PdfPoints::new(fld.rect[1] + 2.0),
                    PdfColor::new(0, 0, 0, 255), PdfPoints::new(1.8));
                let _ = a.set_is_printed(true);
            }
        } else if !fld.value.trim().is_empty() {
            if let Ok(mut a) = page.annotations_mut().create_stamp_annotation() {
                let _ = a.set_bounds(bounds);
                let size = ((fld.rect[3] - fld.rect[1]) * 0.62).clamp(7.0, 14.0);
                if let Ok(mut obj) = PdfPageTextObject::new(doc, &fld.value, font, PdfPoints::new(size)) {
                    let _ = obj.set_fill_color(PdfColor::new(0, 0, 0, 255));
                    let _ = obj.translate(PdfPoints::new(fld.rect[0] + 2.0), PdfPoints::new(fld.rect[1] + (fld.rect[3] - fld.rect[1] - size) * 0.32));
                    let _ = a.objects_mut().add_text_object(obj);
                }
                let _ = a.set_is_printed(true);
            }
        }
    }
}
pub(crate) struct Doc { pub(crate) id: u64, pub(crate) pdf: PdfDocument<'static>, pub(crate) path: PathBuf, pub(crate) name: String, pub(crate) sizes: Vec<(f32, f32)>, pub(crate) cur: usize, pub(crate) zoom: f32, pub(crate) fitpage: bool, pub(crate) tex: HashMap<(usize, i32), egui::TextureHandle>, pub(crate) text: HashMap<usize, Vec<TCh>>, pub(crate) ptext: HashMap<usize, Vec<char>> , pub(crate) form: Vec<FormField>, pub(crate) form_dirty: bool}
#[derive(PartialEq, Clone, Copy)]
pub(crate) enum Tab { Home, Doc(usize) }
pub(crate) type PvKey = (u64, ColorMode, i32, i32, i32, bool); // versione del foglio + colore + chiaro/scuro + contrasto + colori + inversione
/// Cosa determina la ricomposizione del foglio d'anteprima (pagine, scala, carta, poster e risoluzione).
#[derive(PartialEq, Clone)]
pub(crate) struct RawKey {
    pub(crate) di: usize,
    pub(crate) prev: usize,
    pub(crate) sel: PageSel,
    pub(crate) custom: String,
    pub(crate) except: String,
    pub(crate) nup: u32,
    pub(crate) border: bool,
    pub(crate) scale: ScaleMode,
    pub(crate) pct: u32,
    pub(crate) shift: (i32, i32),
    pub(crate) rotate: bool,
    pub(crate) center: bool,
    pub(crate) paper: (i32, i32),
    pub(crate) poster: (u32, u32),
    pub(crate) duplex: DuplexMode,
    pub(crate) res: u32,
    pub(crate) grp: String, // pagine del gruppo scelte (vuoto = stampa normale)
}
/// Carattere del testo di una pagina: unicode + riquadro [sinistra, basso, destra, alto] in punti PDF.
pub(crate) struct TCh { pub(crate) c: char, pub(crate) r: [f32; 4] }
/// Selezione di testo: documento, pagina, indice del primo e dell'ultimo carattere.
pub(crate) struct Sel { pub(crate) doc: usize, pub(crate) page: usize, pub(crate) a: usize, pub(crate) b: usize }

/// Lavoro di stampa in corso: procede un passo (un foglio) per volta cosi' l'interfaccia resta viva e mostra il cerchio di caricamento.
pub(crate) struct PrintTask {
    pub(crate) ids: Vec<u64>, pub(crate) items: Vec<(u64, usize)>, pub(crate) group: bool, pub(crate) st: Settings, pub(crate) di: usize, pub(crate) job: Option<spool::Job>,
    pub(crate) sheets: Vec<Sheet>, pub(crate) order: Vec<usize>, pub(crate) pos: usize, pub(crate) area: (f32, f32, f32),
    pub(crate) last: Option<(usize, usize, usize, Vec<u8>)>, pub(crate) total: usize, pub(crate) done: usize, pub(crate) cancel: bool, pub(crate) quick: bool, pub(crate) start: Instant,
    pub(crate) pdf: Option<PathBuf>, pub(crate) pdf_dest: Option<PathBuf>, pub(crate) pdf_pages: Vec<SavedPdfPage>, pub(crate) jpgs: HashMap<usize, Vec<u8>>, // salvataggio in PDF: pdf=temporaneo, pdf_dest=destinazione finale
}

/// Richiesta di password per un PDF protetto.
pub(crate) struct PwdReq { pub(crate) path: PathBuf, pub(crate) text: String, pub(crate) wrong: bool, pub(crate) first: bool }
/// Esito dell'apertura di un file.
pub(crate) enum Load { Ok, NeedPwd, Fail(String) }

