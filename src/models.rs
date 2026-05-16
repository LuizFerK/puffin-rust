#[derive(Clone, Debug)]
pub struct Connection {
    pub id: i64,
    pub name: String,
    pub grp: String,
    pub host: String,
    pub port: i64,
    pub database: String,
    pub username: String,
    pub password: String,
    pub color: String,
}

impl Connection {
    pub fn conn_str(&self) -> String {
        format!(
            "host={} port={} dbname={} user={} password={}",
            self.host, self.port, self.database, self.username, self.password
        )
    }

    pub fn conn_url(&self) -> String {
        format!(
            "postgresql://{}:{}@{}:{}/{}",
            self.username, self.password, self.host, self.port, self.database
        )
    }
}

#[derive(Clone, Debug, Default)]
pub struct NewConnection {
    pub name: String,
    pub grp: String,
    pub host: String,
    pub port: i64,
    pub database: String,
    pub username: String,
    pub password: String,
    pub color: String,
}

#[derive(Clone, Debug)]
pub struct HistoryEntry {
    pub id: i64,
    pub sql: String,
    pub executed_at: i64,
}

#[derive(Clone, Debug)]
pub struct CollectionEntry {
    pub id: i64,
    pub name: String,
    pub sql: String,
    pub created_at: i64,
}

#[derive(Clone, Debug)]
pub struct AppSettings {
    pub history_max_count: i64,
    pub history_retention_days: i64,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            history_max_count: 500,
            history_retention_days: 30,
        }
    }
}

#[derive(Clone, Debug)]
pub struct QueryResult {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub rows_affected: u64,
    pub duration_ms: u128,
}

#[derive(Clone, Debug)]
pub enum QueryOutcome {
    Results(QueryResult),
    Error(String),
    Empty { rows_affected: u64, duration_ms: u128 },
}
