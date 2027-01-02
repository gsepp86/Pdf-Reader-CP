use crate::*;
use crate::{settings::*,render::*,spooler::*,forms::*,dialogs::*,app_state::*,app_open::*,app_print::*,app_extra::*,app_frame::*};

// ---------- salvataggio in PDF ----------
/// Un foglio del PDF da salvare: immagine JPEG del foglio e dimensione della pagina in punti.
pub(crate) struct SavedPdfPage { pub(crate) jpeg: Vec<u8>, pub(crate) w: u32, pub(crate) h: u32, pub(crate) pw: f32, pub(crate) ph: f32 }

/// Converte un foglio RGBA in JPEG (RGB) per il file PDF.
pub(crate) fn jpeg_rgb(rgba: &[u8], w: usize, h: usize) -> Result<Vec<u8>, String> {
    if w == 0 || h == 0 || rgba.len() < w * h * 4 { return Err("Foglio non valido per il PDF".into()); }
    let mut rgb = Vec::with_capacity(w * h * 3);
    for p in rgba.chunks_exact(4) { rgb.extend_from_slice(&p[..3]); }
    let mut out = Vec::new();
    let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 92);
    enc.encode(&rgb, w as u32, h as u32, image::ExtendedColorType::Rgb8).map_err(|e| format!("Conversione dell'immagine non riuscita: {e}"))?;
    Ok(out)
}

/// Scrive un oggetto PDF (con eventuale stream) e ne ricorda l'offset per la tabella xref.
pub(crate) fn pdf_obj(out: &mut Vec<u8>, off: &mut [usize], id: usize, dict: &str, stream: Option<&[u8]>) {
    off[id] = out.len();
    out.extend_from_slice(format!("{id} 0 obj\n{dict}\n").as_bytes());
    if let Some(s) = stream {
        out.extend_from_slice(b"stream\n");
        out.extend_from_slice(s);
        out.extend_from_slice(b"\nendstream\n");
    }
    out.extend_from_slice(b"endobj\n");
}

/// Costruisce il file PDF: una pagina per ogni foglio, con l'immagine JPEG che riempie la pagina.
/// Non serve nessun driver o stampante virtuale: il PDF viene scritto direttamente dal programma.
pub(crate) fn build_pdf(pages: &[SavedPdfPage]) -> Vec<u8> {
    let n = pages.len();
    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
    let mut off = vec![0usize; 2 + 3 * n + 1]; // off[numero oggetto] = posizione nel file
    let kids: Vec<String> = (0..n).map(|i| format!("{} 0 R", 3 + 2 * i)).collect();
    pdf_obj(&mut out, &mut off, 1, "<< /Type /Catalog /Pages 2 0 R >>", None);
    pdf_obj(&mut out, &mut off, 2, &format!("<< /Type /Pages /Kids [{}] /Count {n} >>", kids.join(" ")), None);
    for (i, p) in pages.iter().enumerate() {
        let (pg, ct, im) = (3 + 2 * i, 4 + 2 * i, 3 + 2 * n + i);
        let (pw, ph) = (p.pw.max(1.0), p.ph.max(1.0));
        pdf_obj(&mut out, &mut off, pg, &format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {pw:.2} {ph:.2}] /Resources << /XObject << /Im0 {im} 0 R >> >> /Contents {ct} 0 R >>"), None);
        let content = format!("q {pw:.2} 0 0 {ph:.2} 0 0 cm /Im0 Do Q");
        pdf_obj(&mut out, &mut off, ct, &format!("<< /Length {} >>", content.len()), Some(content.as_bytes()));
        let dict = format!("<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>", p.w, p.h, p.jpeg.len());
        pdf_obj(&mut out, &mut off, im, &dict, Some(&p.jpeg));
    }
    let xref = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", off.len()).as_bytes());
    for o in off.iter().skip(1) { out.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes()); }
    out.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", off.len()).as_bytes());
    out
}

/// Posizioni (indice di carattere) di tutte le occorrenze di `q` in `t`.
pub(crate) fn find_all(t: &[char], q: &[char]) -> Vec<usize> {
    let mut v = vec![];
    if q.is_empty() || t.len() < q.len() { return v; }
    for i in 0..=t.len() - q.len() { if t[i..i + q.len()] == *q { v.push(i); } }
    v
}

pub(crate) fn to_hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }
pub(crate) fn from_hex(s: &str) -> Vec<u8> { (0..s.len() / 2).filter_map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).ok()).collect() }

pub(crate) fn confirm(title: &str, text: &str) -> bool {
    rfd::MessageDialog::new().set_title(title).set_description(text).set_buttons(rfd::MessageButtons::YesNo).set_level(rfd::MessageLevel::Warning).show() == rfd::MessageDialogResult::Yes
}

pub(crate) fn err(msg: &str) {
    rfd::MessageDialog::new().set_title("PDF Reader CP").set_description(msg).set_level(rfd::MessageLevel::Error).show();
}


// ---------- condivisione file (menu File > Condividi…) ----------
// Azioni oneste e senza nuove dipendenze: il file viene copiato negli appunti come
// file (si incolla con Ctrl+V / Cmd+V in WhatsApp, e-mail ecc.) e, per e-mail e
// WhatsApp, si apre il client/la pagina: nessun allegato automatico promesso,
// perché i client di posta e WhatsApp Web non lo garantiscono da un programma esterno.
// I percorsi viaggiano sempre come argomenti separati o variabile d'ambiente,
// mai interpolati in una riga di comando: nomi con spazi/apostrofi sono sicuri.
pub(crate) mod share {
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};

    #[derive(Clone, Copy, PartialEq)]
    pub enum Act { CopyFile, Mail, WhatsApp, CopyPath, Reveal }

    pub(crate) fn msg(en: bool, it: &str, en_s: &str) -> String { if en { en_s.to_string() } else { it.to_string() } }

    /// Percent-encoding per URL (mailto, file://): lascia solo caratteri non riservati e '/'.
    pub(crate) fn pct_encode(s: &str, keep_slash: bool) -> String {
        let mut out = String::new();
        for b in s.bytes() {
            let ok = b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') || (keep_slash && b == b'/');
            if ok { out.push(b as char); } else { out.push_str(&format!("%{b:02X}")); }
        }
        out
    }

    pub(crate) fn run_ok(cmd: &mut Command) -> Result<(), String> {
        match cmd.status() {
            Ok(s) if s.success() => Ok(()),
            Ok(s) => Err(format!("comando terminato con {s}")),
            Err(e) => Err(e.to_string()),
        }
    }

    /// Apre un URL con il programma predefinito del sistema (argomento separato, nessuna shell).
    pub(crate) fn open_url(url: &str) -> Result<(), String> {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            run_ok(Command::new("rundll32").args(["url.dll,FileProtocolHandler", url]).creation_flags(0x0800_0000))
        }
        #[cfg(target_os = "macos")]
        { run_ok(Command::new("open").arg(url)) }
        #[cfg(all(unix, not(target_os = "macos")))]
        { run_ok(Command::new("xdg-open").arg(url)) }
        #[cfg(not(any(windows, unix)))]
        { let _ = url; Err("sistema non supportato".into()) }
    }

    /// Copia il FILE negli appunti (come "Copia" in Esplora risorse/Finder):
    /// incollandolo in WhatsApp o in una e-mail viene allegato/inviato il file.
    pub(crate) fn copy_file(path: &Path, en: bool) -> Result<(), String> {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // percorso in variabile d'ambiente: nessuna interpolazione nello script
            run_ok(Command::new("powershell")
                .args(["-NoProfile", "-NonInteractive", "-Command", "Set-Clipboard -LiteralPath $env:PDFCP_SHARE_PATH"])
                .env("PDFCP_SHARE_PATH", path)
                .creation_flags(0x0800_0000))
                .map_err(|e| format!("{} ({e})", msg(en, "Copia del file non riuscita", "Could not copy the file")))
        }
        #[cfg(target_os = "macos")]
        {
            run_ok(Command::new("osascript")
                .args(["-e", "set the clipboard to (POSIX file (system attribute \"PDFCP_SHARE_PATH\"))"])
                .env("PDFCP_SHARE_PATH", path))
                .map_err(|e| format!("{} ({e})", msg(en, "Copia del file non riuscita", "Could not copy the file")))
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            use std::io::Write as _;
            let uri = format!("file://{}\r\n", pct_encode(&path.to_string_lossy(), true));
            // Wayland: wl-copy; X11: xclip. Entrambi con tipo text/uri-list (file, non testo).
            let tools: Vec<(&str, Vec<&str>)> = if std::env::var_os("WAYLAND_DISPLAY").is_some() {
                vec![("wl-copy", vec!["--type", "text/uri-list"]), ("xclip", vec!["-selection", "clipboard", "-t", "text/uri-list"])]
            } else {
                vec![("xclip", vec!["-selection", "clipboard", "-t", "text/uri-list"]), ("wl-copy", vec!["--type", "text/uri-list"])]
            };
            let mut last = String::new();
            for (tool, args) in tools {
                match Command::new(tool).args(&args).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
                    Ok(mut child) => {
                        if let Some(mut sin) = child.stdin.take() { let _ = sin.write_all(uri.as_bytes()); }
                        match child.wait() {
                            Ok(s) if s.success() => return Ok(()),
                            Ok(s) => last = format!("{tool}: {s}"),
                            Err(e) => last = format!("{tool}: {e}"),
                        }
                    }
                    Err(e) => last = format!("{tool}: {e}"),
                }
            }
            Err(format!("{} ({last}). {}", msg(en, "Copia del file non riuscita", "Could not copy the file"),
                msg(en, "Su Linux serve xclip (X11) o wl-clipboard (Wayland).", "On Linux xclip (X11) or wl-clipboard (Wayland) is needed.")))
        }
        #[cfg(not(any(windows, unix)))]
        { let _ = (path, en); Err("sistema non supportato".into()) }
    }

    /// Mostra il file nella sua cartella (selezionato dove il sistema lo permette).
    pub(crate) fn reveal(path: &Path) -> Result<(), String> {
        #[cfg(windows)]
        {
            // explorer restituisce spesso codice 1 anche quando riesce: conta solo l'avvio
            Command::new("explorer").arg(format!("/select,\"{}\"", path.display()))
                .spawn().map(|_| ()).map_err(|e| e.to_string())
        }
        #[cfg(target_os = "macos")]
        { run_ok(Command::new("open").arg("-R").arg(path)) }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            let dir: PathBuf = path.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| PathBuf::from("."));
            // FileManager1 (GNOME/KDE) seleziona il file; se manca, si apre la cartella
            let uri = format!("file://{}", pct_encode(&path.to_string_lossy(), true));
            let shown = Command::new("gdbus").args(["call", "--session", "--dest", "org.freedesktop.FileManager1",
                "--object-path", "/org/freedesktop/FileManager1", "--method", "org.freedesktop.FileManager1.ShowItems",
                &format!("[\"{uri}\"]"), ""])
                .stdout(Stdio::null()).stderr(Stdio::null()).status().map(|s| s.success()).unwrap_or(false);
            if shown { Ok(()) } else { run_ok(Command::new("xdg-open").arg(dir)) }
        }
        #[cfg(not(any(windows, unix)))]
        { let _ = path; Err("sistema non supportato".into()) }
    }

    /// Esegue l'azione di condivisione e restituisce il messaggio da mostrare (toast).
    /// `note` = avviso extra già pronto (es. "copia con le modifiche" in PDF Pro CP).
    pub fn run(act: Act, path: &Path, note: &str, ctx: &eframe::egui::Context, en: bool) -> Result<String, String> {
        if !path.is_file() {
            return Err(msg(en, &format!("File non trovato: {}", path.display()), &format!("File not found: {}", path.display())));
        }
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let paste = if cfg!(target_os = "macos") { "Cmd+V" } else { "Ctrl+V" };
        let extra = if note.is_empty() { String::new() } else { format!(" ({note})") };
        match act {
            Act::CopyFile => {
                copy_file(path, en)?;
                Ok(format!("{}: «{name}»{extra}. {} {paste} {}.",
                    msg(en, "File copiato", "File copied"),
                    msg(en, "Incollalo con", "Paste it with"),
                    msg(en, "in WhatsApp o in una e-mail", "in WhatsApp or an e-mail")))
            }
            Act::Mail => {
                let copied = copy_file(path, en).is_ok();
                let subject = pct_encode(&name, false);
                let body = pct_encode(&msg(en,
                    &format!("Ti invio il file «{name}». (Se non è allegato, incollalo con {paste}: è già copiato.)"),
                    &format!("Here is the file \"{name}\". (If it is not attached, paste it with {paste}: it is already copied.)")), false);
                open_url(&format!("mailto:?subject={subject}&body={body}"))
                    .map_err(|e| format!("{} ({e})", msg(en, "Non riesco ad aprire il programma di posta", "Could not open the mail program")))?;
                Ok(if copied {
                    format!("{}: «{name}»{extra}. {} {paste} {}.",
                        msg(en, "Posta aperta e file copiato", "Mail opened and file copied"),
                        msg(en, "Incollalo nella e-mail con", "Paste it into the e-mail with"),
                        msg(en, "per allegarlo", "to attach it"))
                } else {
                    format!("{}: «{name}»{extra}. {}",
                        msg(en, "Posta aperta", "Mail opened"),
                        msg(en, "Allega il file a mano: la copia negli appunti non è riuscita.", "Attach the file by hand: copying it to the clipboard failed."))
                })
            }
            Act::WhatsApp => {
                let copied = copy_file(path, en).is_ok();
                open_url("https://web.whatsapp.com/")
                    .map_err(|e| format!("{} ({e})", msg(en, "Non riesco ad aprire WhatsApp Web", "Could not open WhatsApp Web")))?;
                Ok(if copied {
                    format!("{}: «{name}»{extra}. {} {paste} {}.",
                        msg(en, "WhatsApp Web aperto e file copiato", "WhatsApp Web opened and file copied"),
                        msg(en, "Apri la chat e incolla con", "Open the chat and paste with"),
                        msg(en, "per inviarlo", "to send it"))
                } else {
                    format!("{}: «{name}»{extra}. {}",
                        msg(en, "WhatsApp Web aperto", "WhatsApp Web opened"),
                        msg(en, "Allega il file a mano: la copia negli appunti non è riuscita.", "Attach the file by hand: copying it to the clipboard failed."))
                })
            }
            Act::CopyPath => {
                ctx.copy_text(path.to_string_lossy().to_string());
                Ok(format!("{}: {}", msg(en, "Percorso copiato", "Path copied"), path.display()))
            }
            Act::Reveal => {
                reveal(path).map_err(|e| format!("{} ({e})", msg(en, "Non riesco ad aprire la cartella", "Could not open the folder")))?;
                Ok(format!("{}: «{name}»{extra}", msg(en, "Cartella aperta", "Folder opened")))
            }
        }
    }
}

// ---------- controllo aggiornamenti ----------
/// Esito del controllo aggiornamenti fatto dal pulsante nella finestra Info.
#[derive(Clone, PartialEq)]
pub(crate) enum Upd { None, Wait, Ver(String), Err(String) }

/// Esito del download diretto dell'installer (pulsante nella finestra Info).
#[derive(Clone, PartialEq)]
pub(crate) enum Inst { None, Wait, Err(String) }

pub(crate) fn version_tuple(v: &str) -> (u32, u32, u32) {
    let mut it = v.trim().trim_start_matches('v').split('.').map(|x| x.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse::<u32>().unwrap_or(0));
    (it.next().unwrap_or(0), it.next().unwrap_or(0), it.next().unwrap_or(0))
}

/// Ultima versione pubblicata su GitHub (usa curl.exe, presente in Windows 10/11; nessuna finestra).
pub(crate) fn latest_version() -> Result<String, String> {
    pub(crate) const API: &str = "https://api.github.com/repos/gsepp86/Pdf-Reader-CP/releases/latest";
    let mut c = std::process::Command::new("curl");
    c.args(["-sSL", "--max-time", "20", "-H", "User-Agent: PDFReaderCP", "-H", "Accept: application/vnd.github+json", API]);
    no_window(&mut c); // nessun lampo di console
    let out = c.output().map_err(|_| "Controllo non riuscito: curl non disponibile".to_string())?;
    if !out.status.success() { return Err("Controllo non riuscito (sei collegato a internet?)".into()); }
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).map_err(|_| "Risposta non valida".to_string())?;
    let tag = v.get("tag_name").and_then(|t| t.as_str()).ok_or("Nessuna versione pubblicata")?;
    Ok(tag.trim().trim_start_matches('v').to_string())
}

/// Evita il lampo della finestra di console quando si esegue curl (solo Windows).
pub(crate) fn no_window(c: &mut std::process::Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    #[cfg(not(windows))]
    { let _ = c; }
}

/// Link dell'installer (.exe) allegato all'ultima release di GitHub.
pub(crate) fn latest_installer() -> Result<(String, String), String> {
    pub(crate) const API: &str = "https://api.github.com/repos/gsepp86/Pdf-Reader-CP/releases/latest";
    let mut c = std::process::Command::new("curl");
    c.args(["-sSL", "--max-time", "30", "-H", "User-Agent: PDFReaderCP", "-H", "Accept: application/vnd.github+json", API]);
    no_window(&mut c);
    let out = c.output().map_err(|_| "Download non riuscito: curl non disponibile".to_string())?;
    if !out.status.success() { return Err("Download non riuscito (sei collegato a internet?)".into()); }
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).map_err(|_| "Nessuna versione pubblicata".to_string())?;
    let ver = v.get("tag_name").and_then(|t| t.as_str()).unwrap_or("").trim().trim_start_matches('v').to_string();
    if ver.is_empty() { return Err("Nessuna versione pubblicata".into()); }
    let url = v.get("assets").and_then(|a| a.as_array()).and_then(|list| list.iter().find_map(|a| {
        let name = a.get("name").and_then(|n| n.as_str())?;
        if name.starts_with("PDFReaderCP_Setup") && name.ends_with(".exe") {
            a.get("browser_download_url").and_then(|u| u.as_str()).map(|u| u.to_string())
        } else { None }
    }));
    match url {
        Some(u) => Ok((ver, u)),
        None => Err(format!("La versione {ver} non ha l'installer allegato")),
    }
}

/// Scarica l'installer dell'ultima versione e lo avvia; restituisce la versione.
pub(crate) fn download_and_run() -> Result<String, String> {
    let (ver, url) = latest_installer()?;
    let path = std::env::temp_dir().join(format!("PDFReaderCP_Setup_{ver}.exe"));
    let mut c = std::process::Command::new("curl");
    c.args(["-sSL", "--max-time", "600", "-o"]).arg(&path).arg(&url);
    no_window(&mut c);
    let out = c.output().map_err(|_| "Download non riuscito: curl non disponibile".to_string())?;
    if !out.status.success() { return Err("Download dell'installer non riuscito (sei collegato a internet?)".into()); }
    if std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0) < 100_000 { return Err("Il file scaricato non è valido".into()); }
    std::process::Command::new(&path).spawn().map_err(|_| "Impossibile avviare l'installer".to_string())?;
    Ok(ver)
}

