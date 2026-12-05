//! Line-preserving Unreal ini editor. Everything Arktimizer does not touch is written back byte-for-byte
//! (comments, `;METADATA` line, other sections, line endings, encoding).

use anyhow::{Context, Result, bail};
use std::fs;
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Encoding {
    Utf8,
    Utf8Bom,
    Utf16LeBom,
}

#[derive(Clone, Debug)]
pub struct IniDoc {
    lines: Vec<String>,
    crlf: bool,
    trailing_newline: bool,
    encoding: Encoding,
}

fn header_name(line: &str) -> Option<&str> {
    let t = line.trim();
    (t.starts_with('[') && t.ends_with(']') && t.len() >= 2).then(|| &t[1..t.len() - 1])
}

fn parse_kv(line: &str) -> Option<(&str, &str)> {
    let t = line.trim();
    if t.is_empty() || t.starts_with(';') || t.starts_with('#') || t.starts_with('[') {
        return None;
    }
    t.split_once('=').map(|(k, v)| (k.trim(), v.trim()))
}

impl IniDoc {
    pub fn empty() -> Self {
        Self { lines: Vec::new(), crlf: true, trailing_newline: true, encoding: Encoding::Utf8 }
    }

    pub fn read(path: &Path) -> Result<Self> {
        let bytes = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
        Self::parse_bytes(&bytes).with_context(|| format!("parsing {}", path.display()))
    }

    pub fn parse_bytes(b: &[u8]) -> Result<Self> {
        let (text, encoding) = if let Some(rest) = b.strip_prefix(&[0xFF, 0xFE]) {
            if rest.len() % 2 != 0 {
                bail!("odd byte count in UTF-16 file");
            }
            let units: Vec<u16> = rest.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
            (String::from_utf16(&units).context("invalid UTF-16")?, Encoding::Utf16LeBom)
        } else if let Some(rest) = b.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
            (String::from_utf8(rest.to_vec()).context("invalid UTF-8")?, Encoding::Utf8Bom)
        } else {
            (String::from_utf8(b.to_vec()).context("not valid UTF-8; refusing to edit")?, Encoding::Utf8)
        };
        let crlf = text.contains("\r\n") || text.is_empty();
        let trailing_newline = text.ends_with('\n') || text.is_empty();
        let mut lines: Vec<String> = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l).to_string()).collect();
        if text.ends_with('\n') || text.is_empty() {
            lines.pop();
        }
        Ok(Self { lines, crlf, trailing_newline, encoding })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let nl = if self.crlf { "\r\n" } else { "\n" };
        let mut text = self.lines.join(nl);
        if self.trailing_newline && !self.lines.is_empty() {
            text.push_str(nl);
        }
        match self.encoding {
            Encoding::Utf8 => text.into_bytes(),
            Encoding::Utf8Bom => [&[0xEF, 0xBB, 0xBF][..], text.as_bytes()].concat(),
            Encoding::Utf16LeBom => {
                let mut out = vec![0xFF, 0xFE];
                for u in text.encode_utf16() {
                    out.extend_from_slice(&u.to_le_bytes());
                }
                out
            }
        }
    }

    /// (header line index, end exclusive) of the first section with this name.
    fn section_range(&self, section: &str) -> Option<(usize, usize)> {
        let start = self.lines.iter().position(|l| header_name(l).is_some_and(|n| n.eq_ignore_ascii_case(section)))?;
        let end = self.lines[start + 1..]
            .iter()
            .position(|l| header_name(l).is_some())
            .map_or(self.lines.len(), |p| start + 1 + p);
        Some((start, end))
    }

    pub fn has_section(&self, section: &str) -> bool {
        self.section_range(section).is_some()
    }

    pub fn section_entries(&self, section: &str) -> Vec<(String, String)> {
        let Some((s, e)) = self.section_range(section) else { return Vec::new() };
        self.lines[s + 1..e].iter().filter_map(|l| parse_kv(l)).map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    pub fn get(&self, section: &str, key: &str) -> Option<String> {
        self.section_entries(section).into_iter().rev().find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v)
    }

    /// Set `key=value`, replacing the first occurrence and dropping duplicates; creates the section if missing.
    pub fn set(&mut self, section: &str, key: &str, value: &str) {
        let line = format!("{key}={value}");
        let Some((s, e)) = self.section_range(section) else {
            self.create_section(section);
            self.lines.push(line);
            return;
        };
        let matches: Vec<usize> = (s + 1..e)
            .filter(|&i| parse_kv(&self.lines[i]).is_some_and(|(k, _)| k.eq_ignore_ascii_case(key)))
            .collect();
        if let Some((&first, rest)) = matches.split_first() {
            self.lines[first] = line;
            for &i in rest.iter().rev() {
                self.lines.remove(i);
            }
        } else {
            let mut pos = e;
            while pos > s + 1 && self.lines[pos - 1].trim().is_empty() {
                pos -= 1;
            }
            self.lines.insert(pos, line);
        }
    }

    pub fn remove(&mut self, section: &str, key: &str) -> bool {
        let Some((s, e)) = self.section_range(section) else { return false };
        let matches: Vec<usize> = (s + 1..e)
            .filter(|&i| parse_kv(&self.lines[i]).is_some_and(|(k, _)| k.eq_ignore_ascii_case(key)))
            .collect();
        for &i in matches.iter().rev() {
            self.lines.remove(i);
        }
        !matches.is_empty()
    }

    /// Append an empty section at the end of the file. Returns true if a blank separator line was added before it.
    pub fn create_section(&mut self, section: &str) -> bool {
        let sep = self.lines.last().is_some_and(|l| !l.trim().is_empty());
        if sep {
            self.lines.push(String::new());
        }
        self.lines.push(format!("[{section}]"));
        sep
    }

    /// Remove the section header (and its blank lines) if it holds no keys or comments any more.
    /// `drop_separator`: also remove the blank line before it (one that `create_section` added).
    pub fn remove_section_if_empty(&mut self, section: &str, drop_separator: bool) {
        let Some((s, e)) = self.section_range(section) else { return };
        if self.lines[s + 1..e].iter().any(|l| !l.trim().is_empty()) {
            return;
        }
        self.lines.drain(s..e);
        if drop_separator && s > 0 && self.lines[s - 1].trim().is_empty() {
            self.lines.remove(s - 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = ";METADATA=(Diff=true)\r\n[Core.System]\r\nPaths=../a\r\n\r\n[OnlineSubsystemSteam]\r\nbEnabled=True\r\n";

    #[test]
    fn round_trip_is_byte_identical() {
        let d = IniDoc::parse_bytes(SAMPLE.as_bytes()).unwrap();
        assert_eq!(d.to_bytes(), SAMPLE.as_bytes());
    }

    #[test]
    fn set_creates_section_and_revert_restores_bytes() {
        let mut d = IniDoc::parse_bytes(SAMPLE.as_bytes()).unwrap();
        d.set("SystemSettings", "r.A", "1");
        d.set("SystemSettings", "r.B", "2");
        let s = String::from_utf8(d.to_bytes()).unwrap();
        assert!(s.ends_with("bEnabled=True\r\n\r\n[SystemSettings]\r\nr.A=1\r\nr.B=2\r\n"));
        assert!(d.remove("SystemSettings", "r.a"));
        assert!(d.remove("SystemSettings", "R.B"));
        d.remove_section_if_empty("SystemSettings", true);
        assert_eq!(d.to_bytes(), SAMPLE.as_bytes());
    }

    #[test]
    fn set_replaces_existing_and_dedupes() {
        let mut d = IniDoc::parse_bytes(b"[SystemSettings]\nr.A=1\nr.B=5\nr.a=3\n\n[X]\nk=v\n").unwrap();
        d.set("SystemSettings", "r.A", "9");
        assert_eq!(String::from_utf8(d.to_bytes()).unwrap(), "[SystemSettings]\nr.A=9\nr.B=5\n\n[X]\nk=v\n");
        d.set("SystemSettings", "r.C", "7");
        assert_eq!(String::from_utf8(d.to_bytes()).unwrap(), "[SystemSettings]\nr.A=9\nr.B=5\nr.C=7\n\n[X]\nk=v\n");
    }

    #[test]
    fn trailing_blank_line_survives_create_and_remove() {
        let orig = "[A]\r\nk=v\r\n\r\n";
        let mut d = IniDoc::parse_bytes(orig.as_bytes()).unwrap();
        assert!(!d.create_section("S"));
        d.remove_section_if_empty("S", false);
        assert_eq!(d.to_bytes(), orig.as_bytes());
    }

    #[test]
    fn utf16_round_trip() {
        let mut b = vec![0xFF, 0xFE];
        for u in "[S]\r\nk=v\r\n".encode_utf16() {
            b.extend_from_slice(&u.to_le_bytes());
        }
        let d = IniDoc::parse_bytes(&b).unwrap();
        assert_eq!(d.get("S", "K").as_deref(), Some("v"));
        assert_eq!(d.to_bytes(), b);
    }
}
