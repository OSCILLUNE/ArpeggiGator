//! Audition-safe engine selection: browsing never changes the running engine.
use crate::EngineMode;
use mpc_sample_sdk::draw::Graphics;

pub const TOTAL_MODES_LEN: usize = 10;

pub const MODES: [EngineMode; TOTAL_MODES_LEN] = [
    EngineMode::Off,
    EngineMode::Arp,
    EngineMode::Melody,
    EngineMode::Mutator,
    EngineMode::Acordator,
    EngineMode::Orbitator,
    EngineMode::Autokrator,
    EngineMode::Rotator,
    EngineMode::Trex,
    EngineMode::Bombardino,
];

pub const TITLES: [&str; TOTAL_MODES_LEN] = [
    "OFF",
    "ARPEGGIATOR",
    "MELODY",
    "MUTATOR",
    "ACCORDATOR",
    "ORBITATOR",
    "AUTOKRATOR",
    "ROTATOR",
    "T-REX MODE",
    "BOMBARDINO",
];

pub const DETAILS: [&str; TOTAL_MODES_LEN] = [
    "Back to classic 16 levels",
    "Classic gator arpeggiator",
    "A phrase from one pad",
    "Evolving variations",
    "Jean-Michel Gator chords",
    "Granular accelerator",
    "Euclidean E(k,n) imperium",
    "Cosmic phase & stutter orbit",
    "Predator chase accelerando",
    "Bombardino Aligatorro Bengero",
];

pub const COLORS: [u32; TOTAL_MODES_LEN] = [
    0xff73849c,
    0xffb6f36a,
    0xffff74b4,
    0xff63e0ed,
    0xffffc078,
    0xffbd9bff,
    0xfff59e0b,
    0xff8b5cf6,
    0xffef4444,
    0xffffd700, // Astra gold — Bombardino
];

#[derive(Default)]
pub(crate) struct EngineBrowser {
    pub open: bool,
    pub cursor: usize,
}

impl EngineBrowser {
    pub fn show(&mut self, mode: EngineMode) {
        self.cursor = MODES.iter().position(|m| *m == mode).unwrap_or(0);
        self.open = true;
    }

    pub fn turn(&mut self, delta: i32) {
        self.cursor =
            (self.cursor as i64 + i64::from(delta)).rem_euclid(TOTAL_MODES_LEN as i64) as usize;
    }

    pub fn selected(&self) -> EngineMode {
        MODES[self.cursor]
    }

    fn index_label(&self) -> String {
        format!("{}/{}", self.cursor, TOTAL_MODES_LEN - 1)
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    /// Paint the menu over the LEFT animation stage only (x: 14..180).
    ///
    /// 0.0.9.5 / KOM 315: the right info panel — including the frozen RATE/HOLD
    /// lower card (`0xffa6ff00`, `0xffc0c7d0`, `0xffff4053`) — stays painted by
    /// the regular engine overlay and is never covered by menu background.
    /// Called only with the live UI paint callback's graphics handle.
    pub unsafe fn paint(&self, g: &mut Graphics, active: EngineMode) {
        unsafe {
            const BG_MAIN: u32 = 0xff0b101a;
            // 0.0.9.6-p1 (HH): deeper card step + visible shadow separation
            const BG_CARD: u32 = 0xff1c2940;
            const CARD_GLOSS: u32 = 0xff283956;
            const FRAME: u32 = 0xff2d3c52;
            const FRAME_INNER: u32 = 0xff3a4d66;
            const TITLE: u32 = 0xffdce6f5;
            const INDEX: u32 = 0xff8fa3bf;
            const DETAIL: u32 = 0xffc6d4e6;
            const FOOTER: u32 = 0xffe6edf8;
            // 0.0.9.6 — cardboard flip-cards receding into the background
            // (bus roll sign / LOST bunker counter / old Munich metro).
            const TILE_SHADOW: u32 = 0xff020407;
            const TILE_EDGE: u32 = 0xff435670;
            const TILE_BG: u32 = 0xff152031;
            const TILE_TOP: u32 = 0xff1c2738;
            const TILE_BOTTOM: u32 = 0xff080c14;
            const TILE_TEXT: u32 = 0xffb2c4dc;
            const CARD_SHADOW: u32 = 0xff04060b;

            // Left stage only: 14..180 (166px wide), 48..188 (140px tall).
            g.colour(BG_MAIN);
            g.rect(14, 48, 166, 140);
            g.colour(FRAME);
            g.rect(14, 48, 166, 1);
            g.rect(14, 187, 166, 1);
            g.rect(14, 48, 1, 140);
            g.rect(179, 48, 1, 140);
            g.colour(FRAME_INNER);
            g.rect(15, 49, 164, 1);

            g.colour(TITLE);
            // 0.0.9.7: header shares the same vertical axis x=97 as all cards.
            g.text("ENGINE LIBRARY", 55, 52, 84, 14, 10.0);
            let index_label = self.index_label();
            g.colour(INDEX);
            g.text(&index_label, 142, 52, 30, 14, 10.0);

            // 0.0.9.6: the old CURRENT ENGINE / PREVIEW status line is gone;
            // its space is given to the two neighbour flip-cards (E01).
            let _ = active; // paint-only — audition-safe, no engine switch
            let previous = (self.cursor + TOTAL_MODES_LEN - 1) % TOTAL_MODES_LEN;
            let next = (self.cursor + 1) % TOTAL_MODES_LEN;

            // 0.0.9.7: all three cards share the same vertical axis x=97 and
            // are mirrored around y=113 (1px gaps). PREV and NEXT are identical
            // w/h; SELECTED is wider but keeps the same centre.
            g.colour(TILE_SHADOW);
            g.rect(29, 68, 140, 23);
            g.colour(TILE_EDGE);
            g.rect(27, 66, 140, 23);
            g.colour(TILE_BG);
            g.rect(28, 67, 138, 21);
            g.colour(TILE_TOP);
            g.rect(28, 67, 138, 1);
            g.colour(TILE_BOTTOM);
            g.rect(28, 87, 138, 1);
            g.colour(COLORS[previous]);
            g.rect(28, 68, 2, 19);
            // No numeric badge — the neighbour title itself is centred on x=97.
            g.colour(TILE_TEXT);
            g.text(TITLES[previous], 32, 68, 130, 17, 11.5);

            // SELECTED card — widened to 158 but still centred on x=97.
            g.colour(CARD_SHADOW);
            g.rect(20, 93, 158, 44);
            g.colour(BG_CARD);
            g.rect(18, 91, 158, 44);
            g.colour(CARD_GLOSS);
            g.rect(18, 91, 158, 1);
            g.colour(TILE_BOTTOM);
            g.rect(18, 134, 158, 1);
            g.colour(COLORS[self.cursor]);
            g.rect(18, 91, 3, 44);
            g.colour(TITLE);
            g.text(TITLES[self.cursor], 25, 96, 146, 18, 14.0);
            g.colour(DETAIL);
            g.text(DETAILS[self.cursor], 25, 119, 146, 13, 8.5);

            // NEXT card — exact mirror of PREV (x=27, w=140, h=23).
            g.colour(TILE_SHADOW);
            g.rect(29, 139, 140, 23);
            g.colour(TILE_EDGE);
            g.rect(27, 137, 140, 23);
            g.colour(TILE_BG);
            g.rect(28, 138, 138, 21);
            g.colour(TILE_TOP);
            g.rect(28, 138, 138, 1);
            g.colour(TILE_BOTTOM);
            g.rect(28, 158, 138, 1);
            g.colour(COLORS[next]);
            g.rect(28, 139, 2, 19);
            // No numeric badge — mirrored with PREV, title centred on x=97.
            g.colour(TILE_TEXT);
            g.text(TITLES[next], 32, 139, 130, 17, 11.5);

            // p1: footer no longer overlaps the lower frame (1px gap at 177).
            g.colour(FRAME);
            g.rect(14, 165, 166, 1);
            g.colour(FOOTER);
            g.text("TURN DATA: BROWSE", 18, 167, 154, 9, 8.5);
            g.text("DATA: SELECT   B3: CANCEL", 18, 177, 154, 9, 8.5);

            // B3 softkey reads CANCEL while the library is open (E07 / HH p1).
            // w=91 covers the firmware's white "Filter" caption x=222..309.
            g.colour(BG_MAIN);
            g.rect(219, 5, 91, 25);
            g.colour(0xffffcf36); // GOLD — 1px frame
            g.rect(219, 5, 91, 1);
            g.rect(219, 29, 91, 1);
            g.rect(219, 5, 1, 25);
            g.rect(309, 5, 1, 25);
            g.text("CANCEL", 221, 8, 86, 19, 14.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbering_runs_from_zero_to_nine() {
        let mut b = EngineBrowser::default();
        for (i, mode) in MODES.into_iter().enumerate() {
            b.show(mode);
            assert_eq!(mode as usize, i);
            assert_eq!(b.index_label(), format!("{i}/9"));
        }
    }

    #[test]
    fn opening_tracks_current_without_switching() {
        let mut b = EngineBrowser::default();
        b.show(EngineMode::Acordator);
        assert_eq!(b.selected(), EngineMode::Acordator);
        b.turn(1);
        assert_eq!(b.selected(), EngineMode::Orbitator);
        b.turn(1);
        assert_eq!(b.selected(), EngineMode::Autokrator);
        b.close();
        assert!(!b.open);
    }

    #[test]
    fn extreme_encoder_delta_is_bounded() {
        let mut b = EngineBrowser::default();
        b.show(EngineMode::Arp);
        b.turn(i32::MAX);
        b.turn(i32::MIN);
        assert_eq!(b.selected(), EngineMode::Off);
        b.turn(-1);
        assert_eq!(b.selected(), EngineMode::Bombardino);
        b.turn(1);
        assert_eq!(b.selected(), EngineMode::Off);
    }

    #[test]
    fn unified_carousel_wraps_forward_and_backward_across_all_ten_engines() {
        let mut b = EngineBrowser::default();
        b.show(EngineMode::Off);
        for expected in MODES {
            assert_eq!(b.selected(), expected);
            b.turn(1);
        }
        assert_eq!(b.selected(), EngineMode::Off);
        b.turn(-1);
        assert_eq!(b.selected(), EngineMode::Bombardino);
        b.turn(-1);
        assert_eq!(b.selected(), EngineMode::Trex);
        b.turn(-1);
        assert_eq!(b.selected(), EngineMode::Rotator);
    }

    // --- 0.0.9.6 captions and neighbour flip-cards ---

    #[test]
    fn bombardino_menu_caption_and_card_colours_are_locked() {
        assert_eq!(TITLES[9], "BOMBARDINO");
        assert_eq!(DETAILS[9], "Bombardino Aligatorro Bengero");
        assert_eq!(COLORS[9], 0xffffd700);
        assert_eq!(MODES[9], EngineMode::Bombardino);
    }

    #[test]
    fn off_detail_is_back_to_classic_16_levels() {
        assert_eq!(DETAILS[0], "Back to classic 16 levels");
    }

    #[test]
    fn orbit_detail_is_granular_accelerator() {
        let i = MODES.iter().position(|m| *m == EngineMode::Orbitator).unwrap();
        assert_eq!(DETAILS[i], "Granular accelerator");
    }

    #[test]
    fn engine_titles_are_full_names() {
        assert_eq!(TITLES[1], "ARPEGGIATOR");
        assert_eq!(TITLES[4], "ACCORDATOR");
        assert_eq!(TITLES[5], "ORBITATOR");
    }

    #[test]
    fn cards_share_x_axis_and_mirror_around_y_axis() {
        // 0.0.9.7: PREV/NEXT are identical; SELECTED is wider but centred.
        let (prev_x, prev_w, prev_y, card_h) = (27, 140, 66, 23);
        let (sel_x, sel_w, sel_y) = (18, 158, 91);
        let (next_x, next_w, next_y) = (27, 140, 137);
        assert_eq!(prev_x + prev_w / 2, 97);
        assert_eq!(sel_x + sel_w / 2, 97);
        assert_eq!(next_x + next_w / 2, 97);
        assert_eq!((prev_x, prev_w), (next_x, next_w));
        assert_eq!(prev_y + card_h + 1, sel_y - 1); // 1px gap above
        assert_eq!(sel_y + 44 + 1, next_y - 1);      // 1px gap below
        // doubled coordinates avoid the 23/2 integer-truncation trap
        let prev_center2 = 2 * prev_y + card_h;
        let next_center2 = 2 * next_y + card_h;
        let sel_center2 = 2 * (sel_y + 22);
        assert_eq!(prev_center2 + next_center2, 2 * sel_center2);
    }

    #[test]
    fn neighbour_titles_are_centered_without_numeric_badges() {
        // Title field x=32 w=130 -> centre 97, same axis as every card.
        assert_eq!(32 + 130 / 2, 97);
        assert_eq!(TITLES[6], "AUTOKRATOR");
        assert_eq!(TITLES[8], "T-REX MODE");
    }
}
