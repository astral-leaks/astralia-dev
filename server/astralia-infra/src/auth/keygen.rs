use astralia_infra::keys::{ensure, generate, read, verify, verify_dispatch};
use std::{collections::BTreeMap, env, path::PathBuf, process::ExitCode};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

fn main() -> ExitCode {
    if run().is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
fn run() -> Result<()> {
    let mut args = env::args_os().skip(1);
    let command = args.next().ok_or("")?.into_string().map_err(|_| "")?;
    let allowed: &[&str] = match command.as_str() {
        "init" | "dispatch" => &["--output"],
        "generate" => &["--output", "--client-public-key", "--key-id"],
        "verify" => &["--directory"],
        "verify-dispatch" => &["--seed", "--key"],
        _ => return Err("".into()),
    };
    let mut options = BTreeMap::new();
    while let Some(flag) = args.next() {
        let flag = flag.into_string().map_err(|_| "")?;
        let value = args.next().ok_or("")?;
        if !allowed.contains(&flag.as_str())
            || value.is_empty()
            || value.to_string_lossy().starts_with("--")
            || options.insert(flag, value).is_some()
        {
            return Err("".into());
        }
    }
    let required =
        |name: &str| -> Result<PathBuf> { Ok(PathBuf::from(options.get(name).ok_or("")?)) };
    match command.as_str() {
        "init" => ensure(&required("--output")?),
        "generate" | "dispatch" => {
            let client = options.get("--client-public-key").map(PathBuf::from);
            let id = match (client.is_some(), options.get("--key-id")) {
                (true, Some(value)) => value
                    .to_string_lossy()
                    .parse::<std::num::NonZeroU32>()?
                    .get(),
                (true, None) => rand::random_range(1..=u32::MAX),
                (false, Some(_)) => return Err("".into()),
                (false, None) => 0,
            };
            generate(
                &required("--output")?,
                command == "generate",
                client.as_deref(),
                id,
            )
        }
        "verify" => verify(&required("--directory")?, false),
        "verify-dispatch" => {
            verify_dispatch(&read(&required("--seed")?)?, &read(&required("--key")?)?)
        }
        _ => Err("".into()),
    }
}
