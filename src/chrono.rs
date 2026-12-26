use crate::storage;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const ACTIVITIES: &[&str] = &[
    "Chasse au trésor",
    "Farm Zone",
    "Songes",
    "Forgemagie",
    "Quêtes / Almanax",
    "HDV / Craft",
    "Autre",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KamasInputMode {
    QuickGains,
    BalanceDelta,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChronoSessionRecord {
    pub id: u64,
    pub timestamp_secs: u64,
    pub activity: String,
    pub duration_secs: u64,
    pub net_kamas: i64,
    pub gross_kamas: i64,
    pub costs_kamas: i64,
    pub hunts_completed: u32,
    pub note: String,
}

impl ChronoSessionRecord {
    pub fn kamas_per_hour(&self) -> f64 {
        if self.duration_secs == 0 {
            return 0.0;
        }
        (self.net_kamas as f64) * 3600.0 / (self.duration_secs as f64)
    }
}

pub struct ChronoTracker {
    pub running: bool,
    pub accumulated: Duration,
    pub started_at: Option<Instant>,
    pub activity_idx: usize,
    pub mode: KamasInputMode,
    // Balance mode
    pub start_kamas_input: String,
    pub end_kamas_input: String,
    // Quick gains mode
    pub quick_gross_kamas: i64,
    pub quick_add_input: String,
    // Costs
    pub costs_kamas: i64,
    pub costs_input: String,
    // Hunts
    pub hunts_completed: u32,
    pub note: String,
    // Saved history
    pub history: Vec<ChronoSessionRecord>,
}

impl ChronoTracker {
    pub fn load() -> Self {
        let history = load_sessions();
        Self {
            running: false,
            accumulated: Duration::ZERO,
            started_at: None,
            activity_idx: 0,
            mode: KamasInputMode::QuickGains,
            start_kamas_input: String::new(),
            end_kamas_input: String::new(),
            quick_gross_kamas: 0,
            quick_add_input: String::new(),
            costs_kamas: 0,
            costs_input: String::new(),
            hunts_completed: 0,
            note: String::new(),
            history,
        }
    }

    pub fn elapsed(&self) -> Duration {
        let mut total = self.accumulated;
        if self.running {
            if let Some(start) = self.started_at {
                total += start.elapsed();
            }
        }
        total
    }

    pub fn toggle_run(&mut self) {
        if self.running {
            if let Some(start) = self.started_at.take() {
                self.accumulated += start.elapsed();
            }
            self.running = false;
        } else {
            self.started_at = Some(Instant::now());
            self.running = true;
        }
    }

    pub fn ensure_started(&mut self) {
        if !self.running {
            self.toggle_run();
        }
    }

    pub fn reset_current(&mut self) {
        self.running = false;
        self.accumulated = Duration::ZERO;
        self.started_at = None;
        self.quick_gross_kamas = 0;
        self.quick_add_input.clear();
        self.costs_kamas = 0;
        self.costs_input.clear();
        self.start_kamas_input.clear();
        self.end_kamas_input.clear();
        self.hunts_completed = 0;
        self.note.clear();
    }

    pub fn gross_kamas(&self) -> i64 {
        match self.mode {
            KamasInputMode::QuickGains => self.quick_gross_kamas,
            KamasInputMode::BalanceDelta => {
                let start = parse_kamas(&self.start_kamas_input).unwrap_or(0);
                let end = parse_kamas(&self.end_kamas_input).unwrap_or(start);
                end - start
            }
        }
    }

    pub fn net_kamas(&self) -> i64 {
        self.gross_kamas() - self.costs_kamas
    }

    pub fn kamas_per_hour(&self) -> f64 {
        let secs = self.elapsed().as_secs_f64();
        if secs < 1.0 {
            return 0.0;
        }
        (self.net_kamas() as f64) * 3600.0 / secs
    }

    pub fn hunts_per_hour(&self) -> f64 {
        let secs = self.elapsed().as_secs_f64();
        if secs < 1.0 || self.hunts_completed == 0 {
            return 0.0;
        }
        (self.hunts_completed as f64) * 3600.0 / secs
    }

    pub fn kamas_per_hunt(&self) -> f64 {
        if self.hunts_completed == 0 {
            return 0.0;
        }
        (self.net_kamas() as f64) / (self.hunts_completed as f64)
    }

    pub fn activity_name(&self) -> &'static str {
        ACTIVITIES.get(self.activity_idx).copied().unwrap_or("Autre")
    }

    pub fn save_current_session(&mut self) -> Option<ChronoSessionRecord> {
        let duration_secs = self.elapsed().as_secs();
        if duration_secs == 0 && self.net_kamas() == 0 && self.hunts_completed == 0 {
            return None;
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let rec = ChronoSessionRecord {
            id: now,
            timestamp_secs: now,
            activity: self.activity_name().to_string(),
            duration_secs: duration_secs.max(1),
            net_kamas: self.net_kamas(),
            gross_kamas: self.gross_kamas(),
            costs_kamas: self.costs_kamas,
            hunts_completed: self.hunts_completed,
            note: self.note.trim().to_string(),
        };
        self.history.insert(0, rec.clone());
        save_sessions(&self.history);
        self.reset_current();
        Some(rec)
    }

    pub fn delete_session(&mut self, id: u64) {
        self.history.retain(|s| s.id != id);
        save_sessions(&self.history);
    }

    /// Returns leaderboard of activities sorted by weighted average net kamas/hour.
    pub fn activity_leaderboard(&self) -> Vec<(String, f64, u64, usize)> {
        let mut agg: HashMap<String, (i64, u64, usize)> = HashMap::new();
        for s in &self.history {
            let entry = agg.entry(s.activity.clone()).or_insert((0, 0, 0));
            entry.0 += s.net_kamas;
            entry.1 += s.duration_secs;
            entry.2 += 1;
        }
        let mut rows: Vec<(String, f64, u64, usize)> = agg
            .into_iter()
            .map(|(act, (net, secs, count))| {
                let kph = if secs > 0 {
                    (net as f64) * 3600.0 / (secs as f64)
                } else {
                    0.0
                };
                (act, kph, secs, count)
            })
            .collect();
        rows.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        rows
    }
}

/// Parses Dofus-friendly kamas strings:
/// `"150000"`, `"150 000"`, `"150kk"`, `"150k"`, `"1.5m"`, `"1,2M"`.
pub fn parse_kamas(input: &str) -> Option<i64> {
    let cleaned = input
        .trim()
        .to_lowercase()
        .replace(' ', "")
        .replace('\u{a0}', "")
        .replace('_', "");
    if cleaned.is_empty() {
        return None;
    }

    let (num_part, multiplier) = if let Some(s) = cleaned.strip_suffix("mk") {
        (s, 1_000_000.0)
    } else if let Some(s) = cleaned.strip_suffix('m') {
        (s, 1_000_000.0)
    } else if let Some(s) = cleaned.strip_suffix("kk") {
        (s, 1_000.0)
    } else if let Some(s) = cleaned.strip_suffix('k') {
        (s, 1_000.0)
    } else {
        (cleaned.as_str(), 1.0)
    };

    let normalized = num_part.replace(',', ".");
    let val: f64 = normalized.parse().ok()?;
    Some((val * multiplier).round() as i64)
}

pub fn format_kamas(amount: i64) -> String {
    let neg = amount < 0;
    let abs = amount.unsigned_abs();
    let s = abs.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3 + 3);
    if neg {
        out.push('-');
    }
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(' ');
        }
        out.push(ch);
    }
    out.push_str(" k");
    out
}

pub fn format_kamas_short(amount: f64) -> String {
    let neg = if amount < 0.0 { "-" } else { "" };
    let abs = amount.abs();
    if abs >= 1_000_000.0 {
        format!("{}{:.2} M/h", neg, abs / 1_000_000.0)
    } else if abs >= 1_000.0 {
        format!("{}{:.0} kk/h", neg, abs / 1_000.0)
    } else {
        format!("{}{:.0} k/h", neg, abs)
    }
}

pub fn format_duration(d: Duration) -> String {
    let total = d.as_secs();
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    format!("{:02}:{:02}:{:02}", h, m, s)
}

fn load_sessions() -> Vec<ChronoSessionRecord> {
    let path = storage::sessions_path();
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_sessions(sessions: &[ChronoSessionRecord]) {
    let path = storage::sessions_path();
    if let Ok(json) = serde_json::to_string_pretty(sessions) {
        let _ = fs::write(path, json);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_kamas_variants() {
        assert_eq!(parse_kamas("150000"), Some(150_000));
        assert_eq!(parse_kamas("150 000"), Some(150_000));
        assert_eq!(parse_kamas("150kk"), Some(150_000));
        assert_eq!(parse_kamas("150k"), Some(150_000));
        assert_eq!(parse_kamas("1.5m"), Some(1_500_000));
        assert_eq!(parse_kamas("2,25M"), Some(2_250_000));
        assert_eq!(parse_kamas(""), None);
    }

    #[test]
    fn test_format_kamas() {
        assert_eq!(format_kamas(1_250_000), "1 250 000 k");
        assert_eq!(format_kamas(-45_000), "-45 000 k");
        assert_eq!(format_kamas_short(1_450_000.0), "1.45 M/h");
        assert_eq!(format_kamas_short(320_000.0), "320 kk/h");
    }

    #[test]
    fn test_chrono_kamas_per_hour() {
        let mut t = ChronoTracker::load();
        t.accumulated = Duration::from_secs(1800); // 30 minutes
        t.quick_gross_kamas = 500_000;
        t.costs_kamas = 50_000;
        t.hunts_completed = 6;
        assert_eq!(t.net_kamas(), 450_000);
        assert!((t.kamas_per_hour() - 900_000.0).abs() < 1.0);
        assert!((t.hunts_per_hour() - 12.0).abs() < 0.01);
        assert!((t.kamas_per_hunt() - 75_000.0).abs() < 0.01);
    }
}
