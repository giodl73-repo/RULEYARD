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

#[cfg(test)]
mod tests {
    use super::*;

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
}
