use serde::Deserialize;
use std::{collections::HashSet, env, error::Error, fs, io};

#[derive(Debug, Deserialize)]
struct Gamepack {
    schema_version: String,
    #[serde(default)]
    required_systems: Vec<String>,
    #[serde(default)]
    rubric_axes: Vec<String>,
    #[serde(default)]
    games: Vec<Game>,
}

#[derive(Debug, Deserialize)]
struct Game {
    #[serde(default)]
    game_id: String,
    #[serde(default)]
    canon_id: String,
    #[serde(default)]
    systems: serde_json::Map<String, serde_json::Value>,
    #[serde(default)]
    rubric: serde_json::Map<String, serde_json::Value>,
    #[serde(default)]
    panel_loop: serde_json::Map<String, serde_json::Value>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| "data\\knowledge-system-gamepack.json".to_string());
    let text = fs::read_to_string(&path)?;
    let gamepack = serde_json::from_str::<Gamepack>(&text)?;
    validate(&gamepack).map_err(|message| io::Error::new(io::ErrorKind::InvalidData, message))?;
    println!(
        "validated {} BANISH knowledge-system games",
        gamepack.games.len()
    );
    Ok(())
}

fn validate(gamepack: &Gamepack) -> Result<(), String> {
    if gamepack.games.len() != 10 {
        return Err(format!("expected 10 games, found {}", gamepack.games.len()));
    }

    let expected_systems = match gamepack.schema_version.as_str() {
        "banish.knowledge_gamepack.v1" => ["LUCIA", "MAXIM", "CERES", "PORTO", "CANON"].as_slice(),
        "banish.nature_rite_gamepack.v1" => ["FAUNA", "FLORA", "RITE"].as_slice(),
        "banish.panel_loop_gamepack.v1" => [
            "LUCIA", "MAXIM", "CERES", "PORTO", "CANON", "FAUNA", "FLORA", "RITE",
        ]
        .as_slice(),
        other => return Err(format!("unknown schema_version {other}")),
    };
    let require_panel_loop = gamepack.schema_version == "banish.panel_loop_gamepack.v1";
    let expected = sorted(expected_systems.iter().copied());
    let actual = sorted(gamepack.required_systems.iter().map(String::as_str));
    if actual != expected {
        return Err(format!(
            "required_systems must be {}",
            expected_systems.join(", ")
        ));
    }
    if gamepack.rubric_axes.is_empty() {
        return Err("rubric_axes must not be empty".to_string());
    }

    let mut seen_game_ids = HashSet::new();
    let mut seen_canon_ids = HashSet::new();
    for (index, game) in gamepack.games.iter().enumerate() {
        if game.game_id.is_empty() {
            return Err(format!("game {} is missing game_id", index + 1));
        }
        if !seen_game_ids.insert(game.game_id.as_str()) {
            return Err(format!("duplicate game_id {}", game.game_id));
        }
        if !game.canon_id.starts_with("scenario:banish:") {
            return Err(format!(
                "{} canon_id must start with scenario:banish:",
                game.game_id
            ));
        }
        if !seen_canon_ids.insert(game.canon_id.as_str()) {
            return Err(format!("duplicate canon_id {}", game.canon_id));
        }

        for system in &gamepack.required_systems {
            if !non_empty_string(game.systems.get(system)) {
                return Err(format!("{} is missing {system} contribution", game.game_id));
            }
        }

        for axis in &gamepack.rubric_axes {
            let Some(score) = game.rubric.get(axis).and_then(serde_json::Value::as_i64) else {
                return Err(format!(
                    "{} rubric axis {axis} must be an integer 0..4",
                    game.game_id
                ));
            };
            if !(0..=4).contains(&score) {
                return Err(format!(
                    "{} rubric axis {axis} must be an integer 0..4",
                    game.game_id
                ));
            }
        }

        if require_panel_loop {
            validate_panel_loop(game)?;
        }
    }

    Ok(())
}

fn validate_panel_loop(game: &Game) -> Result<(), String> {
    for field in ["brief", "artifact", "innovation", "handoff"] {
        if !non_empty_string(game.panel_loop.get(field)) {
            return Err(format!(
                "{} panel_loop.{field} must be a string",
                game.game_id
            ));
        }
    }

    let Some(panel) = game
        .panel_loop
        .get("panel")
        .and_then(serde_json::Value::as_object)
    else {
        return Err(format!(
            "{} panel_loop.panel must be an object",
            game.game_id
        ));
    };

    for voice in [
        "primary_repo_steward",
        "consumer_advocate",
        "boundary_skeptic",
        "evidence_source_lens",
        "clarity_user_lens",
    ] {
        if !non_empty_string(panel.get(voice)) {
            return Err(format!(
                "{} panel_loop.panel.{voice} must be a string",
                game.game_id
            ));
        }
    }

    Ok(())
}

fn non_empty_string(value: Option<&serde_json::Value>) -> bool {
    value
        .and_then(serde_json::Value::as_str)
        .is_some_and(|text| !text.trim().is_empty())
}

fn sorted<'a>(items: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
    let mut values = items.collect::<Vec<_>>();
    values.sort_unstable();
    values
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unknown_schema() {
        let gamepack = Gamepack {
            schema_version: "unknown".to_string(),
            required_systems: Vec::new(),
            rubric_axes: vec!["banish_playability".to_string()],
            games: Vec::new(),
        };
        assert!(validate(&gamepack).is_err());
    }

    #[test]
    fn rejects_panel_loop_without_review_voices() {
        let game = Game {
            game_id: "missing-panel".to_string(),
            canon_id: "scenario:banish:missing-panel".to_string(),
            systems: serde_json::Map::new(),
            rubric: serde_json::Map::new(),
            panel_loop: serde_json::Map::new(),
        };

        assert!(validate_panel_loop(&game).is_err());
    }
}
