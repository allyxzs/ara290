//! CLI do ARA 290 · Privacidade em Comunidades.
use std::process::ExitCode;

use ara290::grafico::gerar_grafico;
use ara290::json::analisar_json;
use ara290::nucleo::{analisar, executar_demo, formatar, validar_entrada};
use ara290::servidor::servir;
use ara290::{PORTA_PADRAO, VERSAO};

const AJUDA: &str = "ARA 290 · Privacidade em Comunidades — consentimento e limites do compartilhamento

Uso:
  ara290 demo                          demonstração determinística offline
  ara290 avaliar <arquivo.json>        monta a matriz de consentimento do arquivo
  ara290 grafico <saida.svg>           grava o SVG (risco por dado)
  ara290 serve [--porta N]             sobe a UI em 127.0.0.1:2900
  ara290 --version                     versão
  ara290 ajuda                         esta ajuda

Local e privado: nada sai da sua máquina; segredos são mascarados.";

fn executar(args: &[String]) -> Result<(), (String, u8)> {
    let comando = args.first().map(String::as_str).unwrap_or("ajuda");
    let resto = &args[1.min(args.len())..];
    match comando {
        "ajuda" | "--help" | "-h" => {
            println!("{AJUDA}");
            Ok(())
        }
        "--version" | "-v" => {
            println!("ara290 {VERSAO}");
            Ok(())
        }
        "demo" => {
            println!("{}", formatar(&executar_demo()));
            Ok(())
        }
        "avaliar" => {
            let caminho = resto
                .first()
                .ok_or(("uso: ara290 avaliar <arquivo.json>".to_string(), 1))?;
            let conteudo = std::fs::read_to_string(caminho).map_err(|_| {
                (format!("não consegui ler JSON válido de {caminho}"), 1)
            })?;
            let dados = analisar_json(&conteudo)
                .map_err(|e| (format!("JSON inválido em {caminho}: {e}"), 1))?;
            let entrada = validar_entrada(&dados).map_err(|e| (e, 1))?;
            println!("{}", formatar(&analisar(&entrada)));
            Ok(())
        }
        "grafico" => {
            let caminho = resto
                .first()
                .ok_or(("uso: ara290 grafico <saida.svg>".to_string(), 1))?;
            std::fs::write(caminho, gerar_grafico())
                .map_err(|e| (format!("não consegui gravar {caminho}: {e}"), 1))
        }
        "serve" => {
            let mut porta = PORTA_PADRAO;
            if let Some(i) = resto.iter().position(|a| a == "--porta") {
                porta = resto
                    .get(i + 1)
                    .and_then(|v| v.parse().ok())
                    .filter(|p| *p >= 1)
                    .ok_or(("--porta precisa de um número entre 1 e 65535".to_string(), 1))?;
            }
            servir(porta).map_err(|e| (e, 1))
        }
        outro => Err((format!("comando desconhecido: {outro}\n\n{AJUDA}"), 2)),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err((mensagem, codigo)) => {
            eprintln!("erro: {mensagem}");
            ExitCode::from(codigo)
        }
    }
}
