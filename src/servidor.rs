//! Servidor HTTP local (std::net) — só 127.0.0.1, sem crates.
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::json::{analisar_json, texto};
use crate::nucleo::{analisar, executar_demo, resultado_json, validar_entrada};
use crate::web::PAGINA;
use crate::{PORTA_PADRAO, VERSAO};

const LIMITE_CORPO: usize = 1024 * 1024;

pub fn criar_listener(porta: u16) -> std::io::Result<TcpListener> {
    TcpListener::bind(("127.0.0.1", porta))
}

fn responder(stream: &mut TcpStream, status: u16, tipo: &str, corpo: &str) {
    let razao = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "Internal Server Error",
    };
    let resposta = format!(
        "HTTP/1.1 {status} {razao}\r\ncontent-type: {tipo}; charset=utf-8\r\n\
         content-length: {}\r\ncache-control: no-store\r\nconnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

fn responder_erro(stream: &mut TcpStream, status: u16, erro: &str) {
    responder(
        stream,
        status,
        "application/json",
        &format!("{{\"ok\":false,\"erro\":{}}}", texto(erro)),
    );
}

pub fn atender(mut stream: TcpStream) {
    let mut buffer = Vec::new();
    let mut pedaco = [0u8; 8192];
    // Lê até o fim dos cabeçalhos e depois o corpo pelo content-length.
    let mut cabecalho_fim = None;
    let mut tamanho_corpo = 0usize;
    loop {
        match stream.read(&mut pedaco) {
            Ok(0) => break,
            Ok(n) => buffer.extend_from_slice(&pedaco[..n]),
            Err(_) => return,
        }
        if cabecalho_fim.is_none() {
            if let Some(pos) = buffer.windows(4).position(|j| j == b"\r\n\r\n") {
                cabecalho_fim = Some(pos + 4);
                let cabecalho = String::from_utf8_lossy(&buffer[..pos]).to_lowercase();
                for linha in cabecalho.lines() {
                    if let Some(valor) = linha.strip_prefix("content-length:") {
                        tamanho_corpo = valor.trim().parse().unwrap_or(0);
                    }
                }
                if tamanho_corpo > LIMITE_CORPO {
                    responder_erro(&mut stream, 400, "corpo da requisição grande demais");
                    return;
                }
            }
        }
        if let Some(fim) = cabecalho_fim {
            if buffer.len() >= fim + tamanho_corpo {
                break;
            }
        }
        if buffer.len() > LIMITE_CORPO + 65536 {
            responder_erro(&mut stream, 400, "requisição grande demais");
            return;
        }
    }
    let Some(fim) = cabecalho_fim else { return };
    let cabecalho = String::from_utf8_lossy(&buffer[..fim]).to_string();
    let mut partes = cabecalho.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let caminho_bruto = partes.next().unwrap_or("/");
    let caminho = caminho_bruto.split('?').next().unwrap_or("/");
    let corpo = String::from_utf8_lossy(&buffer[fim..]).to_string();

    match (metodo, caminho) {
        ("GET", "/") => responder(&mut stream, 200, "text/html", PAGINA),
        ("GET", "/api/health") => responder(
            &mut stream,
            200,
            "application/json",
            &format!(
                "{{\"ok\":true,\"agente\":\"ara290\",\"nome\":\"Privacidade em Comunidades\",\"versao\":\"{VERSAO}\",\"porta\":{PORTA_PADRAO}}}"
            ),
        ),
        ("GET", "/api/demo") => responder(
            &mut stream,
            200,
            "application/json",
            &format!("{{\"ok\":true,\"resultado\":{}}}", resultado_json(&executar_demo())),
        ),
        ("POST", "/api/avaliar") => match analisar_json(&corpo)
            .and_then(|dados| validar_entrada(&dados))
        {
            Ok(entrada) => responder(
                &mut stream,
                200,
                "application/json",
                &format!(
                    "{{\"ok\":true,\"resultado\":{}}}",
                    resultado_json(&analisar(&entrada))
                ),
            ),
            Err(erro) => responder_erro(&mut stream, 400, &erro),
        },
        (_, "/api/avaliar") => responder_erro(&mut stream, 405, "use POST /api/avaliar"),
        _ => responder_erro(
            &mut stream,
            404,
            &format!("rota não encontrada: {caminho}"),
        ),
    }
}

pub fn servir_listener(listener: TcpListener) {
    for stream in listener.incoming() {
        if let Ok(stream) = stream {
            std::thread::spawn(move || atender(stream));
        }
    }
}

pub fn servir(porta: u16) -> Result<(), String> {
    let listener = criar_listener(porta)
        .map_err(|e| format!("não consegui abrir 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 290 · Privacidade em Comunidades em http://127.0.0.1:{porta}/");
    println!("Matriz preto ciano. Ctrl+C para fechar.");
    servir_listener(listener);
    Ok(())
}
