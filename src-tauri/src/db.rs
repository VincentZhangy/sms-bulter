use regex::Regex;
use rusqlite::{params, Connection, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    pub id: Option<i64>,
    pub name: String,
    pub sender_pattern: Option<String>,
    pub content_pattern: Option<String>,
    pub pattern_type: String,
    pub category: String,
    pub priority: i64,
    pub enabled: bool,
    pub extract_regex: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmsMessage {
    pub id: Option<i64>,
    pub sender: String,
    pub body: String,
    pub category: Option<String>,
    pub extracted_code: Option<String>,
    pub received_at: i64,
    pub is_read: bool,
}

pub struct Db {
    conn: Connection,
}

impl Db {
    pub fn new(path: &str) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS rules (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                sender_pattern TEXT,
                content_pattern TEXT,
                pattern_type TEXT DEFAULT 'contains',
                category TEXT NOT NULL,
                priority INTEGER DEFAULT 0,
                enabled INTEGER DEFAULT 1,
                extract_regex TEXT,
                created_at INTEGER DEFAULT (strftime('%s','now'))
            )",
            [],
        )?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS messages (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                sender TEXT,
                body TEXT,
                category TEXT,
                extracted_code TEXT,
                received_at INTEGER,
                is_read INTEGER DEFAULT 0
            )",
            [],
        )?;
        Ok(Self { conn })
    }

    // Rule CRUD
    pub fn get_rules(&self) -> Result<Vec<Rule>> {
        let mut stmt = self.conn.prepare("SELECT id, name, sender_pattern, content_pattern, pattern_type, category, priority, enabled, extract_regex FROM rules ORDER BY priority DESC")?;
        let rules = stmt.query_map([], |row| {
            Ok(Rule {
                id: row.get(0)?,
                name: row.get(1)?,
                sender_pattern: row.get(2)?,
                content_pattern: row.get(3)?,
                pattern_type: row.get(4)?,
                category: row.get(5)?,
                priority: row.get(6)?,
                enabled: row.get(7)?,
                extract_regex: row.get(8)?,
            })
        })?;
        rules.collect()
    }

    pub fn get_enabled_rules(&self) -> Result<Vec<Rule>> {
        let mut stmt = self.conn.prepare("SELECT id, name, sender_pattern, content_pattern, pattern_type, category, priority, enabled, extract_regex FROM rules WHERE enabled = 1 ORDER BY priority DESC")?;
        let rules = stmt.query_map([], |row| {
            Ok(Rule {
                id: row.get(0)?,
                name: row.get(1)?,
                sender_pattern: row.get(2)?,
                content_pattern: row.get(3)?,
                pattern_type: row.get(4)?,
                category: row.get(5)?,
                priority: row.get(6)?,
                enabled: row.get(7)?,
                extract_regex: row.get(8)?,
            })
        })?;
        rules.collect()
    }

    pub fn save_rule(&self, rule: &Rule) -> Result<()> {
        if let Some(id) = rule.id {
            self.conn.execute(
                "UPDATE rules SET name=?, sender_pattern=?, content_pattern=?, pattern_type=?, category=?, priority=?, enabled=?, extract_regex=? WHERE id=?",
                params![rule.name, rule.sender_pattern, rule.content_pattern, rule.pattern_type, rule.category, rule.priority, rule.enabled, rule.extract_regex, id],
            )?;
        } else {
            self.conn.execute(
                "INSERT INTO rules (name, sender_pattern, content_pattern, pattern_type, category, priority, enabled, extract_regex) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
                params![rule.name, rule.sender_pattern, rule.content_pattern, rule.pattern_type, rule.category, rule.priority, rule.enabled, rule.extract_regex],
            )?;
        }
        Ok(())
    }

    pub fn delete_rule(&self, id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM rules WHERE id=?", params![id])?;
        Ok(())
    }

    // Message operations
    pub fn save_message(&self, msg: &SmsMessage) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO messages (sender, body, category, extracted_code, received_at, is_read) VALUES (?, ?, ?, ?, ?, ?)",
            params![msg.sender, msg.body, msg.category, msg.extracted_code, msg.received_at, msg.is_read],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn get_messages(&self, limit: usize) -> Result<Vec<SmsMessage>> {
        let mut stmt = self.conn.prepare("SELECT id, sender, body, category, extracted_code, received_at, is_read FROM messages ORDER BY received_at DESC LIMIT ?")?;
        let messages = stmt.query_map(params![limit], |row| {
            Ok(SmsMessage {
                id: row.get(0)?,
                sender: row.get(1)?,
                body: row.get(2)?,
                category: row.get(3)?,
                extracted_code: row.get(4)?,
                received_at: row.get(5)?,
                is_read: row.get(6)?,
            })
        })?;
        messages.collect()
    }
}

// Rule matching logic
pub fn matches_rule(sender: &str, body: &str, rule: &Rule) -> bool {
    if !rule.enabled {
        return false;
    }

    let sender_match = rule
        .sender_pattern
        .as_ref()
        .map(|p| match_pattern(sender, p, &rule.pattern_type))
        .unwrap_or(true);

    let content_match = rule
        .content_pattern
        .as_ref()
        .map(|p| match_pattern(body, p, &rule.pattern_type))
        .unwrap_or(true);

    sender_match && content_match
}

fn match_pattern(text: &str, pattern: &str, pattern_type: &str) -> bool {
    match pattern_type {
        "contains" => text.contains(pattern),
        "starts_with" => text.starts_with(pattern),
        "regex" => Regex::new(pattern)
            .map(|re| re.is_match(text))
            .unwrap_or(false),
        "wildcard" => {
            let regex_pattern = pattern
                .replace('*', ".*")
                .replace('?', ".");
            Regex::new(&format!("^{}$", regex_pattern))
                .map(|re| re.is_match(text))
                .unwrap_or(false)
        }
        _ => false,
    }
}
