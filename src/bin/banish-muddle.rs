use banish::pilgrim_loss_muddle_host;
use muddle_cli::{run_muddle_host_from_env_args, MuddleCliHostInfo};

fn main() -> std::io::Result<()> {
    let mut host = pilgrim_loss_muddle_host();
    run_muddle_host_from_env_args(
        &mut host,
        MuddleCliHostInfo {
            name: "banish-pilgrim-loss",
            description: "BANISH Pilgrim Loss: product-owned MUDDLE host.",
            suggested_commands:
                "`look`, `choose resume`, `inspect manifest`, `go trail`, `resolve loss`, `quit`.",
        },
    )
    .map(|_| ())
}
