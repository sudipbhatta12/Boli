//! Only selected trigger keys and Escape enter the Linux input event stream.
use crate::history::atomic;
use std::{fs, path::Path};
pub const TRIGGERS: &[(&str, u16)] = &[
    ("Off", 0),
    ("Left Alt", 56),
    ("Right Alt", 100),
    ("Left Ctrl", 29),
    ("Right Ctrl", 97),
    ("F8", 66),
    ("F9", 67),
    ("F10", 68),
    ("F11", 87),
    ("F12", 88),
];
pub const LANGUAGES: &[(&str, u8)] = &[
    ("Auto", b'A'),
    ("नेपाली · Nepal", b'I'),
    ("English · US", b'E'),
    ("नेपाली + English", b'N'),
    ("नेपाली · Low memory", b'S'),
];
pub const LIMITS: &[usize] = &[10, 25, 50, 100, 0];
pub fn description(lang: u8) -> &'static str {
    LANGUAGES
        .iter()
        .find(|x| x.1 == lang)
        .unwrap_or(&LANGUAGES[0])
        .0
}
#[derive(Clone, Debug)]
pub struct Bindings(pub [usize; 4]);
impl Default for Bindings {
    fn default() -> Self {
        Self([1, 2, 0, 0])
    }
}
impl Bindings {
    pub fn load(root: &Path) -> Self {
        let v: Vec<_> = fs::read_to_string(root.join("shortcuts"))
            .unwrap_or_default()
            .split_whitespace()
            .filter_map(|x| x.parse::<usize>().ok().filter(|&j| j < TRIGGERS.len()))
            .collect();
        if v.len() != 4 || v[0] == 0 {
            Self::default()
        } else {
            Self(v.try_into().unwrap())
        }
    }
    pub fn set(&mut self, slot: usize, key: usize, root: &Path) -> bool {
        if key >= TRIGGERS.len() || slot >= 4 || slot == 0 && key == 0 {
            return false;
        }
        let mut map = self.clone();
        let old = map.0[slot];
        if key != 0 {
            if let Some(conflict) = map.0.iter().position(|x| *x == key) {
                if conflict == 0 && old == 0 {
                    return false;
                }
                map.0[conflict] = old;
            }
        }
        map.0[slot] = key;
        if atomic(
            &root.join("shortcuts"),
            &map.0
                .iter()
                .map(usize::to_string)
                .collect::<Vec<_>>()
                .join(" "),
        )
        .is_err()
        {
            return false;
        }
        *self = map;
        true
    }
    pub fn hint(&self) -> &'static str {
        if matches!((self.0[0], self.0[1]), (1, 2) | (2, 1)) {
            "Alt"
        } else {
            TRIGGERS[self.0[0]].0
        }
    }
    pub fn route(&self, k: u16, default: u8) -> u8 {
        match self.0.iter().position(|x| TRIGGERS[*x].1 == k) {
            Some(2) => b'I',
            Some(3) => b'E',
            _ => default,
        }
    }
    pub fn mask(&self) -> u128 {
        self.0
            .iter()
            .map(|x| TRIGGERS[*x].1)
            .filter(|v| *v != 0)
            .fold(2, |bits, k| bits | (1 << k))
    }
}
#[test]
fn routing() {
    let dir = std::env::temp_dir().join(format!("boli-bind-{}", crate::history::now()));
    fs::create_dir(&dir).unwrap();
    let mut b = Bindings::default();
    assert_eq!(b.hint(), "Alt");
    assert!(b.set(2, 2, &dir));
    assert_eq!(b.route(100, b'A'), b'I');
    assert_eq!(b.hint(), "Left Alt");
    assert!(b.set(3, 5, &dir));
    assert_eq!(b.route(66, b'A'), b'E');
    assert!(b.set(0, 6, &dir));
    assert_eq!(Bindings::load(&dir).hint(), "F9");
    assert_eq!(b.mask() & (1 << 56), 0);
    fs::remove_dir_all(dir).unwrap();
}
