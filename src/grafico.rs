//! SVG determinístico: risco por item da matriz de consentimento.
use crate::nucleo::{executar_demo, Resultado};

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn gerar_grafico_de(r: &Resultado) -> String {
    let altura = 120 + r.itens.len() * 48;
    let (x0, x_max) = (280, 640);
    let risco_max = r.itens.iter().map(|i| i.risco).max().unwrap_or(1).max(1);
    let mut barras = String::new();
    for (i, item) in r.itens.iter().enumerate() {
        let y = 88 + i * 48;
        let largura = ((x_max - x0) as f64 * item.risco as f64 / risco_max as f64).max(4.0);
        let cor = match item.nivel.as_str() {
            "bloqueado" => "#ff5d5d",
            "alto" => "#ffb84d",
            "atenção" => "#ffe14d",
            _ => "#22d3ee",
        };
        barras.push_str(&format!(
            "<text x=\"24\" y=\"{}\" fill=\"#d7f6fc\" font-size=\"15\">{}</text>\n\
             <rect x=\"{x0}\" y=\"{y}\" width=\"{}\" height=\"22\" rx=\"11\" fill=\"#0d2b33\"/>\n\
             <rect x=\"{x0}\" y=\"{y}\" width=\"{largura:.1}\" height=\"22\" rx=\"11\" fill=\"{cor}\"/>\n\
             <text x=\"{:.1}\" y=\"{}\" fill=\"{cor}\" font-size=\"15\" font-weight=\"bold\">{} · {}</text>\n",
            y + 17,
            esc(&item.dado),
            x_max - x0,
            x0 as f64 + largura + 10.0,
            y + 17,
            item.risco,
            esc(&item.nivel)
        ));
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"760\" height=\"{altura}\" viewBox=\"0 0 760 {altura}\" font-family=\"DejaVu Sans, sans-serif\">\n\
         <rect width=\"760\" height=\"{altura}\" rx=\"18\" fill=\"#05090b\"/>\n\
         <text x=\"24\" y=\"40\" fill=\"#22d3ee\" font-size=\"22\" font-weight=\"bold\">ARA 290 · risco por dado compartilhado</text>\n\
         <text x=\"24\" y=\"64\" fill=\"#7fa8b3\" font-size=\"14\">{} · proteção {}/100 · {} · {} bloqueado(s)</text>\n\
         {barras}</svg>\n",
        esc(&r.comunidade),
        r.protecao,
        esc(&r.nivel),
        r.bloqueados
    )
}

pub fn gerar_grafico() -> String {
    gerar_grafico_de(&executar_demo())
}
