use banish::pilgrim_loss_muddle_host;
use muddle_window::{run_muddle_window_hosts_from_env_args, MuddleWindowHostRegistration};

fn main() -> std::io::Result<()> {
    run_muddle_window_hosts_from_env_args(vec![MuddleWindowHostRegistration {
        name: "banish-pilgrim-loss",
        category: "Games",
        description: "BANISH Pilgrim Loss: product-owned MUDDLE window host.",
        suggested_commands:
            "`look`, `choose resume`, `inspect manifest`, `go trail`, `resolve loss`.",
        create: || Box::new(pilgrim_loss_muddle_host()),
    }])
}
