//! Núcleo do ARA 290 · Privacidade em Comunidades.
//! Matriz de consentimento: cada dado × quem pode ver, com risco por
//! sensibilidade × alcance, consentimento vencido e finalidade ausente.

use crate::json::{texto, Valor};

pub const PUBLICOS: [&str; 5] = ["ninguém", "família", "amigos", "comunidade", "público"];

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub dado: String,
    pub sensibilidade: String, // baixa | média | alta | crítica
    pub publicos: Vec<String>,
    pub finalidade: String,
    pub consentimento_dias: Option<i64>, // dias restantes; negativo = vencido
    pub valor: String,                   // já mascarado
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entrada {
    pub comunidade: String,
    pub itens: Vec<Item>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ItemAvaliado {
    pub dado: String,
    pub sensibilidade: String,
    pub publicos: Vec<String>,
    pub alcance: usize, // 0..4 (índice do público mais amplo)
    pub risco: i64,
    pub nivel: String, // ok | atenção | alto | bloqueado
    pub motivos: Vec<String>,
    pub valor: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Resultado {
    pub comunidade: String,
    pub total: usize,
    pub protecao: i64, // 0..100
    pub nivel: String,
    pub bloqueados: usize,
    pub itens: Vec<ItemAvaliado>,
    pub recomendacoes: Vec<String>,
}

pub fn mascarar_segredos(entrada: &str) -> String {
    let mut saida = String::with_capacity(entrada.len());
    let mut mascarar_proxima = false;
    for palavra in entrada.split_inclusive(char::is_whitespace) {
        let limpa = palavra.trim_end();
        let resto = &palavra[limpa.len()..];
        let minuscula = limpa.to_lowercase();
        let chave = ["token=", "token:", "senha=", "senha:", "password=",
                     "api_key=", "api-key=", "secret=", "segredo="]
            .iter()
            .find(|c| minuscula.starts_with(**c));
        if mascarar_proxima && !limpa.is_empty() {
            saida.push_str("••••");
            mascarar_proxima = false;
        } else if let Some(chave) = chave {
            saida.push_str(&limpa[..chave.len()]);
            if limpa.len() > chave.len() {
                saida.push_str("••••");
            } else {
                // "senha: valor" — o segredo é a próxima palavra.
                mascarar_proxima = true;
            }
        } else if limpa.len() >= 32
            && limpa.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            saida.push_str("••••");
        } else {
            saida.push_str(limpa);
        }
        saida.push_str(resto);
    }
    saida
}

fn peso_sensibilidade(s: &str) -> Option<i64> {
    match s {
        "baixa" => Some(1),
        "média" | "media" => Some(2),
        "alta" => Some(4),
        "crítica" | "critica" => Some(8),
        _ => None,
    }
}

fn indice_publico(p: &str) -> Option<usize> {
    match p {
        "ninguém" | "ninguem" => Some(0),
        "família" | "familia" => Some(1),
        "amigos" => Some(2),
        "comunidade" => Some(3),
        "público" | "publico" => Some(4),
        _ => None,
    }
}

fn campo_texto(obj: &Valor, campo: &str, onde: &str) -> Result<String, String> {
    match obj.get(campo).and_then(Valor::como_texto) {
        Some(s) if !s.trim().is_empty() => Ok(mascarar_segredos(s.trim())),
        _ => Err(format!("{onde}.{campo} (texto) é obrigatório")),
    }
}

pub fn validar_entrada(dados: &Valor) -> Result<Entrada, String> {
    let comunidade = campo_texto(dados, "comunidade", "entrada")?;
    let itens_brutos = dados
        .get("itens")
        .and_then(Valor::como_lista)
        .filter(|l| !l.is_empty())
        .ok_or("campo 'itens' precisa ser uma lista não vazia")?;
    let mut itens = Vec::new();
    for (i, bruto) in itens_brutos.iter().enumerate() {
        let onde = format!("itens[{i}]");
        let dado = campo_texto(bruto, "dado", &onde)?;
        let sensibilidade = campo_texto(bruto, "sensibilidade", &onde)?.to_lowercase();
        if peso_sensibilidade(&sensibilidade).is_none() {
            return Err(format!(
                "{onde}.sensibilidade precisa ser baixa, média, alta ou crítica"
            ));
        }
        let publicos_brutos = bruto
            .get("publicos")
            .and_then(Valor::como_lista)
            .filter(|l| !l.is_empty())
            .ok_or_else(|| format!("{onde}.publicos precisa ser lista não vazia"))?;
        let mut publicos = Vec::new();
        for p in publicos_brutos {
            let nome = p
                .como_texto()
                .ok_or_else(|| format!("{onde}.publicos só aceita textos"))?
                .trim()
                .to_lowercase();
            let indice = indice_publico(&nome).ok_or_else(|| {
                format!("{onde}.publicos: '{nome}' não é ninguém/família/amigos/comunidade/público")
            })?;
            let canonico = PUBLICOS[indice].to_string();
            if !publicos.contains(&canonico) {
                publicos.push(canonico);
            }
        }
        publicos.sort_by_key(|p| indice_publico(p).unwrap_or(0));
        let finalidade = bruto
            .get("finalidade")
            .and_then(Valor::como_texto)
            .map(|s| mascarar_segredos(s.trim()))
            .unwrap_or_default();
        let consentimento_dias = match bruto.get("consentimentoDias") {
            None | Some(Valor::Nulo) => None,
            Some(v) => Some(
                v.como_numero()
                    .ok_or_else(|| format!("{onde}.consentimentoDias precisa ser número"))?
                    as i64,
            ),
        };
        let valor = bruto
            .get("valor")
            .and_then(Valor::como_texto)
            .map(|s| mascarar_segredos(s.trim()))
            .unwrap_or_default();
        itens.push(Item {
            dado,
            sensibilidade,
            publicos,
            finalidade,
            consentimento_dias,
            valor,
        });
    }
    Ok(Entrada { comunidade, itens })
}

fn avaliar_item(item: &Item) -> ItemAvaliado {
    let peso = peso_sensibilidade(&item.sensibilidade).unwrap_or(1);
    let alcance = item
        .publicos
        .iter()
        .filter_map(|p| indice_publico(p))
        .max()
        .unwrap_or(0);
    let mut risco = peso * alcance as i64;
    let mut motivos = Vec::new();
    let vencido = matches!(item.consentimento_dias, Some(d) if d < 0);
    if vencido && alcance > 0 {
        risco += 8;
        motivos.push(format!(
            "consentimento vencido há {} dia(s) e o dado continua compartilhado",
            -item.consentimento_dias.unwrap_or(0)
        ));
    }
    if item.finalidade.is_empty() && alcance > 0 {
        risco += 4;
        motivos.push("sem finalidade declarada para o compartilhamento".to_string());
    }
    if alcance == 4 && peso >= 4 {
        motivos.push("dado sensível visível para o público".to_string());
    }
    if alcance >= 3 && peso >= 8 {
        motivos.push("dado crítico além do círculo próximo".to_string());
    }
    if item.valor.contains("••••") {
        motivos.push("havia um segredo no valor e ele foi mascarado".to_string());
    }
    let nivel = if (alcance == 4 && peso >= 4) || (vencido && alcance == 4) {
        "bloqueado"
    } else if risco >= 16 {
        "alto"
    } else if risco >= 7 {
        "atenção"
    } else {
        "ok"
    }
    .to_string();
    ItemAvaliado {
        dado: item.dado.clone(),
        sensibilidade: item.sensibilidade.clone(),
        publicos: item.publicos.clone(),
        alcance,
        risco,
        nivel,
        motivos,
        valor: item.valor.clone(),
    }
}

pub fn analisar(entrada: &Entrada) -> Resultado {
    let itens: Vec<ItemAvaliado> = entrada.itens.iter().map(avaliar_item).collect();
    let bloqueados = itens.iter().filter(|i| i.nivel == "bloqueado").count();
    let penalidade: i64 = itens
        .iter()
        .map(|i| match i.nivel.as_str() {
            "bloqueado" => 25,
            "alto" => 12,
            "atenção" => 5,
            _ => 0,
        })
        .sum();
    let protecao = (100 - penalidade).clamp(0, 100);
    let nivel = if bloqueados > 0 {
        "Requer ação imediata"
    } else if protecao >= 85 {
        "Bem protegido"
    } else if protecao >= 65 {
        "Proteção razoável"
    } else {
        "Exposição alta"
    }
    .to_string();

    let mut recomendacoes = Vec::new();
    for item in &itens {
        match item.nivel.as_str() {
            "bloqueado" => recomendacoes.push(format!(
                "Retire '{}' do público agora ou reduza o alcance para família/amigos.",
                item.dado
            )),
            "alto" => recomendacoes.push(format!(
                "Reavalie '{}': risco {} — estreite quem vê ou renove o consentimento.",
                item.dado, item.risco
            )),
            _ => {}
        }
    }
    if itens.iter().any(|i| i.motivos.iter().any(|m| m.contains("vencido"))) {
        recomendacoes.push(
            "Consentimento vencido não é consentimento: renove com prazo ou revogue o acesso."
                .to_string(),
        );
    }
    if itens.iter().any(|i| i.motivos.iter().any(|m| m.contains("finalidade"))) {
        recomendacoes.push(
            "Declare a finalidade de cada compartilhamento — quem consente precisa saber para quê."
                .to_string(),
        );
    }
    if recomendacoes.is_empty() {
        recomendacoes.push(
            "Matriz saudável: revise a cada novo membro e a cada mudança de finalidade."
                .to_string(),
        );
    }

    Resultado {
        comunidade: entrada.comunidade.clone(),
        total: itens.len(),
        protecao,
        nivel,
        bloqueados,
        itens,
        recomendacoes,
    }
}

pub fn formatar(r: &Resultado) -> String {
    let mut linhas = vec![
        format!("ARA 290 · Privacidade em Comunidades — {}", r.comunidade),
        format!(
            "Proteção: {}/100 · {} · {} item(ns), {} bloqueado(s)",
            r.protecao, r.nivel, r.total, r.bloqueados
        ),
        "Matriz de consentimento (dado → quem vê · risco):".to_string(),
    ];
    for item in &r.itens {
        linhas.push(format!(
            "  - {} [{}] → {} · risco {} · {}",
            item.dado,
            item.sensibilidade,
            item.publicos.join(", "),
            item.risco,
            item.nivel
        ));
        for motivo in &item.motivos {
            linhas.push(format!("      ⚠ {motivo}"));
        }
    }
    linhas.push("Recomendações:".to_string());
    linhas.extend(r.recomendacoes.iter().map(|x| format!("  • {x}")));
    linhas.join("\n")
}

pub fn resultado_json(r: &Resultado) -> String {
    let itens: Vec<String> = r
        .itens
        .iter()
        .map(|i| {
            let publicos: Vec<String> = i.publicos.iter().map(|p| texto(p)).collect();
            let motivos: Vec<String> = i.motivos.iter().map(|m| texto(m)).collect();
            format!(
                "{{\"dado\":{},\"sensibilidade\":{},\"publicos\":[{}],\"alcance\":{},\"risco\":{},\"nivel\":{},\"motivos\":[{}],\"valor\":{}}}",
                texto(&i.dado),
                texto(&i.sensibilidade),
                publicos.join(","),
                i.alcance,
                i.risco,
                texto(&i.nivel),
                motivos.join(","),
                texto(&i.valor)
            )
        })
        .collect();
    let recomendacoes: Vec<String> = r.recomendacoes.iter().map(|x| texto(x)).collect();
    let publicos: Vec<String> = PUBLICOS.iter().map(|p| texto(p)).collect();
    format!(
        "{{\"comunidade\":{},\"total\":{},\"protecao\":{},\"nivel\":{},\"bloqueados\":{},\"publicos\":[{}],\"itens\":[{}],\"recomendacoes\":[{}]}}",
        texto(&r.comunidade),
        r.total,
        r.protecao,
        texto(&r.nivel),
        r.bloqueados,
        publicos.join(","),
        itens.join(","),
        recomendacoes.join(",")
    )
}

pub fn entrada_demo() -> Entrada {
    let item = |dado: &str, sens: &str, publicos: &[&str], finalidade: &str,
                dias: Option<i64>, valor: &str| Item {
        dado: dado.to_string(),
        sensibilidade: sens.to_string(),
        publicos: publicos.iter().map(|s| s.to_string()).collect(),
        finalidade: finalidade.to_string(),
        consentimento_dias: dias,
        valor: mascarar_segredos(valor),
    };
    Entrada {
        comunidade: "Clube de Leitura Girassol (fictício)".to_string(),
        itens: vec![
            item("apelido no clube", "baixa", &["comunidade", "público"],
                 "identificação nas resenhas", Some(180), ""),
            item("foto de perfil", "média", &["comunidade"],
                 "reconhecimento nos encontros", Some(90), ""),
            item("e-mail", "média", &["amigos"],
                 "avisos de encontro", Some(60), ""),
            item("telefone", "alta", &["família"],
                 "emergências", Some(365), ""),
            item("endereço de casa", "alta", &["comunidade", "público"],
                 "", Some(30), ""),
            item("localização em tempo real", "crítica", &["comunidade"],
                 "combinar carona", Some(-12), ""),
            item("lista de leitura", "baixa", &["público"],
                 "indicações abertas", None, ""),
            item("chave da sala de leitura", "crítica", &["amigos"],
                 "abrir a sala nos sábados", Some(45),
                 "token=exemplo-secreto-290"),
            item("documento de identidade", "crítica", &["ninguém"],
                 "", None, ""),
        ],
    }
}

pub fn executar_demo() -> Resultado {
    analisar(&entrada_demo())
}
