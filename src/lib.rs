use std::collections::HashMap;

use muddle_core::{
    MuddleCommand, MuddleCommandHint, MuddleCommandOutcome, MuddleError, MuddleExit, MuddleHost,
    MuddleInventoryItem, MuddleResource, MuddleRoom,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BanishMuddleSurface {
    pub host_name: &'static str,
    pub title: &'static str,
    pub start_room: &'static str,
    pub rooms: Vec<BanishMuddleRoom>,
    pub resources: Vec<BanishMuddlePanelValue>,
    pub objectives: Vec<BanishMuddleObjective>,
    pub commands: Vec<BanishMuddleCommand>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BanishMuddleRoom {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub exits: Vec<BanishMuddleExit>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BanishMuddleExit {
    pub command: &'static str,
    pub target_room: &'static str,
    pub label: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BanishMuddlePanelValue {
    pub label: &'static str,
    pub value: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BanishMuddleObjective {
    pub room_id: &'static str,
    pub text: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BanishMuddleCommand {
    pub room_id: &'static str,
    pub command: &'static str,
    pub description: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BanishPilgrimLossMuddleHost {
    rooms: HashMap<String, MuddleRoom>,
    state: BanishPilgrimLossMuddleState,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BanishPilgrimLossMuddleState {
    pub selected_choice: Option<String>,
    pub manifest_ready: bool,
    pub session_started: bool,
}

pub fn pilgrim_loss_muddle_surface() -> BanishMuddleSurface {
    BanishMuddleSurface {
        host_name: "banish-pilgrim-loss",
        title: "BANISH Pilgrim Loss",
        start_room: "pilgrim-launcher",
        rooms: vec![
            BanishMuddleRoom {
                id: "pilgrim-launcher",
                title: "Pilgrim Loss Launcher",
                description: "Resume a Pilgrim Loss campaign through a launcher card.",
                exits: vec![BanishMuddleExit {
                    command: "go brief",
                    target_room: "campaign-brief",
                    label: "Campaign Brief",
                }],
            },
            BanishMuddleRoom {
                id: "campaign-brief",
                title: "Campaign Brief",
                description: "Review pack, route, anchor, and continuity choices.",
                exits: vec![
                    BanishMuddleExit {
                        command: "go launcher",
                        target_room: "pilgrim-launcher",
                        label: "Pilgrim Loss Launcher",
                    },
                    BanishMuddleExit {
                        command: "go trail",
                        target_room: "migration-trail",
                        label: "Migration Trail",
                    },
                ],
            },
            BanishMuddleRoom {
                id: "migration-trail",
                title: "Migration Trail",
                description: "Resolve visible loss while preserving remembered continuity.",
                exits: vec![BanishMuddleExit {
                    command: "go brief",
                    target_room: "campaign-brief",
                    label: "Campaign Brief",
                }],
            },
        ],
        resources: vec![
            BanishMuddlePanelValue {
                label: "seed",
                value: "slice-smoke",
            },
            BanishMuddlePanelValue {
                label: "priority",
                value: "continuity",
            },
            BanishMuddlePanelValue {
                label: "choice",
                value: "resume",
            },
        ],
        objectives: vec![
            BanishMuddleObjective {
                room_id: "pilgrim-launcher",
                text: "Choose resume to start the Pilgrim Loss launcher session.",
            },
            BanishMuddleObjective {
                room_id: "campaign-brief",
                text: "Inspect the plan and manifest before entering the trail.",
            },
            BanishMuddleObjective {
                room_id: "migration-trail",
                text: "Resolve the visible loss beat and preserve continuity.",
            },
        ],
        commands: vec![
            BanishMuddleCommand {
                room_id: "pilgrim-launcher",
                command: "choose resume",
                description: "Select the launcher resume action.",
            },
            BanishMuddleCommand {
                room_id: "campaign-brief",
                command: "inspect manifest",
                description: "Prepare the save/replay manifest.",
            },
            BanishMuddleCommand {
                room_id: "migration-trail",
                command: "resolve loss",
                description: "Resolve the legible loss beat.",
            },
        ],
    }
}

pub fn pilgrim_loss_muddle_host() -> BanishPilgrimLossMuddleHost {
    BanishPilgrimLossMuddleHost::new(pilgrim_loss_muddle_surface())
}

impl BanishPilgrimLossMuddleHost {
    pub fn new(surface: BanishMuddleSurface) -> Self {
        let rooms = surface
            .rooms
            .into_iter()
            .map(|room| {
                (
                    room.id.to_string(),
                    MuddleRoom {
                        id: room.id.to_string(),
                        title: room.title.to_string(),
                        description: room.description.to_string(),
                        exits: room
                            .exits
                            .into_iter()
                            .map(|exit| MuddleExit {
                                command: exit.command.to_string(),
                                target_room: exit.target_room.to_string(),
                                label: exit.label.to_string(),
                            })
                            .collect(),
                    },
                )
            })
            .collect();

        Self {
            rooms,
            state: BanishPilgrimLossMuddleState {
                selected_choice: None,
                manifest_ready: false,
                session_started: false,
            },
        }
    }

    pub fn state(&self) -> &BanishPilgrimLossMuddleState {
        &self.state
    }

    fn look(&self, room_id: &str) -> Result<MuddleCommandOutcome, MuddleError> {
        let room = self
            .room(room_id)
            .ok_or_else(|| MuddleError::RoomNotFound {
                room_id: room_id.to_string(),
            })?;
        Ok(MuddleCommandOutcome::stay(format!(
            "{}\n| banish: choice={} manifest_ready={} session_started={}",
            room.ascii_card(),
            self.state.selected_choice.as_deref().unwrap_or("none"),
            self.state.manifest_ready,
            self.state.session_started
        )))
    }
}

impl MuddleHost for BanishPilgrimLossMuddleHost {
    fn start_room(&self) -> &str {
        "pilgrim-launcher"
    }

    fn room(&self, room_id: &str) -> Option<&MuddleRoom> {
        self.rooms.get(room_id)
    }

    fn resource_panel(&self) -> Vec<MuddleResource> {
        vec![
            MuddleResource {
                label: "seed".to_string(),
                value: "slice-smoke".to_string(),
            },
            MuddleResource {
                label: "choice".to_string(),
                value: self
                    .state
                    .selected_choice
                    .clone()
                    .unwrap_or_else(|| "none".to_string()),
            },
            MuddleResource {
                label: "manifest".to_string(),
                value: if self.state.manifest_ready {
                    "ready".to_string()
                } else {
                    "pending".to_string()
                },
            },
        ]
    }

    fn inventory_panel(&self) -> Vec<MuddleInventoryItem> {
        let mut items = vec![MuddleInventoryItem {
            label: "memory chest".to_string(),
            detail: "packed continuity anchor".to_string(),
        }];

        if self.state.session_started {
            items.push(MuddleInventoryItem {
                label: "resume token".to_string(),
                detail: "selected launcher choice".to_string(),
            });
        }

        if self.state.manifest_ready {
            items.push(MuddleInventoryItem {
                label: "replay manifest".to_string(),
                detail: "start_run resume_run inspect_targets".to_string(),
            });
        }

        items
    }

    fn map_panel(&self, current_room: &str) -> Option<String> {
        Some(format!(
            "{} Launcher -- {} Brief -- {} Trail",
            marker(current_room, "pilgrim-launcher"),
            marker(current_room, "campaign-brief"),
            marker(current_room, "migration-trail")
        ))
    }

    fn objective_panel(&self, current_room: &str) -> Vec<String> {
        match current_room {
            "pilgrim-launcher" if !self.state.session_started => {
                vec!["Choose resume to start the Pilgrim Loss launcher session.".to_string()]
            }
            "campaign-brief" if !self.state.manifest_ready => {
                vec!["Inspect the manifest before entering the trail.".to_string()]
            }
            "campaign-brief" => vec!["Enter the migration trail.".to_string()],
            "migration-trail" => {
                vec!["Resolve the visible loss beat and preserve continuity.".to_string()]
            }
            _ => Vec::new(),
        }
    }

    fn command_panel(&self, current_room: &str) -> Vec<MuddleCommandHint> {
        match current_room {
            "pilgrim-launcher" => hints(&[
                ("look", "Show the launcher room."),
                ("choose resume", "Select the launcher resume action."),
                ("go brief", "Open the campaign brief."),
            ]),
            "campaign-brief" => hints(&[
                ("look", "Show the campaign brief."),
                ("inspect manifest", "Prepare the save/replay manifest."),
                ("go trail", "Enter the playable migration slice."),
                ("go launcher", "Return to the launcher."),
            ]),
            "migration-trail" => hints(&[
                ("look", "Show the trail room."),
                ("resolve loss", "Resolve the legible loss beat."),
                ("go brief", "Return to the campaign brief."),
            ]),
            _ => Vec::new(),
        }
    }

    fn export_checkpoint(&self) -> Option<String> {
        Some(format!(
            "selected_choice={};manifest_ready={};session_started={}",
            self.state.selected_choice.as_deref().unwrap_or("none"),
            self.state.manifest_ready,
            self.state.session_started
        ))
    }

    fn import_checkpoint(&mut self, checkpoint: &str) -> Result<(), MuddleError> {
        let mut selected_choice = None;
        let mut manifest_ready = None;
        let mut session_started = None;

        for part in checkpoint.split(';') {
            let (key, value) =
                part.split_once('=')
                    .ok_or_else(|| MuddleError::InvalidHostCheckpoint {
                        message: format!("malformed checkpoint field `{part}`"),
                    })?;
            match key {
                "selected_choice" => {
                    selected_choice = Some(if value == "none" {
                        None
                    } else {
                        Some(value.to_string())
                    });
                }
                "manifest_ready" => manifest_ready = Some(parse_checkpoint_bool(key, value)?),
                "session_started" => session_started = Some(parse_checkpoint_bool(key, value)?),
                _ => {
                    return Err(MuddleError::InvalidHostCheckpoint {
                        message: format!("unknown checkpoint field `{key}`"),
                    });
                }
            }
        }

        self.state = BanishPilgrimLossMuddleState {
            selected_choice: selected_choice.ok_or_else(|| MuddleError::InvalidHostCheckpoint {
                message: "missing selected_choice checkpoint field".to_string(),
            })?,
            manifest_ready: manifest_ready.ok_or_else(|| MuddleError::InvalidHostCheckpoint {
                message: "missing manifest_ready checkpoint field".to_string(),
            })?,
            session_started: session_started.ok_or_else(|| MuddleError::InvalidHostCheckpoint {
                message: "missing session_started checkpoint field".to_string(),
            })?,
        };
        Ok(())
    }

    fn handle_command(
        &mut self,
        room_id: &str,
        command: &MuddleCommand,
    ) -> Result<MuddleCommandOutcome, MuddleError> {
        match (room_id, command.normalized().as_str()) {
            (_, "look") | (_, "status") => self.look(room_id),
            ("pilgrim-launcher", "choose resume") | ("pilgrim-launcher", "start") => {
                self.state.selected_choice = Some("resume".to_string());
                self.state.session_started = true;
                Ok(MuddleCommandOutcome::move_to(
                    "You select resume and open the Pilgrim Loss campaign brief.",
                    "campaign-brief",
                ))
            }
            ("pilgrim-launcher", "go brief") => Ok(MuddleCommandOutcome::move_to(
                "You open the Pilgrim Loss campaign brief.",
                "campaign-brief",
            )),
            ("campaign-brief", "go launcher") => Ok(MuddleCommandOutcome::move_to(
                "You return to the launcher.",
                "pilgrim-launcher",
            )),
            ("campaign-brief", "inspect manifest") => {
                self.state.manifest_ready = true;
                Ok(MuddleCommandOutcome::stay(
                    "Manifest ready: start_run, resume_run, replay_contract, inspect_targets.",
                ))
            }
            ("campaign-brief", "go trail") if self.state.session_started => {
                Ok(MuddleCommandOutcome::move_to(
                    "You enter the first migration trail slice.",
                    "migration-trail",
                ))
            }
            ("campaign-brief", "go trail") => Ok(MuddleCommandOutcome::stay(
                "Choose resume before entering the migration trail.",
            )),
            ("migration-trail", "resolve loss") => Ok(MuddleCommandOutcome::stay(
                "Visible loss resolved: packed structures survive, abandoned structures become memory.",
            )),
            ("migration-trail", "go brief") => Ok(MuddleCommandOutcome::move_to(
                "You return to the campaign brief.",
                "campaign-brief",
            )),
            _ => Err(MuddleError::UnknownCommand {
                room_id: room_id.to_string(),
                command: command.clone(),
            }),
        }
    }
}

fn marker(current_room: &str, room_id: &str) -> &'static str {
    if current_room == room_id {
        "@"
    } else {
        "o"
    }
}

fn hints(items: &[(&str, &str)]) -> Vec<MuddleCommandHint> {
    items
        .iter()
        .map(|(command, description)| MuddleCommandHint {
            command: (*command).to_string(),
            description: (*description).to_string(),
        })
        .collect()
}

fn parse_checkpoint_bool(key: &str, value: &str) -> Result<bool, MuddleError> {
    match value {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(MuddleError::InvalidHostCheckpoint {
            message: format!("invalid boolean checkpoint field `{key}={value}`"),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use muddle_core::{MuddleCommand, MuddleSession};

    #[test]
    fn exposes_pilgrim_loss_muddle_surface() {
        let surface = pilgrim_loss_muddle_surface();

        assert_eq!(surface.host_name, "banish-pilgrim-loss");
        assert_eq!(surface.start_room, "pilgrim-launcher");
        assert!(surface
            .rooms
            .iter()
            .any(|room| room.id == "migration-trail"));
        assert!(surface
            .commands
            .iter()
            .any(|command| command.command == "resolve loss"));
    }

    #[test]
    fn product_owned_muddle_host_plays_pilgrim_loss_path() {
        let mut host = pilgrim_loss_muddle_host();
        let mut session = MuddleSession::for_host(&host).expect("host has start room");

        session
            .play_turn(&mut host, MuddleCommand::parse("choose resume"))
            .expect("resume starts session");
        session
            .play_turn(&mut host, MuddleCommand::parse("inspect manifest"))
            .expect("manifest can be inspected");
        session
            .play_turn(&mut host, MuddleCommand::parse("go trail"))
            .expect("started session enters trail");
        session
            .play_turn(&mut host, MuddleCommand::parse("resolve loss"))
            .expect("trail resolves loss");

        assert_eq!(session.current_room, "migration-trail");
        assert!(host.state().manifest_ready);
        assert_eq!(host.resource_panel()[2].value, "ready");
        assert!(host
            .inventory_panel()
            .iter()
            .any(|item| item.label == "replay manifest"));
    }

    #[test]
    fn product_owned_muddle_host_resumes_from_command_save() {
        let mut host = pilgrim_loss_muddle_host();
        let mut session = MuddleSession::for_host(&host).expect("host has start room");
        session
            .play_turn(&mut host, MuddleCommand::parse("choose resume"))
            .expect("resume starts session");
        session
            .play_turn(&mut host, MuddleCommand::parse("inspect manifest"))
            .expect("manifest can be inspected");

        let save = session.save();
        let mut resumed_host = pilgrim_loss_muddle_host();
        let mut resumed = MuddleSession::resume_for_host(&mut resumed_host, &save)
            .expect("session resumes by replaying commands");
        resumed
            .play_turn(&mut resumed_host, MuddleCommand::parse("go trail"))
            .expect("resumed manifest state permits trail entry");

        assert_eq!(resumed.current_room, "migration-trail");
        assert!(resumed_host.state().manifest_ready);
        assert_eq!(
            resumed_host.state().selected_choice.as_deref(),
            Some("resume")
        );
    }

    #[test]
    fn product_owned_muddle_host_resumes_from_checkpoint_save() {
        let mut host = pilgrim_loss_muddle_host();
        let mut session = MuddleSession::for_host(&host).expect("host has start room");
        session
            .play_turn(&mut host, MuddleCommand::parse("choose resume"))
            .expect("resume starts session");
        session
            .play_turn(&mut host, MuddleCommand::parse("inspect manifest"))
            .expect("manifest can be inspected");

        let save = session.save_for_host(&host);
        assert_eq!(
            save.host_checkpoint.as_deref(),
            Some("selected_choice=resume;manifest_ready=true;session_started=true")
        );

        let checkpoint_only_save = muddle_core::MuddleSessionSave {
            current_room: "campaign-brief".to_string(),
            commands: vec!["go brief".to_string()],
            host_checkpoint: save.host_checkpoint,
        };
        let mut resumed_host = pilgrim_loss_muddle_host();
        let mut resumed = MuddleSession::resume_for_host(&mut resumed_host, &checkpoint_only_save)
            .expect("session resumes from host checkpoint");
        resumed
            .play_turn(&mut resumed_host, MuddleCommand::parse("go trail"))
            .expect("checkpoint restored started session");

        assert_eq!(resumed.current_room, "migration-trail");
        assert!(resumed_host.state().manifest_ready);
        assert_eq!(
            resumed_host.state().selected_choice.as_deref(),
            Some("resume")
        );
    }
}
