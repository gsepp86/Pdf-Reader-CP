// PDF Reader CP 3.18.5 - Programma opensource progettato da Peppe CP con l'aiuto della IA.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
pub(crate) use eframe::egui::{self, Button, Color32, RichText, Vec2};
pub(crate) use pdfium_render::prelude::*;
pub(crate) use serde::{Deserialize, Serialize};
pub(crate) use std::{collections::HashMap, path::PathBuf, time::{Duration, Instant}};
pub(crate) use std::io::{BufRead as _, BufReader, Write as _};
pub(crate) use std::sync::atomic::{AtomicBool, Ordering};

mod settings;
mod render;
mod save_share_update;
mod spooler;
mod forms;
mod dialogs;
mod app_state;
mod app_open;
mod app_print;
mod app_extra;
mod app_frame;
use crate::{settings::*,render::*,save_share_update::*,spooler::*,forms::*,dialogs::*,app_state::*,app_open::*,app_print::*,app_extra::*,app_frame::*};

mod pdfprotect; // spunta «Proteggi con password» al salvataggio PDF (AES-256)

    /// le altre stampe partono subito.

// ---------- istanza unica: un secondo avvio passa i PDF al programma gia' aperto ----------
const IPC_ADDR: &str = "127.0.0.1:47653"; // solo localhost
const IPC_HELLO: &str = "PDFReaderCP/1";
enum Ipc { Open(PathBuf), Focus }

/// Ok(Some(listener)) = siamo la prima istanza. Err(()) = c'e' gia' un'istanza e le abbiamo passato i file: uscire.
fn single_instance(args: &[PathBuf]) -> Result<Option<std::net::TcpListener>, ()> {
    match std::net::TcpListener::bind(IPC_ADDR) {
        Ok(l) => Ok(Some(l)),
        Err(_) => if forward(args) { Err(()) } else { Ok(None) }, // porta occupata da altro: si parte comunque
    }
}

fn forward(args: &[PathBuf]) -> bool {
    let Ok(addr) = IPC_ADDR.parse::<std::net::SocketAddr>() else { return false };
    let Ok(mut s) = std::net::TcpStream::connect_timeout(&addr, Duration::from_millis(800)) else { return false };
    let _ = s.set_read_timeout(Some(Duration::from_millis(2000)));
    #[cfg(windows)]
    unsafe { let _ = windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(u32::MAX); } // permette all'altra finestra di portarsi in primo piano
    let mut msg = format!("{IPC_HELLO}\n");
    if args.is_empty() { msg.push_str("FOCUS\n"); }
    for a in args { msg.push_str(&format!("OPEN\t{}\n", a.to_string_lossy())); }
    msg.push_str("END\n");
    if s.write_all(msg.as_bytes()).is_err() { return false; }
    let mut r = String::new();
    BufReader::new(s).read_line(&mut r).is_ok() && r.trim() == IPC_HELLO
}

fn serve(lst: std::net::TcpListener, tx: std::sync::mpsc::Sender<Ipc>, ctx: egui::Context) {
    std::thread::spawn(move || {
        for s in lst.incoming().flatten() {
            let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
            let mut rd = BufReader::new(&s);
            let mut line = String::new();
            if rd.read_line(&mut line).is_err() || line.trim() != IPC_HELLO { continue; }
            loop {
                line.clear();
                if rd.read_line(&mut line).unwrap_or(0) == 0 { break; }
                let l = line.trim_end_matches(['\r', '\n']);
                if l == "END" { break; }
                if l == "FOCUS" { let _ = tx.send(Ipc::Focus); }
                else if let Some(p) = l.strip_prefix("OPEN\t") {
                    let p = PathBuf::from(p);
                    if p.is_file() { let _ = tx.send(Ipc::Open(p)); }
                }
            }
            let _ = (&s).write_all(format!("{IPC_HELLO}\n").as_bytes());
            ctx.request_repaint();
        }
    });
}

fn main() -> eframe::Result<()> {
    let args: Vec<PathBuf> = std::env::args().skip(1).map(|a| { let p = PathBuf::from(a); std::path::absolute(&p).unwrap_or(p) }).collect();
    // se il programma e' gia' aperto, i PDF si aprono li' (in nuove schede) e questo processo termina
    let listener = match single_instance(&args) { Ok(l) => l, Err(()) => return Ok(()) };
    let cfg0 = Settings::load();
    let icon = eframe::icon_data::from_png_bytes(ICON).expect("icona");
    // Finestra ingrandita fin dall'apertura: su Windows with_inner_size (e anche la dimensione
    // minima) insieme a with_maximized puo' far aprire la finestra ridotta e spostata in basso,
    // pur risultando "ingrandita" (bug di eframe/winit, peggio con with_active(false) per il
    // secondo piano e con le decorazioni disattivate). Quindi dimensione iniziale e minima si
    // impostano solo quando NON deve partire ingrandita; la minima viene poi applicata nei
    // primi fotogrammi, a finestra assestata (vedi `boot` in update).
    // Se invece parte ridotta deve nascere centrata: senza `centered` Windows la mette nella
    // posizione a cascata predefinita, cioe' piu' in basso a destra, mai al centro.
    let mut viewport = egui::ViewportBuilder::default()
        .with_maximized(cfg0.start_max)
        .with_active(!cfg0.background)
        .with_decorations(false)
        .with_icon(icon)
        .with_title("PDF Reader CP");
    if !cfg0.start_max {
        viewport = viewport.with_inner_size([1200.0, 760.0]).with_min_inner_size([800.0, 500.0]);
    }
    let opts = eframe::NativeOptions {
        viewport,
        // centrata solo da ridotta: con la finestra ingrandita eframe calcolerebbe comunque una
        // posizione (su una dimensione presunta 800x600) che puo' spostare il rettangolo ingrandito
        centered: !cfg0.start_max,
        // se eframe ripristina la dimensione salvata ignora with_maximized: la finestra deve sempre
        // rispettare la scelta "Avvia sempre ingrandita".
        persist_window: false,
        ..Default::default()
    };
    eframe::run_native("PDF Reader CP", opts, Box::new(move |cc| Ok(Box::new(App::new(cc, listener, args)))))
}

#[cfg(test)]
mod tests_20261224 {
    use super::*;
    #[test]
    fn spec_pagine_gruppo() {
        let mut st = Settings::default();
        st.sel = PageSel::Custom;
        st.custom = "1".into(); assert_eq!(pages_for(&st, 0, 3), vec![0]);
        st.custom = "4".into(); assert_eq!(pages_for(&st, 0, 5), vec![3]);
        st.custom = "1-3,5".into(); assert_eq!(pages_for(&st, 0, 5), vec![0, 1, 2, 4]);
        st.custom = "2x3".into(); assert_eq!(pages_for(&st, 0, 5), vec![1, 1, 1]);
        st.custom = "".into(); assert!(pages_for(&st, 0, 5).is_empty());
    }
    #[test]
    fn fogli_gruppo_e_copie() {
        let mut st = Settings::default();
        st.nup = 2; st.poster = 0; st.copies = 3;
        let items = vec![(1u64, 0usize), (2u64, 3usize)]; // pag.1 scheda A + pag.4 scheda B
        let sheets = sheets_for_items(&st, &items);
        assert_eq!(sheets.len(), 1);
        assert_eq!(sheets.len() * st.copies as usize, 3);
        st.nup = 1;
        assert_eq!(sheets_for_items(&st, &items).len(), 2);
    }
    #[test]
    fn blit_scalato_ritaglia_fuori_foglio() {
        // pagina ingrandita al 300% e spostata: ritaglio ai bordi, niente panic
        let (dw, dh) = (100usize, 140usize);
        let mut dst = vec![255u8; dw * dh * 4];
        let src = vec![200u8; 50 * 70 * 4];
        blit_scaled(&mut dst, dw, dh, &src, 50, 70, -80, -100, 300, 420);
        assert!(dst.iter().any(|&b| b == 200));
        blit_scaled(&mut dst, dw, dh, &src, 50, 70, 500, 500, 300, 420); // tutto fuori
        blit_scaled(&mut dst, dw, dh, &src, 50, 70, 0, 0, 0, 0);
    }
    #[test]
    fn scrittura_atomica() {
        let dir = std::env::temp_dir().join("pdfcp-test-atomic");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("prova.pdf");
        atomic_write(&path, b"%PDF-1.4 prova").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"%PDF-1.4 prova");
        atomic_write(&path, b"%PDF-1.4 nuovo").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"%PDF-1.4 nuovo");
        assert!(!path.with_extension("pdf.tmp").exists());
    }
    #[test]
    fn anteprima_orientamento_foglio() {
        // foglio composto orizzontale: 2/6 su 1 pagine verticali, pagina orizzontale
        assert!(sheet_landscape((595.0, 842.0), 2, false, true));
        assert!(sheet_landscape((595.0, 842.0), 6, false, true));
        assert!(sheet_landscape((842.0, 595.0), 1, false, true));
        assert!(sheet_landscape((842.0, 595.0), 4, false, true));
        assert!(sheet_landscape((842.0, 595.0), 2, true, true)); // poster orizzontale
        assert!(!sheet_landscape((595.0, 842.0), 1, false, true));
        assert!(!sheet_landscape((595.0, 842.0), 4, false, true));
        assert!(!sheet_landscape((842.0, 595.0), 2, false, true)); // pagine orizzontali impilate
        assert!(!sheet_landscape((595.0, 842.0), 2, false, false)); // Ruota spento
        // anteprima: orizzontale dritta per il foglio orizzontale, verticale altrimenti
        assert_eq!(preview_transform(true, (595.0, 842.0), false), (true, -1));
        assert_eq!(preview_transform(true, (842.0, 595.0), false), (true, 0));
        assert_eq!(preview_transform(false, (842.0, 595.0), false), (true, 0));
        assert_eq!(preview_transform(false, (595.0, 842.0), true), (true, 1));
        assert_eq!(preview_transform(false, (595.0, 842.0), false), (false, 0));
        // trascinamento: diretto sull'anteprima dritta, assi scambiati se ruotata
        assert!(!preview_drag_swapped(true, (595.0, 842.0), false));
        assert!(preview_drag_swapped(false, (595.0, 842.0), true));
        assert!(preview_drag_swapped(false, (842.0, 595.0), false));
        assert!(!preview_drag_swapped(false, (595.0, 842.0), false));
        // rot90_inv annulla esattamente rot90 (foglio dritto senza specchiature)
        let src: Vec<u8> = (0..2 * 3 * 4).collect();
        let (w, h, r) = rot90(2, 3, &src);
        assert_eq!((w, h), (3, 2));
        let (w, h, back) = rot90_inv(w, h, &r);
        assert_eq!((w, h), (2, 3));
        assert_eq!(back, src);
    }
}

#[cfg(test)]
mod tests_dlg_keys {
    use super::*;
    fn key(k: egui::Key, m: egui::Modifiers) -> egui::Event {
        egui::Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: m }
    }
    #[test]
    fn invio_senza_fuoco_conferma() {
        assert_eq!(dlg_decide(&[key(egui::Key::Enter, egui::Modifiers::NONE)], None, false), (true, false, 0));
    }
    #[test]
    fn invio_con_fuoco_non_e_doppio() {
        // fuoco su un pulsante/campo: lo attiva egui, l'azione principale non deve partire anche lei
        let id = egui::Id::new("x");
        assert_eq!(dlg_decide(&[key(egui::Key::Enter, egui::Modifiers::NONE)], Some(id), false), (false, false, 0));
    }
    #[test]
    fn elenco_aperto_inv_e_esc_sono_suoi() {
        assert_eq!(dlg_decide(&[key(egui::Key::Enter, egui::Modifiers::NONE)], None, true), (false, false, 0));
        assert_eq!(dlg_decide(&[key(egui::Key::Escape, egui::Modifiers::NONE)], None, true), (false, false, 0));
        assert_eq!(dlg_decide(&[key(egui::Key::Tab, egui::Modifiers::NONE)], None, true), (false, false, 0));
    }
    #[test]
    fn esc_annulla_e_tab_gira() {
        assert_eq!(dlg_decide(&[key(egui::Key::Escape, egui::Modifiers::NONE)], None, false), (false, true, 0));
        assert_eq!(dlg_decide(&[key(egui::Key::Tab, egui::Modifiers::NONE)], None, false), (false, false, 1));
        assert_eq!(dlg_decide(&[key(egui::Key::Tab, egui::Modifiers::SHIFT)], None, false), (false, false, -1));
    }
    #[test]
    fn modificatori_non_confermano() {
        // Ctrl+Invio (editor multilinea) e Ctrl+Tab (cambia scheda) non sono Invio/Tab del dialogo
        assert_eq!(dlg_decide(&[key(egui::Key::Enter, egui::Modifiers::COMMAND)], None, false), (false, false, 0));
        assert_eq!(dlg_decide(&[key(egui::Key::Enter, egui::Modifiers::SHIFT)], None, false), (false, false, 0));
        assert_eq!(dlg_decide(&[key(egui::Key::Tab, egui::Modifiers::COMMAND)], None, false), (false, false, 0));
    }
}
