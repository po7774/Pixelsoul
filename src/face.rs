//! Face generator: a 45x24 character grid that changes with the mood and the frame number.

pub const W: usize = 45;
pub const H: usize = 24;
const CX: i32 = 22;
const GLITCH: [char; 5] = ['░', '▒', '▓', '█', '▌'];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood {
    Calm,
    Talk,
    Alarm,
    Think,
}

impl Mood {
    pub fn color(self) -> (u8, u8, u8) {
        match self {
            Mood::Calm => (212, 83, 126),
            Mood::Talk => (127, 119, 221),
            Mood::Alarm => (226, 75, 74),
            Mood::Think => (186, 117, 23),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Mood::Calm => "calm",
            Mood::Talk => "talking",
            Mood::Alarm => "alarm",
            Mood::Think => "thinking",
        }
    }

    pub fn parse(s: &str) -> Option<Mood> {
        match s {
            "calm" | "c" | "1" => Some(Mood::Calm),
            "talk" | "t" | "2" => Some(Mood::Talk),
            "alarm" | "a" | "3" => Some(Mood::Alarm),
            "think" | "h" | "4" => Some(Mood::Think),
            _ => None,
        }
    }
}

/// Tiny dependency-free random number generator (xorshift).
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed | 1)
    }

    pub fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        (x >> 32) as u32
    }

    pub fn chance(&mut self, p: f64) -> bool {
        (self.next_u32() as f64 / 4294967296.0) < p
    }
}

/// Deterministic noise: the same inputs always give the same number from 0 to 1.
/// This keeps the hair messy-looking without jittering for no reason.
fn hash(a: i32, b: i32, c: i32) -> f64 {
    let mut h: u32 = (a as u32)
        .wrapping_mul(374761393)
        .wrapping_add((b as u32).wrapping_mul(668265263))
        .wrapping_add((c as u32).wrapping_mul(2147483647));
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^= h >> 16;
    h as f64 / 4294967296.0
}

fn hair_char(x: i32, y: i32) -> char {
    let r = hash(x, y, 7);
    if y == 3 && (13..=31).contains(&x) && x % 2 == 0 {
        return '░';
    }
    if y == 4 && (16..=28).contains(&x) && x % 3 == 0 {
        return '▒';
    }
    if r < 0.07 {
        return '▒';
    }
    if r < 0.2 {
        return '▓';
    }
    if (x + y * 2) % 9 == 0 && r < 0.6 {
        return if x < CX { '╲' } else { '╱' };
    }
    '█'
}

struct Grid {
    cells: Vec<Vec<char>>,
}

impl Grid {
    fn new() -> Self {
        Grid {
            cells: vec![vec![' '; W]; H],
        }
    }

    fn put_char(&mut self, y: i32, x: i32, c: char) {
        if y >= 0 && (y as usize) < H && x >= 0 && (x as usize) < W {
            self.cells[y as usize][x as usize] = c;
        }
    }

    fn put(&mut self, y: i32, x: i32, s: &str) {
        for (i, c) in s.chars().enumerate() {
            self.put_char(y, x + i as i32, c);
        }
    }

    fn fill(&mut self, y: i32, a: i32, b: i32) {
        let mut x = a;
        while x <= b {
            self.put_char(y, x, hair_char(x, y));
            x += 1;
        }
    }
}

/// Renders one frame. `n` is the frame number; blinking, hair and animations follow it.
pub fn render(mood: Mood, n: u32, rng: &mut Rng) -> Vec<String> {
    let ni = n as i32;
    // Hair "seed": changes every frame in alarm, often while talking, rarely when calm.
    let s: i32 = match mood {
        Mood::Alarm => ni,
        Mood::Talk => ni / 2,
        _ => ni / 4,
    };
    let s2 = ni / 5;
    let mut g = Grid::new();

    // Face edge per row (oval: wide cheeks, rounded chin).
    let fl = |y: i32| -> i32 {
        if y <= 15 {
            10
        } else if y == 16 {
            11
        } else if y == 17 {
            12
        } else if y == 18 {
            13
        } else {
            14
        }
    };
    let hw = |y: i32| -> i32 {
        match y {
            1 => 9,
            2 => 13,
            3 => 16,
            4 => 18,
            _ => 20,
        }
    };
    let a_y = |y: i32| -> i32 {
        let j = (hash(y, 1, s) * 3.0) as i32;
        if y <= 5 {
            CX - hw(y) + j
        } else if y <= 14 {
            2 + j
        } else {
            4 + j
        }
    };
    let b_y = |y: i32| -> i32 {
        let j = (hash(y, 2, s) * 3.0) as i32;
        if y <= 5 {
            CX + hw(y) - j
        } else if y <= 14 {
            42 - j
        } else {
            40 - j
        }
    };

    // Top of the hairstyle.
    for y in 1..=5 {
        g.fill(y, a_y(y), b_y(y));
    }
    let xs = [14, 17, 20, 24, 27, 30];
    for (i, &x0) in xs.iter().enumerate() {
        let sx = x0 + (hash(i as i32, 4, s) * 3.0) as i32 - 1;
        g.put_char(0, sx, if sx < CX { '╱' } else { '╲' });
    }
    g.put(0, 21, if n % 4 < 2 { " ╭╯" } else { "╰╮ " });

    // Side locks: each one has its own length.
    let e_l = 19 + (hash(1, 2, s) * 3.0) as i32;
    let e_r = 19 + (hash(2, 2, s) * 3.0) as i32;
    for y in 6..=19 {
        if y <= e_l {
            g.fill(y, a_y(y), fl(y) - 1);
        }
        if y <= e_r {
            g.fill(y, 44 - fl(y) + 1, b_y(y));
        }
    }
    for y in 20..=21 {
        if y <= e_l {
            g.fill(y, a_y(y) + 3, 12);
        }
        if y <= e_r {
            g.fill(y, 32, b_y(y) - 3);
        }
    }

    // Stray flyaway strands on the sides.
    let strays = [3, 6, 9, 12, 15, 18];
    let sc = ['╱', '╲', '/', '\\', '~', '-'];
    for &y in strays.iter() {
        if hash(y, 9, s) < 0.75 {
            let idx = ((hash(y, 8, s) * 6.0) as usize).min(5);
            let c = sc[idx];
            let mirror = match c {
                '╱' => '╲',
                '╲' => '╱',
                '/' => '\\',
                '\\' => '/',
                other => other,
            };
            let a = a_y(y) - 1;
            let b = b_y(y) + 1;
            g.put_char(y, a, c);
            g.put_char(y, b, mirror);
            if hash(y, 10, s) < 0.4 {
                g.put_char(y, a - 1, '-');
                g.put_char(y, b + 1, '-');
            }
        }
    }

    // Bangs.
    for x in 10..=34 {
        g.put_char(5, x, hair_char(x, 5));
    }
    for gi in 0..9 {
        let len = 1 + (hash(gi, 5, s2) * 2.0) as i32;
        for k in 0..3 {
            let x = 10 + gi * 3 + k;
            if x > 34 {
                continue;
            }
            for y in 6..=(5 + len) {
                let c = if y == 5 + len { '▼' } else { hair_char(x, y) };
                g.put_char(y, x, c);
            }
        }
    }
    g.put(6, 21, "███");
    g.put(7, 21, "▀█▀");
    g.put(8, 22, "▼");
    for y in 8..=12 {
        let c = if y == 12 { '▼' } else { '█' };
        g.put_char(y, 11, c);
        g.put_char(y, 33, c);
    }
    for y in 6..=15 {
        g.put_char(y, 10, '▌');
        g.put_char(y, 34, '▐');
    }
    g.put(4, 15, "╳");
    g.put(4, 17, "╳");

    // Moods.
    let mut brow_l = "╶─────╴";
    let mut brow_r = "╶─────╴";
    let mut brow_ry = 8;
    let mut blush = '░';
    let mut m1 = "       ";
    let mut m2 = " ╰───╯ ";
    let mut ir = '◉';
    let mut look = 0i32;
    let mut blink = false;
    match mood {
        Mood::Calm => {
            blink = n % 20 == 0;
            if n % 36 >= 22 && n % 36 < 26 {
                look = if n % 72 < 36 { -1 } else { 1 };
            }
        }
        Mood::Talk => {
            let open = n % 2 == 0;
            ir = if n % 4 < 2 { '◉' } else { '◈' };
            blush = '▒';
            if open {
                m1 = " ╭───╮ ";
                m2 = " ╰─▾─╯ ";
            } else {
                m2 = " ───── ";
            }
        }
        Mood::Alarm => {
            brow_l = "╲▂▂▂▂▂▂";
            brow_r = "▂▂▂▂▂▂╱";
            ir = '·';
            blush = '▓';
            m2 = "╱╲╱╲╱╲╱";
        }
        Mood::Think => {
            look = 1;
            brow_ry = 7;
            m2 = "   o   ";
        }
    }

    // Eyes: 5 rows, 7 characters wide.
    let eye = |r: i32, left: bool| -> String {
        if r == 0 {
            return (if left { "◢██████" } else { "██████◣" }).to_string();
        }
        if r == 4 {
            return " ▀▀▀▀▀ ".to_string();
        }
        if blink {
            return (if r == 1 { "███████" } else { "       " }).to_string();
        }
        let ri = match r {
            1 => "▓▓▓".to_string(),
            2 => format!("▓{}▒", ir),
            _ => "░▒░".to_string(),
        };
        if look == 0 {
            format!("▌ {} ▐", ri)
        } else if look < 0 {
            format!("▌{}  ▐", ri)
        } else {
            format!("▌  {}▐", ri)
        }
    };
    g.put(8, 12, brow_l);
    g.put(brow_ry, 26, brow_r);
    for r in 0..5 {
        g.put(9 + r, 12, &eye(r, true));
        g.put(9 + r, 26, &eye(r, false));
    }

    // Nose, blush, mouth.
    g.put(14, 22, "▾");
    let b6: String = std::iter::repeat(blush).take(6).collect();
    let b4: String = std::iter::repeat(blush).take(4).collect();
    g.put(14, 12, &b6);
    g.put(14, 27, &b6);
    g.put(15, 13, &b4);
    g.put(15, 28, &b4);
    g.put(16, 19, m1);
    g.put(17, 19, m2);

    // Face oval, chin, neck.
    g.put(16, 11, "╲");
    g.put(16, 33, "╱");
    g.put(17, 12, "╲");
    g.put(17, 32, "╱");
    g.put(18, 13, "╲");
    g.put(18, 31, "╱");
    g.put(19, 14, "╰");
    g.put(19, 15, &"▁".repeat(15));
    g.put(19, 30, "╯");
    g.put(20, 19, "║");
    g.put(20, 25, "║");

    // Headphones, shoulders, clothes.
    g.put(21, 13, "▐██▌");
    g.put(21, 28, "▐██▌");
    g.put(21, 17, &format!("╲{}╱", "▁".repeat(9)));
    g.put(22, 6, &"▄".repeat(11));
    g.put(22, 17, "▀▀▀╲▁▁▁╱▀▀▀");
    g.put(22, 28, &"▄".repeat(11));
    for x in 4..=40 {
        let c = if hash(x, 23, 3) < 0.3 { '▓' } else { '█' };
        g.put_char(23, x, c);
    }
    g.put(23, 21, "╲▾╱");

    // Thought bubbles.
    if mood == Mood::Think {
        let d = n % 4;
        if d > 0 {
            g.put(2, 36, "·");
        }
        if d > 1 {
            g.put(1, 39, "o");
        }
        if d > 2 {
            g.put(0, 42, "O");
        }
    }

    // Alarm glitch: shifted rows and random noise characters.
    let mut rows = g.cells;
    if mood == Mood::Alarm {
        for row in rows.iter_mut() {
            if rng.chance(0.2) {
                let k = (rng.next_u32() % 5) as i32 - 2;
                if k > 0 {
                    let k = k as usize;
                    row.rotate_right(k);
                    for c in row.iter_mut().take(k) {
                        *c = ' ';
                    }
                } else if k < 0 {
                    let k = (-k) as usize;
                    row.rotate_left(k);
                    let len = row.len();
                    for c in row.iter_mut().skip(len - k) {
                        *c = ' ';
                    }
                }
            }
            if rng.chance(0.25) {
                let i = (rng.next_u32() as usize) % W;
                row[i] = GLITCH[(rng.next_u32() as usize) % GLITCH.len()];
            }
        }
    }

    rows.into_iter()
        .map(|r| r.into_iter().collect::<String>())
        .collect()
}
