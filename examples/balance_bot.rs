use std::process::ExitCode;
use std::thread::available_parallelism;

use juego::bot::driver::play_runs;
use juego::bot::policy::Policy;
use juego::bot::report::{aggregate, render};

const USAGE: &str = "uso: cargo run --release --features sim --example balance_bot -- \
[--runs N] [--policy aleatoria|gulosa|poupadora|todas] [--crest N] [--seed N] [--threads N] [--out ARQUIVO]";

struct Args {
    runs: u64,
    policies: Vec<Policy>,
    crest: u32,
    first_seed: u64,
    threads: usize,
    out: Option<String>,
}

fn parse_args(mut raw: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut args = Args {
        runs: 100,
        policies: Policy::ALL.to_vec(),
        crest: 0,
        first_seed: 1,
        threads: available_parallelism().map_or(1, |cores| cores.get()),
        out: None,
    };
    while let Some(flag) = raw.next() {
        let value = raw
            .next()
            .ok_or_else(|| format!("falta o valor de {flag}"))?;
        let number = || {
            value
                .parse::<u64>()
                .map_err(|_| format!("{flag} pede um número, veio {value}"))
        };
        match flag.as_str() {
            "--runs" => args.runs = number()?,
            "--crest" => args.crest = number()? as u32,
            "--seed" => args.first_seed = number()?,
            "--threads" => args.threads = number()?.max(1) as usize,
            "--out" => args.out = Some(value),
            "--policy" if value == "todas" => args.policies = Policy::ALL.to_vec(),
            "--policy" => {
                let policy = Policy::named(&value)
                    .ok_or_else(|| format!("política desconhecida: {value}"))?;
                args.policies = vec![policy];
            }
            _ => return Err(format!("argumento desconhecido: {flag}")),
        }
    }
    Ok(args)
}

fn main() -> ExitCode {
    let args = match parse_args(std::env::args().skip(1)) {
        Ok(args) => args,
        Err(problem) => {
            eprintln!("{problem}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    let seeds: Vec<u64> = (args.first_seed..args.first_seed + args.runs).collect();
    let reports: Vec<_> = args
        .policies
        .iter()
        .map(|policy| {
            eprintln!("jogando {} runs da política {}", args.runs, policy.name());
            aggregate(
                *policy,
                &play_runs(*policy, args.crest, &seeds, args.threads),
            )
        })
        .collect();
    let title = format!(
        "Bot de balanceamento: Brasão {}, {} runs por política, seeds {} a {}",
        args.crest,
        args.runs,
        args.first_seed,
        args.first_seed + args.runs.saturating_sub(1)
    );
    let text = render(&title, &reports);
    print!("{text}");
    match args
        .out
        .map(|path| std::fs::write(&path, &text).map(|()| path))
    {
        Some(Ok(path)) => eprintln!("relatório salvo em {path}"),
        Some(Err(problem)) => {
            eprintln!("não deu para salvar o relatório: {problem}");
            return ExitCode::FAILURE;
        }
        None => {}
    }
    ExitCode::SUCCESS
}
