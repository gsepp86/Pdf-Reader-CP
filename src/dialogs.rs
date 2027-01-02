use crate::*;
use crate::{settings::*,render::*,save_share_update::*,spooler::*,forms::*,app_state::*,app_open::*,app_print::*,app_extra::*,app_frame::*};

// ---------- Invio / Esc / Tab nei dialoghi (stesso comportamento nelle tre varianti) ----------
// Regole comuni:
// - il dialogo si apre col fuoco sul pulsante principale (rosso; Annulla se l'azione
//   principale sarebbe distruttiva, es. chiudere senza salvare): Invio lo attiva subito;
// - se il fuoco e' su un altro controllo, Invio/Spazio attivano quel controllo (egui)
//   e NON anche l'azione principale: niente doppie azioni. In un campo di testo su una
//   riga Invio conferma solo il campo (non stampa/salva); nel multilinea va a capo;
// - senza fuoco su nessun controllo, Invio attiva l'azione principale;
// - Esc annulla/chiude il dialogo in cima; se e' aperto un elenco (stampante, menu)
//   Esc chiude solo l'elenco e Invio sceglie la voce, il dialogo resta aperto;
// - Tab/Maiusc+Tab girano solo dentro il dialogo (primo <-> ultimo controllo),
//   nell'ordine in cui i controlli sono disegnati; il fuoco si vede dal bordo scuro.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Dlg { Pwd, Pall, Cfg, Print, Info, Protect }
#[derive(Default)]
pub(crate) struct DlgFocus {
    pub(crate) seen: Option<Dlg>,                 // dialogo in cima al fotogramma precedente (fuoco iniziale)
    pub(crate) pending: Option<(Dlg, egui::Id)>,  // fuoco da dare al prossimo fotogramma (giro Tab ai bordi)
    pub(crate) frame_focused: Option<egui::Id>,   // fuoco a inizio fotogramma, prima che egui lo sposti
}
pub(crate) struct DlgKeys { pub(crate) enter: bool, pub(crate) esc: bool, pub(crate) tab: i8, pub(crate) focused: Option<egui::Id>, pub(crate) just_opened: bool }

/// Decide Invio/Esc/Tab del dialogo dagli eventi del fotogramma (funzione pura, testata sotto).
/// Invio vale come azione principale solo senza fuoco su un controllo e senza elenchi aperti:
/// altrimenti lo usa gia' il controllo col fuoco (pulsante, campo, elenco) e sarebbe doppio.
pub(crate) fn dlg_decide(events: &[egui::Event], focused: Option<egui::Id>, popup: bool) -> (bool, bool, i8) {
    let (mut enter, mut esc, mut tab) = (false, false, 0i8);
    for e in events {
        if let egui::Event::Key { key, pressed: true, repeat, modifiers, .. } = e {
            let plain = !modifiers.command && !modifiers.ctrl && !modifiers.alt && !modifiers.shift;
            match key {
                // niente ripetizione: tenere premuto Invio/Esc non conferma/annulla due volte
                egui::Key::Enter if plain && !repeat => enter = true,
                egui::Key::Escape if plain && !repeat => esc = true,
                // Ctrl+Tab cambia scheda, non deve anche spostare il fuoco nel dialogo
                egui::Key::Tab if !modifiers.command && !modifiers.ctrl && !modifiers.alt => {
                    tab = if modifiers.shift { -1 } else { 1 };
                }
                _ => {}
            }
        }
    }
    (enter && focused.is_none() && !popup, esc && !popup, if popup { 0 } else { tab })
}

/// Sense clic/trascina senza fuoco da tastiera: aree di trascinamento, pagina e anteprime
/// non devono rubare il Tab (li' il fuoco sarebbe invisibile e Invio non farebbe nulla di chiaro).
pub(crate) fn sense_no_focus(click: bool, drag: bool) -> egui::Sense {
    egui::Sense { click, drag, focusable: false }
}

impl App {
    /// Dialogo in cima: l'ultimo disegnato. Solo lui riceve Invio/Esc/Tab, gli altri sotto no.
    pub(crate) fn top_dlg(&self) -> Option<Dlg> {
        if !self.pending_save.is_empty() { Some(Dlg::Protect) }
        else if self.show_info { Some(Dlg::Info) }
        else if self.show_print { Some(Dlg::Print) }
        else if self.show_cfg { Some(Dlg::Cfg) }
        else if self.show_pall { Some(Dlg::Pall) }
        else if self.pwd_req.is_some() { Some(Dlg::Pwd) }
        else { None }
    }
    pub(crate) fn dlg_open(&self) -> bool { self.top_dlg().is_some() }

    /// Tasti del dialogo per questo fotogramma; da chiamare prima di disegnarlo.
    pub(crate) fn dlg_keys(&mut self, ctx: &egui::Context, dlg: Dlg) -> DlgKeys {
        let focused = self.dlg_focus.frame_focused;
        // inerte solo se sopra c'e' un altro dialogo; se top_dlg e' None questo dialogo
        // e' comunque aperto (password/testo vengono tolti dallo stato mentre si disegnano)
        if matches!(self.top_dlg(), Some(top) if top != dlg) {
            return DlgKeys { enter: false, esc: false, tab: 0, focused, just_opened: false };
        }
        // giro Tab ai bordi deciso al fotogramma prima: si applica ora, dopo la barra
        // del titolo (che altrimenti ruberebbe il fuoco come primo controllo disegnato)
        if let Some((d, id)) = self.dlg_focus.pending.take() {
            if d == dlg { ctx.memory_mut(|m| m.request_focus(id)); }
        }
        let just_opened = self.dlg_focus.seen != Some(dlg);
        if just_opened { self.dlg_focus.seen = Some(dlg); }
        let popup = ctx.memory(|m| m.any_popup_open());
        let (enter, esc, tab) = ctx.input(|i| dlg_decide(&i.events, focused, popup));
        DlgKeys { enter, esc, tab, focused, just_opened }
    }

    /// Dopo aver disegnato il dialogo: fuoco iniziale sul pulsante principale e giro
    /// Tab ai bordi (dall'ultimo controllo al primo e viceversa, anche senza fuoco).
    pub(crate) fn dlg_finish(&mut self, ctx: &egui::Context, dlg: Dlg, keys: &DlgKeys,
                  first: Option<egui::Id>, last: Option<egui::Id>, initial: Option<egui::Id>) {
        if keys.just_opened {
            if let Some(id) = initial {
                ctx.memory_mut(|m| m.request_focus(id));
                ctx.request_repaint(); // l'anello di fuoco si vede subito
            }
        }
        // Maiusc+Tab in egui sposta il fuoco al fotogramma dopo: senza repaint
        // l'anello resterebbe fermo fino al prossimo movimento del mouse
        if keys.tab < 0 { ctx.request_repaint(); }
        let wrap = if keys.tab > 0 && (keys.focused.is_none() || keys.focused == last) { first }
            else if keys.tab < 0 && (keys.focused.is_none() || keys.focused == first) { last }
            else { None };
        if let Some(id) = wrap {
            self.dlg_focus.pending = Some((dlg, id));
            ctx.request_repaint(); // il fuoco nuovo si deve vedere subito, senza aspettare un altro tasto
        }
    }
}

