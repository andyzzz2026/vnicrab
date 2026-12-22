use vnicrab::config::InputMode;
use vnicrab::engine::{EditAction, Engine};

/// Giả lập đúng 100% cách ứng dụng đích nhận `EditAction` và điều hướng con trỏ từ Win32 hook.
struct Sim {
    engine: Engine,
    screen: Vec<char>,
    cursor: usize,
}

impl Sim {
    fn new(mode: InputMode) -> Self {
        Self {
            engine: Engine::new(mode),
            screen: Vec::new(),
            cursor: 0,
        }
    }

    fn left_str(&self) -> String {
        self.screen[..self.cursor].iter().collect()
    }

    fn assert_invariants(&self, ctx: &str) {
        let left = self.left_str();
        let rendered = self.engine.rendered();
        assert!(
            left.ends_with(rendered),
            "DESYNC {ctx}: left={left:?}, full={:?}, cursor={}, engine.rendered()={rendered:?}",
            self.output(),
            self.cursor
        );
        for c in rendered.chars() {
            assert!(
                !('\u{0300}'..='\u{036F}').contains(&c),
                "NFD combining char U+{:04X} found in {rendered:?}",
                c as u32
            );
        }
    }

    fn apply_action(&mut self, action: EditAction) {
        assert!(
            action.backspaces <= self.cursor,
            "Invalid backspaces={} for cursor={} screen={:?}",
            action.backspaces,
            self.cursor,
            self.output()
        );
        let start = self.cursor - action.backspaces;
        self.screen.drain(start..self.cursor);
        self.cursor = start;
        let ins: Vec<char> = action.insert.chars().collect();
        let ins_len = ins.len();
        self.screen.splice(self.cursor..self.cursor, ins);
        self.cursor += ins_len;
    }

    fn insert_literal(&mut self, ch: char) {
        self.screen.insert(self.cursor, ch);
        self.cursor += 1;
    }

    fn type_char(&mut self, ch: char) {
        let is_delim = match self.engine.mode() {
            InputMode::Telex => !ch.is_ascii_alphabetic(),
            InputMode::Vni => !ch.is_ascii_alphabetic() && !matches!(ch, '1'..='9'),
        };
        if let Some(action) = self.engine.process_char(ch) {
            self.apply_action(action);
            if is_delim {
                self.insert_literal(ch);
            }
        } else {
            self.insert_literal(ch);
        }
        self.assert_invariants(&format!("after typing {ch:?}"));
    }

    fn type_str(&mut self, s: &str) {
        for ch in s.chars() {
            self.type_char(ch);
        }
    }

    fn backspace(&mut self) {
        if self.cursor > 0 {
            self.screen.remove(self.cursor - 1);
            self.cursor -= 1;
        }
        self.engine.backspace();
        self.assert_invariants("after backspace");
    }

    fn delete_forward(&mut self) {
        if self.cursor < self.screen.len() {
            self.screen.remove(self.cursor);
        }
        self.engine.delete_forward();
        self.assert_invariants("after delete_forward");
    }

    fn move_left(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
        }
        self.engine.move_left();
        self.assert_invariants("after move_left");
    }

    fn move_right(&mut self) {
        if self.cursor < self.screen.len() {
            self.cursor += 1;
        }
        self.engine.move_right();
        self.assert_invariants("after move_right");
    }

    fn move_home(&mut self) {
        self.cursor = 0;
        self.engine.move_home();
        self.assert_invariants("after move_home");
    }

    fn move_end(&mut self) {
        self.cursor = self.screen.len();
        self.engine.move_end();
        self.assert_invariants("after move_end");
    }

    fn commit(&mut self) {
        if let Some(action) = self.engine.commit() {
            self.apply_action(action);
        }
    }

    fn output(&self) -> String {
        self.screen.iter().collect()
    }
}

fn eval_word(mode: InputMode, input: &str) -> String {
    let mut sim = Sim::new(mode);
    sim.type_str(input);
    sim.commit();
    sim.output().to_string()
}

fn eval_stream(mode: InputMode, input: &str) -> String {
    let mut sim = Sim::new(mode);
    sim.type_str(input);
    sim.commit();
    sim.output().to_string()
}

fn assert_cases(mode: InputMode, cases: &[(&str, &str)]) {
    let mut failures = Vec::new();
    for &(input, expected) in cases {
        let actual = eval_word(mode, input);
        if actual != expected {
            failures.push(format!("  [{mode:?}] {input:?} => {actual:?} (expected {expected:?})"));
        }
    }
    assert!(
        failures.is_empty(),
        "{} test case(s) failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn group01_basic_vowel_and_consonant_transforms() {
    assert_cases(
        InputMode::Telex,
        &[
            ("aa", "â"),
            ("aw", "ă"),
            ("ee", "ê"),
            ("oo", "ô"),
            ("ow", "ơ"),
            ("uw", "ư"),
            ("w", "ư"),
            ("dd", "đ"),
            ("uow", "uơ"),
            ("uwow", "ươ"),
            ("uwa", "ưa"),
            ("uaw", "ưa"),
            ("uuw", "ưu"),
            ("oaw", "oă"),
            ("tw", "tư"),
            ("ngw", "ngư"),
            ("chw", "chư"),
        ],
    );

    assert_cases(
        InputMode::Vni,
        &[
            ("a6", "â"),
            ("a8", "ă"),
            ("e6", "ê"),
            ("o6", "ô"),
            ("o7", "ơ"),
            ("u7", "ư"),
            ("d9", "đ"),
            ("u7o7", "ươ"),
            ("uo7", "uơ"),
            ("u7a", "ưa"),
            ("ua7", "ưa"),
            ("u7u", "ưu"),
            ("uu7", "ưu"),
            ("oa8", "oă"),
        ],
    );
}

#[test]
fn group02_all_12_vowels_x_6_tones_and_no_tone_removal_key() {
    let vowels_telex = [
        ("a", ['a', 'á', 'à', 'ả', 'ã', 'ạ']),
        ("aw", ['ă', 'ắ', 'ằ', 'ẳ', 'ẵ', 'ặ']),
        ("aa", ['â', 'ấ', 'ầ', 'ẩ', 'ẫ', 'ậ']),
        ("e", ['e', 'é', 'è', 'ẻ', 'ẽ', 'ẹ']),
        ("ee", ['ê', 'ế', 'ề', 'ể', 'ễ', 'ệ']),
        ("i", ['i', 'í', 'ì', 'ỉ', 'ĩ', 'ị']),
        ("o", ['o', 'ó', 'ò', 'ỏ', 'õ', 'ọ']),
        ("oo", ['ô', 'ố', 'ồ', 'ổ', 'ỗ', 'ộ']),
        ("ow", ['ơ', 'ớ', 'ờ', 'ở', 'ỡ', 'ợ']),
        ("u", ['u', 'ú', 'ù', 'ủ', 'ũ', 'ụ']),
        ("uw", ['ư', 'ứ', 'ừ', 'ử', 'ữ', 'ự']),
        ("y", ['y', 'ý', 'ỳ', 'ỷ', 'ỹ', 'ỵ']),
    ];
    let tones_telex = ["", "s", "f", "r", "x", "j"];
    for &(v, expected) in &vowels_telex {
        for (i, &tk) in tones_telex.iter().enumerate() {
            let input = format!("{v}{tk}");
            let actual = eval_word(InputMode::Telex, &input);
            assert_eq!(actual, expected[i].to_string(), "Telex {input:?}");
        }
    }

    let vowels_vni = [
        ("a", ['a', 'á', 'à', 'ả', 'ã', 'ạ']),
        ("a8", ['ă', 'ắ', 'ằ', 'ẳ', 'ẵ', 'ặ']),
        ("a6", ['â', 'ấ', 'ầ', 'ẩ', 'ẫ', 'ậ']),
        ("e", ['e', 'é', 'è', 'ẻ', 'ẽ', 'ẹ']),
        ("e6", ['ê', 'ế', 'ề', 'ể', 'ễ', 'ệ']),
        ("i", ['i', 'í', 'ì', 'ỉ', 'ĩ', 'ị']),
        ("o", ['o', 'ó', 'ò', 'ỏ', 'õ', 'ọ']),
        ("o6", ['ô', 'ố', 'ồ', 'ổ', 'ỗ', 'ộ']),
        ("o7", ['ơ', 'ớ', 'ờ', 'ở', 'ỡ', 'ợ']),
        ("u", ['u', 'ú', 'ù', 'ủ', 'ũ', 'ụ']),
        ("u7", ['ư', 'ứ', 'ừ', 'ử', 'ữ', 'ự']),
        ("y", ['y', 'ý', 'ỳ', 'ỷ', 'ỹ', 'ỵ']),
    ];
    let tones_vni = ["", "1", "2", "3", "4", "5"];
    for &(v, expected) in &vowels_vni {
        for (i, &tk) in tones_vni.iter().enumerate() {
            let input = format!("{v}{tk}");
            let actual = eval_word(InputMode::Vni, &input);
            assert_eq!(actual, expected[i].to_string(), "VNI {input:?}");
        }
    }

    // Xác nhận KHÔNG có phím xóa dấu z / 0.
    assert_cases(
        InputMode::Telex,
        &[
            ("toansz", "toansz"),
            ("zoom", "zoom"),
            ("jazz", "jazz"),
            ("zero", "zero"),
            ("toanz", "toanz"),
        ],
    );
    assert_cases(
        InputMode::Vni,
        &[
            ("toan10", "toán0"),
            ("a0", "a0"),
            ("10", "10"),
            ("2026", "2026"),
        ],
    );
}

#[test]
fn group03_tone_replacement_and_modifier_switching() {
    assert_cases(
        InputMode::Telex,
        &[
            ("asf", "à"),
            ("asfr", "ả"),
            ("asfrx", "ã"),
            ("asfrxj", "ạ"),
            ("asfrxjs", "á"),
            ("aaw", "ă"),
            ("awa", "â"),
            ("oow", "ơ"),
            ("owo", "ô"),
        ],
    );
    assert_cases(
        InputMode::Vni,
        &[
            ("a12", "à"),
            ("a123", "ả"),
            ("a1234", "ã"),
            ("a12345", "ạ"),
            ("a123451", "á"),
            ("a68", "ă"),
            ("a86", "â"),
            ("o67", "ơ"),
            ("o76", "ô"),
        ],
    );
}

#[test]
fn group04_double_key_undo_and_lock() {
    assert_cases(
        InputMode::Telex,
        &[
            ("aaa", "aa"),
            ("aaaa", "aaa"),
            ("aaab", "aab"),
            ("aww", "aw"),
            ("w", "ư"),
            ("ww", "w"),
            ("www", "ww"),
            ("wwe", "we"),
            ("eee", "ee"),
            ("ooo", "oo"),
            ("oww", "ow"),
            ("uww", "uw"),
            ("ddd", "dd"),
            ("dddd", "ddd"),
            ("dadd", "dad"),
            ("daddd", "dadd"),
            ("uwoww", "uwow"),
            ("uoww", "uow"),
            ("ass", "as"),
            ("asss", "ass"),
            ("aff", "af"),
            ("arr", "ar"),
            ("axx", "ax"),
            ("ajj", "aj"),
            ("chaof", "chào"),
            ("chaoff", "chaof"),
        ],
    );
    assert_cases(
        InputMode::Vni,
        &[
            ("a66", "a6"),
            ("a666", "a66"),
            ("a88", "a8"),
            ("e66", "e6"),
            ("o66", "o6"),
            ("o77", "o7"),
            ("u77", "u7"),
            ("uo77", "uo7"),
            ("d99", "d9"),
            ("a11", "a1"),
            ("a22", "a2"),
            ("a33", "a3"),
            ("a44", "a4"),
            ("a55", "a5"),
            ("chao22", "chao2"),
        ],
    );
}

#[test]
fn group05_modern_tone_placement() {
    assert_cases(
        InputMode::Telex,
        &[
            // 1 nguyên âm
            ("banf", "bàn"),
            ("cas", "cá"),
            ("mar", "mả"),
            ("dax", "dã"),
            ("laj", "lạ"),
            ("kys", "ký"),
            ("myx", "mỹ"),
            // 2 nguyên âm mở: oa, oe, uy -> thứ 2 (kiểu mới: oà, oé, uỷ)
            ("hoaf", "hoà"),
            ("hoas", "hoá"),
            ("hoar", "hoả"),
            ("hoax", "hoã"),
            ("hoaj", "hoạ"),
            ("khoer", "khoẻ"),
            ("xoef", "xoè"),
            ("loes", "loé"),
            ("toef", "toè"),
            ("thuyr", "thuỷ"),
            ("tuys", "tuý"),
            ("tuyj", "tuỵ"),
            ("luyx", "luỹ"),
            ("huyf", "huỳ"),
            // 2 nguyên âm mở khác -> thứ 1
            ("mais", "mái"),
            ("chaof", "chào"),
            ("saus", "sáu"),
            ("mays", "máy"),
            ("keos", "kéo"),
            ("mias", "mía"),
            ("nius", "níu"),
            ("nois", "nói"),
            ("muas", "múa"),
            ("nuis", "núi"),
            ("baif", "bài"),
            ("haor", "hảo"),
            ("naox", "não"),
            ("meof", "mèo"),
            ("ddiax", "đĩa"),
            ("diuf", "dìu"),
            ("hoir", "hỏi"),
            ("cuar", "của"),
            ("buij", "bụi"),
            // 2 nguyên âm đóng -> cuối cụm
            ("toans", "toán"),
            ("hoachj", "hoạch"),
            ("oanhs", "oánh"),
            ("oachj", "oạch"),
            ("huynhf", "huỳnh"),
            ("huychj", "huỵch"),
            ("suyts", "suýt"),
            ("loets", "loét"),
            // 3 nguyên âm mở -> giữa
            ("ngoaif", "ngoài"),
            ("loaij", "loại"),
            ("xoaif", "xoài"),
            ("xoays", "xoáy"),
            ("ngoays", "ngoáy"),
            ("ngoeof", "ngoèo"),
            ("khoeof", "khoèo"),
            ("khuyur", "khuỷu"),
            // Ưu tiên mũ / móc / trăng
            ("tieengs", "tiếng"),
            ("bieenr", "biển"),
            ("hieeur", "hiểu"),
            ("muoons", "muốn"),
            ("cuoocj", "cuộc"),
            ("chuoois", "chuối"),
            ("tuooir", "tuổi"),
            ("tuanaf", "tuần"),
            ("luaatj", "luật"),
            ("hoawcj", "hoặc"),
            ("xoawns", "xoắn"),
            ("hueej", "huệ"),
            ("thuees", "thuế"),
            ("nguyeexn", "nguyễn"),
            ("chuyeenj", "chuyện"),
            ("tuyeetj", "tuyệt"),
            ("khuyeens", "khuyến"),
            ("cuuws", "cứu"),
            ("huwux", "hữu"),
            ("luwar", "lửa"),
            ("giuwax", "giữa"),
            ("suwax", "sữa"),
            ("yeeus", "yếu"),
            ("yeens", "yến"),
            ("ddieefu", "điều"),
            ("nhieefu", "nhiều"),
            ("ddieej", "điệ"),
            ("ddieeuj", "điệu"),
            // Cặp ươ -> ơ
            ("nguwowif", "người"),
            ("muwowif", "mười"),
            ("nuwowcs", "nước"),
            ("dduwowcj", "được"),
            ("dduwowngf", "đường"),
            ("truwowngf", "trường"),
            ("tuwowi", "tươi"),
            ("cuwowif", "cười"),
            ("buwowir", "bưởi"),
            ("huowu", "hươu"),
            ("ruwowuj", "rượu"),
            ("muwowj", "mượ"),
            ("muwownj", "mượn"),
            ("buwowms", "bướm"),
            ("cuwowps", "cướp"),
            ("luwowtj", "lượt"),
            ("luwowix", "lưỡi"),
        ],
    );

    assert_cases(
        InputMode::Vni,
        &[
            ("hoa2", "hoà"),
            ("hoa1", "hoá"),
            ("khoe3", "khoẻ"),
            ("thuy3", "thuỷ"),
            ("chao2", "chào"),
            ("toan1", "toán"),
            ("ngoai2", "ngoài"),
            ("xoay1", "xoáy"),
            ("khuyu3", "khuỷu"),
            ("tie6ng1", "tiếng"),
            ("nguye6n4", "nguyễn"),
            ("chuye6n5", "chuyện"),
            ("ngu7o7i2", "người"),
            ("d9u7o7c5", "được"),
            ("hoa8c5", "hoặc"),
            ("tua6n2", "tuần"),
            ("cuo6c5", "cuộc"),
            ("chuo6i1", "chuối"),
        ],
    );
}

#[test]
fn group06_gi_and_qu_clusters() {
    assert_cases(
        InputMode::Telex,
        &[
            ("gif", "gì"),
            ("gis", "gí"),
            ("gir", "gỉ"),
            ("ginf", "gìn"),
            ("gias", "giá"),
            ("giaf", "già"),
            ("gios", "gió"),
            ("giowf", "giờ"),
            ("gioir", "giỏi"),
            ("giauf", "giàu"),
            ("giawtj", "giặt"),
            ("giatwj", "giặt"),
            ("gieengs", "giếng"),
            ("giuwax", "giữa"),
            ("giuwowngf", "giường"),
            ("quas", "quá"),
            ("quaf", "quà"),
            ("quys", "quý"),
            ("quyf", "quỳ"),
            ("quyr", "quỷ"),
            ("quoocs", "quốc"),
            ("quyeens", "quyến"),
            ("quyeenf", "quyền"),
            ("quyeets", "quyết"),
            ("quawnf", "quằn"),
            ("quow", "quơ"),
            ("quowf", "quờ"),
            ("quais", "quái"),
            ("quanr", "quản"),
            ("quanhs", "quánh"),
        ],
    );

    assert_cases(
        InputMode::Vni,
        &[
            ("gi2", "gì"),
            ("gi1", "gí"),
            ("gi3", "gỉ"),
            ("gin2", "gìn"),
            ("gia1", "giá"),
            ("gie6ng1", "giếng"),
            ("giu7a4", "giữa"),
            ("giuo7ng2", "giường"),
            ("qua1", "quá"),
            ("quy1", "quý"),
            ("quo6c1", "quốc"),
            ("quye6t1", "quyết"),
            ("quo7", "quơ"),
            ("quo72", "quờ"),
        ],
    );
}

#[test]
fn group07_uo_horn_distinction_and_uu() {
    assert_cases(
        InputMode::Telex,
        &[
            ("huow", "huơ"),
            ("thuowr", "thuở"),
            ("quow", "quơ"),
            ("quowf", "quờ"),
            ("huowu", "hươu"),
            ("thuowngf", "thường"),
            ("muowif", "mười"),
            ("duowcj", "dược"),
            ("dduwowcj", "được"),
            ("nguwowif", "người"),
            ("cuuws", "cứu"),
            ("cuwus", "cứu"),
            ("luwu", "lưu"),
            ("luuw", "lưu"),
            ("huwux", "hữu"),
            ("huuwx", "hữu"),
        ],
    );

    assert_cases(
        InputMode::Vni,
        &[
            ("huo7", "huơ"),
            ("thuo73", "thuở"),
            ("quo7", "quơ"),
            ("huo7u", "hươu"),
            ("thuo7ng2", "thường"),
            ("muo7i2", "mười"),
            ("d9uo7c5", "được"),
            ("d9u7o7c5", "được"),
            ("nguo7i2", "người"),
            ("ngu7o7i2", "người"),
            ("cu7u1", "cứu"),
            ("cuu71", "cứu"),
            ("lu7u", "lưu"),
            ("hu7u4", "hữu"),
        ],
    );
}

#[test]
fn group08_free_order_and_free_d() {
    assert_cases(
        InputMode::Telex,
        &[
            ("tieengs", "tiếng"),
            ("tieesng", "tiếng"),
            ("tieseng", "tiếng"),
            ("tiengse", "tiếng"),
            ("tienges", "tiếng"),
            ("dduwowcj", "được"),
            ("dduocwj", "được"),
            ("dduocjw", "được"),
            ("duowcdj", "được"),
            ("dduwowjc", "được"),
            ("duocwjd", "được"),
            ("dangd", "đang"),
            ("did", "đi"),
            ("dad", "đa"),
            ("dadd", "dad"),
            ("nguwowif", "người"),
            ("nguowif", "người"),
            ("nguoiwf", "người"),
            ("nguoifw", "người"),
            ("vieetj", "việt"),
            ("vieejt", "việt"),
            ("vietej", "việt"),
            ("vietje", "việt"),
            ("toans", "toán"),
            ("toasn", "toán"),
            ("hoawcj", "hoặc"),
            ("hoacwj", "hoặc"),
            ("hoacjw", "hoặc"),
        ],
    );

    assert_cases(
        InputMode::Vni,
        &[
            ("tie6ng1", "tiếng"),
            ("tieng61", "tiếng"),
            ("tieng16", "tiếng"),
            ("d9u7o7c5", "được"),
            ("d9uo7c5", "được"),
            ("d9uoc75", "được"),
            ("d9uoc57", "được"),
            ("duoc579", "được"),
            ("ngu7o7i2", "người"),
            ("nguo7i2", "người"),
            ("nguoi72", "người"),
            ("nguoi27", "người"),
            ("vie6t5", "việt"),
            ("viet65", "việt"),
            ("viet56", "việt"),
            ("hoa8c5", "hoặc"),
            ("hoac85", "hoặc"),
            ("hoac58", "hoặc"),
        ],
    );
}

#[test]
fn group09_dynamic_tone_shift() {
    let mut sim = Sim::new(InputMode::Telex);
    sim.type_str("gis");
    assert_eq!(sim.output(), "gí");
    sim.type_char('a');
    assert_eq!(sim.output(), "giá");

    let mut sim = Sim::new(InputMode::Telex);
    sim.type_str("tuaf");
    assert_eq!(sim.output(), "tùa");
    sim.type_char('n');
    assert_eq!(sim.output(), "tuàn");
    sim.type_char('a');
    assert_eq!(sim.output(), "tuần");

    let mut sim = Sim::new(InputMode::Telex);
    sim.type_str("hoaf");
    assert_eq!(sim.output(), "hoà");
    sim.type_char('i');
    assert_eq!(sim.output(), "hoài");

    let mut sim = Sim::new(InputMode::Telex);
    sim.type_str("chuois");
    assert_eq!(sim.output(), "chuói");
    sim.type_char('o');
    assert_eq!(sim.output(), "chuối");

    let mut sim = Sim::new(InputMode::Telex);
    sim.type_str("tiefn");
    assert_eq!(sim.output(), "tièn");
    sim.type_char('e');
    assert_eq!(sim.output(), "tiền");

    let mut sim = Sim::new(InputMode::Vni);
    sim.type_str("gi1");
    assert_eq!(sim.output(), "gí");
    sim.type_char('a');
    assert_eq!(sim.output(), "giá");

    let mut sim = Sim::new(InputMode::Vni);
    sim.type_str("hoa2");
    assert_eq!(sim.output(), "hoà");
    sim.type_char('i');
    assert_eq!(sim.output(), "hoài");

    let mut sim = Sim::new(InputMode::Vni);
    sim.type_str("chuoi1");
    assert_eq!(sim.output(), "chuói");
    sim.type_char('6');
    assert_eq!(sim.output(), "chuối");
}

#[test]
fn group10_casing_preservation() {
    assert_cases(
        InputMode::Telex,
        &[
            ("chao", "chao"),
            ("chaof", "chào"),
            ("Chaof", "Chào"),
            ("CHAOF", "CHÀO"),
            ("DD", "Đ"),
            ("Dd", "Đ"),
            ("dD", "đ"),
            ("dd", "đ"),
            ("Did", "Đi"),
            ("DAD", "ĐA"),
            ("DDUWOWCJ", "ĐƯỢC"),
            ("Dduwowcj", "Được"),
            ("ViEtEj", "ViỆt"),
            ("NGUWOWIF", "NGƯỜI"),
            ("GIUWAX", "GIỮA"),
            ("QUYEENS", "QUYẾN"),
            ("W", "Ư"),
            ("WW", "W"),
        ],
    );
    assert_cases(
        InputMode::Vni,
        &[
            ("CHAO2", "CHÀO"),
            ("Chao2", "Chào"),
            ("D9U7O7C5", "ĐƯỢC"),
            ("D9u7o7c5", "Được"),
            ("TIE6NG1", "TIẾNG"),
            ("NGU7O7I2", "NGƯỜI"),
            ("D9I", "ĐI"),
            ("d9", "đ"),
            ("D9", "Đ"),
        ],
    );
}

#[test]
fn group11_phonotactics_and_unikey_standard_behavior() {
    // Các từ tiếng Anh không hợp lệ âm vị -> tự khôi phục giữ nguyên.
    let preserved = [
        "windows", "setup", "workflow", "server", "web", "word", "work", "fix", "file", "for",
        "from", "function", "java", "json", "jest", "zero", "zoom", "class", "close", "clear",
        "click", "client", "build", "branch", "break", "create", "crash", "start", "stop",
        "state", "style", "script", "scroll", "shift", "short", "share", "switch", "sleep",
        "slide", "print", "press", "project", "prompt", "feature", "filter", "folder", "format",
        "good", "book", "look", "cool", "nice", "price", "service", "device", "source", "course",
        "force", "user", "case", "base", "date", "data", "code", "mode", "node", "just", "fast",
        "text", "next", "type", "byte", "head", "read", "load", "dead", "far", "use", "save",
        "make", "take", "page", "line", "time", "name", "true", "blue", "free",
        // Stop-coda thiếu sắc/nặng lúc commit
        "meet", "deep", "keep", "root", "boot", "loop", "coop", "beet", "feet", "beep", "seep",
    ];
    let cases: Vec<(&str, &str)> = preserved.iter().map(|&w| (w, w)).collect();
    assert_cases(InputMode::Telex, &cases);

    // Các từ trùng âm vị tiếng Việt hợp lệ -> biến đổi đúng chuẩn UniKey (không hardcode ngoại lệ).
    assert_cases(
        InputMode::Telex,
        &[
            ("reset", "rết"),
            ("was", "ứa"),
            ("did", "đi"),
            ("dad", "đa"),
            ("soon", "sôn"),
            ("seen", "sên"),
            ("room", "rôm"),
            ("moon", "môn"),
            ("boom", "bôm"),
            ("aaa", "aa"),
            ("ass", "as"),
            ("boss", "bos"),
            ("deed", "đê"),
            ("list", "lít"),
            ("test", "tét"),
            ("must", "mút"),
            ("last", "lát"),
            ("best", "bét"),
            ("box", "bõ"),
            ("six", "sĩ"),
            ("tax", "tã"),
            ("max", "mã"),
            ("mix", "mĩ"),
            ("car", "cả"),
            ("bar", "bả"),
            ("war", "ửa"),
            ("tree", "trê"),
            ("core", "coẻ"),
            ("more", "moẻ"),
            ("issue", "isue"),
            ("office", "ofice"),
            ("Rust", "Rút"),
        ],
    );
}

#[test]
fn group12_vni_digits_and_codes() {
    assert_cases(
        InputMode::Vni,
        &[
            ("2026", "2026"),
            ("v1", "v1"),
            ("v2.1", "v2.1"),
            ("h2o", "h2o"),
            ("mp3", "mp3"),
            ("mp4", "mp4"),
            ("x64", "x64"),
            ("x86", "x86"),
            ("utf8", "utf8"),
            ("win11", "win11"),
            ("ps5", "ps5"),
            ("s24", "s24"),
            ("f1", "f1"),
            ("m1", "m1"),
            ("m2", "m2"),
            ("m3", "m3"),
            ("m4", "m4"),
            ("g9", "g9"),
            ("k12", "k12"),
            ("q1", "q1"),
            ("q2", "q2"),
            ("q3", "q3"),
            ("q4", "q4"),
            ("b2b", "b2b"),
            ("a1b2", "a1b2"),
            ("user1@gmail.com", "user1@gmail.com"),
            ("http://localhost:8080", "http://localhost:8080"),
        ],
    );
}

#[test]
fn group13_backspace_sync() {
    // tiếng -> tiến -> tiếng
    let mut sim = Sim::new(InputMode::Telex);
    sim.type_str("tieengs");
    assert_eq!(sim.output(), "tiếng");
    sim.backspace();
    assert_eq!(sim.output(), "tiến");
    sim.type_char('g');
    assert_eq!(sim.output(), "tiếng");

    // tiếng -> tiến -> tiế -> tiếp
    let mut sim = Sim::new(InputMode::Telex);
    sim.type_str("tieengs");
    sim.backspace();
    sim.backspace();
    assert_eq!(sim.output(), "tiế");
    sim.type_char('p');
    assert_eq!(sim.output(), "tiếp");

    // chào -> chà -> chài
    let mut sim = Sim::new(InputMode::Telex);
    sim.type_str("chaof");
    sim.backspace();
    assert_eq!(sim.output(), "chà");
    sim.type_char('i');
    assert_eq!(sim.output(), "chài");

    // chào -> chà -> ch -> cha (mất dấu vì đã xóa nguyên âm mang dấu)
    let mut sim = Sim::new(InputMode::Telex);
    sim.type_str("chaof");
    sim.backspace();
    sim.backspace();
    assert_eq!(sim.output(), "ch");
    sim.type_char('a');
    assert_eq!(sim.output(), "cha");

    // người -> ngườ -> người
    let mut sim = Sim::new(InputMode::Telex);
    sim.type_str("nguwowif");
    sim.backspace();
    assert_eq!(sim.output(), "ngườ");
    sim.type_char('i');
    assert_eq!(sim.output(), "người");

    // hoà -> BKSP xóa 'à' (ký tự mang dấu) -> ho -> gõ 'a' -> hoa
    let mut sim = Sim::new(InputMode::Telex);
    sim.type_str("hoaf");
    assert_eq!(sim.output(), "hoà");
    sim.backspace();
    assert_eq!(sim.output(), "ho");
    sim.type_char('a');
    assert_eq!(sim.output(), "hoa");

    // a66 ("a6") -> BKSP -> "a" -> '6' -> "â"
    let mut sim = Sim::new(InputMode::Vni);
    sim.type_str("a66");
    assert_eq!(sim.output(), "a6");
    sim.backspace();
    assert_eq!(sim.output(), "a");
    sim.type_char('6');
    assert_eq!(sim.output(), "â");

    // windows -> BKSPx7 -> "" -> chaof -> "chào"
    let mut sim = Sim::new(InputMode::Telex);
    sim.type_str("windows");
    for _ in 0..7 {
        sim.backspace();
    }
    assert_eq!(sim.output(), "");
    sim.type_str("chaof");
    assert_eq!(sim.output(), "chào");

    // BKSP trên buffer rỗng không panic
    let mut sim = Sim::new(InputMode::Telex);
    sim.backspace();
    assert_eq!(sim.output(), "");
}

#[test]
fn group14_full_paragraph_stream() {
    let telex = "Tooi laf mootj laajp trinhf vieen code, ddang xaay duwngj booj gox tieengs Vieejt treen Windows 11.";
    let vni = "To6i la2 mo65t la65p tri2nh vie6n code, d9ang xa6y du7ng5 bo65 go4 tie6ng1 Vie6t5 tre6n Windows 11.";
    let expected = "Tôi là một lập trình viên code, đang xây dựng bộ gõ tiếng Việt trên Windows 11.";

    assert_eq!(eval_stream(InputMode::Telex, telex), expected);
    assert_eq!(eval_stream(InputMode::Vni, vni), expected);
}

#[test]
fn group15_mode_switch_and_fuzz_invariants() {
    let mut sim = Sim::new(InputMode::Telex);
    sim.type_str("chaof ");
    sim.engine.set_mode(InputMode::Vni);
    sim.type_str("tie6ng1 Vie6t5");
    sim.commit();
    assert_eq!(sim.output(), "chào tiếng Việt");

    // Fuzz test xác định (PRNG đơn giản, không cần crate `rand`).
    let alphabet: &[char] = &[
        'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r',
        's', 't', 'u', 'v', 'w', 'x', 'y', 'z', 'A', 'D', 'O', 'U', 'W', '0', '1', '2', '3', '4',
        '5', '6', '7', '8', '9', ' ', '.',
    ];
    let mut seed: u64 = 0xDEAD_BEEF_CAFE_BABE;
    let mut next_u64 = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        seed
    };

    for mode in [InputMode::Telex, InputMode::Vni] {
        for _ in 0..500 {
            let mut sim = Sim::new(mode);
            let len = (next_u64() % 28) as usize;
            for _ in 0..len {
                let r = next_u64();
                match r % 16 {
                    0 => sim.backspace(),
                    1 => sim.delete_forward(),
                    2 => sim.move_left(),
                    3 => sim.move_right(),
                    4 if r % 64 == 4 => sim.move_home(),
                    5 if r % 64 == 5 => sim.move_end(),
                    _ => {
                        let ch = alphabet[(r as usize) % alphabet.len()];
                        sim.type_char(ch);
                    }
                }
            }
            sim.commit();
        }
    }
}

#[test]
fn group16_vni_inapplicable_digits_and_d98() {
    assert_cases(
        InputMode::Vni,
        &[
            ("d98", "đ8"),
            ("d91", "đ1"),
            ("d96", "đ6"),
            ("d97", "đ7"),
            ("d99", "d9"),
            ("D98", "Đ8"),
            ("bai29", "bài9"),
            ("co7m8", "cơm8"),
            ("tie6ng19", "tiếng9"),
            ("d98i", "đ8i"),
        ],
    );

    // d98 ("đ8") -> BKSP ("đ") -> i1 => "đí"
    let mut sim = Sim::new(InputMode::Vni);
    sim.type_str("d98");
    assert_eq!(sim.output(), "đ8");
    sim.backspace();
    assert_eq!(sim.output(), "đ");
    sim.type_str("i1");
    sim.commit();
    assert_eq!(sim.output(), "đí");
}

#[test]
fn group17_free_order_phonotactics_and_english_commit() {
    assert_cases(
        InputMode::Telex,
        &[
            ("benhej", "bệnh"),
            ("benhje", "bệnh"),
            ("lechej", "lệch"),
            ("lechje", "lệch"),
            ("kenhe", "kênh"),
            ("eches", "ếch"),
            ("quechej", "quệch"),
            ("nguwoiwf", "người"),
            ("huwouw", "hươu"),
            ("techs ", "techs "),
            ("benchs ", "benchs "),
        ],
    );
    assert_cases(
        InputMode::Vni,
        &[
            ("benh65", "bệnh"),
            ("benh56", "bệnh"),
            ("lech65", "lệch"),
            ("kenh6", "kênh"),
            ("ech61", "ếch"),
            ("quech65", "quệch"),
            ("ngu7oi72", "người"),
            ("hu7ou7", "hươu"),
            ("tech1 ", "tech1 "),
        ],
    );
}

#[test]
fn group18_backspace_unlock_and_post_backspace_undo() {
    // chaoff ("chaof") -> BKSP ("chao") -> 'f' => "chào"
    let mut sim = Sim::new(InputMode::Telex);
    sim.type_str("chaoff");
    assert_eq!(sim.output(), "chaof");
    sim.backspace();
    assert_eq!(sim.output(), "chao");
    sim.type_char('f');
    assert_eq!(sim.output(), "chào");

    // tiengb ("tiengb") -> BKSP ("tieng") -> "es" => "tiếng"
    let mut sim = Sim::new(InputMode::Telex);
    sim.type_str("tiengb");
    sim.backspace();
    sim.type_str("es");
    assert_eq!(sim.output(), "tiếng");

    // chaof ("chào") -> BKSP ("chà") -> 'f' => "chaf" (không phải "chàf")
    let mut sim = Sim::new(InputMode::Telex);
    sim.type_str("chaof");
    sim.backspace();
    assert_eq!(sim.output(), "chà");
    sim.type_char('f');
    assert_eq!(sim.output(), "chaf");

    // chao2 ("chào") -> BKSP ("chà") -> '2' => "cha2" (không phải "chà2")
    let mut sim = Sim::new(InputMode::Vni);
    sim.type_str("chao2");
    sim.backspace();
    assert_eq!(sim.output(), "chà");
    sim.type_char('2');
    assert_eq!(sim.output(), "cha2");
}

#[test]
fn group19_cursor_editing_start_middle_end() {
    // 1. Backspace qua Space để sửa từ trước (VNI & Telex)
    let mut sim = Sim::new(InputMode::Vni);
    sim.type_str("toi ");
    sim.backspace();
    sim.type_char('6');
    assert_eq!(sim.output(), "tôi");

    let mut sim = Sim::new(InputMode::Telex);
    sim.type_str("toi ");
    sim.backspace();
    sim.type_char('o');
    assert_eq!(sim.output(), "tôi");

    // 2. Backspace xuyên qua từ sau để sửa dấu từ trước
    let mut sim = Sim::new(InputMode::Telex);
    sim.type_str("tieng viet");
    for _ in 0..5 {
        sim.backspace();
    }
    sim.type_str("es");
    assert_eq!(sim.output(), "tiếng");

    let mut sim = Sim::new(InputMode::Vni);
    sim.type_str("tieng viet");
    for _ in 0..5 {
        sim.backspace();
    }
    sim.type_str("61");
    assert_eq!(sim.output(), "tiếng");

    // 3. Thêm dấu ở giữa câu bằng phím mũi tên Left
    let mut sim = Sim::new(InputMode::Vni);
    sim.type_str("toi di hoc");
    for _ in 0..7 {
        sim.move_left();
    }
    sim.type_char('6');
    assert_eq!(sim.output(), "tôi di hoc");

    let mut sim = Sim::new(InputMode::Telex);
    sim.type_str("toi di hoc");
    for _ in 0..7 {
        sim.move_left();
    }
    sim.type_char('o');
    assert_eq!(sim.output(), "tôi di hoc");

    // 4. Về đầu dòng (Home) và gõ đ
    let mut sim = Sim::new(InputMode::Vni);
    sim.type_str("an com");
    sim.move_home();
    sim.type_str("d9");
    assert_eq!(sim.output(), "đan com");

    let mut sim = Sim::new(InputMode::Telex);
    sim.type_str("an com");
    sim.move_home();
    sim.type_str("dd");
    assert_eq!(sim.output(), "đan com");

    // 5. Xóa 1 ký tự ở giữa rồi gõ lại tiếng Việt
    let mut sim = Sim::new(InputMode::Vni);
    sim.type_str("ban hoc");
    for _ in 0..5 {
        sim.move_left();
    }
    sim.backspace();
    sim.type_str("a61");
    assert_eq!(sim.output(), "bấn hoc");

    let mut sim = Sim::new(InputMode::Telex);
    sim.type_str("ban hoc");
    for _ in 0..5 {
        sim.move_left();
    }
    sim.backspace();
    sim.type_str("aas");
    assert_eq!(sim.output(), "bấn hoc");

    // 6. Xóa 1 ký tự ở đầu rồi gõ lại tiếng Việt
    let mut sim = Sim::new(InputMode::Vni);
    sim.type_str("dan");
    sim.move_home();
    sim.move_right();
    sim.backspace();
    sim.type_str("d9");
    assert_eq!(sim.output(), "đan");

    let mut sim = Sim::new(InputMode::Telex);
    sim.type_str("dan");
    sim.move_home();
    sim.move_right();
    sim.backspace();
    sim.type_str("dd");
    assert_eq!(sim.output(), "đan");

    // 7. Sửa dấu từ ở giữa sau khi xóa 1 ký tự sai
    let mut sim = Sim::new(InputMode::Vni);
    sim.type_str("toix di");
    for _ in 0..3 {
        sim.move_left();
    }
    sim.backspace();
    sim.type_char('6');
    assert_eq!(sim.output(), "tôi di");

    // 8. Delete phía trước rồi gõ dấu ở cuối
    let mut sim = Sim::new(InputMode::Telex);
    sim.type_str("toib di");
    sim.move_home();
    for _ in 0..3 {
        sim.move_right();
    }
    sim.delete_forward();
    sim.type_char('o');
    assert_eq!(sim.output(), "tôi di");
}

#[test]
fn group20_old_tone_style_setting() {
    let eval_with_style = |mode: InputMode, old_style: bool, input: &str| -> String {
        let mut sim = Sim::new(mode);
        sim.engine.set_old_tone_style(old_style);
        sim.type_str(input);
        sim.commit();
        sim.output()
    };

    // Kiểu cũ (old_tone_style = true): oa, oe, uy đặt dấu ở nguyên âm đầu.
    for (input, expected) in [
        ("hoaf", "hòa"),
        ("hoas", "hóa"),
        ("hoar", "hỏa"),
        ("khoer", "khỏe"),
        ("xoef", "xòe"),
        ("thuyr", "thủy"),
        ("tuys", "túy"),
        // Vần đóng, qu/gi, và vần ba giữ nguyên như kiểu mới
        ("toans", "toán"),
        ("hoachj", "hoạch"),
        ("huynhf", "huỳnh"),
        ("quas", "quá"),
        ("quys", "quý"),
        ("gias", "giá"),
        ("ngoaif", "ngoài"),
    ] {
        assert_eq!(eval_with_style(InputMode::Telex, true, input), expected, "Telex old {input:?}");
    }

    for (input, expected) in [
        ("hoa2", "hòa"),
        ("khoe3", "khỏe"),
        ("thuy3", "thủy"),
        ("toan1", "toán"),
        ("hoach5", "hoạch"),
        ("huynh2", "huỳnh"),
        ("qua1", "quá"),
        ("quy1", "quý"),
        ("gia1", "giá"),
        ("ngoai2", "ngoài"),
    ] {
        assert_eq!(eval_with_style(InputMode::Vni, true, input), expected, "VNI old {input:?}");
    }

    // Kiểu mới (old_tone_style = false) vẫn hoạt động như mặc định.
    assert_eq!(eval_with_style(InputMode::Telex, false, "hoaf"), "hoà");
    assert_eq!(eval_with_style(InputMode::Telex, false, "khoer"), "khoẻ");
    assert_eq!(eval_with_style(InputMode::Telex, false, "thuyr"), "thuỷ");
    assert_eq!(eval_with_style(InputMode::Vni, false, "hoa2"), "hoà");
    assert_eq!(eval_with_style(InputMode::Vni, false, "khoe3"), "khoẻ");
    assert_eq!(eval_with_style(InputMode::Vni, false, "thuy3"), "thuỷ");
}

#[test]
fn group21_ui_horn_eu_uop_oong_quych_and_onset_compat() {
    // 1. Vần `ưi` (gửi, ngửi, chửi, cửi, hửi) với mọi thứ tự phím (VNI & Telex)
    assert_cases(
        InputMode::Vni,
        &[
            ("gui73", "gửi"),
            ("gui37", "gửi"),
            ("gu73i", "gửi"),
            ("gu37i", "gửi"),
            ("gu7i3", "gửi"),
            ("gu3i7", "gửi"),
            ("ngui73", "ngửi"),
            ("ngu73i", "ngửi"),
            ("chui73", "chửi"),
            ("chu37i", "chửi"),
            ("cui73", "cửi"),
            ("hui73", "hửi"),
            ("gui77", "gui7"),
        ],
    );
    assert_cases(
        InputMode::Telex,
        &[
            ("guiwr", "gửi"),
            ("guirw", "gửi"),
            ("guwri", "gửi"),
            ("gurwi", "gửi"),
            ("guwir", "gửi"),
            ("guriw", "gửi"),
            ("nguiwr", "ngửi"),
            ("nguwri", "ngửi"),
            ("chuiwr", "chửi"),
            ("churwi", "chửi"),
            ("cuiwr", "cửi"),
            ("huiwr", "hửi"),
            ("guiww", "guiw"),
        ],
    );

    // 2. Vần `êu` gõ tự do (gõ `u` trước `6`/`e`) + khôi phục `eu` chưa hoàn chỉnh lúc commit
    assert_cases(
        InputMode::Vni,
        &[
            ("keu6", "kêu"),
            ("neu6", "nêu"),
            ("treu6", "trêu"),
            ("reu6", "rêu"),
            ("d9eu62", "đều"),
            ("d9eu26", "đều"),
            ("leu62", "lều"),
            ("meu61", "mếu"),
            ("pheu64", "phễu"),
            ("d9eu", "d9eu"),
        ],
    );
    assert_cases(
        InputMode::Telex,
        &[
            ("keue", "kêu"),
            ("neue", "nêu"),
            ("treue", "trêu"),
            ("reue", "rêu"),
            ("ddeuef", "đều"),
            ("ddeufe", "đều"),
            ("leuef", "lều"),
            ("meues", "mếu"),
            ("pheuex", "phễu"),
            ("ddeu", "ddeu"),
        ],
    );

    // 3. Vần `ươp` gõ tự do (gõ `p` trước `7`/`w`)
    assert_cases(
        InputMode::Vni,
        &[
            ("cuop71", "cướp"),
            ("cuop17", "cướp"),
            ("muop71", "mướp"),
            ("uop71", "ướp"),
            ("nuop75", "nượp"),
            ("nuop57", "nượp"),
        ],
    );
    assert_cases(
        InputMode::Telex,
        &[
            ("cuopws", "cướp"),
            ("cuopsw", "cướp"),
            ("muopws", "mướp"),
            ("uopws", "ướp"),
            ("nuopwj", "nượp"),
            ("nuopjw", "nượp"),
        ],
    );

    // 4. Vần `oong`, `oăp` và `qu` + `ych`
    assert_cases(
        InputMode::Vni,
        &[
            ("boong1", "boóng"),
            ("xoong2", "xoòng"),
            ("loong3", "loỏng"),
            ("boon1", "boon1"),
            ("ngoap85", "ngoặp"),
            ("quych5", "quỵch"),
            ("quych1", "quých"),
        ],
    );
    assert_cases(
        InputMode::Telex,
        &[
            ("ngoapwj", "ngoặp"),
            ("ngoapjw", "ngoặp"),
            ("quychj", "quỵch"),
            ("quychs", "quých"),
        ],
    );

    // 5. Tương thích phụ âm đầu `q` (chỉ đi với `u`) và `gi` (không đi với `i`/`y`)
    assert_cases(
        InputMode::Vni,
        &[
            ("qa1", "qa1"),
            ("qu7", "qu7"),
            ("gii1", "gii1"),
            ("giy1", "giy1"),
        ],
    );
    assert_cases(
        InputMode::Telex,
        &[
            ("qas", "qas"),
            ("quw", "quw"),
            ("giis", "giis"),
            ("giys", "giys"),
        ],
    );
}
