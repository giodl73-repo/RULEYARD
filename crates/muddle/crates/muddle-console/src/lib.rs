//! Shared text transcript formatting for MUDDLE clients.

use muddle_host_contract::MuddleTurn;

pub fn render_transcript(host_name: &str, current_room: &str, transcript: &[MuddleTurn]) -> String {
    let mut lines = vec![
        "MUDDLE_TRANSCRIPT_V1".to_string(),
        format!("host={}", host_name),
        format!("current_room={}", current_room),
        format!("turns={}", transcript.len()),
        String::new(),
    ];

    for (index, turn) in transcript.iter().enumerate() {
        lines.push(format!("## Turn {}", index + 1));
        lines.push(format!("room: {}", turn.room_id));
        lines.push(format!("command: {}", turn.command.normalized()));
        lines.push("response:".to_string());
        lines.extend(turn.response.lines().map(|line| format!("  {line}")));
        lines.push(String::new());
    }

    lines.join("\n")
}
