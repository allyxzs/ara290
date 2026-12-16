use std::io::{Read, Write};
use std::net::TcpStream;

use ara290::grafico::gerar_grafico;
use ara290::json::{analisar_json, Valor};
use ara290::nucleo::{
    analisar, executar_demo, mascarar_segredos, resultado_json, validar_entrada,
};
use ara290::servidor::{criar_listener, servir_listener};
use ara290::web::PAGINA;

fn entrada_json(itens: &str) -> ara290::nucleo::Entrada {
    let dados = analisar_json(&format!(
        "{{\"comunidade\":\"Teste\",\"itens\":[{itens}]}}"
    ))
    .unwrap();
    validar_entrada(&dados).unwrap()
}

#[test]
fn json_recursivo_e_erros() {
    let valor = analisar_json(r#"{"a":[1,true,null,"x"],"b":{"c":2.5}}"#).unwrap();
    assert_eq!(valor.get("b").unwrap().get("c"), Some(&Valor::Numero(2.5)));
    assert!(analisar_json("{ops").is_err());
    assert!(analisar_json("{} lixo").is_err());
}

#[test]
fn dado_sensivel_no_publico_e_bloqueado() {
    let entrada = entrada_json(
        r#"{"dado":"endereço","sensibilidade":"alta","publicos":["público"],"finalidade":"mapa"}"#,
    );
    let r = analisar(&entrada);
    assert_eq!(r.itens[0].nivel, "bloqueado");
    assert_eq!(r.bloqueados, 1);
    assert_eq!(r.nivel, "Requer ação imediata");
}

#[test]
fn consentimento_vencido_e_sem_finalidade_penalizam() {
    let entrada = entrada_json(
        r#"{"dado":"foto","sensibilidade":"média","publicos":["comunidade"],"consentimentoDias":-3}"#,
    );
    let r = analisar(&entrada);
    // risco = 2*3 + 8 (vencido) + 4 (sem finalidade) = 18
    assert_eq!(r.itens[0].risco, 18);
    assert_eq!(r.itens[0].nivel, "alto");
    assert!(r.recomendacoes.iter().any(|x| x.contains("vencido")));
}

#[test]
fn dado_privado_e_baixo_risco() {
    let entrada = entrada_json(
        r#"{"dado":"documento","sensibilidade":"crítica","publicos":["ninguém"]}"#,
    );
    let r = analisar(&entrada);
    assert_eq!(r.itens[0].risco, 0);
    assert_eq!(r.protecao, 100);
}

#[test]
fn segredos_mascarados() {
    assert_eq!(mascarar_segredos("token=abc123 fim"), "token=•••• fim");
    let entrada = entrada_json(
        r#"{"dado":"chave","sensibilidade":"crítica","publicos":["amigos"],"finalidade":"sala","valor":"senha: hunter2"}"#,
    );
    let r = analisar(&entrada);
    assert!(!resultado_json(&r).contains("hunter2"));
}

#[test]
fn validacao_rejeita_publico_e_sensibilidade_invalidos() {
    let dados = analisar_json(
        r#"{"comunidade":"X","itens":[{"dado":"a","sensibilidade":"altíssima","publicos":["amigos"]}]}"#,
    )
    .unwrap();
    assert!(validar_entrada(&dados).is_err());
    let dados = analisar_json(
        r#"{"comunidade":"X","itens":[{"dado":"a","sensibilidade":"baixa","publicos":["planeta"]}]}"#,
    )
    .unwrap();
    assert!(validar_entrada(&dados).is_err());
}

#[test]
fn demo_e_grafico_deterministicos_sem_segredo() {
    let a = executar_demo();
    assert_eq!(a, executar_demo());
    assert!(!resultado_json(&a).contains("exemplo-secreto-290"));
    assert_eq!(gerar_grafico(), gerar_grafico());
    assert!(gerar_grafico().starts_with("<svg"));
}

#[test]
fn pagina_preto_ciano_com_matriz() {
    assert!(PAGINA.contains("Privacidade em Comunidades"));
    assert!(PAGINA.contains("#22d3ee"));
    assert!(PAGINA.contains("matriz"));
}

fn requisicao(porta: u16, pedido: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    stream.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    stream.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    let listener = criar_listener(0).unwrap();
    let porta = listener.local_addr().unwrap().port();
    std::thread::spawn(move || servir_listener(listener));

    let health = requisicao(porta, "GET /api/health HTTP/1.1\r\nhost: x\r\n\r\n");
    assert!(health.contains("200 OK"), "{health}");
    assert!(health.contains("\"agente\":\"ara290\""));
    assert!(health.contains("\"porta\":2900"));

    let demo = requisicao(porta, "GET /api/demo HTTP/1.1\r\nhost: x\r\n\r\n");
    assert!(demo.contains("\"ok\":true"));
    assert!(!demo.contains("exemplo-secreto-290"));

    let corpo = r#"{"comunidade":"Teste","itens":[{"dado":"apelido","sensibilidade":"baixa","publicos":["público"],"finalidade":"perfil"}]}"#;
    let pedido = format!(
        "POST /api/avaliar HTTP/1.1\r\nhost: x\r\ncontent-length: {}\r\n\r\n{corpo}",
        corpo.len()
    );
    let post = requisicao(porta, &pedido);
    assert!(post.contains("200 OK"), "{post}");
    assert!(post.contains("\"protecao\":100"));

    let pagina = requisicao(porta, "GET / HTTP/1.1\r\nhost: x\r\n\r\n");
    assert!(pagina.contains("ARA 290"));
    let nao_existe = requisicao(porta, "GET /nada HTTP/1.1\r\nhost: x\r\n\r\n");
    assert!(nao_existe.contains("404"));
}
