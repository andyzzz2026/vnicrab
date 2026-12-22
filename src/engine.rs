use crate::config::InputMode;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditAction {
    pub backspaces: usize,
    pub insert: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shape {
    None,
    Circumflex, // â, ê, ô
    Breve,      // ă
    Horn,       // ơ, ư
    Stroke,     // đ
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Tone {
    #[default]
    None,
    Sac,   // ´
    Huyen, // `
    Hoi,   // ̉
    Nga,   // ~
    Nang,  // .
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct StyledChar {
    base: char, // lowercase ASCII 'a'..'z' or other literal char
    upper: bool,
    shape: Shape,
}

impl StyledChar {
    fn plain(ch: char) -> Self {
        Self {
            base: ch.to_ascii_lowercase(),
            upper: ch.is_ascii_uppercase(),
            shape: Shape::None,
        }
    }

    fn is_vowel(self) -> bool {
        matches!(self.base, 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
    }

    fn render(self, tone: Tone) -> char {
        let ch = match self.shape {
            Shape::Stroke if self.base == 'd' => 'đ',
            Shape::None | Shape::Circumflex | Shape::Breve | Shape::Horn | Shape::Stroke => {
                if self.is_vowel() {
                    compose_vowel(self.base, self.shape, tone)
                } else {
                    self.base
                }
            }
        };
        if self.upper {
            to_upper_vn(ch)
        } else {
            ch
        }
    }
}

/// Bảng dựng sẵn Unicode NFC cho toàn bộ 12 nguyên âm × 6 dấu thanh (chữ thường).
fn compose_vowel(base: char, shape: Shape, tone: Tone) -> char {
    let idx = match tone {
        Tone::None => 0,
        Tone::Sac => 1,
        Tone::Huyen => 2,
        Tone::Hoi => 3,
        Tone::Nga => 4,
        Tone::Nang => 5,
    };
    let table: [char; 6] = match (base, shape) {
        ('a', Shape::None) => ['a', 'á', 'à', 'ả', 'ã', 'ạ'],
        ('a', Shape::Breve) => ['ă', 'ắ', 'ằ', 'ẳ', 'ẵ', 'ặ'],
        ('a', Shape::Circumflex) => ['â', 'ấ', 'ầ', 'ẩ', 'ẫ', 'ậ'],
        ('e', Shape::None) => ['e', 'é', 'è', 'ẻ', 'ẽ', 'ẹ'],
        ('e', Shape::Circumflex) => ['ê', 'ế', 'ề', 'ể', 'ễ', 'ệ'],
        ('i', Shape::None) => ['i', 'í', 'ì', 'ỉ', 'ĩ', 'ị'],
        ('o', Shape::None) => ['o', 'ó', 'ò', 'ỏ', 'õ', 'ọ'],
        ('o', Shape::Circumflex) => ['ô', 'ố', 'ồ', 'ổ', 'ỗ', 'ộ'],
        ('o', Shape::Horn) => ['ơ', 'ớ', 'ờ', 'ở', 'ỡ', 'ợ'],
        ('u', Shape::None) => ['u', 'ú', 'ù', 'ủ', 'ũ', 'ụ'],
        ('u', Shape::Horn) => ['ư', 'ứ', 'ừ', 'ử', 'ữ', 'ự'],
        ('y', Shape::None) => ['y', 'ý', 'ỳ', 'ỷ', 'ỹ', 'ỵ'],
        _ => return base,
    };
    table[idx]
}

fn to_upper_vn(ch: char) -> char {
    if ch.is_ascii_lowercase() {
        return ch.to_ascii_uppercase();
    }
    match ch {
        'đ' => 'Đ',
        'á' => 'Á', 'à' => 'À', 'ả' => 'Ả', 'ã' => 'Ã', 'ạ' => 'Ạ',
        'ă' => 'Ă', 'ắ' => 'Ắ', 'ằ' => 'Ằ', 'ẳ' => 'Ẳ', 'ẵ' => 'Ẵ', 'ặ' => 'Ặ',
        'â' => 'Â', 'ấ' => 'Ấ', 'ầ' => 'Ầ', 'ẩ' => 'Ẩ', 'ẫ' => 'Ẫ', 'ậ' => 'Ậ',
        'é' => 'É', 'è' => 'È', 'ẻ' => 'Ẻ', 'ẽ' => 'Ẽ', 'ẹ' => 'Ẹ',
        'ê' => 'Ê', 'ế' => 'Ế', 'ề' => 'Ề', 'ể' => 'Ể', 'ễ' => 'Ễ', 'ệ' => 'Ệ',
        'í' => 'Í', 'ì' => 'Ì', 'ỉ' => 'Ỉ', 'ĩ' => 'Ĩ', 'ị' => 'Ị',
        'ó' => 'Ó', 'ò' => 'Ò', 'ỏ' => 'Ỏ', 'õ' => 'Õ', 'ọ' => 'Ọ',
        'ô' => 'Ô', 'ố' => 'Ố', 'ồ' => 'Ồ', 'ổ' => 'Ổ', 'ỗ' => 'Ỗ', 'ộ' => 'Ộ',
        'ơ' => 'Ơ', 'ớ' => 'Ớ', 'ờ' => 'Ờ', 'ở' => 'Ở', 'ỡ' => 'Ỡ', 'ợ' => 'Ợ',
        'ú' => 'Ú', 'ù' => 'Ù', 'ủ' => 'Ủ', 'ũ' => 'Ũ', 'ụ' => 'Ụ',
        'ư' => 'Ư', 'ứ' => 'Ứ', 'ừ' => 'Ừ', 'ử' => 'Ử', 'ữ' => 'Ữ', 'ự' => 'Ự',
        'ý' => 'Ý', 'ỳ' => 'Ỳ', 'ỷ' => 'Ỷ', 'ỹ' => 'Ỹ', 'ỵ' => 'Ỵ',
        other => other,
    }
}

fn decompose_char(ch: char) -> (StyledChar, Tone) {
    if ch.is_ascii() {
        return (StyledChar::plain(ch), Tone::None);
    }
    if ch == 'đ' || ch == 'Đ' {
        return (
            StyledChar {
                base: 'd',
                upper: ch == 'Đ',
                shape: Shape::Stroke,
            },
            Tone::None,
        );
    }
    const ROWS: &[(char, Shape, [char; 6])] = &[
        ('a', Shape::None, ['a', 'á', 'à', 'ả', 'ã', 'ạ']),
        ('a', Shape::Breve, ['ă', 'ắ', 'ằ', 'ẳ', 'ẵ', 'ặ']),
        ('a', Shape::Circumflex, ['â', 'ấ', 'ầ', 'ẩ', 'ẫ', 'ậ']),
        ('e', Shape::None, ['e', 'é', 'è', 'ẻ', 'ẽ', 'ẹ']),
        ('e', Shape::Circumflex, ['ê', 'ế', 'ề', 'ể', 'ễ', 'ệ']),
        ('i', Shape::None, ['i', 'í', 'ì', 'ỉ', 'ĩ', 'ị']),
        ('o', Shape::None, ['o', 'ó', 'ò', 'ỏ', 'õ', 'ọ']),
        ('o', Shape::Circumflex, ['ô', 'ố', 'ồ', 'ổ', 'ỗ', 'ộ']),
        ('o', Shape::Horn, ['ơ', 'ớ', 'ờ', 'ở', 'ỡ', 'ợ']),
        ('u', Shape::None, ['u', 'ú', 'ù', 'ủ', 'ũ', 'ụ']),
        ('u', Shape::Horn, ['ư', 'ứ', 'ừ', 'ử', 'ữ', 'ự']),
        ('y', Shape::None, ['y', 'ý', 'ỳ', 'ỷ', 'ỹ', 'ỵ']),
    ];
    const TONES: [Tone; 6] = [
        Tone::None,
        Tone::Sac,
        Tone::Huyen,
        Tone::Hoi,
        Tone::Nga,
        Tone::Nang,
    ];
    for &(base, shape, row) in ROWS {
        for (i, &lower_c) in row.iter().enumerate() {
            if ch == lower_c {
                return (
                    StyledChar {
                        base,
                        upper: false,
                        shape,
                    },
                    TONES[i],
                );
            }
            if ch == to_upper_vn(lower_c) {
                return (
                    StyledChar {
                        base,
                        upper: true,
                        shape,
                    },
                    TONES[i],
                );
            }
        }
    }
    (StyledChar::plain(ch), Tone::None)
}

#[derive(Debug, Default, Clone)]
struct WordState {
    raw: String,
    rendered: String,
    chars: Vec<StyledChar>,
    tone: Tone,
    raw_locked: bool,
    had_transform: bool,
    last_standalone_w: bool,
    last_tone_key: Option<char>,
    last_shape_key: Option<char>,
}

impl WordState {
    fn clear(&mut self) {
        self.raw.clear();
        self.rendered.clear();
        self.chars.clear();
        self.tone = Tone::None;
        self.raw_locked = false;
        self.had_transform = false;
        self.last_standalone_w = false;
        self.last_tone_key = None;
        self.last_shape_key = None;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LockAction {
    None,
    RestoreRaw,
    AppendLiteralAndLock,
}

const MAX_LINE_BUF: usize = 512;

pub struct Engine {
    mode: InputMode,
    old_tone_style: bool,
    word: WordState,
    line_buf: Vec<char>,
    cursor: usize,
}

impl Engine {
    pub fn new(mode: InputMode) -> Self {
        Self {
            mode,
            old_tone_style: false,
            word: WordState::default(),
            line_buf: Vec::new(),
            cursor: 0,
        }
    }

    pub fn old_tone_style(&self) -> bool {
        self.old_tone_style
    }

    pub fn set_old_tone_style(&mut self, val: bool) {
        self.old_tone_style = val;
    }

    pub fn mode(&self) -> InputMode {
        self.mode
    }

    pub fn set_mode(&mut self, mode: InputMode) {
        if self.mode != mode {
            self.mode = mode;
            self.reset();
        }
    }

    pub fn reset(&mut self) {
        self.word.clear();
        self.line_buf.clear();
        self.cursor = 0;
    }

    pub fn rendered(&self) -> &str {
        &self.word.rendered
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    fn apply_line_edit(&mut self, backspaces: usize, insert: &str) {
        let remove = backspaces.min(self.cursor);
        let start = self.cursor - remove;
        if remove > 0 {
            self.line_buf.drain(start..self.cursor);
            self.cursor = start;
        }
        if !insert.is_empty() {
            let chars: Vec<char> = insert.chars().collect();
            let count = chars.len();
            self.line_buf.splice(self.cursor..self.cursor, chars);
            self.cursor += count;
        }
        if self.line_buf.len() > MAX_LINE_BUF {
            let excess = self.line_buf.len() - MAX_LINE_BUF;
            self.line_buf.drain(0..excess);
            self.cursor = self.cursor.saturating_sub(excess);
        }
    }

    fn sync_word_from_cursor(&mut self) {
        self.word.clear();
        if self.cursor == 0 {
            return;
        }
        let mut start = self.cursor;
        while start > 0 && is_token_char(self.line_buf[start - 1]) {
            start -= 1;
        }
        if start == self.cursor {
            return;
        }
        let token: String = self.line_buf[start..self.cursor].iter().collect();
        self.word.rendered = token.clone();
        self.word.raw = token.clone();
        if let Some((chars, tone, had_transform)) = try_decompose_vn_word(&token)
            && is_valid_syllable_prefix(&chars)
        {
            self.word.chars = chars;
            self.word.tone = tone;
            self.word.had_transform = had_transform;
            self.word.raw_locked = false;
        } else {
            self.word.raw_locked = true;
        }
    }

    /// Di chuyển con trỏ sang trái 1 ký tự và đồng bộ từ bên trái con trỏ.
    pub fn move_left(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
        }
        self.sync_word_from_cursor();
    }

    /// Di chuyển con trỏ sang phải 1 ký tự và đồng bộ từ bên trái con trỏ.
    pub fn move_right(&mut self) {
        if self.cursor < self.line_buf.len() {
            self.cursor += 1;
        }
        self.sync_word_from_cursor();
    }

    /// Di chuyển con trỏ về đầu dòng.
    pub fn move_home(&mut self) {
        self.cursor = 0;
        self.sync_word_from_cursor();
    }

    /// Di chuyển con trỏ về cuối dòng.
    pub fn move_end(&mut self) {
        self.cursor = self.line_buf.len();
        self.sync_word_from_cursor();
    }

    /// Xử lý `VK_DELETE`: xóa ký tự ngay sau con trỏ và đồng bộ lại từ hiện tại.
    pub fn delete_forward(&mut self) {
        if self.cursor < self.line_buf.len() {
            self.line_buf.remove(self.cursor);
        }
        self.sync_word_from_cursor();
    }

    /// Gọi khi gặp delimiter (Space, Enter, Tab, dấu câu, '0' ở VNI...).
    /// Nếu từ đang có stop coda (c, ch, p, t) mà thiếu dấu sắc/nặng (và từng biến đổi),
    /// trả về `EditAction` khôi phục chuỗi phím gốc `raw`.
    pub fn commit(&mut self) -> Option<EditAction> {
        let action = if !self.word.raw_locked
            && self.word.had_transform
            && !is_valid_syllable_commit(&self.word.chars, self.word.tone)
        {
            let edit = diff_edit(&self.word.rendered, &self.word.raw);
            if let Some(ref e) = edit {
                self.apply_line_edit(e.backspaces, &e.insert);
            }
            self.word.clear();
            edit
        } else {
            self.word.clear();
            None
        };
        action
    }

    /// Commit từ hiện tại kèm theo ký tự delimiter (Space/Tab/Enter...).
    /// Với Enter (`\n` / `\r`), sẽ reset bộ đệm dòng sau khi commit.
    pub fn commit_delimiter(&mut self, delim: Option<char>) -> Option<EditAction> {
        let action = self.commit();
        match delim {
            Some('\n' | '\r') => {
                self.reset();
            }
            Some(c) => {
                self.apply_line_edit(0, &c.to_string());
            }
            None => {}
        }
        action
    }

    /// Xử lý `VK_BACK`: đồng bộ với việc ứng dụng đích đã xóa 1 ký tự Unicode trước con trỏ.
    pub fn backspace(&mut self) {
        if self.cursor > 0 {
            self.line_buf.remove(self.cursor - 1);
            self.cursor -= 1;
        }
        if self.word.rendered.is_empty() {
            // Có thể vừa xóa dấu cách nối liền về cuối từ trước đó -> nạp lại từ bên trái con trỏ.
            self.sync_word_from_cursor();
            return;
        }
        self.word.rendered.pop();
        if self.word.rendered.is_empty() {
            self.word.clear();
            return;
        }
        if self.word.raw_locked {
            self.word.raw.pop();
            self.word.last_standalone_w = false;
            self.word.last_tone_key = None;
            self.word.last_shape_key = None;
            // Nếu xóa ký tự gây undo/lỗi (vd: `d98` -> `đ`, `chaoff` -> BKSP -> `chao`, `tiengb` -> `tieng`),
            // phân rã lại toàn bộ phần còn lại để mở khóa cho phép gõ dấu tiếp.
            if let Some((rebuilt, tone, had_transform)) = try_decompose_vn_word(&self.word.rendered)
                && is_valid_syllable_prefix(&rebuilt)
            {
                self.word.chars = rebuilt;
                self.word.tone = tone;
                self.word.raw = self.word.rendered.clone();
                self.word.raw_locked = false;
                self.word.had_transform = had_transform;
            }
            return;
        }

        // Đồng bộ lại cấu trúc từ theo đúng chuỗi Unicode còn hiển thị trên màn hình.
        let snapshot = self.word.rendered.clone();
        let mut chars = Vec::with_capacity(snapshot.chars().count());
        let mut tone = Tone::None;
        let mut had_transform = false;
        for ch in snapshot.chars() {
            let (sc, t) = decompose_char(ch);
            if sc.shape != Shape::None || t != Tone::None {
                had_transform = true;
            }
            if t != Tone::None {
                tone = t;
            }
            chars.push(sc);
        }
        self.word.chars = chars;
        self.word.tone = tone;
        self.word.raw = snapshot;
        self.word.had_transform = had_transform;
        self.word.last_standalone_w = false;
        self.word.last_tone_key = None;
        self.word.last_shape_key = None;
    }

    /// Xử lý một ký tự người dùng gõ.
    /// - Trả `Some(EditAction)` nếu cần thay thế phần đuôi đã có trên màn hình.
    /// - Trả `None` nếu hook chỉ cần cho ký tự `ch` đi qua bình thường (pass-through).
    pub fn process_char(&mut self, ch: char) -> Option<EditAction> {
        let is_delimiter = match self.mode {
            InputMode::Telex => !ch.is_ascii_alphabetic(),
            // Trong VNI, '0' không phải phím xóa dấu nên được coi như số/delimiter bình thường.
            InputMode::Vni => !ch.is_ascii_alphabetic() && !matches!(ch, '1'..='9'),
        };
        if is_delimiter {
            return self.commit_delimiter(Some(ch));
        }

        let old_rendered = self.word.rendered.clone();
        self.word.raw.push(ch);

        if self.word.raw_locked {
            self.word.rendered.push(ch);
            self.apply_line_edit(0, &ch.to_string());
            return None;
        }

        let mut modified = false;
        let mut lock_action = LockAction::None;

        match self.mode {
            InputMode::Telex => {
                self.process_telex_char(ch, &mut modified, &mut lock_action);
            }
            InputMode::Vni => {
                self.process_vni_char(ch, &mut modified, &mut lock_action);
            }
        }

        match lock_action {
            LockAction::AppendLiteralAndLock => {
                // Phím số VNI không có ký tự đích (vd: `d98` -> `đ8`, `bai29` -> `bài9`, `v1` -> `v1`).
                // Giữ nguyên phần tiếng Việt đã render, nối nguyên ký tự số và khóa từ.
                self.word.raw_locked = true;
                self.word.rendered.push(ch);
                self.word.raw = self.word.rendered.clone();
                self.apply_line_edit(0, &ch.to_string());
                return None;
            }
            LockAction::RestoreRaw => {
                self.word.raw_locked = true;
                self.word.rendered = self.word.raw.clone();
                let edit = diff_or_passthrough(&old_rendered, &self.word.rendered, ch);
                if let Some(ref e) = edit {
                    self.apply_line_edit(e.backspaces, &e.insert);
                } else {
                    self.apply_line_edit(0, &ch.to_string());
                }
                return edit;
            }
            LockAction::None => {}
        }

        // Sau khi biến đổi hoặc thêm ký tự, kiểm tra âm vị tiếng Việt (dạng prefix).
        if !self.word.chars.is_empty() {
            // Nâng cấp uơ → ươ tự động khi người dùng gõ thêm coda/off-glide (vd: huơ+u→hươu, duơ+c→dược).
            if self.try_auto_upgrade_uo() {
                modified = true;
                self.word.had_transform = true;
            }

            if !is_valid_syllable_prefix(&self.word.chars) {
                if self.word.had_transform {
                    // Khôi phục lại chuỗi phím gốc vì từ không phải âm tiết tiếng Việt (vd: windows, web, workflow, server, nice...)
                    self.word.raw_locked = true;
                    self.word.rendered = self.word.raw.clone();
                    let edit = diff_or_passthrough(&old_rendered, &self.word.rendered, ch);
                    if let Some(ref e) = edit {
                        self.apply_line_edit(e.backspaces, &e.insert);
                    } else {
                        self.apply_line_edit(0, &ch.to_string());
                    }
                    return edit;
                }
                // Chưa từng biến đổi nhưng đã rõ là từ ngoại lai → khóa để tránh biến đổi sai về sau.
                self.word.raw_locked = true;
                self.word.rendered = self.word.raw.clone();
                self.apply_line_edit(0, &ch.to_string());
                return None;
            }
        }

        if modified {
            self.word.had_transform = true;
        }

        let new_rendered = render_word(&self.word.chars, self.word.tone, self.old_tone_style);
        self.word.rendered = new_rendered;
        let edit = diff_or_passthrough(&old_rendered, &self.word.rendered, ch);
        if let Some(ref e) = edit {
            self.apply_line_edit(e.backspaces, &e.insert);
        } else {
            self.apply_line_edit(0, &ch.to_string());
        }
        edit
    }

    fn process_telex_char(&mut self, ch: char, modified: &mut bool, lock_action: &mut LockAction) {
        let lower = ch.to_ascii_lowercase();

        // 1. Hoàn tác standalone w khi gõ lặp: w -> ư, ww -> w (khóa raw).
        if lower == 'w' && self.word.last_standalone_w {
            self.word.last_standalone_w = false;
            *lock_action = LockAction::RestoreRaw;
            // Sửa raw từ "w" -> "w" (thực tế raw đã chứa "ww", ta muốn giữ 1 chữ 'w' giữ hoa/thường chữ đầu).
            let first_w = self
                .word
                .chars
                .last()
                .map(|c| if c.upper { 'W' } else { 'w' })
                .unwrap_or('w');
            // Raw chứa prefix + "ww" → thay 2 ký tự cuối thành 1 ký tự 'w'.
            if self.word.raw.len() >= 2 {
                self.word.raw.pop();
                self.word.raw.pop();
                self.word.raw.push(first_w);
            }
            return;
        }

        // 2. Xóa cờ standalone w nếu ký tự mới không phải w.
        let was_standalone_w = self.word.last_standalone_w;
        self.word.last_standalone_w = false;

        // 3. Thử áp dụng phím dấu thanh (s, f, r, x, j). KHÔNG có phím 'z'.
        if let Some(tone) = telex_tone(lower) {
            if self.apply_tone(tone, ch, modified, lock_action) {
                return;
            }
            // Không có nguyên âm để đặt dấu → push literal.
            self.word.chars.push(StyledChar::plain(ch));
            self.word.last_tone_key = None;
            self.word.last_shape_key = None;
            return;
        }

        // 4. Phím 'd': cho phép d...d tự do giống UniKey (dd, dad, did, dangd, duowcdj).
        if lower == 'd' {
            if self.apply_stroke_d(ch, modified, lock_action) {
                return;
            }
            self.word.chars.push(StyledChar::plain(ch));
            self.word.last_tone_key = None;
            self.word.last_shape_key = None;
            return;
        }

        // 5. Phím 'w': ă / ơ / ư / ươ / ưa / ưu / oă / standalone ư.
        if lower == 'w' {
            if self.apply_horn_or_breve_w(ch, modified, lock_action) {
                return;
            }
            // Standalone w (chưa có nguyên âm nào hợp lệ để gắn móc/trăng) → 'ư' (hoặc literal nếu đã có coda).
            if self.can_accept_standalone_w() {
                self.word.chars.push(StyledChar {
                    base: 'u',
                    upper: ch.is_ascii_uppercase(),
                    shape: Shape::Horn,
                });
                self.word.last_standalone_w = true;
                self.word.last_tone_key = None;
                self.word.last_shape_key = Some('w');
                *modified = true;
                return;
            }
            self.word.chars.push(StyledChar::plain(ch));
            self.word.last_tone_key = None;
            self.word.last_shape_key = None;
            return;
        }

        // 6. Phím 'a', 'e', 'o': dấu mũ (aa→â, ee→ê, oo→ô, a→â từ ă, o→ô từ ơ).
        if matches!(lower, 'a' | 'e' | 'o') {
            if self.apply_circumflex(lower, ch, was_standalone_w, modified, lock_action) {
                return;
            }
            self.word.chars.push(StyledChar::plain(ch));
            self.word.last_tone_key = None;
            self.word.last_shape_key = None;
            return;
        }

        // 7. Các chữ cái còn lại.
        self.word.chars.push(StyledChar::plain(ch));
        self.word.last_tone_key = None;
        self.word.last_shape_key = None;
    }

    fn process_vni_char(&mut self, ch: char, modified: &mut bool, lock_action: &mut LockAction) {
        // 1..5: dấu thanh
        if let Some(tone) = vni_tone(ch) {
            if self.apply_tone(tone, ch, modified, lock_action) {
                return;
            }
            // Không có nguyên âm → giữ nguyên phần đã render, nối số và khóa từ (vd: v1, mp3, f1, d91).
            *lock_action = LockAction::AppendLiteralAndLock;
            return;
        }

        match ch {
            '6' => {
                // Circumflex trên nguyên âm a/e/o.
                if let Some((start, end)) = vowel_span(&self.word.chars) {
                    if let Some(pos) = (start..end)
                        .rev()
                        .find(|&i| matches!(self.word.chars[i].base, 'a' | 'e' | 'o'))
                    {
                        if self.word.chars[pos].shape == Shape::Circumflex {
                            // Undo: a66 -> a6
                            self.word.chars[pos].shape = Shape::None;
                            if !self.undo_last_raw_shape_key('6') {
                                self.rebuild_raw_with_key(ch);
                            }
                            *lock_action = LockAction::RestoreRaw;
                            return;
                        }
                        self.word.chars[pos].shape = Shape::Circumflex;
                        self.word.last_shape_key = Some('6');
                        self.word.last_tone_key = None;
                        *modified = true;
                        return;
                    }
                }
                *lock_action = LockAction::AppendLiteralAndLock;
            }
            '7' => {
                // Horn trên o/u (hỗ trợ uo7 → ươ/uơ, ua7 → ưa, uu7 → ưu).
                if self.apply_horn_vni(ch, modified, lock_action) {
                    return;
                }
                *lock_action = LockAction::AppendLiteralAndLock;
            }
            '8' => {
                // Breve trên a.
                if let Some((start, end)) = vowel_span(&self.word.chars) {
                    if let Some(pos) = (start..end).rev().find(|&i| self.word.chars[i].base == 'a') {
                        if self.word.chars[pos].shape == Shape::Breve {
                            self.word.chars[pos].shape = Shape::None;
                            if !self.undo_last_raw_shape_key('8') {
                                self.rebuild_raw_with_key(ch);
                            }
                            *lock_action = LockAction::RestoreRaw;
                            return;
                        }
                        self.word.chars[pos].shape = Shape::Breve;
                        self.word.last_shape_key = Some('8');
                        self.word.last_tone_key = None;
                        *modified = true;
                        return;
                    }
                }
                *lock_action = LockAction::AppendLiteralAndLock;
            }
            '9' => {
                // Stroke trên d ở đầu từ (d9 hoặc d...9 tự do).
                if !self.word.chars.is_empty() && self.word.chars[0].base == 'd' {
                    if self.word.chars[0].shape == Shape::Stroke {
                        self.word.chars[0].shape = Shape::None;
                        if !self.undo_last_raw_shape_key('9') {
                            self.rebuild_raw_with_key(ch);
                        }
                        *lock_action = LockAction::RestoreRaw;
                        return;
                    }
                    self.word.chars[0].shape = Shape::Stroke;
                    self.word.last_shape_key = Some('9');
                    self.word.last_tone_key = None;
                    *modified = true;
                    return;
                }
                *lock_action = LockAction::AppendLiteralAndLock;
            }
            _ => {
                self.word.chars.push(StyledChar::plain(ch));
                self.word.last_tone_key = None;
                self.word.last_shape_key = None;
            }
        }
    }

    fn apply_tone(
        &mut self,
        tone: Tone,
        key: char,
        modified: &mut bool,
        lock_action: &mut LockAction,
    ) -> bool {
        let Some((start, end)) = vowel_span(&self.word.chars) else {
            return false;
        };
        if start >= end {
            return false;
        }
        // Kiểm tra: nếu đã mang đúng dấu thanh này → double-key undo (ass → as, a11 → a1, chaoff → chaof).
        if self.word.tone == tone {
            self.word.tone = Tone::None;
            // Raw đang chứa cả 2 phím dấu (vd "ass" hoặc "a11"), bỏ 1 phím dấu trước đó để còn đúng "as" / "a1".
            // Nếu không tìm thấy (do vừa backspace xong khiến raw là chuỗi Unicode đã gộp), dựng lại từ chars đã gỡ dấu.
            if !self.remove_one_prior_key(key) {
                self.rebuild_raw_with_key(key);
            }
            *lock_action = LockAction::RestoreRaw;
            return true;
        }
        self.word.tone = tone;
        self.word.last_tone_key = Some(key.to_ascii_lowercase());
        self.word.last_shape_key = None;
        *modified = true;
        true
    }

    fn apply_stroke_d(
        &mut self,
        ch: char,
        modified: &mut bool,
        lock_action: &mut LockAction,
    ) -> bool {
        if self.word.chars.is_empty() || self.word.chars[0].base != 'd' {
            return false;
        }
        if self.word.chars[0].shape == Shape::Stroke {
            // Undo: ddd -> dd, dadd -> dad
            self.word.chars[0].shape = Shape::None;
            if !self.remove_one_prior_key(ch) {
                self.rebuild_raw_with_key(ch);
            }
            *lock_action = LockAction::RestoreRaw;
            return true;
        }
        self.word.chars[0].shape = Shape::Stroke;
        self.word.last_shape_key = Some('d');
        self.word.last_tone_key = None;
        *modified = true;
        true
    }

    fn apply_circumflex(
        &mut self,
        lower: char,
        ch: char,
        was_standalone_w: bool,
        modified: &mut bool,
        lock_action: &mut LockAction,
    ) -> bool {
        // Khi gõ `wa` (w vừa thành ư), `a` được nối bình thường thành `ưa`, không tạo circumflex.
        if was_standalone_w {
            return false;
        }
        let Some((start, end)) = vowel_span(&self.word.chars) else {
            return false;
        };
        let Some(pos) = (start..end)
            .rev()
            .find(|&i| self.word.chars[i].base == lower)
        else {
            return false;
        };
        // Khi gõ `oeo` (`ngoèo`, `khoèo`) hoặc `oao` (`ngoáo`), không biến đổi chữ `o` đầu thành `ô`.
        if lower == 'o'
            && pos + 1 < end
            && pos + 2 == end
            && matches!(self.word.chars[pos + 1].base, 'a' | 'e')
        {
            return false;
        }
        // Tránh biến đổi nếu có nguyên âm khác nằm chen? Vẫn cho phép như `tuan`+`a`→`tuân`, `viet`+`e`→`viêt`, `duoc`+`o`→`duôc`, `reset`→`rết` (đúng UniKey).
        if self.word.chars[pos].shape == Shape::Circumflex {
            // Undo: aaa -> aa, eee -> ee, ooo -> oo
            self.word.chars[pos].shape = Shape::None;
            if !self.remove_one_prior_key(ch) {
                self.rebuild_raw_with_key(ch);
            }
            *lock_action = LockAction::RestoreRaw;
            return true;
        }
        // Không tự ý đặt circumflex lên chữ 'o' thứ hai trong 'uơ' chưa hoàn chỉnh nếu không cần;
        // còn `aw` + `a` -> `â`, `ow` + `o` -> `ô` hoạt động đúng!
        self.word.chars[pos].shape = Shape::Circumflex;
        self.word.last_shape_key = Some(lower);
        self.word.last_tone_key = None;
        *modified = true;
        true
    }

    fn apply_horn_or_breve_w(
        &mut self,
        ch: char,
        modified: &mut bool,
        lock_action: &mut LockAction,
    ) -> bool {
        let Some((start, end)) = vowel_span(&self.word.chars) else {
            return false;
        };
        if start >= end {
            return false;
        }
        let vowels_len = end - start;
        let has_coda = end < self.word.chars.len();

        // 1. Cụm `uo` (không phải `qu`):
        if vowels_len >= 2
            && self.word.chars[start].base == 'u'
            && self.word.chars[start + 1].base == 'o'
        {
            let u_shape = self.word.chars[start].shape;
            let o_shape = self.word.chars[start + 1].shape;
            if u_shape == Shape::Horn && o_shape == Shape::Horn {
                // Undo uwoww -> uwow
                self.word.chars[start].shape = Shape::None;
                self.word.chars[start + 1].shape = Shape::None;
                if !self.remove_one_prior_key(ch) {
                    self.rebuild_raw_with_key(ch);
                }
                *lock_action = LockAction::RestoreRaw;
                return true;
            }
            if u_shape == Shape::None && o_shape == Shape::Horn {
                if self.word.last_shape_key == Some('w') {
                    // Undo uoww -> uow
                    self.word.chars[start + 1].shape = Shape::None;
                    if !self.remove_one_prior_key(ch) {
                        self.rebuild_raw_with_key(ch);
                    }
                    *lock_action = LockAction::RestoreRaw;
                    return true;
                }
                self.word.chars[start].shape = Shape::Horn;
                self.word.last_shape_key = Some('w');
                self.word.last_tone_key = None;
                *modified = true;
                return true;
            }
            if u_shape == Shape::Horn || has_coda || vowels_len >= 3 {
                self.word.chars[start].shape = Shape::Horn;
                self.word.chars[start + 1].shape = Shape::Horn;
            } else {
                // Chưa có coda (vd: huow, thuowr) -> tạm để `uơ`; nếu gõ thêm coda sẽ tự nâng lên `ươ`.
                self.word.chars[start + 1].shape = Shape::Horn;
            }
            self.word.last_shape_key = Some('w');
            self.word.last_tone_key = None;
            *modified = true;
            return true;
        }

        // 2. Cụm `uu` -> `ưu` (ưu tiên horn ở chữ u đầu tiên).
        if vowels_len == 2
            && !has_coda
            && self.word.chars[start].base == 'u'
            && self.word.chars[start + 1].base == 'u'
        {
            if self.word.chars[start].shape == Shape::Horn {
                self.word.chars[start].shape = Shape::None;
                if !self.remove_one_prior_key(ch) {
                    self.rebuild_raw_with_key(ch);
                }
                *lock_action = LockAction::RestoreRaw;
                return true;
            }
            self.word.chars[start].shape = Shape::Horn;
            self.word.last_shape_key = Some('w');
            self.word.last_tone_key = None;
            *modified = true;
            return true;
        }

        // 3. Cụm `ua` mở (không coda, không thuộc `qu`) -> `ưa` (`muaw` -> `mưa`).
        if vowels_len == 2
            && !has_coda
            && self.word.chars[start].base == 'u'
            && self.word.chars[start + 1].base == 'a'
        {
            if self.word.chars[start].shape == Shape::Horn {
                self.word.chars[start].shape = Shape::None;
                if !self.remove_one_prior_key(ch) {
                    self.rebuild_raw_with_key(ch);
                }
                *lock_action = LockAction::RestoreRaw;
                return true;
            }
            self.word.chars[start].shape = Shape::Horn;
            self.word.last_shape_key = Some('w');
            self.word.last_tone_key = None;
            *modified = true;
            return true;
        }

        // 4. Chọn nguyên âm cuối cùng trong {a, o, u} để gắn breve (a→ă) hoặc horn (o→ơ, u→ư).
        if let Some(pos) = (start..end)
            .rev()
            .find(|&i| matches!(self.word.chars[i].base, 'a' | 'o' | 'u'))
        {
            let new_shape = if self.word.chars[pos].base == 'a' {
                Shape::Breve
            } else {
                Shape::Horn
            };
            if self.word.chars[pos].shape == new_shape {
                // Undo: aww -> aw, oww -> ow, uww -> uw
                self.word.chars[pos].shape = Shape::None;
                if !self.remove_one_prior_key(ch) {
                    self.rebuild_raw_with_key(ch);
                }
                *lock_action = LockAction::RestoreRaw;
                return true;
            }
            self.word.chars[pos].shape = new_shape;
            self.word.last_shape_key = Some('w');
            self.word.last_tone_key = None;
            *modified = true;
            return true;
        }

        false
    }

    fn apply_horn_vni(&mut self, ch: char, modified: &mut bool, lock_action: &mut LockAction) -> bool {
        let Some((start, end)) = vowel_span(&self.word.chars) else {
            return false;
        };
        if start >= end {
            return false;
        }
        let vowels_len = end - start;
        let has_coda = end < self.word.chars.len();

        // 1. Cụm `uo` (không thuộc `qu`).
        if vowels_len >= 2
            && self.word.chars[start].base == 'u'
            && self.word.chars[start + 1].base == 'o'
        {
            let u_shape = self.word.chars[start].shape;
            let o_shape = self.word.chars[start + 1].shape;
            if u_shape == Shape::Horn && o_shape == Shape::Horn {
                self.word.chars[start].shape = Shape::None;
                self.word.chars[start + 1].shape = Shape::None;
                if !self.undo_last_raw_shape_key('7') {
                    self.rebuild_raw_with_key(ch);
                }
                *lock_action = LockAction::RestoreRaw;
                return true;
            }
            if u_shape == Shape::None && o_shape == Shape::Horn {
                // Đã có o7 (`uơ`) và người dùng gõ thêm 7 nữa (`uơ7`) -> undo về `uo7` nếu vừa gõ 7,
                // hoặc nâng `u` -> `ươ` nếu không phải gõ lặp ngay.
                if self.word.last_shape_key == Some('7') {
                    self.word.chars[start + 1].shape = Shape::None;
                    if !self.undo_last_raw_shape_key('7') {
                        self.rebuild_raw_with_key(ch);
                    }
                    *lock_action = LockAction::RestoreRaw;
                    return true;
                }
                self.word.chars[start].shape = Shape::Horn;
                self.word.last_shape_key = Some('7');
                self.word.last_tone_key = None;
                *modified = true;
                return true;
            }
            if u_shape == Shape::Horn || has_coda || vowels_len >= 3 {
                self.word.chars[start].shape = Shape::Horn;
                self.word.chars[start + 1].shape = Shape::Horn;
            } else {
                self.word.chars[start + 1].shape = Shape::Horn;
            }
            self.word.last_shape_key = Some('7');
            self.word.last_tone_key = None;
            *modified = true;
            return true;
        }

        // 2. Cụm `uu` -> `ưu`.
        if vowels_len == 2
            && !has_coda
            && self.word.chars[start].base == 'u'
            && self.word.chars[start + 1].base == 'u'
        {
            if self.word.chars[start].shape == Shape::Horn {
                self.word.chars[start].shape = Shape::None;
                if !self.undo_last_raw_shape_key('7') {
                    self.rebuild_raw_with_key(ch);
                }
                *lock_action = LockAction::RestoreRaw;
                return true;
            }
            self.word.chars[start].shape = Shape::Horn;
            self.word.last_shape_key = Some('7');
            self.word.last_tone_key = None;
            *modified = true;
            return true;
        }

        // 3. Cụm `ua` -> `ưa` (`mua7` -> `mưa`).
        if vowels_len == 2
            && !has_coda
            && self.word.chars[start].base == 'u'
            && self.word.chars[start + 1].base == 'a'
        {
            if self.word.chars[start].shape == Shape::Horn {
                self.word.chars[start].shape = Shape::None;
                if !self.undo_last_raw_shape_key('7') {
                    self.rebuild_raw_with_key(ch);
                }
                *lock_action = LockAction::RestoreRaw;
                return true;
            }
            self.word.chars[start].shape = Shape::Horn;
            self.word.last_shape_key = Some('7');
            self.word.last_tone_key = None;
            *modified = true;
            return true;
        }

        // 4. Chọn nguyên âm cuối cùng trong {o, u}.
        if let Some(pos) = (start..end)
            .rev()
            .find(|&i| matches!(self.word.chars[i].base, 'o' | 'u'))
        {
            if self.word.chars[pos].shape == Shape::Horn {
                self.word.chars[pos].shape = Shape::None;
                if !self.undo_last_raw_shape_key('7') {
                    self.rebuild_raw_with_key(ch);
                }
                *lock_action = LockAction::RestoreRaw;
                return true;
            }
            self.word.chars[pos].shape = Shape::Horn;
            self.word.last_shape_key = Some('7');
            self.word.last_tone_key = None;
            *modified = true;
            return true;
        }

        false
    }

    fn can_accept_standalone_w(&self) -> bool {
        // Chỉ cho phép w đứng riêng thành `ư` khi chưa có nguyên âm nào trong từ (w, tw, ngw, chw, dw, ...).
        vowel_span(&self.word.chars).is_none()
    }

    /// Tự nâng `uơ` → `ươ` khi đã có phụ âm cuối hoặc bán nguyên âm `i`/`u` (giữ `huơ`, `thuở`, `quơ`).
    fn try_auto_upgrade_uo(&mut self) -> bool {
        let Some((start, end)) = vowel_span(&self.word.chars) else {
            return false;
        };
        if end - start >= 2
            && self.word.chars[start].base == 'u'
            && self.word.chars[start].shape == Shape::None
            && self.word.chars[start + 1].base == 'o'
            && self.word.chars[start + 1].shape == Shape::Horn
        {
            let has_coda = end < self.word.chars.len();
            let has_offglide = end - start >= 3
                && matches!(self.word.chars[start + 2].base, 'i' | 'u');
            if has_coda || has_offglide {
                self.word.chars[start].shape = Shape::Horn;
                return true;
            }
        }
        false
    }

    /// Khi undo phím lặp (vd raw = "chao" + 'f' + 'f' = "chaoff"), bỏ đúng 1 phím trước đó
    /// (để lại "chaof") và giữ nguyên phím vừa nhấn ở cuối. Trả về `true` nếu tìm thấy và đã xóa.
    fn remove_one_prior_key(&mut self, key: char) -> bool {
        let lower_key = key.to_ascii_lowercase();
        let len = self.word.raw.len();
        if len < 2 {
            return false;
        }
        // Loại tạm ký tự vừa thêm ở cuối.
        let last = self.word.raw.pop().unwrap();
        let found = if let Some(pos) = self
            .word
            .raw
            .char_indices()
            .rev()
            .find(|&(_, c)| c.to_ascii_lowercase() == lower_key)
            .map(|(i, _)| i)
        {
            self.word.raw.remove(pos);
            true
        } else {
            false
        };
        self.word.raw.push(last);
        found
    }

    /// Dựng lại `raw` từ trạng thái `chars`/`tone` đã gỡ dấu + phím trigger vừa nhấn
    /// (dùng khi undo ngay sau `backspace()`, lúc `raw` đã bị đồng bộ thành chuỗi Unicode gộp).
    fn rebuild_raw_with_key(&mut self, key: char) {
        let mut rebuilt = render_word(&self.word.chars, self.word.tone, self.old_tone_style);
        rebuilt.push(key);
        self.word.raw = rebuilt;
    }

    /// VNI undo (vd raw = "a66" -> bỏ '6' trước để còn "a6").
    fn undo_last_raw_shape_key(&mut self, digit: char) -> bool {
        self.remove_one_prior_key(digit)
    }
}

fn is_token_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || {
        let (sc, t) = decompose_char(ch);
        sc.shape != Shape::None || t != Tone::None
    }
}

fn try_decompose_vn_word(s: &str) -> Option<(Vec<StyledChar>, Tone, bool)> {
    if s.is_empty() {
        return None;
    }
    let mut chars = Vec::with_capacity(s.chars().count());
    let mut tone = Tone::None;
    let mut had_transform = false;
    for ch in s.chars() {
        let (sc, t) = decompose_char(ch);
        let is_vn_letter = ch.is_ascii_alphabetic() || sc.shape != Shape::None || t != Tone::None;
        if !is_vn_letter {
            return None;
        }
        if sc.shape != Shape::None || t != Tone::None {
            had_transform = true;
        }
        if t != Tone::None {
            tone = t;
        }
        chars.push(sc);
    }
    Some((chars, tone, had_transform))
}

fn telex_tone(lower: char) -> Option<Tone> {
    match lower {
        's' => Some(Tone::Sac),
        'f' => Some(Tone::Huyen),
        'r' => Some(Tone::Hoi),
        'x' => Some(Tone::Nga),
        'j' => Some(Tone::Nang),
        _ => None,
    }
}

fn vni_tone(ch: char) -> Option<Tone> {
    match ch {
        '1' => Some(Tone::Sac),
        '2' => Some(Tone::Huyen),
        '3' => Some(Tone::Hoi),
        '4' => Some(Tone::Nga),
        '5' => Some(Tone::Nang),
        _ => None,
    }
}

/// Xác định phạm vi `[start, end)` của cụm nguyên âm thuộc vần (loại bỏ `u` trong `qu` và `i` trong `gi` nếu sau nó có nguyên âm).
fn vowel_span(chars: &[StyledChar]) -> Option<(usize, usize)> {
    let onset_end = find_onset_end(chars)?;
    if onset_end >= chars.len() || !chars[onset_end].is_vowel() {
        return None;
    }
    let mut end = onset_end;
    while end < chars.len() && chars[end].is_vowel() {
        end += 1;
    }
    Some((onset_end, end))
}

/// Trả về chỉ số bắt đầu phần vần sau phụ âm đầu (hoặc `None` nếu phụ âm đầu không hợp lệ).
fn find_onset_end(chars: &[StyledChar]) -> Option<usize> {
    if chars.is_empty() {
        return Some(0);
    }
    let first_vowel = chars.iter().position(|c| c.is_vowel());
    let onset_len = first_vowel.unwrap_or(chars.len());
    let onset: String = chars[..onset_len].iter().map(|c| c.base).collect();

    // Đặc biệt: `qu` + nguyên âm khác -> `u` thuộc onset.
    if onset == "q"
        && chars.get(onset_len).is_some_and(|c| c.base == 'u' && c.shape == Shape::None)
    {
        if chars.get(onset_len + 1).is_some_and(|c| c.is_vowel()) {
            return Some(onset_len + 1);
        }
        return Some(onset_len);
    }

    // Đặc biệt: `gi` + nguyên âm khác -> `gi` là onset; `gi` đơn / có coda -> `i` là nguyên âm chính.
    if onset == "g"
        && chars.get(onset_len).is_some_and(|c| c.base == 'i' && c.shape == Shape::None)
        && chars.get(onset_len + 1).is_some_and(|c| c.is_vowel())
    {
        return Some(onset_len + 1);
    }

    if is_valid_onset(&onset, chars[0].shape == Shape::Stroke) {
        Some(onset_len)
    } else {
        None
    }
}

fn is_valid_onset(onset: &str, has_stroke_d: bool) -> bool {
    if has_stroke_d {
        return onset == "d";
    }
    matches!(
        onset,
        "" | "b"
            | "c"
            | "ch"
            | "d"
            | "g"
            | "gh"
            | "gi"
            | "h"
            | "k"
            | "kh"
            | "l"
            | "m"
            | "n"
            | "ng"
            | "ngh"
            | "nh"
            | "p"
            | "ph"
            | "q"
            | "r"
            | "s"
            | "t"
            | "th"
            | "tr"
            | "v"
            | "x"
    )
}

/// Kiểm tra vị trí đặt dấu thanh theo quy tắc kiểu mới hoặc kiểu cũ (`hòa`, `khỏe`, `thủy`).
fn tone_target_index(chars: &[StyledChar], old_tone_style: bool) -> Option<usize> {
    let (start, end) = vowel_span(chars)?;
    let len = end - start;
    if len == 0 {
        return None;
    }
    if len == 1 {
        return Some(start);
    }

    // 1. Có cặp `ươ` -> đặt dấu lên `ơ`.
    for i in start..end.saturating_sub(1) {
        if chars[i].base == 'u'
            && chars[i].shape == Shape::Horn
            && chars[i + 1].base == 'o'
            && chars[i + 1].shape == Shape::Horn
        {
            return Some(i + 1);
        }
    }

    // 2. Có nguyên âm mang mũ/móc/trăng -> đặt dấu lên nó.
    // (Nếu đang gõ `ưo` trước khi bấm `w` thứ 2 thành `ươ`, vẫn đặt trên `ư`.)
    if let Some(pos) = (start..end)
        .rev()
        .find(|&i| matches!(chars[i].shape, Shape::Circumflex | Shape::Breve | Shape::Horn))
    {
        return Some(pos);
    }

    // 3. Không có dấu phụ:
    let has_coda = end < chars.len();
    if has_coda {
        // Có phụ âm cuối -> nguyên âm cuối của cụm.
        return Some(end - 1);
    }

    // 4. Vần mở 3 nguyên âm (oai, oay, oao, oeo, uya, uyu) -> nguyên âm giữa.
    if len == 3 {
        return Some(start + 1);
    }

    // 5. Vần mở 2 nguyên âm: oa, oe, uy -> nguyên âm thứ 2 (kiểu mới) hoặc nguyên âm đầu (kiểu cũ: hòa, khỏe, thủy).
    let pair = (chars[start].base, chars[start + 1].base);
    if !old_tone_style && matches!(pair, ('o', 'a') | ('o', 'e') | ('u', 'y')) {
        return Some(start + 1);
    }

    // 6. Các vần mở 2 nguyên âm còn lại (ai, ao, au, ay, eo, ia, iu, oi, ua, ui) -> nguyên âm đầu.
    Some(start)
}

fn render_word(chars: &[StyledChar], tone: Tone, old_tone_style: bool) -> String {
    let tone_idx = if tone == Tone::None {
        None
    } else {
        tone_target_index(chars, old_tone_style)
    };
    chars
        .iter()
        .enumerate()
        .map(|(i, &sc)| {
            let t = if tone_idx == Some(i) {
                tone
            } else {
                Tone::None
            };
            sc.render(t)
        })
        .collect()
}

fn vowel_key(sc: StyledChar) -> char {
    match (sc.base, sc.shape) {
        ('a', Shape::None) => 'a',
        ('a', Shape::Breve) => 'ă',
        ('a', Shape::Circumflex) => 'â',
        ('e', Shape::None) => 'e',
        ('e', Shape::Circumflex) => 'ê',
        ('i', Shape::None) => 'i',
        ('o', Shape::None) => 'o',
        ('o', Shape::Circumflex) => 'ô',
        ('o', Shape::Horn) => 'ơ',
        ('u', Shape::None) => 'u',
        ('u', Shape::Horn) => 'ư',
        ('y', Shape::None) => 'y',
        _ => sc.base,
    }
}

fn is_valid_coda_prefix(coda: &str) -> bool {
    matches!(
        coda,
        "" | "c" | "ch" | "m" | "n" | "ng" | "nh" | "p" | "t"
    )
}

fn is_valid_onset_vowel_compat(onset: &str, first_v: char) -> bool {
    match onset {
        "k" | "gh" | "ngh" => matches!(first_v, 'e' | 'ê' | 'i' | 'y'),
        "c" | "ng" => !matches!(first_v, 'e' | 'ê' | 'i' | 'y'),
        "g" => !matches!(first_v, 'e' | 'ê' | 'y'),
        "gi" => !matches!(first_v, 'i' | 'y'),
        "q" => first_v == 'u',
        "qu" => !matches!(first_v, 'u' | 'ư'),
        _ => true,
    }
}

fn is_valid_rime(nucleus: &str, coda: &str) -> bool {
    if coda.is_empty() {
        return matches!(
            nucleus,
            // Đơn (gồm cả tiền tố đang gõ ă, â)
            "a" | "ă" | "â" | "e" | "ê" | "i" | "y" | "o" | "ô" | "ơ" | "u" | "ư"
            // Đôi mở (gồm tiền tố đang gõ eu, oă, uâ, uê, uơ, iê, yê, uô, ươ, ưo, uu, ie, ye, uo, oo, uyê)
            | "ai" | "ao" | "au" | "ay" | "âu" | "ây"
            | "eo" | "eu" | "êu"
            | "ia" | "ie" | "iê" | "iu"
            | "oa" | "oă" | "oe" | "oi" | "ôi" | "ơi" | "oo"
            | "ua" | "uâ" | "ue" | "uê" | "ui" | "uo" | "uô" | "uơ" | "uu" | "uy" | "uya" | "uye" | "uyê" | "uyu"
            | "ưa" | "ưi" | "ưo" | "ươ" | "ưu"
            | "ye" | "yê"
            // Ba mở (gồm tiền tố đang gõ ieu, yeu, uay, uoi, uou, ưoi, ưou)
            | "ieu" | "iêu" | "yeu" | "yêu"
            | "oai" | "oao" | "oay" | "oeo"
            | "uay" | "uây" | "uoi" | "uôi" | "uou" | "ưoi" | "ươi" | "ưou" | "ươu"
        );
    }

    match nucleus {
        "a" => matches!(coda, "c" | "ch" | "m" | "n" | "ng" | "nh" | "p" | "t"),
        "ă" | "â" => matches!(coda, "c" | "m" | "n" | "ng" | "p" | "t"),
        "e" => matches!(coda, "c" | "ch" | "m" | "n" | "ng" | "nh" | "p" | "t"),
        "ê" | "i" => matches!(coda, "c" | "ch" | "m" | "n" | "nh" | "p" | "t"),
        "y" => matches!(coda, "c" | "ch" | "n" | "nh" | "p" | "t"),
        "o" | "ô" | "u" => matches!(coda, "c" | "m" | "n" | "ng" | "p" | "t"),
        "ơ" => matches!(coda, "c" | "m" | "n" | "p" | "t"),
        "ư" => matches!(coda, "c" | "m" | "n" | "ng" | "t"),
        "oa" => matches!(coda, "c" | "ch" | "m" | "n" | "ng" | "nh" | "p" | "t"),
        "oă" => matches!(coda, "c" | "m" | "n" | "ng" | "p" | "t"),
        "oe" => matches!(coda, "n" | "t"),
        "ua" | "uâ" => matches!(coda, "n" | "ng" | "t"),
        "ue" | "uê" => matches!(coda, "c" | "ch" | "n" | "nh" | "t"),
        "uy" => matches!(coda, "c" | "ch" | "n" | "nh" | "p" | "t"),
        "uyê" | "uye" => matches!(coda, "n" | "t"),
        "iê" | "ie" => matches!(coda, "c" | "m" | "n" | "ng" | "p" | "t"),
        "yê" | "ye" => matches!(coda, "m" | "n" | "ng" | "p" | "t"),
        "uô" => matches!(coda, "c" | "m" | "n" | "ng" | "t"),
        "uo" | "ươ" | "ưo" => matches!(coda, "c" | "m" | "n" | "ng" | "p" | "t"),
        "oo" => matches!(coda, "c" | "n" | "ng"),
        _ => false,
    }
}

/// Kiểm tra âm tiết hợp lệ ở dạng đang gõ dở (prefix).
fn is_valid_syllable_prefix(chars: &[StyledChar]) -> bool {
    let Some(onset_end) = find_onset_end(chars) else {
        return false;
    };
    if onset_end >= chars.len() {
        // Mới chỉ gõ phụ âm đầu (vd: "d", "đ", "ng", "tr", "ch", "ngh", "qu")
        return true;
    }
    // Ngăn phụ âm đầu có shape sai (vd chỉ 'd' mới có Stroke).
    if chars[0].shape == Shape::Stroke && chars[0].base != 'd' {
        return false;
    }

    let onset: String = chars[..onset_end].iter().map(|c| c.base).collect();
    let Some((_, v_end)) = vowel_span(chars) else {
        return false;
    };
    let nucleus: String = chars[onset_end..v_end].iter().map(|&c| vowel_key(c)).collect();
    let first_v = nucleus.chars().next().unwrap();

    if !is_valid_onset_vowel_compat(&onset, first_v) {
        return false;
    }

    // Kiểm tra có ký tự không phải nguyên âm/phụ âm hợp lệ ở cuối không.
    if chars[v_end..].iter().any(|c| c.is_vowel() || !c.base.is_ascii_alphabetic()) {
        return false;
    }

    let coda: String = chars[v_end..].iter().map(|c| c.base).collect();
    if !is_valid_coda_prefix(&coda) {
        return false;
    }

    // Chấp nhận tiền tố đang gõ: `n` có thể tiếp tục thành `ng`/`nh`, `c` thành `ch`.
    if is_valid_rime(&nucleus, &coda) {
        return true;
    }
    // Đặc biệt: sau `gi`, vần `iê` được viết là `ê` (giếng, giêng, giếc, giết, giễu...).
    if onset == "gi" && (nucleus.starts_with('ê') || nucleus.starts_with('e')) {
        let expanded = format!("i{nucleus}");
        return is_valid_rime(&expanded, &coda);
    }
    false
}

/// Kiểm tra lúc kết thúc từ (commit):
/// - Phụ âm cuối tắc (`c, ch, p, t`) bắt buộc mang dấu `Sắc` hoặc `Nặng`.
/// - Một số tiền tố mở đang gõ dở (như `ue` trong `use`) không phải âm tiết tiếng Việt hoàn chỉnh.
fn is_valid_syllable_commit(chars: &[StyledChar], tone: Tone) -> bool {
    let Some((v_start, v_end)) = vowel_span(chars) else {
        return true;
    };
    let nucleus: String = chars[v_start..v_end].iter().map(|&c| vowel_key(c)).collect();
    let coda: String = chars[v_end..].iter().map(|c| c.base).collect();
    if coda.is_empty() && matches!(nucleus.as_str(), "eu" | "ue" | "ưo" | "uu" | "ưoi" | "ưou") {
        return false;
    }
    if nucleus == "e" && matches!(coda.as_str(), "ch" | "nh") {
        return false;
    }
    if nucleus == "oo" && coda == "n" {
        return false;
    }
    if matches!(coda.as_str(), "c" | "ch" | "p" | "t") {
        return matches!(tone, Tone::Sac | Tone::Nang);
    }
    true
}

fn diff_edit(old: &str, new: &str) -> Option<EditAction> {
    if old == new {
        return None;
    }
    let old_chars: Vec<char> = old.chars().collect();
    let new_chars: Vec<char> = new.chars().collect();
    let common = old_chars
        .iter()
        .zip(new_chars.iter())
        .take_while(|(a, b)| a == b)
        .count();
    let backspaces = old_chars.len() - common;
    let insert: String = new_chars[common..].iter().collect();
    Some(EditAction { backspaces, insert })
}

/// Trả `None` nếu thao tác duy nhất chỉ là nối đúng ký tự vừa gõ `trigger_ch` vào cuối (cho hook pass-through).
fn diff_or_passthrough(old: &str, new: &str, trigger_ch: char) -> Option<EditAction> {
    let edit = diff_edit(old, new)?;
    if edit.backspaces == 0 && edit.insert.chars().count() == 1 && edit.insert.starts_with(trigger_ch)
    {
        return None;
    }
    Some(edit)
}
