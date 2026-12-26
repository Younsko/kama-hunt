use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

pub const MAX_CLUE_DISTANCE: i32 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Direction {
    North,
    South,
    East,
    West,
}

impl Direction {
    pub fn delta(self) -> (i32, i32) {
        match self {
            Direction::North => (0, -1),
            Direction::South => (0, 1),
            Direction::East => (1, 0),
            Direction::West => (-1, 0),
        }
    }

    pub fn api_name(self) -> &'static str {
        match self {
            Direction::North => "north",
            Direction::South => "south",
            Direction::East => "east",
            Direction::West => "west",
        }
    }

    pub fn label_fr(self) -> &'static str {
        match self {
            Direction::North => "Nord",
            Direction::South => "Sud",
            Direction::East => "Est",
            Direction::West => "Ouest",
        }
    }

    #[allow(dead_code)]
    pub fn arrow(self) -> &'static str {
        match self {
            Direction::North => "↑",
            Direction::South => "↓",
            Direction::East => "→",
            Direction::West => "←",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub struct Coord {
    pub x: i32,
    pub y: i32,
}

impl Coord {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn step(self, dir: Direction, distance: i32) -> Self {
        let (dx, dy) = dir.delta();
        Self {
            x: self.x + dx * distance,
            y: self.y + dy * distance,
        }
    }

    pub fn travel_command(self) -> String {
        format!("/travel {},{}", self.x, self.y)
    }

    pub fn display_bracket(self) -> String {
        format!("[{}, {}]", self.x, self.y)
    }
}

/// Parses coordinates from clipboard or free text:
/// `[4, -12]`, `4,-12`, `/travel 4,-12`, `/travel 4 -12`, `pos: -20 5`, etc.
pub fn parse_coords(input: &str) -> Option<Coord> {
    let mut nums: Vec<i32> = Vec::new();
    let mut current = String::new();
    let chars: Vec<char> = input.chars().collect();

    for (i, &c) in chars.iter().enumerate() {
        if c.is_ascii_digit() {
            current.push(c);
        } else if c == '-' && current.is_empty() {
            if let Some(&next) = chars.get(i + 1) {
                if next.is_ascii_digit() {
                    current.push(c);
                }
            }
        } else if !current.is_empty() {
            if let Ok(val) = current.parse::<i32>() {
                nums.push(val);
            }
            current.clear();
        }
    }
    if !current.is_empty() {
        if let Ok(val) = current.parse::<i32>() {
            nums.push(val);
        }
    }

    if nums.len() >= 2 && nums[0].abs() <= 200 && nums[1].abs() <= 200 {
        Some(Coord::new(nums[0], nums[1]))
    } else {
        None
    }
}

/// Accent-insensitive, lowercase normalization for fast French clue search.
pub fn normalize_fr(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars().flat_map(|ch| ch.to_lowercase()) {
        let mapped = match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
            'ç' => 'c',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ñ' => 'n',
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ý' | 'ÿ' => 'y',
            'œ' => {
                out.push_str("oe");
                continue;
            }
            'æ' => {
                out.push_str("ae");
                continue;
            }
            '\'' | '’' | '-' | '_' => ' ',
            other => other,
        };
        out.push(mapped);
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Returns a match score (higher is better) if `query` matches `candidate`.
pub fn fuzzy_score(query_norm: &str, candidate_norm: &str) -> Option<i32> {
    if query_norm.is_empty() {
        return Some(100);
    }
    if candidate_norm == query_norm {
        return Some(1000);
    }
    if candidate_norm.starts_with(query_norm) {
        return Some(850 - (candidate_norm.len() as i32 - query_norm.len() as i32).max(0));
    }
    if let Some(idx) = candidate_norm.find(query_norm) {
        let word_boundary_bonus = if idx == 0 || candidate_norm.as_bytes()[idx - 1] == b' ' {
            100
        } else {
            0
        };
        return Some(650 + word_boundary_bonus - idx as i32);
    }

    // Multi-word token match (every query token must appear in candidate)
    let tokens: Vec<&str> = query_norm.split_whitespace().collect();
    if tokens.len() > 1 && tokens.iter().all(|t| candidate_norm.contains(t)) {
        return Some(500);
    }

    // Subsequence fuzzy match
    let mut q_chars = query_norm.chars().peekable();
    let mut gaps = 0i32;
    for ch in candidate_norm.chars() {
        if let Some(&qc) = q_chars.peek() {
            if ch == qc {
                q_chars.next();
            } else {
                gaps += 1;
            }
        } else {
            break;
        }
    }
    if q_chars.peek().is_none() {
        Some((300 - gaps * 3).max(10))
    } else {
        None
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClueEntry {
    pub id: i32,
    pub name_fr: String,
    pub name_en: Option<String>,
    #[serde(skip)]
    pub normalized_fr: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserClueOverride {
    pub coord: Coord,
    pub clue_id: i32,
    pub clue_name_fr: String,
}

#[derive(Debug, Clone)]
pub struct SolverMatch {
    pub clue_id: i32,
    pub clue_name_fr: String,
    pub target: Coord,
    pub distance: i32,
    pub from_user_override: bool,
}

#[derive(Debug, Clone)]
pub struct HuntStep {
    pub from: Coord,
    pub direction: Direction,
    pub clue_label: String,
    pub to: Coord,
    pub distance: i32,
}

// --- DBI API Export JSON Schema (https://api.dofusbatteriesincluded.fr/treasure-solver/clues/export) ---

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DbiExportFile {
    #[serde(default)]
    pub version: String,
    #[serde(rename = "last-modification-date", default)]
    pub last_modification_date: String,
    #[serde(default)]
    pub clues: Vec<DbiExportClue>,
    #[serde(default)]
    pub maps: HashMap<String, DbiExportMap>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DbiExportClue {
    #[serde(rename = "clue-id")]
    pub clue_id: i32,
    #[serde(rename = "name-fr", default)]
    pub name_fr: String,
    #[serde(rename = "name-en", default)]
    pub name_en: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DbiExportMap {
    pub position: Coord,
    #[serde(default)]
    pub clues: Vec<i32>,
}

#[derive(Debug, Clone)]
pub struct ClueDatabase {
    pub clues: Vec<ClueEntry>,
    pub clue_by_id: HashMap<i32, usize>,
    /// Map (x, y) -> set of clue IDs present on any map at this coordinate
    pub clues_by_pos: HashMap<Coord, Vec<i32>>,
    /// User-added local overrides (coord, clue_id)
    pub user_overrides: Vec<UserClueOverride>,
    pub source_label: String,
    pub last_updated: String,
    pub total_map_records: usize,
}

const EMBEDDED_CLUES_JSON: &str = include_str!("../assets/clues_db.json");

impl ClueDatabase {
    /// Loads the complete embedded offline Dofus 3 treasure hunt database (179 clues, 11,236 maps).
    pub fn bootstrap() -> Self {
        if let Ok(export) = serde_json::from_str::<DbiExportFile>(EMBEDDED_CLUES_JSON) {
            return Self::from_dbi_export(
                export,
                "Base intégrée hors-ligne (100% locale)",
                Vec::new(),
            );
        }

        let mut clues = Vec::new();
        let mut clue_by_id = HashMap::new();
        for (idx, &name) in BUILTIN_FR_CLUES.iter().enumerate() {
            let id = -(idx as i32 + 1);
            clue_by_id.insert(id, clues.len());
            clues.push(ClueEntry {
                id,
                name_fr: name.to_string(),
                name_en: None,
                normalized_fr: normalize_fr(name),
            });
        }
        Self {
            clues,
            clue_by_id,
            clues_by_pos: HashMap::new(),
            user_overrides: Vec::new(),
            source_label: "Liste FR intégrée".to_string(),
            last_updated: "Hors-ligne".to_string(),
            total_map_records: 0,
        }
    }

    pub fn from_dbi_export(
        export: DbiExportFile,
        source_label: impl Into<String>,
        overrides: Vec<UserClueOverride>,
    ) -> Self {
        let mut clues = Vec::with_capacity(export.clues.len());
        let mut clue_by_id = HashMap::with_capacity(export.clues.len());

        for c in export.clues {
            let name = if !c.name_fr.trim().is_empty() {
                c.name_fr
            } else {
                c.name_en.clone().unwrap_or_else(|| format!("Indice #{}", c.clue_id))
            };
            let norm = normalize_fr(&name);
            clue_by_id.insert(c.clue_id, clues.len());
            clues.push(ClueEntry {
                id: c.clue_id,
                name_fr: name,
                name_en: c.name_en,
                normalized_fr: norm,
            });
        }
        clues.sort_by(|a, b| a.normalized_fr.cmp(&b.normalized_fr));
        clue_by_id.clear();
        for (i, c) in clues.iter().enumerate() {
            clue_by_id.insert(c.id, i);
        }

        let mut pos_sets: HashMap<Coord, HashSet<i32>> = HashMap::new();
        let total_map_records = export.maps.len();
        for map in export.maps.into_values() {
            let entry = pos_sets.entry(map.position).or_default();
            for cid in map.clues {
                entry.insert(cid);
            }
        }

        let clues_by_pos: HashMap<Coord, Vec<i32>> = pos_sets
            .into_iter()
            .map(|(coord, set)| (coord, set.into_iter().collect()))
            .collect();

        let last_updated = if export.last_modification_date.is_empty() {
            export.version
        } else {
            export
                .last_modification_date
                .split('T')
                .next()
                .unwrap_or(&export.last_modification_date)
                .to_string()
        };

        let mut db = Self {
            clues,
            clue_by_id,
            clues_by_pos,
            user_overrides: Vec::new(),
            source_label: source_label.into(),
            last_updated,
            total_map_records,
        };
        for ov in overrides {
            db.apply_user_override(ov);
        }
        db
    }

    pub fn apply_user_override(&mut self, ov: UserClueOverride) {
        if !self.clue_by_id.contains_key(&ov.clue_id) {
            let norm = normalize_fr(&ov.clue_name_fr);
            self.clue_by_id.insert(ov.clue_id, self.clues.len());
            self.clues.push(ClueEntry {
                id: ov.clue_id,
                name_fr: ov.clue_name_fr.clone(),
                name_en: None,
                normalized_fr: norm,
            });
        }
        let list = self.clues_by_pos.entry(ov.coord).or_default();
        if !list.contains(&ov.clue_id) {
            list.push(ov.clue_id);
        }
        if !self
            .user_overrides
            .iter()
            .any(|x| x.coord == ov.coord && x.clue_id == ov.clue_id)
        {
            self.user_overrides.push(ov);
        }
    }

    pub fn has_map_data(&self) -> bool {
        !self.clues_by_pos.is_empty()
    }

    #[allow(dead_code)]
    pub fn clue_name(&self, clue_id: i32) -> Option<&str> {
        self.clue_by_id
            .get(&clue_id)
            .and_then(|&idx| self.clues.get(idx))
            .map(|c| c.name_fr.as_str())
    }

    /// Scans 1..=10 maps in `direction` from `start` and returns every matching clue
    /// filtered by `query`, sorted by fuzzy relevance then shortest distance (first occurrence per clue).
    pub fn find_clues_in_direction(
        &self,
        start: Coord,
        direction: Direction,
        query: &str,
    ) -> Vec<SolverMatch> {
        let query_norm = normalize_fr(query);
        let mut seen_clue_ids: HashSet<i32> = HashSet::new();
        let mut matches: Vec<(i32, SolverMatch)> = Vec::new();

        for dist in 1..=MAX_CLUE_DISTANCE {
            let pos = start.step(direction, dist);
            if let Some(clue_ids) = self.clues_by_pos.get(&pos) {
                for &cid in clue_ids {
                    // In Dofus treasure hunts, you always stop at the FIRST occurrence of a clue in the direction.
                    if seen_clue_ids.contains(&cid) {
                        continue;
                    }
                    let Some(&idx) = self.clue_by_id.get(&cid) else {
                        continue;
                    };
                    let clue = &self.clues[idx];
                    seen_clue_ids.insert(cid);

                    if let Some(score) = fuzzy_score(&query_norm, &clue.normalized_fr) {
                        let is_override = self
                            .user_overrides
                            .iter()
                            .any(|o| o.coord == pos && o.clue_id == cid);
                        matches.push((
                            score,
                            SolverMatch {
                                clue_id: cid,
                                clue_name_fr: clue.name_fr.clone(),
                                target: pos,
                                distance: dist,
                                from_user_override: is_override,
                            },
                        ));
                    }
                }
            }
        }

        if query_norm.is_empty() {
            // When user hasn't typed yet, sort by distance then alphabetically
            matches.sort_by(|a, b| {
                a.1.distance
                    .cmp(&b.1.distance)
                    .then_with(|| a.1.clue_name_fr.cmp(&b.1.clue_name_fr))
            });
        } else {
            // When user typed a query, sort by best match score, then shortest distance
            matches.sort_by(|a, b| {
                b.0.cmp(&a.0)
                    .then_with(|| a.1.distance.cmp(&b.1.distance))
                    .then_with(|| a.1.clue_name_fr.cmp(&b.1.clue_name_fr))
            });
        }

        matches.into_iter().map(|(_, m)| m).collect()
    }

    /// Searches all known clue names (useful for WorldGraph live lookup or adding a local override).
    pub fn search_all_clues(&self, query: &str, limit: usize) -> Vec<&ClueEntry> {
        let query_norm = normalize_fr(query);
        let mut scored: Vec<(i32, &ClueEntry)> = self
            .clues
            .iter()
            .filter_map(|c| fuzzy_score(&query_norm, &c.normalized_fr).map(|s| (s, c)))
            .collect();
        scored.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| a.1.normalized_fr.cmp(&b.1.normalized_fr))
        });
        scored.into_iter().take(limit).map(|(_, c)| c).collect()
    }

    /// Finds the exact first occurrence of a specific `clue_id` in `direction` from `start` (1..=10).
    #[allow(dead_code)]
    pub fn solve_clue_id(
        &self,
        start: Coord,
        direction: Direction,
        clue_id: i32,
    ) -> Option<SolverMatch> {
        for dist in 1..=MAX_CLUE_DISTANCE {
            let pos = start.step(direction, dist);
            if let Some(ids) = self.clues_by_pos.get(&pos) {
                if ids.contains(&clue_id) {
                    let name = self
                        .clue_name(clue_id)
                        .unwrap_or("Indice")
                        .to_string();
                    let is_override = self
                        .user_overrides
                        .iter()
                        .any(|o| o.coord == pos && o.clue_id == clue_id);
                    return Some(SolverMatch {
                        clue_id,
                        clue_name_fr: name,
                        target: pos,
                        distance: dist,
                        from_user_override: is_override,
                    });
                }
            }
        }
        None
    }
}

/// Core French Dofus 3 treasure hunt clue names (fallback list before live DBI sync).
const BUILTIN_FR_CLUES: &[&str] = &[
    "Affiche de Taverne",
    "Aiguille dorée",
    "Ancre dorée",
    "Anneau d'or",
    "Arbre à trous",
    "Arbre calciné",
    "Arbre ensanglanté",
    "Arbre glacé",
    "Arbre mort",
    "Balance",
    "Ballon",
    "Banc",
    "Bannière",
    "Barque",
    "Barque renversée",
    "Bocal",
    "Bombe",
    "Bonhomme de neige",
    "Botte",
    "Bottes suspendues",
    "Bouchon",
    "Bouclier",
    "Bougie",
    "Bouteille flottante",
    "Brouette",
    "Cactus",
    "Cadenas",
    "Cage",
    "Cairn",
    "Caisse",
    "Caisse explosive",
    "Caleçon",
    "Canne à pêche",
    "Canon",
    "Carapace",
    "Casque",
    "Chapeau",
    "Charrette",
    "Charrette cassée",
    "Chaudron",
    "Cible",
    "Citerne",
    "Clé dorée",
    "Cloche",
    "Coffre",
    "Coffre au trésor",
    "Colonne",
    "Coquillage",
    "Corne",
    "Crâne",
    "Crâne de dragon",
    "Cristal",
    "Croix",
    "Dalle",
    "Dé",
    "Drapeau",
    "Échelle",
    "Écriteau",
    "Éolienne",
    "Épée",
    "Épée plantée",
    "Épouvantail",
    "Étoile de mer",
    "Flèche",
    "Fleur",
    "Fleurs souriantes",
    "Fontaine",
    "Fossile",
    "Four",
    "Gargouille",
    "Glaive",
    "Grille",
    "Hache",
    "Horloge",
    "Lanterne",
    "Malle",
    "Marmite",
    "Marteau",
    "Menhir",
    "Meule",
    "Moulin",
    "Nid",
    "Œuf",
    "Ossements",
    "Panneau",
    "Panneau directionnel",
    "Pelle",
    "Pelle plantée",
    "Phorreur",
    "Piège",
    "Pierre",
    "Pioche",
    "Planches",
    "Poteau",
    "Poupée",
    "Puits",
    "Râteau",
    "Rocher",
    "Roue",
    "Ruban",
    "Rune",
    "Sablier",
    "Sac",
    "Sceau",
    "Seau",
    "Squelette",
    "Statue",
    "Stèle",
    "Table",
    "Tambour",
    "Tente",
    "Tonneau",
    "Tonneau couché",
    "Torche",
    "Totem",
    "Trou",
    "Vase",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_coords_formats() {
        assert_eq!(parse_coords("[4, -12]"), Some(Coord::new(4, -12)));
        assert_eq!(parse_coords("/travel -20,5"), Some(Coord::new(-20, 5)));
        assert_eq!(parse_coords("/travel -20 -5"), Some(Coord::new(-20, -5)));
        assert_eq!(parse_coords("Position : 0, 0"), Some(Coord::new(0, 0)));
        assert_eq!(parse_coords("invalid"), None);
    }

    #[test]
    fn test_normalize_and_fuzzy_french() {
        assert_eq!(normalize_fr("Épouvantail d'Été"), "epouvantail d ete");
        assert_eq!(normalize_fr("Œuf doré"), "oeuf dore");
        assert!(fuzzy_score(&normalize_fr("epou"), &normalize_fr("Épouvantail")).is_some());
        assert!(fuzzy_score(&normalize_fr("pelle pl"), &normalize_fr("Pelle plantée")).is_some());
        assert!(fuzzy_score(&normalize_fr("xyz"), &normalize_fr("Épouvantail")).is_none());
    }

    #[test]
    fn test_solver_first_occurrence_in_direction() {
        let json = r#"{
            "version": "1.0",
            "last-modification-date": "2026-12-01T10:00:00Z",
            "clues": [
                {"clue-id": 10, "name-fr": "Épouvantail"},
                {"clue-id": 20, "name-fr": "Pelle plantée"}
            ],
            "maps": {
                "1": {"position": {"x": 5, "y": -10}, "clues": [10]},
                "2": {"position": {"x": 8, "y": -10}, "clues": [10, 20]},
                "3": {"position": {"x": 15, "y": -10}, "clues": [20]}
            }
        }"#;
        let export: DbiExportFile = serde_json::from_str(json).unwrap();
        let db = ClueDatabase::from_dbi_export(export, "test", vec![]);

        // From (3, -10) heading East:
        // Clue 10 appears at x=5 (dist 2) AND x=8 (dist 5) -> must return dist 2 only!
        // Clue 20 appears at x=8 (dist 5) AND x=15 (dist 12, out of 10-map range) -> dist 5!
        let results = db.find_clues_in_direction(Coord::new(3, -10), Direction::East, "");
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].clue_id, 10);
        assert_eq!(results[0].distance, 2);
        assert_eq!(results[0].target, Coord::new(5, -10));
        assert_eq!(results[1].clue_id, 20);
        assert_eq!(results[1].distance, 5);
        assert_eq!(results[1].target, Coord::new(8, -10));

        // Filtered query
        let filtered = db.find_clues_in_direction(Coord::new(3, -10), Direction::East, "pelle");
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].target, Coord::new(8, -10));

        // Direct ID lookup
        let by_id = db.solve_clue_id(Coord::new(3, -10), Direction::East, 20).unwrap();
        assert_eq!(by_id.target, Coord::new(8, -10));
        assert_eq!(by_id.clue_name_fr, "Pelle plantée");
    }
}
