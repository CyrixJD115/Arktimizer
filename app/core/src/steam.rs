//! Steam: read the game's current launch options (read-only), build a new launch-options line, start the game.
//!
//! Arktimizer never writes Steam's localconfig.vdf: Steam keeps it in memory and overwrites it while running.
//! The user pastes the line Arktimizer builds into Properties -> General -> Launch Options.

use anyhow::{Context, Result};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

use crate::game::APP_ID;

#[derive(Debug, Clone, PartialEq)]
pub enum Vdf {
    Str(String),
    Obj(Vec<(String, Vdf)>),
}

impl Vdf {
    pub fn get(&self, key: &str) -> Option<&Vdf> {
        match self {
            Vdf::Obj(items) => items.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v),
            Vdf::Str(_) => None,
        }
    }
    pub fn path(&self, keys: &[&str]) -> Option<&Vdf> {
        keys.iter().try_fold(self, |v, k| v.get(k))
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Vdf::Str(s) => Some(s),
            Vdf::Obj(_) => None,
        }
    }
}

/// Parse Valve's text KeyValues format.
pub fn parse_vdf(text: &str) -> Option<Vdf> {
    let mut toks = Tokens { s: text.as_bytes(), i: 0 };
    let mut items = Vec::new();
    while let Some(k) = toks.next() {
        let Tok::Str(k) = k else { return None };
        items.push((k, parse_value(&mut toks)?));
    }
    Some(Vdf::Obj(items))
}

fn parse_value(t: &mut Tokens) -> Option<Vdf> {
    match t.next()? {
        Tok::Str(s) => Some(Vdf::Str(s)),
        Tok::Open => {
            let mut items = Vec::new();
            loop {
                match t.next()? {
                    Tok::Close => return Some(Vdf::Obj(items)),
                    Tok::Str(k) => items.push((k, parse_value(t)?)),
                    Tok::Open => return None,
                }
            }
        }
        Tok::Close => None,
    }
}

enum Tok {
    Str(String),
    Open,
    Close,
}

struct Tokens<'a> {
    s: &'a [u8],
    i: usize,
}

impl Tokens<'_> {
    fn next(&mut self) -> Option<Tok> {
        loop {
            while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() {
                self.i += 1;
            }
            if self.s[self.i..].starts_with(b"//") {
                while self.i < self.s.len() && self.s[self.i] != b'\n' {
                    self.i += 1;
                }
                continue;
            }
            break;
        }
        let c = *self.s.get(self.i)?;
        self.i += 1;
        match c {
            b'{' => Some(Tok::Open),
            b'}' => Some(Tok::Close),
            b'"' => {
                let mut out = Vec::new();
                while let Some(&c) = self.s.get(self.i) {
                    self.i += 1;
                    match c {
                        b'"' => break,
                        b'\\' => {
                            let e = *self.s.get(self.i)?;
                            self.i += 1;
                            out.push(match e {
                                b'n' => b'\n',
                                b't' => b'\t',
                                other => other,
                            });
                        }
                        _ => out.push(c),
                    }
                }
                Some(Tok::Str(String::from_utf8_lossy(&out).into_owned()))
            }
            _ => {
                let start = self.i - 1;
                while self.i < self.s.len() && !self.s[self.i].is_ascii_whitespace() && !matches!(self.s[self.i], b'{' | b'}' | b'"') {
                    self.i += 1;
                }
                Some(Tok::Str(String::from_utf8_lossy(&self.s[start..self.i]).into_owned()))
            }
        }
    }
}

fn steam_roots() -> Vec<PathBuf> {
    crate::util::steam_roots()
        .into_iter()
    .filter(|p| p.join("userdata").is_dir())
    .collect()
}

/// ASA launch options for every Steam account on this machine that has played it: `(account id, options)`.
pub fn launch_options() -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for root in steam_roots() {
        let Ok(rd) = fs::read_dir(root.join("userdata")) else { continue };
        for e in rd.flatten() {
            let cfg = e.path().join("config/localconfig.vdf");
            let Ok(text) = fs::read_to_string(&cfg) else { continue };
            let Some(v) = parse_vdf(&text) else { continue };
            let app = v
                .path(&["UserLocalConfigStore", "Software", "Valve", "Steam", "apps", APP_ID])
                .or_else(|| v.path(&["UserLocalConfigStore", "Software", "valve", "Steam", "apps", APP_ID]));
            if let Some(app) = app {
                let opts = app.get("LaunchOptions").and_then(Vdf::as_str).unwrap_or("").to_string();
                let id = e.file_name().to_string_lossy().to_string();
                if !out.iter().any(|(i, _)| *i == id) {
                    out.push((id, opts));
                }
            }
        }
    }
    out
}

/// A launch-options line: `ENV=1 wrapper %command% -arg -arg2=x`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LaunchLine {
    pub env: Vec<(String, String)>,
    pub wrappers: Vec<String>,
    pub args: Vec<String>,
}

impl LaunchLine {
    /// Best-effort split of an existing line. Text without `%command%` is treated as game arguments.
    pub fn parse(line: &str) -> Self {
        let words = shell_words(line);
        let mut l = LaunchLine::default();
        let cmd_pos = words.iter().position(|w| w == "%command%");
        let (pre, post) = match cmd_pos {
            Some(p) => (&words[..p], &words[p + 1..]),
            None => (&words[..0], &words[..]),
        };
        for w in pre {
            match w.split_once('=') {
                Some((k, v)) if !k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') => {
                    l.env.push((k.to_string(), v.to_string()))
                }
                _ => l.wrappers.push(w.clone()),
            }
        }
        l.args = post.to_vec();
        l
    }

    pub fn set_env(&mut self, k: &str, v: Option<&str>) {
        self.env.retain(|(ek, _)| ek != k);
        if let Some(v) = v {
            self.env.push((k.to_string(), v.to_string()));
        }
    }

    pub fn env_value(&self, k: &str) -> Option<&str> {
        self.env.iter().find(|(ek, _)| ek == k).map(|(_, v)| v.as_str())
    }

    pub fn has_wrapper(&self, w: &str) -> bool {
        self.wrappers.iter().any(|x| x == w)
    }

    pub fn set_wrapper(&mut self, w: &str, on: bool) {
        self.wrappers.retain(|x| x != w);
        if on {
            self.wrappers.push(w.to_string());
        }
    }

    /// Argument name as the catalog spells it: `-ResX=` for `-ResX=1920`, `-nosplash` for `-nosplash`.
    fn arg_name(a: &str) -> String {
        match a.split_once('=') {
            Some((n, _)) => format!("{n}="),
            None => a.to_string(),
        }
    }

    pub fn arg_value(&self, name: &str) -> Option<String> {
        self.args.iter().find(|a| Self::arg_name(a).eq_ignore_ascii_case(name)).map(|a| match a.split_once('=') {
            Some((_, v)) => v.trim_matches('"').to_string(),
            None => String::new(),
        })
    }

    pub fn set_arg(&mut self, name: &str, value: Option<&str>) {
        self.args.retain(|a| !Self::arg_name(a).eq_ignore_ascii_case(name));
        if let Some(v) = value {
            if name.ends_with('=') {
                let v = if v.contains(' ') { format!("\"{v}\"") } else { v.to_string() };
                self.args.push(format!("{name}{v}"));
            } else {
                self.args.push(name.to_string());
            }
        }
    }

    pub fn render(&self) -> String {
        let mut parts: Vec<String> = self.env.iter().map(|(k, v)| format!("{k}={}", quote(v))).collect();
        parts.extend(self.wrappers.iter().cloned());
        parts.push("%command%".into());
        parts.extend(self.args.iter().cloned());
        parts.join(" ")
    }
}

fn quote(v: &str) -> String {
    if v.is_empty() || v.chars().any(|c| c.is_whitespace() || c == '"' || c == '\'') {
        format!("\"{}\"", v.replace('"', "\\\""))
    } else {
        v.to_string()
    }
}

/// Split on whitespace, keeping quoted parts together (quotes kept for `-ExecCmds="a, b"`).
fn shell_words(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    for c in s.chars() {
        match (quote, c) {
            (None, c) if c.is_whitespace() => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            (None, '"' | '\'') => {
                quote = Some(c);
                cur.push(c);
            }
            (Some(q), c) if c == q => {
                quote = None;
                cur.push(c);
            }
            (_, c) => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    // Env values: strip their quotes (`K="a b"` -> `K=a b`) so render can re-quote consistently.
    out.into_iter()
        .map(|w| match w.split_once('=') {
            Some((k, v)) if !k.starts_with('-') && v.len() >= 2 && v.starts_with('"') && v.ends_with('"') => {
                format!("{k}={}", &v[1..v.len() - 1])
            }
            _ => w,
        })
        .collect()
}

/// Ask Steam to start ARK (with the launch options set in Steam).
pub fn launch_game() -> Result<()> {
    let url = format!("steam://rungameid/{APP_ID}");
    if cfg!(windows) {
        Command::new("cmd").args(["/C", "start", "", &url]).spawn().context("starting Steam")?;
        return Ok(());
    }
    let r = Command::new("steam").arg(&url).spawn();
    if r.is_err() {
        Command::new("xdg-open").arg(&url).spawn().context("starting Steam (neither `steam` nor `xdg-open` worked)")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_launch_options_from_localconfig() {
        let text = r#""UserLocalConfigStore"
{
	"Software" { "Valve" { "Steam" { "apps" {
		"2399830" { "LastPlayed" "1" "LaunchOptions" "PROTON_ENABLE_NVAPI=1 gamemoderun %command% -nosplash -ExecCmds=\"t.MaxFPS 60\"" }
		"10" { "x" "y" }
	} } } }
}"#;
        let v = parse_vdf(text).unwrap();
        let o = v.path(&["UserLocalConfigStore", "Software", "Valve", "Steam", "apps", "2399830", "LaunchOptions"]).unwrap();
        let line = LaunchLine::parse(o.as_str().unwrap());
        assert_eq!(line.env_value("PROTON_ENABLE_NVAPI"), Some("1"));
        assert!(line.has_wrapper("gamemoderun"));
        assert_eq!(line.arg_value("-ExecCmds="), Some("t.MaxFPS 60".into()));
        assert_eq!(line.arg_value("-nosplash"), Some(String::new()));
    }

    #[test]
    fn builds_and_round_trips() {
        let mut l = LaunchLine::default();
        l.set_env("PROTON_USE_NTSYNC", Some("1"));
        l.set_env("DXVK_NVAPI_SET_NGX_DEBUG_OPTIONS", Some("DLSSIndicator=1024,DLSSGIndicator=2"));
        l.set_wrapper("gamemoderun", true);
        l.set_arg("-nosplash", Some(""));
        l.set_arg("-ExecCmds=", Some("r.VolumetricCloud.ViewRaySampleMaxCount 256, t.MaxFPS 60"));
        let s = l.render();
        assert_eq!(
            s,
            "PROTON_USE_NTSYNC=1 DXVK_NVAPI_SET_NGX_DEBUG_OPTIONS=DLSSIndicator=1024,DLSSGIndicator=2 gamemoderun %command% -nosplash -ExecCmds=\"r.VolumetricCloud.ViewRaySampleMaxCount 256, t.MaxFPS 60\""
        );
        assert_eq!(LaunchLine::parse(&s), l);
        l.set_arg("-nosplash", None);
        assert!(!l.render().contains("nosplash"));
    }
}
