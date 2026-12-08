use std::collections::HashMap;

use muddle_core::{
    MuddleCommand, MuddleCommandHint, MuddleCommandOutcome, MuddleError, MuddleExit, MuddleHost,
    MuddleInventoryItem, MuddleResource, MuddleRoom, MuddleVisualNode,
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
    pub route_scouted: bool,
    pub supplies_secured: bool,
    pub loss_resolved: bool,
    pub hearth_lit: bool,
    pub closeout_ready: bool,
    pub supplies: i32,
    pub continuity: i32,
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
                description: "Scout the lowland route and choose what the settlement can carry.",
                exits: vec![
                    BanishMuddleExit {
                        command: "go brief",
                        target_room: "campaign-brief",
                        label: "Campaign Brief",
                    },
                    BanishMuddleExit {
                        command: "go crossing",
                        target_room: "loss-crossing",
                        label: "Loss Crossing",
                    },
                ],
            },
            BanishMuddleRoom {
                id: "loss-crossing",
                title: "Loss Crossing",
                description:
                    "Commit the painful trade: what is carried forward and what becomes memory.",
                exits: vec![
                    BanishMuddleExit {
                        command: "go trail",
                        target_room: "migration-trail",
                        label: "Migration Trail",
                    },
                    BanishMuddleExit {
                        command: "go camp",
                        target_room: "winter-camp",
                        label: "Winter Camp",
                    },
                ],
            },
            BanishMuddleRoom {
                id: "winter-camp",
                title: "Winter Camp",
                description:
                    "Close the slice by lighting the remembered hearth and recording continuity.",
                exits: vec![BanishMuddleExit {
                    command: "go crossing",
                    target_room: "loss-crossing",
                    label: "Loss Crossing",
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
                label: "supplies",
                value: "3",
            },
            BanishMuddlePanelValue {
                label: "continuity",
                value: "0",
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
                text: "Scout the route, ration supplies, then enter the loss crossing.",
            },
            BanishMuddleObjective {
                room_id: "loss-crossing",
                text: "Resolve the visible loss beat and preserve continuity.",
            },
            BanishMuddleObjective {
                room_id: "winter-camp",
                text: "Light the hearth and close out the migration slice.",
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
                room_id: "campaign-brief",
                command: "pack memory",
                description: "Pack the memory chest as the continuity anchor.",
            },
            BanishMuddleCommand {
                room_id: "migration-trail",
                command: "scout route",
                description: "Reveal the safer lowland crossing.",
            },
            BanishMuddleCommand {
                room_id: "migration-trail",
                command: "ration supplies",
                description: "Spend supplies carefully before the crossing.",
            },
            BanishMuddleCommand {
                room_id: "loss-crossing",
                command: "resolve loss",
                description: "Resolve the legible loss beat.",
            },
            BanishMuddleCommand {
                room_id: "winter-camp",
                command: "light hearth",
                description: "Turn carried memory into a settlement hearth.",
            },
            BanishMuddleCommand {
                room_id: "winter-camp",
                command: "closeout",
                description: "End the vertical slice with the settlement alive.",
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
                route_scouted: false,
                supplies_secured: false,
                loss_resolved: false,
                hearth_lit: false,
                closeout_ready: false,
                supplies: 3,
                continuity: 0,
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
            "{}\n| banish: choice={} manifest_ready={} session_started={} route_scouted={} supplies={} continuity={} loss_resolved={} hearth_lit={} closeout_ready={}",
            room.ascii_card(),
            self.state.selected_choice.as_deref().unwrap_or("none"),
            self.state.manifest_ready,
            self.state.session_started,
            self.state.route_scouted,
            self.state.supplies,
            self.state.continuity,
            self.state.loss_resolved,
            self.state.hearth_lit,
            self.state.closeout_ready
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
            MuddleResource {
                label: "supplies".to_string(),
                value: self.state.supplies.to_string(),
            },
            MuddleResource {
                label: "continuity".to_string(),
                value: self.state.continuity.to_string(),
            },
            MuddleResource {
                label: "closeout".to_string(),
                value: if self.state.closeout_ready {
                    "complete".to_string()
                } else {
                    "open".to_string()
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

        if self.state.route_scouted {
            items.push(MuddleInventoryItem {
                label: "lowland route".to_string(),
                detail: "scouted before the crossing".to_string(),
            });
        }

        if self.state.loss_resolved {
            items.push(MuddleInventoryItem {
                label: "remembered beams".to_string(),
                detail: "abandoned structures became usable memory".to_string(),
            });
        }

        if self.state.hearth_lit {
            items.push(MuddleInventoryItem {
                label: "winter hearth".to_string(),
                detail: "continuity converted into shelter".to_string(),
            });
        }

        items
    }

    fn map_panel(&self, current_room: &str) -> Option<String> {
        Some(format!(
            "{} Launcher -- {} Brief -- {} Trail -- {} Crossing -- {} Camp",
            marker(current_room, "pilgrim-launcher"),
            marker(current_room, "campaign-brief"),
            marker(current_room, "migration-trail"),
            marker(current_room, "loss-crossing"),
            marker(current_room, "winter-camp")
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
            "campaign-brief" if self.state.continuity == 0 => {
                vec!["Pack memory before the crossing so continuity can survive.".to_string()]
            }
            "campaign-brief" => vec!["Enter the migration trail.".to_string()],
            "migration-trail" if !self.state.route_scouted => {
                vec!["Scout the route before committing the settlement.".to_string()]
            }
            "migration-trail" if !self.state.supplies_secured => {
                vec!["Ration supplies so the crossing has a winter buffer.".to_string()]
            }
            "migration-trail" => vec!["Enter the loss crossing.".to_string()],
            "loss-crossing" if !self.state.loss_resolved => {
                vec!["Resolve visible loss and decide what becomes memory.".to_string()]
            }
            "loss-crossing" => {
                vec!["Move the survivors into winter camp.".to_string()]
            }
            "winter-camp" if !self.state.hearth_lit => {
                vec!["Light the hearth from the carried memory chest.".to_string()]
            }
            "winter-camp" if !self.state.closeout_ready => {
                vec!["Close out the slice with the settlement alive.".to_string()]
            }
            "winter-camp" => {
                vec!["Slice complete: save, export, or restart for another route.".to_string()]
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
                ("pack memory", "Pack the memory chest continuity anchor."),
                ("go trail", "Enter the playable migration slice."),
                ("go launcher", "Return to the launcher."),
            ]),
            "migration-trail" => hints(&[
                ("look", "Show the trail room."),
                ("scout route", "Reveal the safer lowland crossing."),
                ("ration supplies", "Prepare the settlement's winter buffer."),
                ("go crossing", "Enter the loss crossing."),
                ("go brief", "Return to the campaign brief."),
            ]),
            "loss-crossing" => hints(&[
                ("look", "Show the loss crossing."),
                ("resolve loss", "Resolve the legible loss beat."),
                ("go camp", "Move to winter camp after resolving loss."),
                ("go trail", "Return to the migration trail."),
            ]),
            "winter-camp" => hints(&[
                ("look", "Show the winter camp."),
                ("light hearth", "Convert carried memory into shelter."),
                ("closeout", "Complete the playable slice."),
                ("go crossing", "Return to the loss crossing."),
            ]),
            _ => Vec::new(),
        }
    }

    fn visual_nodes(&self, current_room: &str) -> Vec<MuddleVisualNode> {
        let mut children = vec![
            MuddleVisualNode::sprite(
                "pilgrim-loss-map",
                "Pilgrim Loss route",
                "sprites/banish/pilgrim-loss-route.png",
                "A playable overworld surface for the Pilgrim Loss slice, not a menu strip.",
            )
            .with_layer(0)
            .with_rect(0, 0, 10, 4),
            MuddleVisualNode::sprite(
                "game-world-surface",
                "Game world surface",
                "sprites/banish/game-world-surface.png",
                "The visible video-game world plane: launcher clearing, trail, crossing, and camp are spaces the player moves through.",
            )
            .with_layer(1)
            .with_rect(0, 1, 10, 4)
            .with_frame("scouted"),
            MuddleVisualNode::sprite(
                "camera-vignette",
                "Camera frame",
                "sprites/banish/camera-vignette.png",
                "A game camera frame around the world surface.",
            )
            .with_layer(2)
            .with_rect(0, 0, 10, 5)
            .with_frame("ready"),
            MuddleVisualNode::sprite(
                "player-avatar",
                "Pilgrim avatar",
                "sprites/banish/pilgrim-avatar.png",
                format!("Player avatar standing in {current_room}."),
            )
            .with_layer(16)
            .with_rect(
                match current_room {
                    "pilgrim-launcher" | "campaign-brief" => 1,
                    "migration-trail" => 4,
                    "loss-crossing" => 6,
                    "winter-camp" => 8,
                    _ => 1,
                },
                3,
                1,
                1,
            )
            .with_frame(if self.state.loss_resolved {
                "resolved"
            } else {
                "ready"
            }),
            MuddleVisualNode::sprite(
                "terrain-ridge",
                "Terrain ridge",
                "sprites/banish/terrain-ridge.png",
                "A low ridge gives the route physical height and direction.",
            )
            .with_layer(5)
            .with_rect(2, 2, 5, 1)
            .with_frame("scouted"),
            MuddleVisualNode::sprite(
                "river-crossing-surface",
                "River crossing",
                "sprites/banish/river-crossing.png",
                "The visible loss crossing as a place on the game map.",
            )
            .with_layer(6)
            .with_rect(6, 3, 2, 1)
            .with_frame(if self.state.loss_resolved {
                "resolved"
            } else {
                "ready"
            }),
            MuddleVisualNode::sprite(
                "game-hud-strip",
                "Game HUD",
                "sprites/banish/game-hud-strip.png",
                "In-world HUD strip for manifest, route, loss, hearth, and closeout state.",
            )
            .with_layer(25)
            .with_rect(0, 5, 10, 1)
            .with_frame(if self.state.closeout_ready {
                "lit"
            } else {
                "ready"
            }),
            MuddleVisualNode::text("current-room-label", "Current room", current_room)
                .with_layer(30)
                .with_rect(1, 0, 4, 1),
            banish_room_token(
                "launcher-token",
                "Launcher",
                "pilgrim-launcher",
                current_room,
                1,
            ),
            banish_room_token("brief-token", "Brief", "campaign-brief", current_room, 2),
            banish_room_token("trail-token", "Trail", "migration-trail", current_room, 3),
            banish_room_token(
                "crossing-token",
                "Crossing",
                "loss-crossing",
                current_room,
                4,
            ),
            banish_room_token("camp-token", "Camp", "winter-camp", current_room, 5),
        ];

        if self.state.manifest_ready {
            children.push(
                MuddleVisualNode::sprite(
                    "manifest-ready-badge",
                    "Manifest ready",
                    "sprites/banish/replay-manifest.png",
                    "Replay manifest ready badge.",
                )
                .with_layer(20)
                .with_rect(1, 5, 2, 1)
                .with_frame("ready"),
            );
        }
        if self.state.route_scouted {
            children.push(
                MuddleVisualNode::sprite(
                    "route-scouted-badge",
                    "Route scouted",
                    "sprites/banish/lowland-route.png",
                    "Lowland route scouted badge.",
                )
                .with_layer(20)
                .with_rect(3, 5, 2, 1)
                .with_frame("scouted"),
            );
        }
        if self.state.loss_resolved {
            children.push(
                MuddleVisualNode::sprite(
                    "loss-resolved-badge",
                    "Loss resolved",
                    "sprites/banish/remembered-beams.png",
                    "Remembered beams recovered from visible loss.",
                )
                .with_layer(20)
                .with_rect(5, 5, 2, 1)
                .with_frame("resolved"),
            );
        }
        if self.state.hearth_lit {
            children.push(
                MuddleVisualNode::sprite(
                    "hearth-lit-badge",
                    "Hearth lit",
                    "sprites/banish/winter-hearth.png",
                    "Winter hearth lit badge.",
                )
                .with_layer(20)
                .with_rect(7, 5, 2, 1)
                .with_frame("lit")
                .with_animation("pulse"),
            );
        }

        vec![MuddleVisualNode::group(
            "pilgrim-loss-scene",
            "Pilgrim Loss scene",
            children,
        )]
    }

    fn export_checkpoint(&self) -> Option<String> {
        Some(format!(
            "selected_choice={};manifest_ready={};session_started={};route_scouted={};supplies_secured={};loss_resolved={};hearth_lit={};closeout_ready={};supplies={};continuity={}",
            self.state.selected_choice.as_deref().unwrap_or("none"),
            self.state.manifest_ready,
            self.state.session_started,
            self.state.route_scouted,
            self.state.supplies_secured,
            self.state.loss_resolved,
            self.state.hearth_lit,
            self.state.closeout_ready,
            self.state.supplies,
            self.state.continuity
        ))
    }

    fn import_checkpoint(&mut self, checkpoint: &str) -> Result<(), MuddleError> {
        let mut selected_choice = None;
        let mut manifest_ready = None;
        let mut session_started = None;
        let mut route_scouted = None;
        let mut supplies_secured = None;
        let mut loss_resolved = None;
        let mut hearth_lit = None;
        let mut closeout_ready = None;
        let mut supplies = None;
        let mut continuity = None;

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
                "route_scouted" => route_scouted = Some(parse_checkpoint_bool(key, value)?),
                "supplies_secured" => supplies_secured = Some(parse_checkpoint_bool(key, value)?),
                "loss_resolved" => loss_resolved = Some(parse_checkpoint_bool(key, value)?),
                "hearth_lit" => hearth_lit = Some(parse_checkpoint_bool(key, value)?),
                "closeout_ready" => closeout_ready = Some(parse_checkpoint_bool(key, value)?),
                "supplies" => supplies = Some(parse_checkpoint_i32(key, value)?),
                "continuity" => continuity = Some(parse_checkpoint_i32(key, value)?),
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
            route_scouted: route_scouted.unwrap_or(false),
            supplies_secured: supplies_secured.unwrap_or(false),
            loss_resolved: loss_resolved.unwrap_or(false),
            hearth_lit: hearth_lit.unwrap_or(false),
            closeout_ready: closeout_ready.unwrap_or(false),
            supplies: supplies.unwrap_or(3),
            continuity: continuity.unwrap_or(0),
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
            (_, "go camp") if !self.state.loss_resolved => Ok(MuddleCommandOutcome::stay(
                "Winter camp is the destination, but the crossing loss must be resolved before the route is safe.",
            )),
            (_, "resolve loss") if room_id != "loss-crossing" => Ok(MuddleCommandOutcome::stay(
                "The visible loss has to be faced at the crossing. Scout, ration, and go crossing first.",
            )),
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
            ("campaign-brief", "pack memory") => {
                if self.state.continuity == 0 {
                    self.state.continuity = 1;
                }
                Ok(MuddleCommandOutcome::stay(
                    "Memory chest packed: names, beam marks, and the old hearth-stone are ready to carry.",
                ))
            }
            ("campaign-brief", "go trail")
                if self.state.session_started && self.state.manifest_ready =>
            {
                Ok(MuddleCommandOutcome::move_to(
                    "You enter the first migration trail slice.",
                    "migration-trail",
                ))
            }
            ("campaign-brief", "go trail") if !self.state.manifest_ready => Ok(
                MuddleCommandOutcome::stay("Inspect the manifest before entering the trail."),
            ),
            ("campaign-brief", "go trail") => Ok(MuddleCommandOutcome::stay(
                "Choose resume before entering the migration trail.",
            )),
            ("migration-trail", "scout route") => {
                self.state.route_scouted = true;
                Ok(MuddleCommandOutcome::stay(
                    "Scouts mark the lowland crossing and flag which wagons must be abandoned before dark.",
                ))
            }
            ("migration-trail", "ration supplies") => {
                if !self.state.supplies_secured {
                    self.state.supplies = (self.state.supplies - 1).max(0);
                    self.state.supplies_secured = true;
                }
                Ok(MuddleCommandOutcome::stay(
                    "Supplies rationed: one crate becomes a winter buffer instead of trail comfort.",
                ))
            }
            ("migration-trail", "go crossing")
                if self.state.route_scouted && self.state.supplies_secured =>
            {
                Ok(MuddleCommandOutcome::move_to(
                    "The settlement reaches the lowland loss crossing with scouts and rations ready.",
                    "loss-crossing",
                ))
            }
            ("migration-trail", "go crossing") => Ok(MuddleCommandOutcome::stay(
                "Scout the route and ration supplies before the crossing.",
            )),
            ("migration-trail", "go brief") => Ok(MuddleCommandOutcome::move_to(
                "You return to the campaign brief.",
                "campaign-brief",
            )),
            ("loss-crossing", "resolve loss") => {
                if !self.state.loss_resolved {
                    self.state.loss_resolved = true;
                    self.state.continuity += 2;
                }
                Ok(MuddleCommandOutcome::stay(
                    "Visible loss resolved: packed structures survive, abandoned structures become memory.",
                ))
            }
            ("loss-crossing", "go camp") if self.state.loss_resolved => {
                Ok(MuddleCommandOutcome::move_to(
                    "Survivors carry the named beams into the first winter camp.",
                    "winter-camp",
                ))
            }
            ("loss-crossing", "go camp") => Ok(MuddleCommandOutcome::stay(
                "Resolve the visible loss before moving to winter camp.",
            )),
            ("loss-crossing", "go trail") => Ok(MuddleCommandOutcome::move_to(
                "You step back from the crossing to reconsider the trail.",
                "migration-trail",
            )),
            ("winter-camp", "light hearth") if self.state.loss_resolved => {
                self.state.hearth_lit = true;
                self.state.continuity += 1;
                Ok(MuddleCommandOutcome::stay(
                    "The old hearth-stone catches. The settlement has a remembered center again.",
                ))
            }
            ("winter-camp", "light hearth") => Ok(MuddleCommandOutcome::stay(
                "The hearth needs resolved memory from the crossing first.",
            )),
            ("winter-camp", "closeout") if self.state.hearth_lit => {
                self.state.closeout_ready = true;
                Ok(MuddleCommandOutcome::stay(
                    "Pilgrim Loss slice complete: a smaller camp survives with continuity recorded.",
                ))
            }
            ("winter-camp", "closeout") => Ok(MuddleCommandOutcome::stay(
                "Light the hearth before closing out the slice.",
            )),
            ("winter-camp", "go crossing") => Ok(MuddleCommandOutcome::move_to(
                "You return to the loss crossing.",
                "loss-crossing",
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

fn banish_room_token(
    id: &str,
    label: &str,
    room_id: &str,
    current_room: &str,
    order: i32,
) -> MuddleVisualNode {
    let frame = if current_room == room_id {
        "active"
    } else {
        "idle"
    };
    MuddleVisualNode::sprite(
        id,
        label,
        format!("sprites/banish/{room_id}.png"),
        format!("{label} room token"),
    )
    .with_layer(10)
    .with_rect(order * 2 - 1, 2, 1, 1)
    .with_frame(frame)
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

fn parse_checkpoint_i32(key: &str, value: &str) -> Result<i32, MuddleError> {
    value
        .parse::<i32>()
        .map_err(|_| MuddleError::InvalidHostCheckpoint {
            message: format!("invalid integer checkpoint field `{key}={value}`"),
        })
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
        assert!(surface.rooms.iter().any(|room| room.id == "winter-camp"));
        assert!(surface
            .commands
            .iter()
            .any(|command| command.command == "closeout"));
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
            .play_turn(&mut host, MuddleCommand::parse("pack memory"))
            .expect("memory can be packed");
        session
            .play_turn(&mut host, MuddleCommand::parse("go trail"))
            .expect("started session enters trail");
        session
            .play_turn(&mut host, MuddleCommand::parse("scout route"))
            .expect("route can be scouted");
        session
            .play_turn(&mut host, MuddleCommand::parse("ration supplies"))
            .expect("supplies can be rationed");
        session
            .play_turn(&mut host, MuddleCommand::parse("go crossing"))
            .expect("prepared session enters crossing");
        session
            .play_turn(&mut host, MuddleCommand::parse("resolve loss"))
            .expect("crossing resolves loss");
        session
            .play_turn(&mut host, MuddleCommand::parse("go camp"))
            .expect("resolved loss reaches camp");
        session
            .play_turn(&mut host, MuddleCommand::parse("light hearth"))
            .expect("camp lights hearth");
        session
            .play_turn(&mut host, MuddleCommand::parse("closeout"))
            .expect("slice closes out");

        assert_eq!(session.current_room, "winter-camp");
        assert!(host.state().manifest_ready);
        assert!(host.state().closeout_ready);
        assert_eq!(host.state().continuity, 4);
        assert_eq!(host.resource_panel()[2].value, "ready");
        assert!(host
            .inventory_panel()
            .iter()
            .any(|item| item.label == "replay manifest"));
    }

    #[test]
    fn product_owned_muddle_host_guides_friction_commands() {
        let mut host = pilgrim_loss_muddle_host();
        let mut session = MuddleSession::for_host(&host).expect("host has start room");
        for command in [
            "go camp",
            "choose resume",
            "inspect manifest",
            "pack memory",
            "go trail",
            "resolve loss",
            "scout route",
            "ration supplies",
            "go crossing",
            "resolve loss",
            "go camp",
            "light hearth",
            "closeout",
        ] {
            session
                .play_turn(&mut host, MuddleCommand::parse(command))
                .expect("friction command remains guided");
        }

        assert_eq!(session.current_room, "winter-camp");
        assert!(host.state().closeout_ready);
    }

    #[test]
    fn product_owned_muddle_host_emits_visual_scene_nodes() {
        let mut host = pilgrim_loss_muddle_host();
        let mut session = MuddleSession::for_host(&host).expect("host has start room");
        for command in [
            "choose resume",
            "inspect manifest",
            "pack memory",
            "go trail",
            "scout route",
            "ration supplies",
            "go crossing",
            "resolve loss",
            "go camp",
            "light hearth",
        ] {
            session
                .play_turn(&mut host, MuddleCommand::parse(command))
                .expect("command plays");
        }

        let visuals = host.visual_nodes(&session.current_room);
        let scene = visuals
            .iter()
            .find(|node| node.id == "pilgrim-loss-scene")
            .expect("scene group exists");
        assert!(scene.children.iter().any(|node| node.id == "camp-token"));
        assert!(scene
            .children
            .iter()
            .any(|node| node.id == "game-world-surface"));
        assert!(scene.children.iter().any(|node| node.id == "player-avatar"));
        assert!(scene
            .children
            .iter()
            .any(|node| node.id == "game-hud-strip"));
        assert!(scene
            .children
            .iter()
            .any(|node| node.id == "hearth-lit-badge"));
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
            Some("selected_choice=resume;manifest_ready=true;session_started=true;route_scouted=false;supplies_secured=false;loss_resolved=false;hearth_lit=false;closeout_ready=false;supplies=3;continuity=0")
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
