use std::time::Instant;

use postgres::NoTls;
use postgres::types::{FromSql, ToSql, Type};
use uuid::Uuid;

use crate::models::{Connection, QueryOutcome, QueryResult};

pub fn run_query(conn: &Connection, sql: &str) -> QueryOutcome {
    let mut client = match postgres::Client::connect(&conn.conn_str(), NoTls) {
        Ok(c) => c,
        Err(e) => return QueryOutcome::Error(format!("Connection failed: {e}")),
    };

    let start = Instant::now();
    let empty_params: &[&(dyn ToSql + Sync)] = &[];

    match client.query(sql, empty_params) {
        Ok(rows) if rows.is_empty() => QueryOutcome::Empty {
            rows_affected: 0,
            duration_ms: start.elapsed().as_millis(),
        },
        Ok(rows) => {
            let col_count = rows[0].columns().len();
            let columns: Vec<String> = rows[0]
                .columns()
                .iter()
                .map(|c| c.name().to_string())
                .collect();
            let result_rows: Vec<Vec<String>> = rows
                .iter()
                .map(|row| (0..col_count).map(|i| row_value(row, i)).collect())
                .collect();
            QueryOutcome::Results(QueryResult {
                rows_affected: rows.len() as u64,
                columns,
                rows: result_rows,
                duration_ms: start.elapsed().as_millis(),
            })
        }
        Err(e) => QueryOutcome::Error(e.to_string()),
    }
}

fn row_value(row: &postgres::Row, idx: usize) -> String {
    // Option<T>::from_sql returns Ok(None) for any NULL value regardless of T,
    // so the first Ok(None) arm reliably detects NULL across all column types.
    match row.try_get::<_, Option<String>>(idx) {
        Ok(None) => return "NULL".to_string(),
        Ok(Some(v)) => return v,
        Err(_) => {}
    }
    if let Ok(Some(v)) = row.try_get::<_, Option<Uuid>>(idx) {
        return v.to_string();
    }
    if let Ok(Some(PgNumeric(v))) = row.try_get::<_, Option<PgNumeric>>(idx) {
        return v;
    }
    if let Ok(Some(v)) = row.try_get::<_, Option<i64>>(idx) {
        return v.to_string();
    }
    if let Ok(Some(v)) = row.try_get::<_, Option<i32>>(idx) {
        return v.to_string();
    }
    if let Ok(Some(v)) = row.try_get::<_, Option<i16>>(idx) {
        return v.to_string();
    }
    if let Ok(Some(v)) = row.try_get::<_, Option<f32>>(idx) {
        return v.to_string();
    }
    if let Ok(Some(v)) = row.try_get::<_, Option<f64>>(idx) {
        return v.to_string();
    }
    if let Ok(Some(v)) = row.try_get::<_, Option<bool>>(idx) {
        return v.to_string();
    }
    "[NOT SUPPORTED]".to_string()
}

struct PgNumeric(String);

impl<'a> FromSql<'a> for PgNumeric {
    fn from_sql(_ty: &Type, raw: &'a [u8]) -> Result<Self, Box<dyn std::error::Error + Sync + Send>> {
        decode_pg_numeric(raw).map(PgNumeric)
    }

    fn accepts(ty: &Type) -> bool {
        *ty == Type::NUMERIC
    }
}

fn decode_pg_numeric(raw: &[u8]) -> Result<String, Box<dyn std::error::Error + Sync + Send>> {
    if raw.len() < 8 {
        return Err("numeric: buffer too short".into());
    }
    let ndigits = u16::from_be_bytes([raw[0], raw[1]]) as usize;
    let weight  = i16::from_be_bytes([raw[2], raw[3]]);
    let sign    = u16::from_be_bytes([raw[4], raw[5]]);
    let dscale  = u16::from_be_bytes([raw[6], raw[7]]) as usize;

    if sign == 0xC000 {
        return Ok("NaN".to_string());
    }

    if raw.len() < 8 + ndigits * 2 {
        return Err("numeric: digit buffer too short".into());
    }

    let digits: Vec<u16> = (0..ndigits)
        .map(|i| u16::from_be_bytes([raw[8 + i * 2], raw[9 + i * 2]]))
        .collect();

    let mut s = String::new();
    if sign == 0x4000 {
        s.push('-');
    }

    // weight is the index (0-based) of the last integer digit group;
    // int_groups = weight + 1 (can be 0 if value is a pure fraction).
    let int_groups = (weight + 1).max(0) as usize;

    if int_groups == 0 {
        s.push('0');
    } else if int_groups <= ndigits {
        s.push_str(&digits[0].to_string());
        for d in digits.iter().take(int_groups).skip(1) {
            s.push_str(&format!("{d:04}"));
        }
    } else {
        if ndigits > 0 {
            s.push_str(&digits[0].to_string());
            for d in digits.iter().skip(1) {
                s.push_str(&format!("{d:04}"));
            }
        } else {
            s.push('0');
        }
        for _ in ndigits..int_groups {
            s.push_str("0000");
        }
    }

    if dscale > 0 {
        s.push('.');
        let mut written = 0usize;
        let mut gi = int_groups;
        while written < dscale {
            let d = if gi < ndigits { digits[gi] } else { 0 };
            let group = format!("{d:04}");
            let take = (dscale - written).min(4);
            s.push_str(&group[..take]);
            written += take;
            gi += 1;
        }
    }

    Ok(s)
}
