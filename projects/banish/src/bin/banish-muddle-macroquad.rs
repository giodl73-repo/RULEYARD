use banish::pilgrim_loss_muddle_host;
use macroquad::prelude::*;
use muddle_core::MuddleClientHostRegistration;
use muddle_macroquad::{
    apply_default_macroquad_paths, macroquad_usage, macroquad_window_conf,
    parse_macroquad_run_options, run_muddle_macroquad_hosts, MuddleMacroquadRunConfig,
};

const HOST_NAME: &str = "banish-pilgrim-loss";

fn window_conf() -> Conf {
    macroquad_window_conf("BANISH Pilgrim Loss")
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut options = match parse_macroquad_run_options(std::env::args().skip(1)) {
        Ok(options) => options,
        Err(error) => {
            eprintln!("{error}");
            eprintln!("{}", macroquad_usage());
            std::process::exit(1);
        }
    };
    if options.host_name.is_none() && !options.list_hosts && !options.show_help {
        options.host_name = Some(HOST_NAME.to_string());
    }
    apply_default_macroquad_paths(
        &mut options,
        "pilgrim-loss.macroquad.muddle",
        "pilgrim-loss.macroquad.txt",
        "pilgrim-loss.import.muddle",
        "pilgrim-loss.export.muddle",
    );

    let registrations = vec![MuddleClientHostRegistration {
        name: HOST_NAME,
        category: "Games",
        description: "BANISH Pilgrim Loss: native visible vertical slice.",
        suggested_commands:
            "`choose resume`, `inspect manifest`, `pack memory`, `go trail`, `scout route`, `ration supplies`, `go crossing`, `resolve loss`, `go camp`, `light hearth`, `closeout`.",
        create: || Box::new(pilgrim_loss_muddle_host()),
    }];

    let config = MuddleMacroquadRunConfig {
        screen_title: "BANISH Pilgrim Loss".to_string(),
    };
    if let Err(error) = run_muddle_macroquad_hosts(registrations, options, config).await {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
