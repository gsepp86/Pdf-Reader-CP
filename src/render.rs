use crate::*;
use crate::{settings::*,save_share_update::*,spooler::*,forms::*,dialogs::*,app_state::*,app_open::*,app_print::*,app_extra::*,app_frame::*};

// ---------- rendering ----------
pub(crate) fn rot90(w: usize, h: usize, d: &[u8]) -> (usize, usize, Vec<u8>) {
    let mut o = vec![0u8; d.len()];
    for y in 0..h { for x in 0..w {
        let (s, t) = ((y * w + x) * 4, (x * h + (h - 1 - y)) * 4);
        o[t..t + 4].copy_from_slice(&d[s..s + 4]);
    } }
    (h, w, o)
}


/// Rotazione inversa di `rot90` (per mostrare dritto il foglio composto orizzontale).
pub(crate) fn rot90_inv(w: usize, h: usize, d: &[u8]) -> (usize, usize, Vec<u8>) {
    let mut o = vec![0u8; d.len()];
    for y in 0..h { for x in 0..w {
        let (s, t) = ((y * w + x) * 4, ((w - 1 - x) * h + y) * 4);
        o[t..t + 4].copy_from_slice(&d[s..s + 4]);
    } }
    (h, w, o)
}

/// true se il foglio composto e' orizzontale (stessa regola di `compose`):
/// 2/6 su 1 con pagine verticali, pagina orizzontale 1 su 1/poster, 4/9/16 su 1
/// con pagine orizzontali. Con «Ruota» spento il foglio resta verticale.
pub(crate) fn sheet_landscape(page: (f32, f32), nup: usize, poster: bool, rotate: bool) -> bool {
    let n = if poster { 1 } else { nup.max(1) };
    let land = page.0 > page.1;
    let pg = match n { 2 => (1, 2), 4 => (2, 2), 6 => (2, 3), 9 => (3, 3), 16 => (4, 4), _ => (1, 1) };
    rotate && if n == 1 { land } else if pg.0 != pg.1 { !land } else { land }
}

/// Come mostrare l'anteprima (correzione Jos 24 dic 19:00): (orizzontale?,
/// rotazione da applicare all'immagine di `compose`: +1 = 90° orario,
/// -1 = 90° antiorario, 0 = nessuna).
/// - Foglio composto orizzontale: anteprima orizzontale e dritta (pagine
///   affiancate leggibili); se la carta fisica e' verticale `compose` ha
///   ruotato il foglio per la stampante e qui si ruota indietro. La stampa
///   non cambia: sul foglio fisico le pagine escono affiancate e dritte
///   girando il foglio in orizzontale, come ci si aspetta.
/// - Carta orizzontale (driver): anteprima orizzontale come la carta.
/// - Solo fronte/retro orizzontale (lato corto): anteprima ruotata come prima.
/// - Altrimenti verticale, come prima.
pub(crate) fn preview_transform(sheet_land: bool, paper: (f32, f32), duplex_h: bool) -> (bool, i8) {
    let paper_land = paper.0 > paper.1;
    if sheet_land {
        (true, if paper_land { 0 } else { -1 })
    } else if paper_land {
        (true, 0)
    } else if duplex_h {
        (true, 1)
    } else {
        (false, 0)
    }
}

/// true se trascinando l'anteprima gli assi X/Y dello spostamento vanno
/// scambiati: succede quando l'anteprima mostra il foglio ruotato di 90°
/// in senso orario rispetto alle coordinate logiche del foglio composto.
/// Con l'anteprima orizzontale dritta (2 su 1) il trascinamento e' diretto:
/// destra = X positivo, basso = Y positivo, come si vede.
pub(crate) fn preview_drag_swapped(sheet_land: bool, paper: (f32, f32), duplex_h: bool) -> bool {
    match preview_transform(sheet_land, paper, duplex_h).1 {
        1 => true,
        -1 => false,
        _ => !sheet_land && paper.0 > paper.1,
    }
}

/// true se i byte grezzi restituiti da PDFium sono BGRA (da scambiare in RGBA). Impostato all'avvio da detect_byte_order().
pub(crate) static BGRA_RAW: AtomicBool = AtomicBool::new(false);

/// Rileva l'ordine dei byte di PDFium disegnando un minuscolo PDF tutto rosso: cosi' i colori sono giusti con qualsiasi versione della libreria.
pub(crate) fn detect_byte_order(pdfium: &Pdfium) {
    pub(crate) const PROBE: &[u8] = b"%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj\n3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 20 20]/Contents 4 0 R>>endobj\n4 0 obj<</Length 24>>stream\n1 0 0 rg 0 0 20 20 re f\nendstream\nendobj\ntrailer<</Root 1 0 R>>\n";
    let Ok(doc) = pdfium.load_pdf_from_byte_vec(PROBE.to_vec(), None) else { return };
    let Ok(page) = doc.pages().get(0) else { return };
    let Ok(bmp) = page.render_with_config(&PdfRenderConfig::new().set_target_width(20)) else { return };
    let raw = bmp.as_raw_bytes();
    let (w, h) = (bmp.width() as usize, bmp.height() as usize);
    let i = ((h / 2) * w + w / 2) * 4;
    if raw.len() < i + 4 { return; }
    // rosso puro: in RGBA e' [255,0,0], in BGRA e' [0,0,255]
    BGRA_RAW.store(raw[i] < 128 && raw[i + 2] > 128, Ordering::Relaxed);
}

/// Rende una pagina in RGBA con la larghezza indicata (px).
pub(crate) fn render(doc: &PdfDocument, page: usize, width: i32) -> Option<(usize, usize, Vec<u8>)> {
    let p = doc.pages().get(page as u16).ok()?;
    let bmp = p.render_with_config(&PdfRenderConfig::new().set_target_width(width)).ok()?;
    let (w, h) = (bmp.width() as usize, bmp.height() as usize);
    let mut d = bmp.as_raw_bytes().to_vec();
    let bgra = BGRA_RAW.load(Ordering::Relaxed);
    for c in d.chunks_exact_mut(4) { if bgra { c.swap(0, 2); } c[3] = 255; }
    Some((w, h, d))
}

#[allow(dead_code)] // sostituita da blit_scaled; resta per usi futuri
pub(crate) fn blit(dst: &mut [u8], dw: usize, dh: usize, src: &[u8], sw: usize, sh: usize, x: i32, y: i32) {
    for r in 0..sh {
        let ty = y + r as i32;
        if ty < 0 || ty >= dh as i32 { continue; }
        let x0 = x.max(0) as usize;
        let x1 = (x + sw as i32).min(dw as i32).max(0) as usize;
        if x1 <= x0 { continue; }
        let (sx, len) = ((x0 as i32 - x) as usize, x1 - x0);
        let (d, s) = ((ty as usize * dw + x0) * 4, (r * sw + sx) * 4);
        dst[d..d + len * 4].copy_from_slice(&src[s..s + len * 4]);
    }
}

/// Come `blit`, ma l'immagine sorgente puo' essere resa a risoluzione ridotta (tetto di
/// memoria con ingrandimenti forti) e viene stirata sul rettangolo di destinazione.
/// Il ritaglio ai bordi del foglio e' voluto: la parte fuori foglio non viene disegnata.
pub(crate) fn blit_scaled(dst: &mut [u8], dw: usize, dh: usize, src: &[u8], sw: usize, sh: usize, x: i32, y: i32, w: i32, h: i32) {
    if w <= 0 || h <= 0 || sw == 0 || sh == 0 { return; }
    let x0 = x.max(0); let x1 = (x + w).min(dw as i32);
    let y0 = y.max(0); let y1 = (y + h).min(dh as i32);
    if x1 <= x0 || y1 <= y0 { return; }
    let cols: Vec<usize> = (x0..x1).map(|dx| (((dx - x) as i64 * sw as i64) / w as i64).clamp(0, sw as i64 - 1) as usize).collect();
    for dy in y0..y1 {
        let sy = (((dy - y) as i64 * sh as i64) / h as i64).clamp(0, sh as i64 - 1) as usize;
        let (drow, srow) = (dy as usize * dw, sy * sw);
        for (k, &sx) in cols.iter().enumerate() {
            let d = (drow + (x0 as usize + k)) * 4;
            let q = (srow + sx) * 4;
            dst[d..d + 4].copy_from_slice(&src[q..q + 4]);
        }
    }
}

/// Scrive un file in modo atomico: prima un temporaneo nella stessa cartella, poi rinomina.
/// Se qualcosa va storto il file di destinazione precedente resta intatto.
pub(crate) fn atomic_write(path: &std::path::Path, bytes: &[u8]) -> Result<(), String> {
    let tmp = path.with_extension("pdf.tmp");
    std::fs::write(&tmp, bytes).map_err(|e| format!("Non riesco a scrivere «{}»: {e}", tmp.display()))?;
    if path.exists() { let _ = std::fs::remove_file(path); }
    std::fs::rename(&tmp, path).map_err(|e| format!("Non riesco a completare il salvataggio di «{}»: {e}", path.display()))
}

pub(crate) fn outline(dst: &mut [u8], dw: usize, dh: usize, x: i32, y: i32, w: usize, h: usize) {
    let mut px = |xx: i32, yy: i32| {
        if xx >= 0 && yy >= 0 && (xx as usize) < dw && (yy as usize) < dh {
            let i = (yy as usize * dw + xx as usize) * 4;
            dst[i..i + 3].copy_from_slice(&[140, 140, 140]);
        }
    };
    for i in 0..w as i32 { px(x + i, y); px(x + i, y + h as i32 - 1); }
    for j in 0..h as i32 { px(x, y + j); px(x + w as i32 - 1, y + j); }
}

/// Compone UN foglio (1, 2, 4, 6, 9 o 16 pagine) su carta `pap` (punti). Usata sia per l'anteprima sia per la stampa.
/// `ppp` = pixel per punto. Restituisce RGBA gia' ruotato come la carta fisica.
pub(crate) fn compose(_pdfium: &Pdfium, docs: &[Doc], items: &[(u64, usize)], pap: (f32, f32), st: &Settings, ppp: f32, apply_tone: bool, tile: Option<(u32, u32)>) -> Option<(usize, usize, Vec<u8>)> {
    let n = if st.poster >= 2 { 1 } else { st.nup.max(1) as usize };
    let (id0, p0) = *items.first()?;
    let d0 = docs.iter().find(|d| d.id == id0)?;
    let (pw0, ph0) = d0.sizes[p0];
    let land = pw0 > ph0;
    let pg = match n { 2 => (1, 2), 4 => (2, 2), 6 => (2, 3), 9 => (3, 3), 16 => (4, 4), _ => (1, 1) }; // colonne x righe su foglio verticale
    // 2 su 1 / 6 su 1 con pagine verticali: foglio orizzontale (pagine affiancate)
    let sheet_land = st.rotate && if n == 1 { land } else if pg.0 != pg.1 { !land } else { land };
    let (cols, rows) = if sheet_land { (pg.1, pg.0) } else { pg };
    let (mx, mn) = (pap.0.max(pap.1), pap.0.min(pap.1));
    let (sw, sh) = if sheet_land { (mx, mn) } else { (mn, mx) };
    let rot = sheet_land != (pap.0 > pap.1);
    // poster: questo foglio e' solo un riquadro ingrandito della pagina
    if let Some(t) = tile { return compose_poster(d0, p0, (sw, sh), rot, st, ppp, apply_tone, t); }
    let (bw, bh) = (((sw * ppp) as usize).max(1), ((sh * ppp) as usize).max(1));
    let mut buf = vec![255u8; bw * bh * 4];
    let (cw, ch) = (sw / cols as f32, sh / rows as f32);
    let m = if n > 1 { 6.0 } else { 0.0 };
    for (i, &(id, p)) in items.iter().enumerate() {
        let Some(d) = docs.iter().find(|d| d.id == id) else { continue };
        let (pw, ph) = d.sizes[p];
        let (aw, ah) = (cw - 2.0 * m, ch - 2.0 * m);
        let fit = (aw / pw).min(ah / ph);
        // Proporzione personalizzata 10-400%: con 1 su 1 la percentuale e' la dimensione
        // reale; con N su 1 e' rispetto all'adattamento nella cella (100% = come sempre).
        // Oltre il 100% la pagina esce dai margini e viene ritagliata ai bordi del foglio:
        // e' voluto, per ingrandire una parte della pagina.
        let custom = st.scale == ScaleMode::Custom;
        let pct = st.pct.clamp(10, 400) as f32 / 100.0;
        let s = if custom { if n > 1 { fit * pct } else { pct } }
            else if n > 1 { fit }
            else { match st.scale { ScaleMode::Fit => fit, _ => 1.0 } };
        let (w, h) = (pw * s, ph * s);
        let (cx, cy) = ((i % cols) as f32 * cw + m, (i / cols) as f32 * ch + m);
        let (mut x, mut y) = if st.center || n > 1 { (cx + (aw - w) / 2.0, cy + (ah - h) / 2.0) } else { (cx, cy) };
        // Spostamento personalizzato (mm): vale anche con N su 1 (sposta tutto il foglio
        // composto); la parte che esce dal foglio viene ritagliata.
        if custom {
            x += st.shift_x / 25.4 * 72.0;
            y += st.shift_y / 25.4 * 72.0;
        }
        // tetto di memoria: la pagina resa non supera ~24 milioni di pixel anche al 400%
        // a 300 dpi; la parte visibile sul foglio resta nitida, il resto e' ritagliato.
        let cap = (24_000_000.0f32 / (w * ppp * h * ppp).max(1.0)).sqrt().min(1.0);
        let (iw, ih, data) = render(&d.pdf, p, ((w * ppp * cap) as i32).max(8))?;
        let (xi, yi) = ((x * ppp) as i32, (y * ppp) as i32);
        let (wi, hi) = (((w * ppp) as i32).max(1), ((h * ppp) as i32).max(1));
        blit_scaled(&mut buf, bw, bh, &data, iw, ih, xi, yi, wi, hi);
        // X delle checkbox compilate (l'aspetto del campo non sempre si rende)
        for fld in d.form.iter().filter(|f| f.page == p && f.checked && matches!(f.kind, FormKind::Check | FormKind::Radio)) {
            let fx = xi as f32 + fld.rect[0] / pw * wi as f32;
            let fy = yi as f32 + (ph - fld.rect[3]) / ph * hi as f32;
            let fw = (fld.rect[2] - fld.rect[0]) / pw * wi as f32;
            let fh = (fld.rect[3] - fld.rect[1]) / ph * hi as f32;
            for t in 0..=20 {
                let u = t as f32 / 20.0;
                for (px, py) in [(fx + fw * u, fy + fh * u), (fx + fw * u, fy + fh * (1.0 - u))] {
                    for dy in 0..2 { for dx in 0..2 {
                        let (px, py) = (px as i32 + dx, py as i32 + dy);
                        if px >= 0 && py >= 0 && (px as usize) < bw && (py as usize) < bh {
                            let o = (py as usize * bw + px as usize) * 4;
                            buf[o] = 0; buf[o + 1] = 0; buf[o + 2] = 0; buf[o + 3] = 255;
                        }
                    } }
                }
            }
        }
        if n > 1 && st.border {
            for t in 0..((ppp / 2.0).max(1.0) as i32) {
                outline(&mut buf, bw, bh, xi + t, yi + t, (wi - 2 * t).max(1) as usize, (hi - 2 * t).max(1) as usize);
            }
        }
    }
    if apply_tone { tone(&mut buf, st); }
    Some(if rot { rot90(bw, bh, &buf) } else { (bw, bh, buf) })
}

/// Copia un rettangolo dell'immagine `src` dentro `dst` (stessi pixel, nessuna scala).
pub(crate) fn blit_rect(dst: &mut [u8], dw: usize, dh: usize, src: &[u8], sw: usize, sh: usize, sx: i32, sy: i32, w: i32, h: i32, dx: i32, dy: i32) {
    if w <= 0 || h <= 0 { return; }
    for r in 0..h {
        let (ty, srow) = (dy + r, sy + r);
        if ty < 0 || ty >= dh as i32 || srow < 0 || srow >= sh as i32 { continue; }
        let x0 = dx.max(0);
        let x1 = (dx + w).min(dw as i32);
        if x1 <= x0 { continue; }
        let sx0 = sx + (x0 - dx);
        let len = (x1 - x0) as usize;
        if sx0 < 0 || sx0 as usize + len > sw { continue; }
        let d = (ty as usize * dw + x0 as usize) * 4;
        let s = (srow as usize * sw + sx0 as usize) * 4;
        dst[d..d + len * 4].copy_from_slice(&src[s..s + len * 4]);
    }
}

/// Un riquadro del poster: la pagina ingrandita e divisa su piu' fogli, con sovrapposizione per incollarla.
pub(crate) fn compose_poster(d: &Doc, page: usize, sheet: (f32, f32), rot: bool, st: &Settings, ppp: f32, apply_tone: bool, tile: (u32, u32)) -> Option<(usize, usize, Vec<u8>)> {
    let g = st.poster.max(2) as usize;
    let (sw, sh) = sheet;
    let ov = (st.poster_overlap as f32 / 25.4 * 72.0).clamp(0.0, sw.min(sh) / 4.0);
    let (tw, th) = (sw - ov, sh - ov); // parte di poster coperta da un foglio
    let (total_w, total_h) = (tw * g as f32 + ov, th * g as f32 + ov);
    let (pw, ph) = d.sizes[page];
    let s = (total_w / pw).min(total_h / ph) as f32; // il poster sta dentro il blocco di fogli
    let (poster_w, poster_h) = (pw * s, ph * s);
    let (ox, oy) = ((total_w - poster_w) / 2.0, (total_h - poster_h) / 2.0);
    let (x0, y0) = (tile.1 as f32 * tw, tile.0 as f32 * th); // riquadro di questo foglio nel blocco
    // risoluzione: 300 dpi, ridotta solo se l'intera pagina in memoria sarebbe troppo grande
    let lim = (24_000_000.0f32 / (poster_w * poster_h * ppp * ppp)).sqrt().min(1.0);
    let pp = (ppp * lim).max(0.4);
    let (bw, bh) = (((sw * pp) as usize).max(1), ((sh * pp) as usize).max(1));
    let mut buf = vec![255u8; bw * bh * 4];
    // parte di pagina visibile in questo riquadro (punti PDF, origine in alto a sinistra)
    let (px0, py0) = (((x0 - ox) / s).max(0.0), ((y0 - oy) / s).max(0.0));
    let (px1, py1) = (((x0 + sw - ox) / s).min(pw), ((y0 + sh - oy) / s).min(ph));
    if px1 > px0 && py1 > py0 {
        let (iw, ih, data) = render(&d.pdf, page, ((poster_w * pp) as i32).max(8))?;
        let k = iw as f32 / pw; // pixel per punto dell'immagine resa
        let (sx, sy) = ((px0 * k) as i32, (py0 * k) as i32);
        let (cw, ch) = (((px1 - px0) * k) as i32, ((py1 - py0) * k) as i32);
        let (dx, dy) = (((px0 * s + ox - x0) * pp) as i32, ((py0 * s + oy - y0) * pp) as i32);
        blit_rect(&mut buf, bw, bh, &data, iw, ih, sx, sy, cw, ch, dx, dy);
    }
    if apply_tone { tone(&mut buf, st); }
    Some(if rot { rot90(bw, bh, &buf) } else { (bw, bh, buf) })
}

/// Legge i caratteri (con posizione) di una pagina dal livello di testo del PDF.
pub(crate) fn load_chars(doc: &PdfDocument, page: usize) -> Vec<TCh> {
    let mut v = vec![];
    let Ok(p) = doc.pages().get(page as u16) else { return v };
    let Ok(t) = p.text() else { return v };
    for ch in t.chars().iter() {
        let c = ch.unicode_char().unwrap_or('\0');
        let r = ch.loose_bounds().map(|b| [b.left().value, b.bottom().value, b.right().value, b.top().value]).unwrap_or([0.0; 4]);
        v.push(TCh { c, r });
    }
    v
}

/// Carattere piu' vicino al punto (x, y) in coordinate pagina PDF.
pub(crate) fn hit(chars: &[TCh], x: f32, y: f32) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    for (i, c) in chars.iter().enumerate() {
        let [l, b, r, t] = c.r;
        if r - l < 0.01 || t - b < 0.01 { continue; }
        let dx = if x < l { l - x } else if x > r { x - r } else { 0.0 };
        let dy = if y < b { b - y } else if y > t { y - t } else { 0.0 };
        let d = dx * dx + dy * dy * 4.0; // privilegia la stessa riga
        if best.map_or(true, |(_, bd)| d < bd) { best = Some((i, d)); }
        if d == 0.0 { break; }
    }
    best.map(|(i, _)| i)
}

/// Colore / automatico / bianco e nero (scala di grigi, così le linee chiare restano visibili), chiaro-scuro (curva gamma: il bianco della carta resta bianco),
/// contrasto, regolazione dei colori (saturazione, solo con «Colori» e «Automatico») e inversione dei colori, valida anche per il bianco e nero.
pub(crate) fn tone(buf: &mut [u8], st: &Settings) {
    let bw = st.color == ColorMode::Bw;
    let sat = if bw { 0 } else { st.satur.clamp(-100, 100) }; // in bianco e nero i colori non ci sono: la regolazione non serve
    if !bw && st.bright == 0 && st.contrast == 0 && sat == 0 && !st.invert { return; }
    let gam = 2f32.powf(-(st.bright as f32) / 50.0); // >0 = piu' chiaro, <0 = piu' scuro
    let f = 1.0 + st.contrast as f32 / 100.0 * 0.8; // contrasto: -100 = piu' piatto, +100 = piu' deciso
    let lut: Vec<u8> = (0..256).map(|v| {
        let x = (v as f32 / 255.0).powf(gam);
        let c = ((x - 0.5) * f + 0.5).clamp(0.0, 1.0);
        (255.0 * c).round() as u8
    }).collect();
    let k = 1.0 + sat as f32 / 100.0; // colori: -100 = solo grigi, 0 = tinte del PDF, +100 = tinte piu' vive
    for p in buf.chunks_exact_mut(4) {
        let (mut r, mut g, mut b) = (lut[p[0] as usize], lut[p[1] as usize], lut[p[2] as usize]);
        if bw || k != 1.0 {
            let l = 0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32; // grigio equivalente del colore
            if bw {
                // bianco e nero = scala di grigi: niente soglia netta, altrimenti le linee sottili chiare (griglie, bordi, scansioni sbiadite) diventavano bianche e sparivano
                r = l.round().clamp(0.0, 255.0) as u8; g = r; b = r;
            } else { // la distanza dal grigio si allarga (>1) o si stringe (<1): a -100 resta solo il grigio
                r = (l + (r as f32 - l) * k).clamp(0.0, 255.0).round() as u8;
                g = (l + (g as f32 - l) * k).clamp(0.0, 255.0).round() as u8;
                b = (l + (b as f32 - l) * k).clamp(0.0, 255.0).round() as u8;
            }
        }
        if st.invert { p[0] = 255 - r; p[1] = 255 - g; p[2] = 255 - b; }
        else { p[0] = r; p[1] = g; p[2] = b; }
    }
}

