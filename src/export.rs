use std::fs;
use std::io::Write;
use std::path::Path;

use eyre::{Context as _, Result};

use crate::model::ScrapedMedal;

pub fn write_json(path: &Path, medals: &[ScrapedMedal]) -> Result<()> {
    let json = serde_json::to_vec_pretty(medals)
        .context("failed to serialize medals as JSON")?;
    fs::write(path, json)
        .with_context(|| format!("failed to write JSON file {}", path.display()))
}

pub fn write_sql(path: &Path, medals: &[ScrapedMedal]) -> Result<()> {
    let mut file = fs::File::create(path)
        .with_context(|| format!("failed to create SQL file {}", path.display()))?;

    writeln!(file, "CREATE TABLE IF NOT EXISTS medals (")?;
    writeln!(file, "  id SMALLINT UNSIGNED PRIMARY KEY,")?;
    writeln!(file, "  name VARCHAR(50) NOT NULL,")?;
    writeln!(file, "  description VARCHAR(500) NOT NULL,")?;
    writeln!(file, "  icon_url VARCHAR(255) NOT NULL,")?;
    writeln!(file, "  grouping VARCHAR(30) NOT NULL,")?;
    writeln!(file, "  ordering TINYINT UNSIGNED NOT NULL,")?;
    writeln!(file, "  mode VARCHAR(8) NULL,")?;
    writeln!(file, "  instructions VARCHAR(500) NULL,")?;
    writeln!(file, "  achieved_count INT UNSIGNED NOT NULL,")?;
    writeln!(file, "  achieved_percent DOUBLE NOT NULL")?;
    writeln!(file, ");\n")?;

    for medal in medals {
        writeln!(file, "INSERT INTO medals (id, name, description, icon_url, grouping, ordering, mode, instructions, achieved_count, achieved_percent) VALUES ({} , {}, {}, {}, {}, {}, {}, {}, {}, {});",
            medal.id,
            sql_string(medal.name.as_ref()),
            sql_string(medal.description.as_ref()),
            sql_string(medal.icon_url.as_ref()),
            sql_string(medal.grouping.as_ref()),
            medal.ordering,
            sql_optional(medal.mode.as_deref()),
            sql_optional(medal.instructions.as_deref()),
            medal.achieved_count,
            medal.achieved_percent,
        )?;
    }

    Ok(())
}

fn sql_string(value: &str) -> String {
    format!("'{}'", value.replace('\\', "\\\\").replace('\'', "''"))
}

fn sql_optional(value: Option<&str>) -> String {
    value.map(sql_string).unwrap_or_else(|| "NULL".to_owned())
}
