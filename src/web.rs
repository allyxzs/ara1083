//! Trilingual page for ARA 1083 (EN default, PT, ES).
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1083 — Building Guardian</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 500px at 8% -10%,#5b2a0e,transparent),radial-gradient(800px 520px at 112% 112%,#3d1c08,transparent),#120d0a;color:#fff7ed}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#ffe8d6;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#ff8a3d,#ffb03d);color:#2b1402}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px}.sub{color:#e8cdb4;max-width:760px;line-height:1.55}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(180px,1fr));gap:14px;margin-top:18px}
.stat{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:24px;padding:18px;backdrop-filter:blur(14px)}
.stat small{color:#ff8a3d;font-weight:800;letter-spacing:.08em}.stat b{display:block;font-size:40px;margin-top:6px}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px;overflow-x:auto}
table{width:100%;border-collapse:collapse;min-width:640px}th,td{padding:12px 10px;text-align:left;border-bottom:1px solid rgba(255,255,255,.1)}
.cell{display:inline-block;min-width:74px;text-align:center;border-radius:14px;padding:10px 8px;font-weight:800;cursor:pointer;border:2px solid transparent}
.cell.red{background:rgba(239,68,68,.28);border-color:#ef4444}.cell.amber{background:rgba(250,204,21,.22);border-color:#facc15}.cell.green{background:rgba(34,197,94,.2);border-color:#22c55e}
tr.sel td{background:rgba(255,138,61,.1)}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#170f08;color:#fff7ed;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:800;background:linear-gradient(90deg,#ff8a3d,#ffb03d);color:#2b1402;cursor:pointer;margin-top:12px}
.note{color:#dcbd9e;font-size:14px;line-height:1.55;margin-top:16px}li{margin:6px 0}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1083</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="stats">
<div class="stat"><small data-i18n="buildings"></small><b id="s-count">–</b></div>
<div class="stat"><small data-i18n="mean"></small><b id="s-mean">–</b></div>
<div class="stat"><small data-i18n="high"></small><b id="s-high">–</b></div>
<div class="stat"><small data-i18n="worst"></small><b id="s-worst" style="font-size:28px">–</b></div></section>
<section class="card"><h2 data-i18n="matrix"></h2><p class="note" data-i18n="matrixhint"></p><div id="grid"></div>
<h3><span data-i18n="actions"></span> — <span id="selname">–</span></h3><ul id="actions"></ul></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="assess"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Building Guardian",subtitle:"A guard post for buildings: fire, electrical, structural and hydraulic risk per building, ranked with prevention actions — private and offline.",buildings:"BUILDINGS",mean:"MEAN RISK",high:"HIGH / CRITICAL",worst:"HIGHEST RISK",matrix:"Risk matrix by building",matrixhint:"Click a building row to see its prevention actions. Scores run 0–10; taller, busier buildings amplify exposure.",actions:"Prevention actions",try:"Assess your buildings",tryhint:"Paste JSON like the example with scores 0–10 per system and assess locally.",assess:"Assess",limits:"Honest limits: a local prevention organizer based on scores you provide. It does not replace fire department inspections, licensed engineers or official building codes; in an emergency call emergency services.",building:"Building",overall:"Overall",fire:"Fire",electrical:"Electrical",structural:"Structural",hydraulic:"Hydraulic",low:"low",moderate:"moderate",high_level:"high",critical:"critical",floors:"floors",people:"people",test_alarms:"Test alarms and emergency lighting",clear_exits:"Clear and signpost emergency exits",service_extinguishers:"Service extinguishers and hydrants",thermography:"Thermography of electrical panels",replace_breakers:"Replace overloaded breakers",label_panels:"Label panels and circuits",structural_survey:"Commission a structural survey",monitor_cracks:"Monitor cracks with markers",restrict_loads:"Restrict loads on suspect slabs",find_leaks:"Find and fix leaks",service_pumps:"Service pumps and reservoirs",test_valves:"Test shut-off valves",keep_routine:"Keep the routine inspection schedule",ok:"Assessment updated.",err:"Invalid JSON or scores."},
pt:{title:"Guardião de Prédios",subtitle:"Posto de guarda para prédios: risco de incêndio, elétrico, estrutural e hidráulico por prédio, ordenado com ações de prevenção — privado e offline.",buildings:"PRÉDIOS",mean:"RISCO MÉDIO",high:"ALTO / CRÍTICO",worst:"MAIOR RISCO",matrix:"Matriz de risco por prédio",matrixhint:"Clique na linha de um prédio para ver suas ações de prevenção. Notas de 0–10; prédios mais altos e ocupados amplificam a exposição.",actions:"Ações de prevenção",try:"Avalie seus prédios",tryhint:"Cole JSON como o exemplo com notas 0–10 por sistema e avalie localmente.",assess:"Avaliar",limits:"Limites honestos: organizador local de prevenção a partir de notas que você fornece. Não substitui vistoria do Corpo de Bombeiros, engenheiros habilitados nem normas oficiais; em emergência ligue para os serviços de emergência.",building:"Prédio",overall:"Geral",fire:"Incêndio",electrical:"Elétrico",structural:"Estrutural",hydraulic:"Hidráulico",low:"baixo",moderate:"moderado",high_level:"alto",critical:"crítico",floors:"andares",people:"pessoas",test_alarms:"Testar alarmes e iluminação de emergência",clear_exits:"Desobstruir e sinalizar saídas de emergência",service_extinguishers:"Manutenção de extintores e hidrantes",thermography:"Termografia dos quadros elétricos",replace_breakers:"Trocar disjuntores sobrecarregados",label_panels:"Identificar quadros e circuitos",structural_survey:"Contratar laudo estrutural",monitor_cracks:"Monitorar trincas com marcadores",restrict_loads:"Restringir cargas em lajes suspeitas",find_leaks:"Localizar e corrigir vazamentos",service_pumps:"Manutenção de bombas e reservatórios",test_valves:"Testar registros de fechamento",keep_routine:"Manter o cronograma de inspeção de rotina",ok:"Avaliação atualizada.",err:"JSON ou notas inválidas."},
es:{title:"Guardián de Edificios",subtitle:"Puesto de guardia para edificios: riesgo de incendio, eléctrico, estructural e hidráulico por edificio, ordenado con acciones de prevención — privado y sin conexión.",buildings:"EDIFICIOS",mean:"RIESGO MEDIO",high:"ALTO / CRÍTICO",worst:"MAYOR RIESGO",matrix:"Matriz de riesgo por edificio",matrixhint:"Haz clic en la fila de un edificio para ver sus acciones de prevención. Notas de 0–10; los edificios más altos y ocupados amplifican la exposición.",actions:"Acciones de prevención",try:"Evalúa tus edificios",tryhint:"Pega JSON como el ejemplo con notas 0–10 por sistema y evalúa localmente.",assess:"Evaluar",limits:"Límites honestos: organizador local de prevención a partir de notas que aportas. No sustituye la inspección de bomberos, ingenieros habilitados ni normas oficiales; en una emergencia llama a los servicios de emergencia.",building:"Edificio",overall:"General",fire:"Incendio",electrical:"Eléctrico",structural:"Estructural",hydraulic:"Hidráulico",low:"bajo",moderate:"moderado",high_level:"alto",critical:"crítico",floors:"pisos",people:"personas",test_alarms:"Probar alarmas e iluminación de emergencia",clear_exits:"Despejar y señalizar salidas de emergencia",service_extinguishers:"Mantenimiento de extintores e hidrantes",thermography:"Termografía de tableros eléctricos",replace_breakers:"Reemplazar interruptores sobrecargados",label_panels:"Etiquetar tableros y circuitos",structural_survey:"Encargar un estudio estructural",monitor_cracks:"Monitorear grietas con marcadores",restrict_loads:"Restringir cargas en losas sospechosas",find_leaks:"Localizar y reparar fugas",service_pumps:"Mantenimiento de bombas y depósitos",test_valves:"Probar válvulas de cierre",keep_routine:"Mantener el cronograma de inspección de rutina",ok:"Evaluación actualizada.",err:"JSON o notas no válidas."}};
let lang=localStorage.getItem("ara1083-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
function cls(v){return v>=5.5?"red":v>=3.5?"amber":"green";}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang];
 document.getElementById("s-count").textContent=data.count;
 document.getElementById("s-mean").textContent=data.mean_overall.toFixed(2);
 document.getElementById("s-high").textContent=data.high;
 document.getElementById("s-worst").textContent=data.worst;
 const cols=["fire","electrical","structural","hydraulic"];
 let h="<table><tr><th>"+t.building+"</th>"+cols.map(c=>"<th>"+t[c]+"</th>").join("")+"<th>"+t.overall+"</th></tr>";
 data.ranking.forEach((r,i)=>{h+='<tr data-i="'+i+'" class="'+(i===sel?"sel":"")+'"><td><strong>'+r.name+"</strong><br><small>"+r.floors+" "+t.floors+" · "+r.occupancy+" "+t.people+"</small></td>"+
  cols.map(c=>'<td><span class="cell '+cls(r[c])+'">'+r[c].toFixed(1)+"</span></td>").join("")+
  "<td><strong>"+r.overall.toFixed(2)+"</strong><br><small>"+t[r.level==="high"?"high_level":r.level]+" · "+t[r.dominant]+"</small></td></tr>";});
 document.getElementById("grid").innerHTML=h+"</table>";
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});
 const a=data.ranking[sel];
 document.getElementById("selname").textContent=a.name;
 document.getElementById("actions").innerHTML=a.actions.map(x=>"<li>"+t[x]+"</li>").join("");}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1083-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/assess",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({buildings:[{name:"Torre Aurora",floors:18,occupancy:420,fire:8.2,electrical:6.4,structural:4.1,hydraulic:5.7}]},null,2);
apply();
</script></body></html>
"#;
