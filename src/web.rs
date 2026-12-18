//! Trilingual page for ARA 1463 (EN default, PT, ES).
//! Hero: trilateration circles intersecting at the receiver, redrawn live
//! from POST /api/solve as the pseudorange sliders move.
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1463 — GPS and Navigation Lab</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -12%,#1e3a8a,transparent),radial-gradient(820px 520px at 112% 112%,#0c2a4d,transparent),#040a16;color:#e0f2fe}
.wrap{max-width:1200px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(147,197,253,.28);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#bfdbfe;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#60a5fa,#38bdf8);color:#04182e}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px}.sub{color:#a8c8ec;max-width:760px;line-height:1.55}
.grid{display:grid;grid-template-columns:minmax(0,2fr) minmax(240px,1fr);gap:18px;margin-top:18px}
@media(max-width:820px){.grid{grid-template-columns:minmax(0,1fr)}}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(147,197,253,.24);border-radius:26px;padding:22px;backdrop-filter:blur(14px)}
.card h2{margin:0 0 12px;font-size:20px}
#sky{width:100%;height:auto;display:block;border-radius:18px;background:#071426}
.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:14px}
.metric{border-radius:20px;padding:16px;background:rgba(96,165,250,.10);border:1px solid rgba(96,165,250,.35)}
.metric small{display:block;color:#93c5fd;font-weight:700;letter-spacing:.04em;text-transform:uppercase}
.metric b{font-size:clamp(26px,4vw,38px);display:block;margin-top:6px;color:#fff}
.metric span{color:#a8c8ec;font-size:14px}
.controls{margin-top:18px}.sliders{display:grid;grid-template-columns:repeat(auto-fit,minmax(230px,1fr));gap:16px}
.slider{border-radius:18px;padding:14px 16px;background:rgba(255,255,255,.05);border:1px solid rgba(147,197,253,.20)}
.slider label{display:flex;flex-wrap:wrap;gap:8px;justify-content:space-between;font-weight:700}
.slider output{color:#60a5fa;font-family:monospace}
.slider input{width:100%;accent-color:#60a5fa;margin-top:10px}
table{width:100%;border-collapse:collapse;margin-top:8px;font-size:15px}
th,td{text-align:left;padding:9px 8px;border-bottom:1px solid rgba(147,197,253,.18);overflow-wrap:anywhere}
th{color:#93c5fd}.mono{font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:800;background:linear-gradient(90deg,#60a5fa,#38bdf8);color:#04182e;cursor:pointer;margin-top:14px}
.note{color:#a8c8ec;font-size:14px;line-height:1.6;margin-top:16px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1463 · 127.0.0.1:14630</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="grid">
<section class="card"><h2 data-i18n="circles"></h2><svg id="sky" viewBox="0 0 880 640" role="img" aria-label="trilateration circles"></svg></section>
<section class="card"><h2 data-i18n="position"></h2><div class="metrics">
<div class="metric"><small>X</small><b id="mx">–</b><span data-i18n="metres"></span></div>
<div class="metric"><small>Y</small><b id="my">–</b><span data-i18n="metres"></span></div>
<div class="metric"><small data-i18n="clockbias"></small><b id="mb">–</b><span data-i18n="metres"></span></div>
<div class="metric"><small data-i18n="rms"></small><b id="mr">–</b><span data-i18n="metres"></span></div>
<div class="metric"><small data-i18n="gdop"></small><b id="mg">–</b><span data-i18n="iterations"></span>: <span id="mi">–</span></div>
</div><p class="note" id="msg"></p></section>
</div>
<section class="card controls"><h2 data-i18n="controls"></h2><p class="note" data-i18n="controlshint"></p>
<div class="sliders" id="sliders"></div>
<button class="btn" id="reset" data-i18n="reset"></button>
<table><thead><tr><th data-i18n="satellite"></th><th data-i18n="pseudorange"></th><th data-i18n="residual"></th></tr></thead><tbody id="rows"></tbody></table></section>
<section class="card controls"><h2 data-i18n="how"></h2><p class="note" data-i18n="howtext"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"GPS and Navigation Lab",subtitle:"A 2D satellite trilateration laboratory: each pseudorange draws a circle, and the receiver sits where the circles agree — solved live by least squares, private and offline.",circles:"Trilateration circles",position:"Solved receiver position",clockbias:"Clock bias",rms:"Residual RMS",gdop:"GDOP (approx.)",iterations:"iterations",controls:"Pseudorange controls",controlshint:"Drag a slider to add noise to a pseudorange (metres) and watch the circles, the fix and the residuals react through the local API.",satellite:"Satellite",pseudorange:"Pseudorange (m)",residual:"Residual (m)",reset:"Reset pseudoranges",how:"How the fix works",howtext:"Each satellite reports pseudorange = true distance + receiver clock bias. Gauss-Newton least squares solves for x, y and the bias together; the drawn circle radius is pseudorange minus the solved bias, residuals show the leftover disagreement, and GDOP summarises how satellite geometry amplifies noise.",limits:"Honest limits: a simplified 2D educational model with invented satellites. It is not a real GNSS receiver, uses no real signals or ephemeris, and must not be used for navigation.",ok:"Fix updated from the local solver.",err:"The solver rejected these pseudoranges (check geometry).",receiver:"receiver",metres:"metres"},
pt:{title:"Laboratório de GPS e Navegação",subtitle:"Laboratório 2D de trilateração por satélite: cada pseudodistância desenha um círculo, e o receptor fica onde os círculos concordam — resolvido ao vivo por mínimos quadrados, privado e offline.",circles:"Círculos de trilateração",position:"Posição resolvida do receptor",clockbias:"Viés de relógio",rms:"RMS dos resíduos",gdop:"GDOP (aprox.)",iterations:"iterações",controls:"Controles de pseudodistância",controlshint:"Arraste um controle para adicionar ruído a uma pseudodistância (metros) e veja os círculos, a posição e os resíduos reagirem pela API local.",satellite:"Satélite",pseudorange:"Pseudodistância (m)",residual:"Resíduo (m)",reset:"Restaurar pseudodistâncias",how:"Como a posição é calculada",howtext:"Cada satélite informa pseudodistância = distância verdadeira + viés do relógio do receptor. Mínimos quadrados por Gauss-Newton resolve x, y e o viés juntos; o raio desenhado é a pseudodistância menos o viés resolvido, os resíduos mostram a discordância restante e o GDOP resume como a geometria dos satélites amplifica o ruído.",limits:"Limites honestos: modelo 2D educacional simplificado, com satélites inventados. Não é um receptor GNSS real, não usa sinais nem efemérides reais e não deve ser usado para navegação.",ok:"Posição atualizada pelo resolvedor local.",err:"O resolvedor rejeitou estas pseudodistâncias (verifique a geometria).",receiver:"receptor",metres:"metros"},
es:{title:"Laboratorio de GPS y Navegación",subtitle:"Laboratorio 2D de trilateración por satélite: cada pseudodistancia dibuja un círculo, y el receptor está donde los círculos concuerdan — resuelto en vivo por mínimos cuadrados, privado y sin conexión.",circles:"Círculos de trilateración",position:"Posición resuelta del receptor",clockbias:"Sesgo de reloj",rms:"RMS de residuos",gdop:"GDOP (aprox.)",iterations:"iteraciones",controls:"Controles de pseudodistancia",controlshint:"Arrastra un control para añadir ruido a una pseudodistancia (metros) y observa cómo reaccionan los círculos, la posición y los residuos mediante la API local.",satellite:"Satélite",pseudorange:"Pseudodistancia (m)",residual:"Residuo (m)",reset:"Restablecer pseudodistancias",how:"Cómo se calcula la posición",howtext:"Cada satélite informa pseudodistancia = distancia verdadera + sesgo del reloj del receptor. Los mínimos cuadrados de Gauss-Newton resuelven x, y y el sesgo juntos; el radio dibujado es la pseudodistancia menos el sesgo resuelto, los residuos muestran el desacuerdo restante y el GDOP resume cómo la geometría satelital amplifica el ruido.",limits:"Límites honestos: modelo 2D educativo simplificado, con satélites inventados. No es un receptor GNSS real, no usa señales ni efemérides reales y no debe usarse para navegar.",ok:"Posición actualizada por el solucionador local.",err:"El solucionador rechazó estas pseudodistancias (revisa la geometría).",receiver:"receptor",metres:"metros"}};
let lang=localStorage.getItem("ara1463-lang")||"en"; if(!I18N[lang])lang="en";
const COLORS=["#60a5fa","#38bdf8","#818cf8","#22d3ee","#93c5fd","#a5b4fc"];
let base=[],deltas=[],sol=null;
const px=x=>440+(x-50)*0.40, py=y=>330-(y-100)*0.40;
function draw(){if(!sol)return;let h='<defs><clipPath id="plot"><rect x="30" y="70" width="820" height="500" rx="18"/></clipPath></defs>';
 h+='<rect width="880" height="640" fill="#050b18"/><g clip-path="url(#plot)"><rect x="30" y="70" width="820" height="500" fill="#071426"/>';
 for(let gx=-500;gx<=600;gx+=100)h+='<line x1="'+px(gx)+'" y1="70" x2="'+px(gx)+'" y2="570" stroke="#12325e"/>';
 for(let gy=-400;gy<=700;gy+=100)h+='<line x1="30" y1="'+py(gy)+'" x2="850" y2="'+py(gy)+'" stroke="#12325e"/>';
 sol.satellites.forEach((a,i)=>{const c=COLORS[i%COLORS.length];
  h+='<circle cx="'+px(a.x)+'" cy="'+py(a.y)+'" r="'+(Math.abs(a.corrected_range)*0.40)+'" fill="none" stroke="'+c+'" stroke-width="2.5" stroke-opacity="0.85"/>';
  h+='<line x1="'+px(a.x)+'" y1="'+py(a.y)+'" x2="'+px(sol.x)+'" y2="'+py(sol.y)+'" stroke="'+c+'" stroke-dasharray="4 5" stroke-opacity="0.55"/>';});
 sol.satellites.forEach((a,i)=>{const c=COLORS[i%COLORS.length];
  h+='<circle cx="'+px(a.x)+'" cy="'+py(a.y)+'" r="9" fill="'+c+'" stroke="#e0f2fe" stroke-width="2"/>';
  h+='<text x="'+(px(a.x)+14)+'" y="'+(py(a.y)-10)+'" font-family="monospace" font-size="15" font-weight="700" fill="#e0f2fe">'+a.name+'</text>';});
 h+='<circle cx="'+px(sol.x)+'" cy="'+py(sol.y)+'" r="16" fill="none" stroke="#facc15" stroke-width="2.5"/>';
 h+='<circle cx="'+px(sol.x)+'" cy="'+py(sol.y)+'" r="5" fill="#facc15"/></g>';
 h+='<rect x="30" y="70" width="820" height="500" rx="18" fill="none" stroke="#1e3a5f" stroke-width="2"/>';
 h+='<text x="40" y="606" font-family="monospace" font-size="17" fill="#93c5fd">'+I18N[lang].receiver+' x='+sol.x.toFixed(2)+' m  y='+sol.y.toFixed(2)+' m  RMS='+sol.rms.toFixed(3)+' m  GDOP='+sol.gdop.toFixed(2)+'</text>';
 document.getElementById("sky").innerHTML=h;
 document.getElementById("mx").textContent=sol.x.toFixed(2);
 document.getElementById("my").textContent=sol.y.toFixed(2);
 document.getElementById("mb").textContent=sol.clock_bias.toFixed(2);
 document.getElementById("mr").textContent=sol.rms.toFixed(3);
 document.getElementById("mg").textContent=sol.gdop.toFixed(2);
 document.getElementById("mi").textContent=sol.iterations;
 document.getElementById("rows").innerHTML=sol.satellites.map(a=>'<tr><td>'+a.name+'</td><td class="mono">'+a.pseudorange.toFixed(2)+'</td><td class="mono">'+a.residual.toFixed(3)+'</td></tr>').join("");}
function buildSliders(){document.getElementById("sliders").innerHTML=base.map((a,i)=>
 '<div class="slider"><label><span>'+a.name+'</span><output id="out'+i+'">'+(a.pseudorange+deltas[i]).toFixed(1)+' m</output></label>'+
 '<input type="range" min="-30" max="30" step="0.1" value="'+deltas[i]+'" data-i="'+i+'"></div>').join("");
 document.querySelectorAll("input[type=range]").forEach(el=>el.oninput=()=>{const i=+el.dataset.i;deltas[i]=+el.value;
  document.getElementById("out"+i).textContent=(base[i].pseudorange+deltas[i]).toFixed(1)+" m";solveNow();});}
let pending=null;
async function solveNow(){const sats=base.map((a,i)=>({name:a.name,x:a.x,y:a.y,pseudorange:+(a.pseudorange+deltas[i]).toFixed(3)}));
 try{const r=await fetch("/api/solve",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify({satellites:sats})});
  if(!r.ok)throw 0; sol=await r.json(); draw(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(sol)draw();}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1463-lang",lang);apply();});
document.getElementById("reset").onclick=()=>{deltas=base.map(()=>0);buildSliders();solveNow();};
fetch("/api/demo").then(r=>r.json()).then(d=>{sol=d;base=d.satellites.map(a=>({name:a.name,x:a.x,y:a.y,pseudorange:a.pseudorange}));deltas=base.map(()=>0);buildSliders();apply();});
apply();
</script></body></html>
"##;
