//! English is the source language; the key is the English text itself.
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

use crate::config::Lang;
static LANGUAGE: AtomicU8 = AtomicU8::new(Lang::En as u8);

pub fn set_language(lang: Lang) { LANGUAGE.store(lang as u8, Ordering::Relaxed); }
pub fn polish() -> bool { LANGUAGE.load(Ordering::Relaxed) == Lang::Pl as u8 }
pub fn russian() -> bool { LANGUAGE.load(Ordering::Relaxed) == Lang::Ru as u8 }

fn ru() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| include_str!("ru.txt").lines().filter_map(|l| l.split_once(" = ")).collect())
}

fn table() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| include_str!("pl.txt").lines().filter_map(|l| l.split_once(" = ")).collect())
}

pub fn tr(en: &'static str) -> &'static str {
    if russian() {
        ru().get(en).copied().unwrap_or(en)
    } else if polish() {
        table().get(en).copied().unwrap_or(en)
    } else {
        en
    }
}
pub fn known(en: &str) -> bool {
    table().contains_key(en) && ru().contains_key(en)
}

/// `n` of something, with Polish plural forms: `plural(5, "app", "apps", ["aplikacja", "aplikacje", "aplikacji"])`.
pub fn plural(n: u64, one: &str, many: &str, pl: [&str; 3]) -> String {
    let word = if russian() {
        let words = match one {
            "window" => ["окно","окна","окон"],
            "agent waits for you" => ["агент ждёт ответа","агента ждут ответа","агентов ждут ответа"],
            "agent at work" => ["агент работает","агента работают","агентов работают"],
            "item" => ["элемент","элемента","элементов"],
            "character" => ["символ","символа","символов"],
            "day" => ["день","дня","дней"],
            "account with limits" => ["аккаунт с лимитами","аккаунта с лимитами","аккаунтов с лимитами"],
            "reset left to use" => ["сброс доступен","сброса доступны","сбросов доступны"],
            "file" => ["файл","файла","файлов"],
            _ => [one,many,many],
        };
        words[match (n % 100, n % 10) {
            (11..=14, _) => 2,
            (_, 1) => 0,
            (_, 2..=4) => 1,
            _ => 2,
        }]
    } else if polish() {
        match (n, n % 10, n % 100) {
            (1, ..) => pl[0],
            (_, 2..=4, t) if !(12..=14).contains(&t) => pl[1],
            _ => pl[2],
        }
    } else if n == 1 {
        one
    } else {
        many
    };
    format!("{n} {word}")
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const MONTHS_PL: [&str; 12] = ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"];
const MONTHS_PL_NOM: [&str; 12] = ["Styczeń", "Luty", "Marzec", "Kwiecień", "Maj", "Czerwiec", "Lipiec", "Sierpień", "Wrzesień", "Październik", "Listopad", "Grudzień"];
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const DAYS_PL: [&str; 7] = ["poniedziałek", "wtorek", "środa", "czwartek", "piątek", "sobota", "niedziela"];
const SHORT_PL: [&str; 7] = ["pon.", "wt.", "śr.", "czw.", "pt.", "sob.", "niedz."];

const MONTHS_RU: [&str; 12] = ["января","февраля","марта","апреля","мая","июня","июля","августа","сентября","октября","ноября","декабря"];
const MONTHS_RU_NOM: [&str; 12] = ["Январь","Февраль","Март","Апрель","Май","Июнь","Июль","Август","Сентябрь","Октябрь","Ноябрь","Декабрь"];
const DAYS_RU: [&str; 7] = ["понедельник","вторник","среда","четверг","пятница","суббота","воскресенье"];
const SHORT_RU: [&str; 7] = ["Пн","Вт","Ср","Чт","Пт","Сб","Вс"];

pub fn weekday(w: usize) -> &'static str {
    if polish() {
        DAYS_PL[w % 7]
    } else if russian() {
        DAYS_RU[w % 7]
    } else {
        DAYS[w % 7]
    }
}
pub fn weekday_short(w: usize) -> &'static str {
    if polish() {
        SHORT_PL[w % 7]
    } else if russian() {
        SHORT_RU[w % 7]
    } else {
        &DAYS[w % 7][..3]
    }
}
pub fn month(m: u8) -> &'static str {
    let i = (m.max(1) as usize - 1) % 12;
    if polish() {
        MONTHS_PL_NOM[i]
    } else if russian() {
        MONTHS_RU_NOM[i]
    } else {
        MONTHS[i]
    }
}
/// Polish names of days are written small, but not at the beginning of a line.
pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// `Thursday, December 24` / `czwartek, 24 grudnia`.
pub fn long_date(d: crate::date::Date) -> String {
    let i = (d.m.max(1) as usize - 1) % 12;
    if polish() {
        format!("{}, {} {}", weekday(d.weekday()), d.d, MONTHS_PL[i])
    } else if russian() {
        format!("{}, {} {}", weekday(d.weekday()), d.d, MONTHS_RU[i])
    } else {
        format!("{}, {} {}", weekday(d.weekday()), MONTHS[i], d.d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plurals_and_dates() {
        let p = ["plik", "pliki", "plików"];
        let f = |n| plural(n, "file", "files", p);
        assert_eq!((f(1), f(2)), ("1 file".into(), "2 files".into()));
        set_language(Lang::Pl);
        assert_eq!((0..7).map(|d| capital(weekday(d))).collect::<String>(), "PoniedziałekWtorekŚrodaCzwartekPiątekSobotaNiedziela");
        assert_eq!([f(1), f(3), f(5), f(12), f(22)], ["1 plik", "3 pliki", "5 plików", "12 plików", "22 pliki"].map(String::from));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "czwartek, 24 grudnia");
        set_language(Lang::Ru);
        assert_eq!([f(1), f(2), f(11), f(21), f(22)], ["1 файл","2 файла","11 файлов","21 файл","22 файла"].map(String::from));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "четверг, 24 декабря");
        assert_eq!(tr("Islands"), "Островки");
        set_language(Lang::En);
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "Thursday, December 24");
    }
}
