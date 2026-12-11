[35msrc/main.rs[m[36m:[m[32m26[m[36m:[m    [1;31mresult[m: Option<String>,
[35msrc/main.rs[m[36m:[m[32m40[m[36m:[m            [1;31mresult[m: None,
[35msrc/main.rs[m[36m:[m[32m41[m[36m:[m            keys: vec![rust_chess::[1;31mdraw[m::position_key(&Board::startpos())],
[35msrc/main.rs[m[36m:[m[32m56[m[36m:[m        self.[1;31mresult[m = None;
[35msrc/main.rs[m[36m:[m[32m64[m[36m:[m        if self.[1;31mresult[m.is_none() {
[35msrc/main.rs[m[36m:[m[32m70[m[36m:[m            self.[1;31mresult[m = Some(format!("{} resigns", who));
[35msrc/main.rs[m[36m:[m[32m73[m[36m:[m    fn refresh_[1;31mresult[m(&mut self) {
[35msrc/main.rs[m[36m:[m[32m74[m[36m:[m        self.keys.push(rust_chess::[1;31mdraw[m::position_key(&self.board));
[35msrc/main.rs[m[36m:[m[32m76[m[36m:[m            if rust_chess::[1;31mdraw[m::is_threefold(&self.keys) {
[35msrc/main.rs[m[36m:[m[32m77[m[36m:[m                self.[1;31mresult[m = Some("Draw by repetition".to_owned());
[35msrc/main.rs[m[36m:[m[32m80[m[36m:[m            if rust_chess::[1;31mdraw[m::is_fifty_move(&self.board) {
[35msrc/main.rs[m[36m:[m[32m81[m[36m:[m                self.[1;31mresult[m = Some("Draw by fifty-move rule".to_owned());
[35msrc/main.rs[m[36m:[m[32m86[m[36m:[m            if self.[1;31mresult[m.is_none() { self.[1;31mresult[m = Some(rust_chess::status::end_text(self.board.in_check()).to_owned()); rust_chess::sound::play(rust_chess::sound::Sfx::Over); }
[35msrc/main.rs[m[36m:[m[32m91[m[36m:[m        if self.[1;31mresult[m.is_some() || self.board.side != self.human || self.pending.is_some() {
[35msrc/main.rs[m[36m:[m[32m113[m[36m:[m                self.refresh_[1;31mresult[m();
[35msrc/main.rs[m[36m:[m[32m126[m[36m:[m            self.refresh_[1;31mresult[m();
[35msrc/main.rs[m[36m:[m[32m130[m[36m:[m        if self.[1;31mresult[m.is_none() && self.board.side != self.human {
[35msrc/main.rs[m[36m:[m[32m135[m[36m:[m            self.refresh_[1;31mresult[m();
[35msrc/main.rs[m[36m:[m[32m152[m[36m:[mfn [1;31mdraw[m_board(game: &Game) {
[35msrc/main.rs[m[36m:[m[32m153[m[36m:[m    fn [1;31mdraw[m_picker(game: &Game) {
[35msrc/main.rs[m[36m:[m[32m155[m[36m:[m            [1;31mdraw[m_rectangle(
[35msrc/main.rs[m[36m:[m[32m162[m[36m:[m            [1;31mdraw[m_text("Promote to:", 240.0, 285.0, 30.0, WHITE);
[35msrc/main.rs[m[36m:[m[32m163[m[36m:[m            [1;31mdraw[m_text("Q   R   B   N", 240.0, 330.0, 40.0, SELECT_TINT);
[35msrc/main.rs[m[36m:[m[32m188[m[36m:[m        [1;31mdraw[m_rectangle(x, y, CELL, CELL, colour);
[35msrc/main.rs[m[36m:[m[32m190[m[36m:[m            [1;31mdraw[m_rectangle(x, y, CELL, CELL, SELECT_TINT);
[35msrc/main.rs[m[36m:[m[32m193[m[36m:[m            [1;31mdraw[m_rectangle(x, y, CELL, CELL, Color::new(0.608, 0.78, 0.0, 0.41));
[35msrc/main.rs[m[36m:[m[32m196[m[36m:[m        if let Some(c) = rust_chess::status::rank_label(sq, game.human == Side::White) { [1;31mdraw[m_text(&c.to_string(), x + 4.0, y + 16.0, 20.0, label); }
[35msrc/main.rs[m[36m:[m[32m197[m[36m:[m        if let Some(c) = rust_chess::status::file_label(sq, game.human == Side::White) { [1;31mdraw[m_text(&c.to_string(), x + CELL - 14.0, y + CELL - 6.0, 20.0, label); }
[35msrc/main.rs[m[36m:[m[32m201[m[36m:[m            crate::pieces::[1;31mdraw[m_piece(white, letter, x + 5.0, y + 5.0, CELL - 10.0);
[35msrc/main.rs[m[36m:[m[32m204[m[36m:[m    [1;31mdraw[m_picker(game);
[35msrc/main.rs[m[36m:[m[32m616[m[36m:[mfn [1;31mdraw[m_menu() -> Option<Level> {
[35msrc/main.rs[m[36m:[m[32m618[m[36m:[m    [1;31mdraw[m_text("rust-chess", (screen_width() - measure_text("rust-chess", None, 80, 1.0).width) / 2.0, 140.0, 80.0, WHITE);
[35msrc/main.rs[m[36m:[m[32m630[m[36m:[m        [1;31mdraw[m_rectangle(x, y, 240.0, 60.0, fill);
[35msrc/main.rs[m[36m:[m[32m631[m[36m:[m        [1;31mdraw[m_text(level.name(), x + 70.0, y + 40.0, 36.0, WHITE);
[35msrc/main.rs[m[36m:[m[32m659[m[36m:[m                [1;31mdraw[m_text(
[35msrc/main.rs[m[36m:[m[32m670[m[36m:[m                [1;31mdraw[m_text(
[35msrc/main.rs[m[36m:[m[32m681[m[36m:[m                if let Some(level) = [1;31mdraw[m_menu() {
[35msrc/main.rs[m[36m:[m[32m689[m[36m:[m                [1;31mdraw[m_board(g);
[35msrc/main.rs[m[36m:[m[32m690[m[36m:[m[1;31mdraw[m_panel(g);
[35msrc/main.rs[m[36m:[m[32m691[m[36m:[m                rust_chess::hints::[1;31mdraw[m_hints(
[35msrc/main.rs[m[36m:[m[32m699[m[36m:[m                rust_chess::status::[1;31mdraw[m_status(g.board.side == g.human, g.[1;31mresult[m.is_some(), g.board.in_check());
[35msrc/main.rs[m[36m:[m[32m700[m[36m:[m                if let Some(text) = &g.[1;31mresult[m {
[35msrc/main.rs[m[36m:[m[32m701[m[36m:[m                    [1;31mdraw[m_rectangle(100.0, 556.0, 600.0, 96.0, Color::from_rgba(38, 36, 33, 240));
[35msrc/main.rs[m[36m:[m[32m702[m[36m:[m                    [1;31mdraw[m_text(text, 120.0, 590.0, 34.0, WHITE);
[35msrc/main.rs[m[36m:[m[32m703[m[36m:[m                    [1;31mdraw[m_text("Press Esc for menu", 120.0, 632.0, 24.0, Color::from_rgba(186, 186, 186, 255));
[35msrc/main.rs[m[36m:[m[32m704[m[36m:[m                    [1;31mdraw[m_text("N for a new game", 420.0, 632.0, 24.0, Color::from_rgba(186, 186, 186, 255));
[35msrc/main.rs[m[36m:[m[32m748[m[36m:[mfn [1;31mdraw[m_panel(g: &Game) { let px = ORIGIN_X + CELL * 8.0 + 16.0; let pw = screen_width() - px - 12.0; [1;31mdraw[m_rectangle(px, ORIGIN_Y, pw, CELL * 8.0, Color::from_rgba(38, 36, 33, 255)); [1;31mdraw[m_text("Moves", px + 12.0, ORIGIN_Y + 28.0, 28.0, Color::from_rgba(186, 186, 186, 255)); let rows = rust_chess::status::move_rows(&g.log); let fit = ((CELL * 8.0 - 150.0) / 24.0) as usize; for (i, row) in rows.iter().skip(rows.len().saturating_sub(fit)).enumerate() { [1;31mdraw[m_text(row, px + 12.0, ORIGIN_Y + 58.0 + 24.0 * i as f32, 22.0, Color::from_rgba(222, 222, 222, 255)); } let wy = ORIGIN_Y + CELL * 8.0 - 72.0; let mut wt = Vec::new(); let mut bt = Vec::new(); for (j, e) in g.log.iter().enumerate() { if let Some(k) = e.1 { if j % 2 == 0 { bt.push(k); } else { wt.push(k); } } } for (i, k) in rust_chess::status::captured_summary(&bt).chars().enumerate() { pieces::[1;31mdraw[m_piece(false, k, px + 12.0 + i as f32 * 26.0, wy, 24.0); } for (i, k) in rust_chess::status::captured_summary(&wt).chars().enumerate() { pieces::[1;31mdraw[m_piece(true, k, px + 12.0 + i as f32 * 26.0, wy + 34.0, 24.0); } }
[35msrc/status.rs[m[36m:[m[32m3[m[36m:[mpub fn [1;31mdraw[m_status(human_turn: bool, over: bool, in_check: bool) {
[35msrc/status.rs[m[36m:[m[32m7[m[36m:[m    [1;31mdraw[m_text(text, 100.0, 636.0, 28.0, Color::from_rgba(186, 186, 186, 255));
