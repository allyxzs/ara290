//! UI preto ciano: a matriz de consentimento é a heroína — linhas de
//! dados × colunas de públicos, células acesas em ciano/âmbar/vermelho.

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 290 — Privacidade em Comunidades</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,'Segoe UI',sans-serif;color:#e6fbff;
background:radial-gradient(880px 500px at 90% -10%,#06333d 0,transparent 55%),
radial-gradient(700px 440px at -10% 110%,#04222b 0,transparent 50%),#05090b;min-height:100vh}
header{max-width:1120px;margin:0 auto;padding:26px 20px 4px;display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
h1{margin:0;font-size:30px}h1 .n{color:#22d3ee}.sub{color:#7fa8b3;margin:4px 0 0}
nav{display:flex;gap:8px;background:rgba(255,255,255,.05);border:1px solid rgba(34,211,238,.35);
border-radius:999px;padding:5px;backdrop-filter:blur(10px)}
nav button{border:0;background:transparent;color:#bfeef7;font:inherit;padding:7px 16px;border-radius:999px;cursor:pointer}
nav button.ativo{background:linear-gradient(120deg,#0e7490,#22d3ee);color:#03222b;font-weight:700}
main{max-width:1120px;margin:0 auto;padding:18px 20px 42px;display:grid;grid-template-columns:1fr 300px;gap:18px}
@media(max-width:900px){main{grid-template-columns:1fr}}
.painel{background:rgba(255,255,255,.04);border:1px solid rgba(34,211,238,.28);border-radius:24px;
padding:20px;backdrop-filter:blur(12px);box-shadow:0 18px 44px rgba(0,0,0,.55);overflow-x:auto}
table{border-collapse:separate;border-spacing:6px;width:100%;min-width:640px}
th{color:#7fa8b3;font-size:13px;text-transform:uppercase;letter-spacing:1px;padding:4px}
td.dado{text-align:left;padding:8px 10px;background:rgba(255,255,255,.04);border-radius:12px;min-width:190px}
td.dado .sens{color:#7fa8b3;font-size:12px}
td.celula{text-align:center;border-radius:12px;height:46px;background:#0a1518;color:#33545c;font-size:18px}
td.celula.sim{background:linear-gradient(135deg,rgba(34,211,238,.32),rgba(34,211,238,.12));
color:#a5f3fc;border:1px solid rgba(34,211,238,.6);box-shadow:0 0 14px rgba(34,211,238,.25)}
td.celula.risco{background:linear-gradient(135deg,rgba(255,184,77,.35),rgba(255,93,93,.18));
color:#ffd9a8;border:1px solid rgba(255,184,77,.7)}
td.celula.bloq{background:linear-gradient(135deg,rgba(255,93,93,.5),rgba(255,93,93,.2));
color:#ffe1e1;border:1px solid #ff5d5d;box-shadow:0 0 16px rgba(255,93,93,.4)}
.nivel{font-weight:700}.nivel.ok{color:#22d3ee}.nivel.atencao{color:#ffe14d}
.nivel.alto{color:#ffb84d}.nivel.bloqueado{color:#ff5d5d}
.grande{font-size:76px;font-weight:800;color:#22d3ee;line-height:1;text-shadow:0 0 32px rgba(34,211,238,.45)}
.motivo{color:#ffb4a2;font-size:14px;margin:4px 0}
textarea{width:100%;min-height:170px;background:#041014;color:#e6fbff;border:1px solid rgba(34,211,238,.4);
border-radius:14px;padding:12px;font-family:ui-monospace,monospace;font-size:12px}
button.acao{background:linear-gradient(120deg,#0e7490,#22d3ee);border:0;color:#03222b;font-weight:700;
border-radius:999px;padding:10px 22px;font:inherit;cursor:pointer}
.nota{color:#7fa8b3;font-size:13px}.oculto{display:none}
</style></head><body>
<header><div><h1><span class="n">ARA 290</span> · Privacidade em Comunidades</h1>
<p class="sub">Consentimento e limites do compartilhamento — local, em 127.0.0.1:2900</p></div>
<nav><button data-aba="matriz" class="ativo">Matriz</button><button data-aba="avaliar">Avaliar</button></nav></header>
<main>
<section class="painel" id="aba-matriz"><h2 style="margin-top:0" id="titulo">Matriz de consentimento</h2>
<table id="matriz" aria-label="Matriz de consentimento: dados por público"></table>
<div id="motivos"></div></section>
<section class="painel oculto" id="aba-avaliar"><h2 style="margin-top:0">Avaliar outra comunidade</h2>
<p class="nota">Cole JSON com <code>comunidade</code> e <code>itens</code>
(dado, sensibilidade, publicos, finalidade, consentimentoDias).
Análise 100% local; segredos são mascarados (••••).</p>
<textarea id="entrada" aria-label="JSON de compartilhamentos"></textarea>
<p><button class="acao" id="rodar">Montar matriz</button></p><div id="erro"></div></section>
<aside class="painel"><div class="grande" id="protecao">–</div>
<p><b id="nivel"></b></p><p class="nota" id="resumo"></p>
<h3>Recomendações</h3><div id="recomendacoes"></div>
<p class="nota">Risco = sensibilidade × alcance, com penalidade para
consentimento vencido e finalidade ausente. Dado sensível no público
é bloqueado, sem negociação.</p></aside>
</main>
<script>
const esc=s=>String(s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
const classe=n=>n==='atenção'?'atencao':n;
function mostrar(d){
 document.getElementById('titulo').textContent='Matriz de consentimento — '+d.comunidade;
 document.getElementById('protecao').textContent=d.protecao;
 document.getElementById('nivel').textContent=d.nivel;
 document.getElementById('resumo').textContent=d.total+' dados mapeados · '+d.bloqueados+' bloqueado(s)';
 let html='<tr><th style="text-align:left">dado</th>'+d.publicos.map(p=>'<th>'+esc(p)+'</th>').join('')+'<th>risco</th></tr>';
 html+=d.itens.map(i=>'<tr><td class="dado"><b>'+esc(i.dado)+'</b><br><span class="sens">'+esc(i.sensibilidade)+'</span></td>'+
  d.publicos.map(p=>{const sim=i.publicos.includes(p);
   const cls=!sim?'':(i.nivel==='bloqueado'?'bloq':(i.nivel==='ok'?'sim':'risco'));
   return '<td class="celula '+cls+'">'+(sim?'●':'·')+'</td>';}).join('')+
  '<td class="celula"><span class="nivel '+classe(i.nivel)+'">'+i.risco+'<br><small>'+esc(i.nivel)+'</small></span></td></tr>').join('');
 document.getElementById('matriz').innerHTML=html;
 document.getElementById('motivos').innerHTML=d.itens.filter(i=>i.motivos.length)
  .map(i=>i.motivos.map(m=>'<p class="motivo">⚠ <b>'+esc(i.dado)+'</b>: '+esc(m)+'</p>').join('')).join('');
 document.getElementById('recomendacoes').innerHTML=d.recomendacoes.map(r=>'<p>• '+esc(r)+'</p>').join('');
}
fetch('/api/demo').then(r=>r.json()).then(d=>mostrar(d.resultado));
document.querySelectorAll('nav button').forEach(b=>b.onclick=()=>{
 document.querySelectorAll('nav button').forEach(x=>x.classList.toggle('ativo',x===b));
 ['matriz','avaliar'].forEach(a=>
  document.getElementById('aba-'+a).classList.toggle('oculto',a!==b.dataset.aba));});
document.getElementById('rodar').onclick=async()=>{
 const r=await fetch('/api/avaliar',{method:'POST',headers:{'content-type':'application/json'},
  body:document.getElementById('entrada').value});
 const d=await r.json();
 if(d.erro){document.getElementById('erro').innerHTML='<p class="motivo">'+esc(d.erro)+'</p>';return;}
 document.getElementById('erro').innerHTML='';mostrar(d.resultado);
 document.querySelector('nav button').click();};
</script></body></html>
"##;
