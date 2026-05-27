use rusqlite::{params, Connection, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    pub id: Option<i64>,
    pub name: String,
    pub keywords: Vec<String>,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub id: Option<i64>,
    pub sender: String,
    pub body: String,
    pub message_type: Option<String>,
    pub source: String,
    pub app_package: Option<String>,
    pub app_name: Option<String>,
    pub extracted_code: Option<String>,
    pub received_at: i64,
    pub is_read: bool,
}

pub struct Db {
    conn: Connection,
}

fn keywords_to_str(kw: &[String]) -> String {
    kw.join(",")
}

fn str_to_keywords(s: &str) -> Vec<String> {
    s.split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

impl Db {
    pub fn new(path: &str) -> Result<Self> {
        let conn = Connection::open(path)?;

        // Migrate messages table
        let has_old_table: bool = conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type='table' AND name='messages'",
                [],
                |r| r.get(0),
            )
            .unwrap_or(false);

        if has_old_table {
            let has_source: bool = conn
                .query_row(
                    "SELECT count(*) FROM pragma_table_info('messages') WHERE name='source'",
                    [],
                    |r| r.get(0),
                )
                .unwrap_or(false);
            if !has_source {
                conn.execute("ALTER TABLE messages RENAME TO messages_old", [])?;
                conn.execute(
                    "CREATE TABLE messages (
                        id INTEGER PRIMARY KEY AUTOINCREMENT,
                        sender TEXT,
                        body TEXT,
                        message_type TEXT,
                        source TEXT DEFAULT 'sms',
                        app_package TEXT,
                        app_name TEXT,
                        extracted_code TEXT,
                        received_at INTEGER,
                        is_read INTEGER DEFAULT 0
                    )",
                    [],
                )?;
                conn.execute(
                    "INSERT INTO messages (id, sender, body, message_type, extracted_code, received_at, is_read)
                     SELECT id, sender, body, category, extracted_code, received_at, is_read FROM messages_old",
                    [],
                )?;
                conn.execute("DROP TABLE messages_old", [])?;
            }
        } else {
            conn.execute(
                "CREATE TABLE IF NOT EXISTS messages (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    sender TEXT,
                    body TEXT,
                    message_type TEXT,
                    source TEXT DEFAULT 'sms',
                    app_package TEXT,
                    app_name TEXT,
                    extracted_code TEXT,
                    received_at INTEGER,
                    is_read INTEGER DEFAULT 0
                )",
                [],
            )?;
        }

        // Drop old rules table and recreate with new schema
        conn.execute("DROP TABLE IF EXISTS rules", [])?;
        conn.execute(
            "CREATE TABLE rules (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                keywords TEXT NOT NULL DEFAULT '',
                enabled INTEGER DEFAULT 1,
                created_at INTEGER DEFAULT (strftime('%s','now'))
            )",
            [],
        )?;

        Ok(Self { conn })
    }

    pub fn get_rules(&self) -> Result<Vec<Rule>> {
        let mut stmt = self.conn.prepare("SELECT id, name, keywords, enabled FROM rules ORDER BY created_at ASC")?;
        let rules = stmt.query_map([], |row| {
            Ok(Rule {
                id: row.get(0)?,
                name: row.get(1)?,
                keywords: str_to_keywords(&row.get::<_, String>(2)?),
                enabled: row.get(3)?,
            })
        })?;
        rules.collect()
    }

    pub fn get_enabled_rules(&self) -> Result<Vec<Rule>> {
        let mut stmt = self.conn.prepare("SELECT id, name, keywords, enabled FROM rules WHERE enabled = 1 ORDER BY created_at ASC")?;
        let rules = stmt.query_map([], |row| {
            Ok(Rule {
                id: row.get(0)?,
                name: row.get(1)?,
                keywords: str_to_keywords(&row.get::<_, String>(2)?),
                enabled: row.get(3)?,
            })
        })?;
        rules.collect()
    }

    pub fn save_rule(&self, rule: &Rule) -> Result<i64> {
        if let Some(id) = rule.id {
            self.conn.execute(
                "UPDATE rules SET name=?, keywords=?, enabled=? WHERE id=?",
                params![rule.name, keywords_to_str(&rule.keywords), rule.enabled, id],
            )?;
            Ok(id)
        } else {
            self.conn.execute(
                "INSERT INTO rules (name, keywords, enabled) VALUES (?, ?, ?)",
                params![rule.name, keywords_to_str(&rule.keywords), rule.enabled],
            )?;
            Ok(self.conn.last_insert_rowid())
        }
    }

    pub fn delete_rule(&self, id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM rules WHERE id=?", params![id])?;
        Ok(())
    }

    // Message operations
    pub fn save_message(&self, msg: &Message) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO messages (sender, body, message_type, source, app_package, app_name, extracted_code, received_at, is_read) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
            params![msg.sender, msg.body, msg.message_type, msg.source, msg.app_package, msg.app_name, msg.extracted_code, msg.received_at, msg.is_read],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn get_messages(&self, limit: usize) -> Result<Vec<Message>> {
        let mut stmt = self.conn.prepare("SELECT id, sender, body, message_type, source, app_package, app_name, extracted_code, received_at, is_read FROM messages ORDER BY received_at DESC LIMIT ?")?;
        let messages = stmt.query_map(params![limit], |row| {
            Ok(Message {
                id: row.get(0)?,
                sender: row.get(1)?,
                body: row.get(2)?,
                message_type: row.get(3)?,
                source: row.get(4)?,
                app_package: row.get(5)?,
                app_name: row.get(6)?,
                extracted_code: row.get(7)?,
                received_at: row.get(8)?,
                is_read: row.get(9)?,
            })
        })?;
        messages.collect()
    }

    pub fn get_messages_by_type(&self, message_type: &str, limit: usize) -> Result<Vec<Message>> {
        let mut stmt = self.conn.prepare("SELECT id, sender, body, message_type, source, app_package, app_name, extracted_code, received_at, is_read FROM messages WHERE message_type = ? ORDER BY received_at DESC LIMIT ?")?;
        let messages = stmt.query_map(params![message_type, limit], |row| {
            Ok(Message {
                id: row.get(0)?,
                sender: row.get(1)?,
                body: row.get(2)?,
                message_type: row.get(3)?,
                source: row.get(4)?,
                app_package: row.get(5)?,
                app_name: row.get(6)?,
                extracted_code: row.get(7)?,
                received_at: row.get(8)?,
                is_read: row.get(9)?,
            })
        })?;
        messages.collect()
    }

    pub fn get_message_type_counts_today(&self) -> Result<Vec<(String, i64)>> {
        let today_start = chrono::Utc::now().date_naive().and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp();
        let mut stmt = self.conn.prepare(
            "SELECT message_type, COUNT(*) FROM messages WHERE received_at >= ? AND message_type IS NOT NULL GROUP BY message_type"
        )?;
        let rows = stmt.query_map(params![today_start], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
        })?;
        rows.collect()
    }

    pub fn get_all_message_types(&self) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare("SELECT DISTINCT message_type FROM messages WHERE message_type IS NOT NULL ORDER BY message_type")?;
        let types = stmt.query_map([], |row| row.get::<_, String>(0))?;
        types.collect()
    }

    // Default rules
    pub fn get_rule_count(&self) -> Result<i64> {
        self.conn.query_row("SELECT COUNT(*) FROM rules", [], |r| r.get(0))
    }

    pub fn insert_default_rules(&self) -> Result<()> {
        let defaults: &[(&str, &[&str])] = &[
            ("取件码通知", &["快递", "菜鸟", "丰巢", "取件码"]),
            ("验证码", &["验证码", "verification"]),
            ("支付宝通知", &["支付宝"]),
            ("微信支付通知", &["微信支付"]),
            ("银行通知", &["银行"]),
            ("物流通知", &["物流", "圆通", "中通", "韵达", "顺丰"]),
            ("营销推广", &["退订", "回T", "回复TD"]),
        ];

        for (name, kws) in defaults {
            self.conn.execute(
                "INSERT INTO rules (name, keywords, enabled) VALUES (?, ?, 1)",
                params![name, keywords_to_str(&kws.iter().map(|s| s.to_string()).collect::<Vec<_>>())],
            )?;
        }
        Ok(())
    }
}

// Rule matching: any keyword matches sender or body
pub fn matches_rule(sender: &str, body: &str, rule: &Rule) -> bool {
    if !rule.enabled || rule.keywords.is_empty() {
        return false;
    }
    let sender_lower = sender.to_lowercase();
    let body_lower = body.to_lowercase();
    rule.keywords.iter().any(|kw| {
        let kw_lower = kw.to_lowercase();
        sender_lower.contains(&kw_lower) || body_lower.contains(&kw_lower)
    })
}
