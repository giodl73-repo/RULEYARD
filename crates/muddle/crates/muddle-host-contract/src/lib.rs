//! Interfaces and shared values exchanged between the MUDDLE runtime and playable hosts.

use rune_derive::RuneContract as DeriveRuneContract;

#[derive(Debug, Clone, PartialEq, Eq, DeriveRuneContract)]
#[rune(
    id = "muddle.room",
    version = "v0",
    kind = "entity",
    requirement = "RUNE-REQ-076",
    invariant(id = "muddle.room.id.present", text = "id is not empty")
)]
pub struct MuddleRoom {
    #[rune_field(
        required = true,
        sensitivity = "public",
        example = "campfire",
        stability = "stable"
    )]
    pub id: String,
    #[rune_field(
        required = true,
        sensitivity = "public",
        example = "Campfire",
        stability = "stable"
    )]
    pub title: String,
    #[rune_field(
        required = true,
        sensitivity = "public",
        example = "A shared starting room.",
        stability = "stable"
    )]
    pub description: String,
    #[rune_field(
        required = true,
        sensitivity = "public",
        example = "[]",
        stability = "stable"
    )]
    pub exits: Vec<MuddleExit>,
}

#[derive(Debug, Clone, PartialEq, Eq, DeriveRuneContract)]
#[rune(
    id = "muddle.exit",
    version = "v0",
    kind = "command",
    requirement = "RUNE-REQ-076",
    invariant(id = "muddle.exit.command.present", text = "command is not empty")
)]
pub struct MuddleExit {
    #[rune_field(
        required = true,
        sensitivity = "public",
        example = "go road",
        stability = "stable"
    )]
    pub command: String,
    #[rune_field(
        required = true,
        sensitivity = "public",
        example = "pilgrim-road",
        stability = "stable"
    )]
    pub target_room: String,
    #[rune_field(
        required = true,
        sensitivity = "public",
        example = "Pilgrim Road",
        stability = "stable"
    )]
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, DeriveRuneContract)]
#[rune(
    id = "muddle.command",
    version = "v0",
    kind = "command",
    requirement = "RUNE-REQ-076",
    invariant(id = "muddle.command.verb.present", text = "verb is not empty")
)]
pub struct MuddleCommand {
    #[rune_field(
        required = true,
        sensitivity = "public",
        example = "go",
        stability = "stable"
    )]
    pub verb: String,
    #[rune_field(
        required = false,
        sensitivity = "public",
        example = "north",
        stability = "stable"
    )]
    pub target: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, DeriveRuneContract)]
#[rune(
    id = "muddle.turn",
    version = "v0",
    kind = "event",
    requirement = "RUNE-REQ-076",
    invariant(id = "muddle.turn.room_id.present", text = "room_id is not empty")
)]
pub struct MuddleTurn {
    #[rune_field(
        required = true,
        sensitivity = "public",
        example = "campfire",
        stability = "stable"
    )]
    pub room_id: String,
    #[rune_field(
        required = true,
        sensitivity = "public",
        example = "MuddleCommand",
        stability = "stable"
    )]
    pub command: MuddleCommand,
    #[rune_field(
        required = true,
        sensitivity = "public",
        example = "You see exits.",
        stability = "stable"
    )]
    pub response: String,
}

#[derive(Debug, Clone, PartialEq, Eq, DeriveRuneContract)]
#[rune(
    id = "muddle.visual_node",
    version = "v0",
    kind = "entity",
    requirement = "RUNE-REQ-076",
    invariant(id = "muddle.visual_node.id.present", text = "id is not empty")
)]
pub struct MuddleVisualNode {
    #[rune_field(
        required = true,
        sensitivity = "public",
        example = "player-token",
        stability = "stable"
    )]
    pub id: String,
    #[rune_field(
        required = true,
        sensitivity = "public",
        example = "Sprite",
        stability = "stable"
    )]
    pub kind: MuddleVisualNodeKind,
    #[rune_field(
        required = true,
        sensitivity = "public",
        example = "Player",
        stability = "stable"
    )]
    pub label: String,
    #[rune_field(
        required = false,
        sensitivity = "public",
        example = "MuddleSpriteRef",
        stability = "stable"
    )]
    pub sprite: Option<MuddleSpriteRef>,
    #[rune_field(
        required = false,
        sensitivity = "public",
        example = "Camp",
        stability = "stable"
    )]
    pub text: Option<String>,
    #[rune_field(
        required = true,
        unit = "z-index",
        sensitivity = "public",
        example = "10",
        stability = "stable"
    )]
    pub layer: i32,
    #[rune_field(
        required = true,
        unit = "grid-cell",
        sensitivity = "public",
        example = "0",
        stability = "stable"
    )]
    pub x: i32,
    #[rune_field(
        required = true,
        unit = "grid-cell",
        sensitivity = "public",
        example = "0",
        stability = "stable"
    )]
    pub y: i32,
    #[rune_field(
        required = true,
        unit = "grid-cell",
        min = "0",
        sensitivity = "public",
        example = "1",
        stability = "stable"
    )]
    pub width: i32,
    #[rune_field(
        required = true,
        unit = "grid-cell",
        min = "0",
        sensitivity = "public",
        example = "1",
        stability = "stable"
    )]
    pub height: i32,
    #[rune_field(
        required = true,
        sensitivity = "public",
        example = "[]",
        stability = "stable"
    )]
    pub children: Vec<MuddleVisualNode>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MuddleVisualNodeKind {
    Sprite,
    Text,
    Group,
}

#[derive(Debug, Clone, PartialEq, Eq, DeriveRuneContract)]
#[rune(
    id = "muddle.sprite_ref",
    version = "v0",
    kind = "entity",
    requirement = "RUNE-REQ-076",
    invariant(id = "muddle.sprite_ref.source.present", text = "source is not empty")
)]
pub struct MuddleSpriteRef {
    #[rune_field(
        required = true,
        sensitivity = "public",
        example = "sprites/player.png",
        stability = "stable"
    )]
    pub source: String,
    #[rune_field(
        required = true,
        sensitivity = "public",
        example = "Player token",
        stability = "stable"
    )]
    pub alt: String,
    #[rune_field(
        required = false,
        sensitivity = "public",
        example = "idle",
        stability = "stable"
    )]
    pub frame: Option<String>,
    #[rune_field(
        required = false,
        sensitivity = "public",
        example = "breathing",
        stability = "stable"
    )]
    pub animation: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MuddleCommandOutcome {
    pub response: String,
    pub next_room: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MuddleError {
    InvalidStartRoom {
        room_id: String,
    },
    RoomNotFound {
        room_id: String,
    },
    MissingCommandTarget {
        room_id: String,
        verb: String,
    },
    UnknownCommand {
        room_id: String,
        command: MuddleCommand,
    },
    InvalidSessionSave {
        message: String,
    },
    InvalidHostCheckpoint {
        message: String,
    },
    ResumeRoomMismatch {
        expected_room: String,
        actual_room: String,
    },
}

pub trait MuddleHost {
    fn start_room(&self) -> &str;
    fn room(&self, room_id: &str) -> Option<&MuddleRoom>;
    fn resource_panel(&self) -> Vec<MuddleResource> {
        Vec::new()
    }
    fn inventory_panel(&self) -> Vec<MuddleInventoryItem> {
        Vec::new()
    }
    fn map_panel(&self, _current_room: &str) -> Option<String> {
        None
    }
    fn objective_panel(&self, _current_room: &str) -> Vec<String> {
        Vec::new()
    }
    fn command_panel(&self, _current_room: &str) -> Vec<MuddleCommandHint> {
        Vec::new()
    }
    fn visual_nodes(&self, _current_room: &str) -> Vec<MuddleVisualNode> {
        Vec::new()
    }
    fn export_checkpoint(&self) -> Option<String> {
        None
    }
    fn import_checkpoint(&mut self, checkpoint: &str) -> Result<(), MuddleError> {
        Err(MuddleError::InvalidHostCheckpoint {
            message: format!("host does not support checkpoints: {checkpoint}"),
        })
    }
    fn handle_command(
        &mut self,
        room_id: &str,
        command: &MuddleCommand,
    ) -> Result<MuddleCommandOutcome, MuddleError>;
}

#[derive(Debug, Clone, PartialEq, Eq, DeriveRuneContract)]
#[rune(
    id = "muddle.resource",
    version = "v0",
    kind = "entity",
    requirement = "RUNE-REQ-076"
)]
pub struct MuddleResource {
    #[rune_field(
        required = true,
        sensitivity = "public",
        example = "Embers",
        stability = "stable"
    )]
    pub label: String,
    #[rune_field(
        required = true,
        sensitivity = "public",
        example = "3",
        stability = "stable"
    )]
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, DeriveRuneContract)]
#[rune(
    id = "muddle.inventory_item",
    version = "v0",
    kind = "entity",
    requirement = "RUNE-REQ-076"
)]
pub struct MuddleInventoryItem {
    #[rune_field(
        required = true,
        sensitivity = "public",
        example = "Lantern",
        stability = "stable"
    )]
    pub label: String,
    #[rune_field(
        required = true,
        sensitivity = "public",
        example = "Still lit",
        stability = "stable"
    )]
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, DeriveRuneContract)]
#[rune(
    id = "muddle.command_hint",
    version = "v0",
    kind = "command",
    requirement = "RUNE-REQ-076",
    invariant(
        id = "muddle.command_hint.command.present",
        text = "command is not empty"
    )
)]
pub struct MuddleCommandHint {
    #[rune_field(
        required = true,
        sensitivity = "public",
        example = "look",
        stability = "stable"
    )]
    pub command: String,
    #[rune_field(
        required = true,
        sensitivity = "public",
        example = "Inspect the room",
        stability = "stable"
    )]
    pub description: String,
}

impl MuddleCommand {
    pub fn parse(input: &str) -> Self {
        let mut parts = input.split_whitespace();
        let verb = parts.next().unwrap_or("look").to_ascii_lowercase();
        let target = parts.collect::<Vec<_>>().join(" ");
        let target = if target.is_empty() {
            None
        } else {
            Some(target)
        };

        Self { verb, target }
    }

    pub fn normalized(&self) -> String {
        match &self.target {
            Some(target) => format!("{} {}", self.verb, target),
            None => self.verb.clone(),
        }
    }
}

impl MuddleVisualNode {
    pub fn sprite(
        id: impl Into<String>,
        label: impl Into<String>,
        source: impl Into<String>,
        alt: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            kind: MuddleVisualNodeKind::Sprite,
            label: label.into(),
            sprite: Some(MuddleSpriteRef {
                source: source.into(),
                alt: alt.into(),
                frame: None,
                animation: None,
            }),
            text: None,
            layer: 0,
            x: 0,
            y: 0,
            width: 1,
            height: 1,
            children: Vec::new(),
        }
    }

    pub fn text(id: impl Into<String>, label: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            kind: MuddleVisualNodeKind::Text,
            label: label.into(),
            sprite: None,
            text: Some(text.into()),
            layer: 0,
            x: 0,
            y: 0,
            width: 1,
            height: 1,
            children: Vec::new(),
        }
    }

    pub fn group(
        id: impl Into<String>,
        label: impl Into<String>,
        children: Vec<MuddleVisualNode>,
    ) -> Self {
        Self {
            id: id.into(),
            kind: MuddleVisualNodeKind::Group,
            label: label.into(),
            sprite: None,
            text: None,
            layer: 0,
            x: 0,
            y: 0,
            width: 1,
            height: 1,
            children,
        }
    }

    pub fn with_layer(mut self, layer: i32) -> Self {
        self.layer = layer;
        self
    }

    pub fn with_rect(mut self, x: i32, y: i32, width: i32, height: i32) -> Self {
        self.x = x;
        self.y = y;
        self.width = width;
        self.height = height;
        self
    }

    pub fn with_frame(mut self, frame: impl Into<String>) -> Self {
        if let Some(sprite) = &mut self.sprite {
            sprite.frame = Some(frame.into());
        }
        self
    }

    pub fn with_animation(mut self, animation: impl Into<String>) -> Self {
        if let Some(sprite) = &mut self.sprite {
            sprite.animation = Some(animation.into());
        }
        self
    }
}

impl MuddleRoom {
    pub fn ascii_card(&self) -> String {
        let exits = self
            .exits
            .iter()
            .map(|exit| format!("{} -> {}", exit.command, exit.label))
            .collect::<Vec<_>>()
            .join(" | ");

        format!(
            "+ {title}\n| {description}\n| exits: {exits}",
            title = self.title,
            description = self.description
        )
    }
}

impl MuddleCommandOutcome {
    pub fn stay(response: impl Into<String>) -> Self {
        Self {
            response: response.into(),
            next_room: None,
        }
    }

    pub fn move_to(response: impl Into<String>, next_room: impl Into<String>) -> Self {
        Self {
            response: response.into(),
            next_room: Some(next_room.into()),
        }
    }
}
