use crate::*;
use crate::{settings::*,render::*,save_share_update::*,forms::*,dialogs::*,app_state::*,app_open::*,app_print::*,app_extra::*,app_frame::*};

// ---------- spooler Windows (GDI) ----------
#[cfg(windows)]
pub(crate) mod spool {
    use windows::{core::{w, PCWSTR}, Win32::Foundation::HANDLE, Win32::Graphics::Gdi::*, Win32::Graphics::Printing::{ClosePrinter, DocumentPropertiesW, GetPrinterW, OpenPrinterW, PRINTER_INFO_8W, PRINTER_INFO_9W}, Win32::Storage::Xps::*, Win32::UI::WindowsAndMessaging::GetForegroundWindow};
    pub struct Job { dc: HDC, aborted: bool }

    /// Crea il contesto di stampa, applicando (se presenti) le impostazioni del driver (DEVMODE).
    unsafe fn make_dc(printer: &str, devmode: Option<&[u8]>) -> HDC {
        let p: Vec<u16> = printer.encode_utf16().chain([0]).collect();
        let mut al: Vec<u64> = Vec::new(); // copia allineata del DEVMODE
        let dm: Option<*const DEVMODEW> = match devmode {
            Some(d) if d.len() >= std::mem::size_of::<DEVMODEW>() => {
                al = vec![0u64; (d.len() + 7) / 8];
                std::ptr::copy_nonoverlapping(d.as_ptr(), al.as_mut_ptr() as *mut u8, d.len());
                Some(al.as_ptr() as *const DEVMODEW)
            }
            _ => None,
        };
        let dc = CreateDCW(w!("WINSPOOL"), PCWSTR(p.as_ptr()), PCWSTR::null(), dm);
        drop(al);
        dc
    }

    /// Finestra "Proprieta'" del driver (fronte/retro, vassoio, qualita', colore...). Some(DEVMODE) se l'utente preme OK.
    pub fn driver_dialog(printer: &str, current: Option<&[u8]>) -> Option<Vec<u8>> {
        unsafe {
            let name: Vec<u16> = printer.encode_utf16().chain([0]).collect();
            let pn = PCWSTR(name.as_ptr());
            let mut h = HANDLE::default();
            OpenPrinterW(pn, &mut h, None).ok()?;
            let hwnd = GetForegroundWindow();
            let size = DocumentPropertiesW(hwnd, h, pn, None, None, 0);
            let mut out = None;
            if size > 0 {
                let mut buf = vec![0u64; (size as usize + 7) / 8];
                let dm = buf.as_mut_ptr() as *mut DEVMODEW;
                let mut mode = 4u32 | 2u32; // DM_IN_PROMPT | DM_OUT_BUFFER
                let mut input: Option<*const DEVMODEW> = None;
                if let Some(c) = current {
                    if c.len() == size as usize {
                        std::ptr::copy_nonoverlapping(c.as_ptr(), buf.as_mut_ptr() as *mut u8, c.len());
                        mode |= 8; // DM_IN_BUFFER: riparte dalle impostazioni attuali
                        input = Some(dm as *const DEVMODEW);
                    }
                }
                if DocumentPropertiesW(hwnd, h, pn, Some(dm), input, mode) == 1 { // IDOK
                    out = Some(std::slice::from_raw_parts(buf.as_ptr() as *const u8, size as usize).to_vec());
                }
            }
            let _ = ClosePrinter(h);
            out
        }
    }

    /// Preferenze predefinite del driver lette dal DEVMODE: colore, fronte/retro, orientamento, copie.
    #[derive(Clone, Copy, Default)]
    pub struct DriverPrefs { pub mono: bool, pub duplex: u8, pub landscape: bool, pub copies: u32 }

    /// DEVMODE salvato da Windows per la stampante: prima quello dell'utente (livello 9), poi quello globale
    /// (livello 8). È qui che il driver mette fronte/retro e orientamento scelti in «Preferenze stampa»: senza
    /// leggerlo le impostazioni fatte nel driver fuori dal programma non arrivavano mai all'applicazione.
    pub fn user_devmode(printer: &str) -> Option<Vec<u8>> {
        unsafe {
            let name: Vec<u16> = printer.encode_utf16().chain([0]).collect();
            let pn = PCWSTR(name.as_ptr());
            let mut h = HANDLE::default();
            if OpenPrinterW(pn, &mut h, None).is_err() { return None; }
            let mut out = None;
            for level in [9u32, 8u32] {
                let mut need = 0u32;
                let _ = GetPrinterW(h, level, None, &mut need);
                if need == 0 { continue; }
                let mut buf = vec![0u64; (need as usize + 7) / 8];
                let bytes = std::slice::from_raw_parts_mut(buf.as_mut_ptr() as *mut u8, need as usize);
                if GetPrinterW(h, level, Some(bytes), &mut need).is_err() { continue; }
                let ptr = if level == 9 {
                    (*(buf.as_ptr() as *const PRINTER_INFO_9W)).pDevMode
                } else {
                    (*(buf.as_ptr() as *const PRINTER_INFO_8W)).pDevMode
                };
                if ptr.is_null() { continue; }
                let dm = &*ptr;
                let size = dm.dmSize as usize + dm.dmDriverExtra as usize;
                let off = ptr as usize - buf.as_ptr() as usize;
                if size >= std::mem::size_of::<DEVMODEW>() && off + size <= need as usize {
                    out = Some(std::slice::from_raw_parts(ptr as *const u8, size).to_vec());
                    break;
                }
            }
            let _ = ClosePrinter(h);
            out
        }
    }

    unsafe fn parse_devmode(dm: *const DEVMODEW) -> DriverPrefs {
        let d = &*dm;
        let mut p = DriverPrefs { copies: 1, ..Default::default() };
        let f = d.dmFields.0;
        if f & 0x0800 != 0 { p.mono = d.dmColor.0 == 1; }                     // DM_COLOR, DMCOLOR_MONOCHROME = 1, DMCOLOR_COLOR = 2
        // 1 = solo fronte, 2 = verticale, 3 = orizzontale. Molti driver non mettono DM_DUPLEX tra i campi validi
        // ma valorizzano lo stesso dmDuplex: si legge quindi il valore quando è uno di quelli previsti.
        if (1..=3).contains(&d.dmDuplex.0) { p.duplex = d.dmDuplex.0 as u8; }
        if f & 0x0001 != 0 { p.landscape = d.Anonymous1.Anonymous1.dmOrientation == 2; } // DM_ORIENTATION, DMORIENT_LANDSCAPE
        if f & 0x0100 != 0 && d.Anonymous1.Anonymous1.dmCopies > 0 { p.copies = d.Anonymous1.Anonymous1.dmCopies as u32; } // DM_COPIES
        p
    }

    /// Legge le preferenze del driver: quelle salvate nel DEVMODE indicato oppure quelle predefinite della stampante.
    pub fn driver_prefs(printer: &str, devmode: Option<&[u8]>) -> Option<DriverPrefs> {
        unsafe {
            const DM_OUT_BUFFER: u32 = 2;
            let name: Vec<u16> = printer.encode_utf16().chain([0]).collect();
            let pn = PCWSTR(name.as_ptr());
            let mut h = HANDLE::default();
            OpenPrinterW(pn, &mut h, None).ok()?;
            let mut out = None;
            match devmode {
                Some(d) if d.len() >= std::mem::size_of::<DEVMODEW>() => {
                    let mut buf = vec![0u64; (d.len() + 7) / 8];
                    std::ptr::copy_nonoverlapping(d.as_ptr(), buf.as_mut_ptr() as *mut u8, d.len());
                    out = Some(parse_devmode(buf.as_ptr() as *const DEVMODEW));
                }
                _ => {
                    // prima le impostazioni salvate da Windows per questa stampante (fronte/retro, orientamento…)
                    if let Some(d) = user_devmode(printer) {
                        let mut buf = vec![0u64; (d.len() + 7) / 8];
                        std::ptr::copy_nonoverlapping(d.as_ptr(), buf.as_mut_ptr() as *mut u8, d.len());
                        out = Some(parse_devmode(buf.as_ptr() as *const DEVMODEW));
                    }
                    if out.is_none() {
                        let size = DocumentPropertiesW(GetForegroundWindow(), h, pn, None, None, 0);
                        if size > 0 {
                            let mut buf = vec![0u64; (size as usize + 7) / 8];
                            let dm = buf.as_mut_ptr() as *mut DEVMODEW;
                            if DocumentPropertiesW(GetForegroundWindow(), h, pn, Some(dm), None, DM_OUT_BUFFER) == 1 {
                                out = Some(parse_devmode(dm as *const DEVMODEW));
                            }
                        }
                    }
                }
            }
            let _ = ClosePrinter(h);
            out
        }
    }

    /// DEVMODE da usare per la stampa: quello scelto nel driver (se c'e') con il fronte/retro impostato
    /// nella finestra di stampa. `duplex`: 0 = lascia l'impostazione del driver, 2 = verticale, 3 = orizzontale.
    pub fn print_devmode(printer: &str, devmode: Option<&[u8]>, duplex: u32) -> Option<Vec<u8>> {
        let mut out = match devmode {
            Some(d) if d.len() >= std::mem::size_of::<DEVMODEW>() => Some(d.to_vec()),
            // nessuna impostazione salvata dal programma: si parte da quelle salvate da Windows per la stampante,
            // così fronte/retro e orientamento scelti nel driver valgono anche per «Stampa subito» e «Fronte»
            _ => user_devmode(printer),
        };
        if duplex == 0 { return out; }
        unsafe {
            if out.is_none() { // nessuna impostazione del driver salvata: si parte dalle predefinite
                const DM_OUT_BUFFER: u32 = 2;
                let name: Vec<u16> = printer.encode_utf16().chain([0]).collect();
                let pn = PCWSTR(name.as_ptr());
                let mut h = HANDLE::default();
                if OpenPrinterW(pn, &mut h, None).is_err() { return None; }
                let size = DocumentPropertiesW(GetForegroundWindow(), h, pn, None, None, 0);
                if size > 0 {
                    let mut buf = vec![0u64; (size as usize + 7) / 8];
                    let dm = buf.as_mut_ptr() as *mut DEVMODEW;
                    if DocumentPropertiesW(GetForegroundWindow(), h, pn, Some(dm), None, DM_OUT_BUFFER) == 1 {
                        out = Some(std::slice::from_raw_parts(buf.as_ptr() as *const u8, size as usize).to_vec());
                    }
                }
                let _ = ClosePrinter(h);
            }
            if let Some(v) = out.as_mut() {
                let d = &mut *(v.as_mut_ptr() as *mut DEVMODEW);
                d.dmDuplex.0 = duplex as i16;
                d.dmFields.0 |= 0x1000; // DM_DUPLEX
            }
        }
        out
    }

    /// Dimensione fisica della carta (punti) con le impostazioni correnti del driver.
    pub fn paper_pts(printer: &str, devmode: Option<&[u8]>) -> Option<(f32, f32)> {
        unsafe {
            let dc = make_dc(printer, devmode);
            if dc.is_invalid() { return None; }
            let (dx, dy) = (GetDeviceCaps(dc, LOGPIXELSX) as f32, GetDeviceCaps(dc, LOGPIXELSY) as f32);
            let r = (GetDeviceCaps(dc, PHYSICALWIDTH) as f32 / dx * 72.0, GetDeviceCaps(dc, PHYSICALHEIGHT) as f32 / dy * 72.0);
            let _ = DeleteDC(dc);
            if r.0 > 50.0 && r.1 > 50.0 { Some(r) } else { None }
        }
    }

    impl Job {
        pub fn new(printer: &str, name: &str, devmode: Option<&[u8]>) -> Result<Job, String> {
            unsafe {
                let dc = make_dc(printer, devmode);
                if dc.is_invalid() { return Err(format!("Impossibile aprire la stampante «{printer}»")); }
                let n: Vec<u16> = name.encode_utf16().chain([0]).collect();
                let di = DOCINFOW { cbSize: std::mem::size_of::<DOCINFOW>() as i32, lpszDocName: PCWSTR(n.as_ptr()), ..Default::default() };
                if StartDocW(dc, &di) <= 0 { let _ = DeleteDC(dc); return Err("Avvio del lavoro di stampa non riuscito".into()); }
                Ok(Job { dc, aborted: false })
            }
        }
        /// Area stampabile in punti e risoluzione (dpi).
        pub fn area(&self) -> (f32, f32, f32) {
            unsafe {
                let d = GetDeviceCaps(self.dc, LOGPIXELSX) as f32;
                (GetDeviceCaps(self.dc, HORZRES) as f32 / d * 72.0, GetDeviceCaps(self.dc, VERTRES) as f32 / d * 72.0, d)
            }
        }
        /// Annulla il lavoro: non viene mandato alla stampante.
        pub fn abort(&mut self) { if !self.aborted { self.aborted = true; unsafe { AbortDoc(self.dc); } } }
        pub fn page(&self, bgra: &[u8], w: i32, h: i32, x: i32, y: i32, dw: i32, dh: i32) {
            unsafe {
                StartPage(self.dc);
                let mut bi = BITMAPINFO::default();
                bi.bmiHeader = BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, biCompression: 0, ..Default::default() };
                StretchDIBits(self.dc, x, y, dw, dh, 0, 0, w, h, Some(bgra.as_ptr() as *const _), &bi, DIB_RGB_COLORS, SRCCOPY);
                EndPage(self.dc);
            }
        }
    }
    impl Drop for Job { fn drop(&mut self) { unsafe { if !self.aborted { EndDoc(self.dc); } let _ = DeleteDC(self.dc); } } }
}
#[cfg(not(windows))]
pub(crate) mod spool {
    pub struct Job;
    impl Job {
        pub fn new(_: &str, _: &str, _: Option<&[u8]>) -> Result<Job, String> { Err("La stampa e' disponibile solo su Windows".into()) }
        pub fn area(&self) -> (f32, f32, f32) { (595.0, 842.0, 72.0) }
        pub fn abort(&mut self) {}
        pub fn page(&self, _: &[u8], _: i32, _: i32, _: i32, _: i32, _: i32, _: i32) {}
    }
    pub fn driver_dialog(_: &str, _: Option<&[u8]>) -> Option<Vec<u8>> { None }
    pub fn paper_pts(_: &str, _: Option<&[u8]>) -> Option<(f32, f32)> { None }
    #[derive(Clone, Copy, Default)]
    pub struct DriverPrefs { pub mono: bool, pub duplex: u8, pub landscape: bool, pub copies: u32 }
    pub fn driver_prefs(_: &str, _: Option<&[u8]>) -> Option<DriverPrefs> { None }
    pub fn print_devmode(_: &str, _: Option<&[u8]>, _: u32) -> Option<Vec<u8>> { None }
}

