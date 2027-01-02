use crate::*;
use crate::{render::*,save_share_update::*,spooler::*,forms::*,dialogs::*,app_state::*,app_open::*,app_print::*,app_extra::*,app_frame::*};

pub(crate) const ACCENT: Color32 = Color32::from_rgb(198, 47, 47);
pub(crate) const BAR: Color32 = Color32::from_rgb(229, 231, 235);
pub(crate) const A4: (f32, f32) = (595.0, 842.0); // punti (1/72")
pub(crate) const ICON: &[u8] = include_bytes!("../assets/icon.png");
pub(crate) const DONATE_URL: &str = "https://paypal.me/PeppeCP";
pub(crate) const GITHUB_URL: &str = "https://github.com/gsepp86/Pdf-Reader-CP";
pub(crate) const VERSION: &str = "3.18.5";
pub(crate) const NUPS: [u32; 6] = [1, 2, 4, 6, 9, 16]; // pagine per foglio
pub(crate) const QUICK_SECS: u64 = 3; // secondi in cui si puo' annullare la stampa subito prima che parta

// ---------- impostazioni di stampa (salvate: servono a "Stampa subito") ----------
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq)]
pub(crate) enum PageSel { All, Current, Custom, Except }

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq)]
pub(crate) enum ScaleMode { Fit, Actual, Custom }

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq)]
pub(crate) enum ColorMode { Color, #[serde(alias = "Gray")] Auto, Bw }

/// Impostazioni di stampa all'avvio: ultime usate oppure quelle scelte dall'utente.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq)]
pub(crate) enum StartMode { Last, Mine }

/// Vista delle pagine all'avvio: anteprime a sinistra, pagine affiancate oppure come al precedente avvio.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq)]
pub(crate) enum PageView { Thumbs, Facing, Last }

/// Fronte/retro della stampa: solo fronte, verticale (lato lungo) oppure orizzontale (lato corto).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Default)]
pub(crate) enum DuplexMode { #[default] #[serde(alias = "Driver")] Fronte, Vertical, Horizontal }
impl DuplexMode {
    /// Valore per il driver (DEVMODE): 0 = lascia l'impostazione del driver (che stampa una sola facciata se non fa
    /// fronte/retro), 2 = verticale, 3 = orizzontale. Così il programma non forza mai una sola facciata.
    pub(crate) fn devmode(self) -> u32 { match self { DuplexMode::Fronte => 0, DuplexMode::Vertical => 2, DuplexMode::Horizontal => 3 } }
    /// Fronte/retro salvato nel driver: 1 = solo fronte, 2 = verticale, 3 = orizzontale (0 = non indicato).
    pub(crate) fn from_driver(v: u8) -> Option<Self> { match v { 1 => Some(DuplexMode::Fronte), 2 => Some(DuplexMode::Vertical), 3 => Some(DuplexMode::Horizontal), _ => None } }
    /// true con il fronte/retro orizzontale (rilegatura sul lato corto).
    pub(crate) fn horizontal(self) -> bool { self == DuplexMode::Horizontal }
}

/// Lingua della finestra Impostazioni (salvata in settings.json).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Default)]
pub(crate) enum Lang { #[default] It, En }

/// Scritta della finestra Impostazioni in italiano o in inglese.
pub(crate) fn tr(lang: Lang, it: &'static str, en: &'static str) -> &'static str { if lang == Lang::En { en } else { it } }

/// "Le mie impostazioni predefinite" di stampa (stampante, copie, colore e funzioni del driver, es. fronte/retro).
#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
pub(crate) struct PrintPrefs { pub(crate) printer: String, pub(crate) copies: u32, pub(crate) color: ColorMode, pub(crate) bright: i32, pub(crate) contrast: i32, pub(crate) satur: i32, pub(crate) invert: bool, pub(crate) duplex: DuplexMode, pub(crate) drv_printer: String, pub(crate) drv_mode: String }
impl Default for PrintPrefs {
    fn default() -> Self { Self { printer: String::new(), copies: 1, color: ColorMode::Color, bright: 0, contrast: 0, satur: 0, invert: false, duplex: DuplexMode::Fronte, drv_printer: String::new(), drv_mode: String::new() } }
}
impl PrintPrefs {
    pub(crate) fn from_settings(st: &Settings) -> Self {
        Self { printer: st.printer.clone(), copies: st.copies, color: st.color, bright: st.bright, contrast: st.contrast, satur: st.satur, invert: st.invert, duplex: st.duplex, drv_printer: st.drv_printer.clone(), drv_mode: st.drv_mode.clone() }
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
pub(crate) struct Settings { pub(crate) printer: String, pub(crate) copies: u32, pub(crate) collate: bool, pub(crate) sel: PageSel, pub(crate) custom: String, pub(crate) except: String, pub(crate) pdf_text: bool, pub(crate) scale: ScaleMode, pub(crate) pct: u32, pub(crate) shift_x: f32, pub(crate) shift_y: f32, pub(crate) rotate: bool, pub(crate) center: bool, pub(crate) nup: u32, pub(crate) poster: u32, pub(crate) poster_overlap: u32, pub(crate) border: bool, pub(crate) color: ColorMode, pub(crate) bright: i32, pub(crate) contrast: i32, pub(crate) satur: i32, pub(crate) invert: bool, pub(crate) duplex: DuplexMode, pub(crate) drv_printer: String, pub(crate) drv_mode: String, pub(crate) background: bool, pub(crate) start_max: bool, pub(crate) start_pan: bool, pub(crate) fit_page: bool, pub(crate) ask_copies: bool, pub(crate) start_mode: StartMode, pub(crate) reset_std: bool, pub(crate) use_driver_defaults: bool, pub(crate) view: PageView, pub(crate) thumb_on: bool, pub(crate) facing: bool, pub(crate) lang: Lang, pub(crate) quick_wait: bool, pub(crate) mine: PrintPrefs }
impl Default for Settings {
    fn default() -> Self {
        Self { printer: String::new(), copies: 1, collate: true, sel: PageSel::All, custom: "1-".into(), except: String::new(), pdf_text: true, scale: ScaleMode::Actual, pct: 100, shift_x: 0.0, shift_y: 0.0, rotate: true, center: true, nup: 1, poster: 0, poster_overlap: 0, border: true, color: ColorMode::Color, bright: 0, contrast: 0, satur: 0, invert: false, duplex: DuplexMode::Fronte, drv_printer: String::new(), drv_mode: String::new(), background: false, start_max: true, start_pan: false, fit_page: false, ask_copies: true, start_mode: StartMode::Last, reset_std: true, use_driver_defaults: true, view: PageView::Thumbs, thumb_on: true, facing: false, lang: Lang::It, quick_wait: true, mine: PrintPrefs::default() }
    }
}
impl Settings {
    /// Quand'è che parte la stampa subito: tra `QUICK_SECS` secondi (per poter annullare) oppure subito,
    /// se l'avviso e' stato tolto con «Non mostrare piu'» o in Impostazioni > Conferme.
    pub(crate) fn quick_start(&self) -> Instant { if self.quick_wait { Instant::now() + Duration::from_secs(QUICK_SECS) } else { Instant::now() } }
    /// Politica di avvio per la stampa: ultime impostazioni o "le mie predefinite"; poi ripristino della stampa standard
    /// (1 su 1, tutte le pagine, scala adatta) e delle impostazioni predefinite del driver (es. fronte/retro).
    pub(crate) fn apply_startup(&mut self, printers: &[String]) {
        if self.start_mode == StartMode::Mine {
            let m = self.mine.clone();
            if !m.printer.is_empty() && printers.contains(&m.printer) { self.printer = m.printer; }
            self.copies = m.copies.max(1);
            self.color = m.color;
            self.bright = m.bright;
            self.contrast = m.contrast;
            self.satur = m.satur;
            self.invert = m.invert;
            self.duplex = m.duplex;
            self.drv_printer = m.drv_printer;
            self.drv_mode = m.drv_mode;
        } else {
            if self.reset_std { self.copies = 1; }
            if self.use_driver_defaults { self.drv_printer.clear(); self.drv_mode.clear(); } // si usano le impostazioni predefinite del driver
        }
        if self.reset_std {
            self.nup = 1; self.poster = 0; self.sel = PageSel::All; self.custom = "1-".into(); self.except.clear();
            self.scale = ScaleMode::Actual; self.pct = 100; self.shift_x = 0.0; self.shift_y = 0.0; self.collate = true;
        }
    }

    pub(crate) fn path() -> Option<PathBuf> { dirs::config_dir().map(|d| d.join("PDFReaderCP").join("settings.json")) }
    pub(crate) fn load() -> Self {
        Self::path().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }
    pub(crate) fn save(&self) {
        if let Some(p) = Self::path() {
            let _ = std::fs::create_dir_all(p.parent().unwrap());
            let _ = std::fs::write(p, serde_json::to_string_pretty(self).unwrap());
        }
    }
}

pub(crate) fn pages_for(st: &Settings, cur: usize, n: usize) -> Vec<usize> {
    match st.sel {
        PageSel::All => (0..n).collect(),
        PageSel::Current => vec![cur],
        PageSel::Except => {
            // tutte le pagine tranne quelle scritte: "3,4" oppure "3-4" (anche "1-3, 7")
            let ex = excluded_pages(&st.except, n);
            (0..n).filter(|p| !ex.contains(p)).collect()
        }
        PageSel::Custom => {
            // es. "1-3, 5"  |  "1,1" = pagina 1 due volte  |  "2x3" = pagina 2 per 3 volte (anche "1-3x2": ogni pagina due volte)
            let mut v = vec![];
            for part in st.custom.split(',') {
                let part = part.trim().to_lowercase();
                let (spec, rep) = match part.split_once('x') {
                    Some((a, k)) => (a.trim().to_string(), k.trim().parse::<usize>().unwrap_or(1).clamp(1, 99)),
                    None => (part.clone(), 1),
                };
                let (a, b) = match spec.split_once('-') {
                    Some((a, b)) => (a.trim().parse::<usize>().unwrap_or(1), if b.trim().is_empty() { n } else { b.trim().parse::<usize>().unwrap_or(n) }),
                    None => { let x = spec.trim().parse::<usize>().unwrap_or(0); (x, x) }
                };
                for p in a.max(1)..=b.min(n) { for _ in 0..rep { v.push(p - 1); } }
            }
            v
        }
    }
}

/// Pagine da NON stampare (indici da 0), lette da "3,4", "3-4" oppure "1-3, 7".
pub(crate) fn excluded_pages(spec: &str, n: usize) -> Vec<usize> {
    let mut v = vec![];
    for part in spec.split(',') {
        let part = part.trim().to_lowercase();
        if part.is_empty() { continue; }
        let (a, b) = match part.split_once('-') {
            Some((a, b)) => (a.trim().parse::<usize>().unwrap_or(1), if b.trim().is_empty() { n } else { b.trim().parse::<usize>().unwrap_or(n) }),
            None => { let x = part.parse::<usize>().unwrap_or(0); (x, x) }
        };
        if a == 0 { continue; }
        for p in a.max(1)..=b.min(n) { v.push(p - 1); }
    }
    v
}

/// Un foglio da stampare: le pagine (documento + indice) che ci vanno sopra e, in modalita' poster, il riquadro.
#[derive(Clone)]
pub(crate) struct Sheet { pub(crate) items: Vec<(u64, usize)>, pub(crate) tile: Option<(u32, u32)> }

/// Divide le pagine di un documento in fogli (N su 1) oppure nei riquadri di un poster.
pub(crate) fn sheets_for(st: &Settings, doc: u64, pages: &[usize]) -> Vec<Sheet> {
    sheets_for_items(st, &pages.iter().map(|&p| (doc, p)).collect::<Vec<_>>())
}

/// Divide un elenco di pagine (anche di documenti diversi) in fogli: cosi' il 2 su 1 puo' unire file diversi.
pub(crate) fn sheets_for_items(st: &Settings, items: &[(u64, usize)]) -> Vec<Sheet> {
    let g = st.poster;
    if g >= 2 {
        let mut v = Vec::with_capacity(items.len() * (g * g) as usize);
        for &(id, p) in items { for r in 0..g { for c in 0..g { v.push(Sheet { items: vec![(id, p)], tile: Some((r, c)) }); } } }
        v
    } else {
        let nup = st.nup.max(1) as usize;
        items.chunks(nup).map(|c| Sheet { items: c.to_vec(), tile: None }).collect()
    }
}

pub(crate) fn short(s: &str, n: usize) -> String {
    if s.chars().count() > n { format!("{}…", s.chars().take(n - 1).collect::<String>()) } else { s.to_string() }
}

