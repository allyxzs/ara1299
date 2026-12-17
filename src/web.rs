//! Trilingual page for ARA 1299 (EN default, PT, ES) — rainbow neon catalog.
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1299 — Supreme Work Hub</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 480px at 8% -12%,#7c3aed66,transparent),radial-gradient(820px 520px at 108% 8%,#0891b266,transparent),radial-gradient(700px 500px at 50% 115%,#be185d55,transparent),#0b0714;color:#f5f1ff}
.wrap{max-width:1220px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#ede9fe;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#f43f5e,#f97316,#facc15,#22c55e,#22d3ee,#818cf8,#e879f9);color:#160a24}
.arc{height:14px;border-radius:99px;background:linear-gradient(90deg,#f43f5e,#f97316,#facc15,#a3e635,#22c55e,#2dd4bf,#22d3ee,#38bdf8,#818cf8,#c084fc,#e879f9);box-shadow:0 0 26px #a855f788;margin:20px 0 4px}
h1{font-size:clamp(32px,5.4vw,58px);margin:14px 0 4px;background:linear-gradient(90deg,#fda4af,#fdba74,#fde68a,#86efac,#67e8f9,#a5b4fc,#f0abfc);-webkit-background-clip:text;background-clip:text;color:transparent}
.sub{color:#d8cff5;max-width:780px;line-height:1.55}
.stats{display:flex;flex-wrap:wrap;gap:14px;margin:18px 0}.stat{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.15);border-radius:24px;padding:16px 24px;backdrop-filter:blur(14px)}
.stat b{font-size:44px;display:block;line-height:1}.stat span{color:#c9bdf2;font-size:14px}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
input[type=search]{width:100%;padding:15px 18px;border-radius:999px;border:1px solid rgba(255,255,255,.25);background:#150d28;color:#fff;font-size:17px}
.themes{display:flex;flex-wrap:wrap;gap:8px;margin-top:16px}
.themes button{border:1px solid rgba(255,255,255,.25);background:rgba(255,255,255,.06);color:#f5f1ff;border-radius:999px;padding:8px 14px;cursor:pointer;font-weight:650}
.themes button.on{color:#160a24;font-weight:850}
.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(250px,1fr));gap:14px;margin-top:18px}
.agent{border-radius:22px;padding:18px;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.13);border-top:6px solid var(--c)}
.agent .num{font-size:34px;font-weight:900;color:var(--c)}.agent h3{margin:6px 0 4px;font-size:18px}
.agent p{color:#d8cff5;line-height:1.45;margin:4px 0 12px}.agent .theme{font-size:12px;letter-spacing:.08em;text-transform:uppercase;color:var(--c);font-weight:800}
.agent a{color:#fff;font-weight:800;text-decoration:none;border-bottom:2px solid var(--c)}
textarea{width:100%;min-height:92px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#150d28;color:#f5f1ff;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:850;background:linear-gradient(90deg,#f43f5e,#facc15,#22c55e,#22d3ee,#e879f9);color:#160a24;cursor:pointer;margin-top:12px}
.note{color:#c9bdf2;font-size:14px;line-height:1.55;margin-top:14px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1299 · 12xx</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<div class="arc"></div><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="stats"><div class="stat"><b id="st-total">100</b><span data-i18n="agents"></span></div>
<div class="stat"><b id="st-themes">–</b><span data-i18n="themes"></span></div>
<div class="stat"><b id="st-showing">100</b><span id="st-showing-lab"></span></div></div>
<section class="card"><label for="q"><strong data-i18n="search"></strong></label>
<input type="search" id="q" style="margin-top:10px"><div class="themes" id="themes"></div>
<p class="note" data-i18n="catalog_note"></p><div class="grid" id="grid"></div></section>
<section class="card"><h2 data-i18n="try_title"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="run"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={"en": {"title": "Supreme Work Hub", "subtitle": "Catalog and hub of the ARA 12xx family — work, business & production. Search 100 agents by theme, name or number; links only, no network calls from this page's server.", "search": "Search agents", "placeholder": "Try: estoque, vendas, 1277, reuniões…", "all": "All themes", "agents": "agents", "themes": "themes", "showing": "Showing", "of": "of", "open": "Open on GitHub", "catalog_note": "Agent names and descriptions are shown exactly as defined for the family (Portuguese).", "try_title": "Search via JSON", "tryhint": "POST a JSON like {\"query\":\"estoque\",\"theme\":\"\"} to the local API, or use the search box above.", "run": "Search", "ok": "Search updated.", "err": "Invalid JSON.", "limits": "Honest limits: this hub is an embedded, offline catalog snapshot of ara1200–ara1299. It does not check whether a repository is online or up to date; the GitHub links open only when you click them."}, "pt": {"title": "Central Suprema Trabalho", "subtitle": "Catálogo e hub da família ARA 12xx — trabalho, negócios & produção. Busque 100 agentes por tema, nome ou número; só links, sem chamadas de rede do servidor desta página.", "search": "Buscar agentes", "placeholder": "Tente: estoque, vendas, 1277, reuniões…", "all": "Todos os temas", "agents": "agentes", "themes": "temas", "showing": "Mostrando", "of": "de", "open": "Abrir no GitHub", "catalog_note": "Nomes e descrições dos agentes aparecem exatamente como definidos para a família (português).", "try_title": "Buscar via JSON", "tryhint": "Envie um JSON como {\"query\":\"estoque\",\"theme\":\"\"} para a API local, ou use a busca acima.", "run": "Buscar", "ok": "Busca atualizada.", "err": "JSON inválido.", "limits": "Limites honestos: este hub é um catálogo embutido e offline de ara1200–ara1299. Ele não confere se um repositório está online ou atualizado; os links do GitHub só abrem quando você clica."}, "es": {"title": "Central Suprema Trabajo", "subtitle": "Catálogo y centro de la familia ARA 12xx — trabajo, negocios y producción. Busca 100 agentes por tema, nombre o número; solo enlaces, sin llamadas de red del servidor de esta página.", "search": "Buscar agentes", "placeholder": "Prueba: estoque, vendas, 1277, reuniões…", "all": "Todos los temas", "agents": "agentes", "themes": "temas", "showing": "Mostrando", "of": "de", "open": "Abrir en GitHub", "catalog_note": "Los nombres y descripciones de los agentes se muestran tal como se definieron para la familia (portugués).", "try_title": "Buscar vía JSON", "tryhint": "Envía un JSON como {\"query\":\"estoque\",\"theme\":\"\"} a la API local, o usa el buscador de arriba.", "run": "Buscar", "ok": "Búsqueda actualizada.", "err": "JSON no válido.", "limits": "Límites honestos: este centro es un catálogo integrado y sin conexión de ara1200–ara1299. No comprueba si un repositorio está en línea o actualizado; los enlaces de GitHub solo se abren cuando haces clic."}};
const COLORS=["#f43f5e","#f97316","#facc15","#a3e635","#22c55e","#2dd4bf","#22d3ee","#38bdf8","#818cf8","#c084fc","#e879f9","#fb7185"];
let lang=localStorage.getItem("ara1299-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,theme="";
function esc(s){return s.replace(/&/g,"&amp;").replace(/</g,"&lt;");}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 document.getElementById("q").placeholder=I18N[lang].placeholder; if(data)render();}
function render(){const t=I18N[lang];
 document.getElementById("st-total").textContent=data.total;
 document.getElementById("st-themes").textContent=data.themes.length;
 document.getElementById("st-showing").textContent=data.count;
 document.getElementById("st-showing-lab").textContent=t.showing+" "+data.count+" "+t.of+" "+data.total;
 const th=document.getElementById("themes");
 th.innerHTML='<button data-theme="" class="'+(theme===""?"on":"")+'" style="'+(theme===""?"background:#f5f1ff":"")+'">'+t.all+" · "+data.total+"</button>"+
  data.themes.map((x,i)=>'<button data-theme="'+esc(x.theme)+'" class="'+(theme===x.theme?"on":"")+'" style="'+(theme===x.theme?"background:"+COLORS[i%COLORS.length]:"border-color:"+COLORS[i%COLORS.length])+'">'+esc(x.theme)+" · "+x.count+"</button>").join("");
 th.querySelectorAll("[data-theme]").forEach(b=>b.onclick=()=>{theme=b.dataset.theme;load();});
 const idx={}; data.themes.forEach((x,i)=>idx[x.theme]=i);
 document.getElementById("grid").innerHTML=data.agents.map(a=>'<article class="agent" style="--c:'+COLORS[(idx[a.theme]||0)%COLORS.length]+'"><div class="num">'+a.n+'</div><div class="theme">'+esc(a.theme)+'</div><h3>'+esc(a.name)+'</h3><p>'+esc(a.desc)+'</p><a href="'+a.url+'" target="_blank" rel="noopener">'+t.open+" ↗</a></article>").join("");}
async function load(){const q=document.getElementById("q").value;
 const r=await fetch("/api/catalog?q="+encodeURIComponent(q)+"&theme="+encodeURIComponent(theme));
 data=await r.json(); render();}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1299-lang",lang);apply();});
document.getElementById("q").addEventListener("input",load);
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/search",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); theme=data.theme||""; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
document.getElementById("input").value=JSON.stringify({query:"estoque",theme:""},null,2);
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();}); apply();
</script></body></html>
"##;
