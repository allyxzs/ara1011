//! Trilingual page (EN default / PT / ES), dark nautical-chart dashboard.

pub const PAGINA_HTML: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 1011 — Ocean Guide</title>
<style>
:root{--bg:#06141a;--panel:rgba(255,255,255,.05);--line:rgba(45,212,191,.25);--txt:#ecfeff;--mut:#9db8b5;--acc:#2dd4bf;--sand:#e7c873}
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(950px 540px at 88% -10%,rgba(45,212,191,.16),transparent),radial-gradient(760px 520px at -12% 112%,rgba(231,200,115,.12),transparent),var(--bg);color:var(--txt);padding:22px}
.wrap{max-width:1120px;margin:auto}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
h1{margin:0;font-size:clamp(26px,4vw,40px)}h1 span{color:var(--acc)}.sub{color:var(--mut);margin:4px 0 0}
.langs{display:flex;gap:6px}.langs button{background:var(--panel);color:var(--mut);border:1px solid var(--line);border-radius:999px;padding:7px 16px;cursor:pointer;font-weight:700}
.langs button.on{background:var(--acc);color:#03211c;border-color:var(--acc)}
.card{background:var(--panel);border:1px solid var(--line);border-radius:20px;padding:18px;backdrop-filter:blur(10px);margin-top:18px}
.trail{display:grid;grid-template-columns:repeat(auto-fit,minmax(180px,1fr));gap:14px;position:relative}
.node{background:rgba(0,0,0,.28);border:2px dashed rgba(231,200,115,.45);border-radius:18px;padding:16px;text-align:center;cursor:pointer;color:var(--txt)}
.node .n{width:52px;height:52px;margin:0 auto 8px;border-radius:50%;border:3px solid var(--sand);display:grid;place-items:center;font-size:22px;font-weight:900;color:var(--sand)}
.node.sel{border-style:solid;border-color:var(--acc);background:rgba(45,212,191,.12)}
.node.sel .n{background:var(--acc);color:#03211c;border-color:var(--acc)}
.node .score{font-size:26px;font-weight:900}
.sliders{display:grid;grid-template-columns:repeat(auto-fit,minmax(190px,1fr));gap:6px 26px}
label{display:block;color:var(--mut);font-size:14px;margin:12px 0 4px}input[type=range]{width:100%;accent-color:var(--acc)}
.val{font-weight:800;color:var(--sand)}
.cols{display:grid;grid-template-columns:repeat(auto-fit,minmax(280px,1fr));gap:18px}
.big{font-size:44px;font-weight:900}.go{color:#4ade80}.caution{color:#fbbf24}.no-go{color:#fb7185}
ul{margin:8px 0;padding-left:20px;line-height:1.6}
.note{color:var(--mut);font-size:13px;margin-top:16px;line-height:1.5}
</style></head><body><div class="wrap">
<header><div><h1>ARA 1011 · <span data-i18n="title"></span></h1><p class="sub" data-i18n="subtitle"></p></div>
<nav class="langs"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>

<section class="card"><h2 data-i18n="trail"></h2><div class="trail" id="trail"></div></section>

<section class="card"><h2 data-i18n="conditions"></h2><div class="sliders">
<div><label><span data-i18n="wind"></span> <span class="val" id="vWind"></span></label><input type="range" id="wind" min="0" max="80" value="20"></div>
<div><label><span data-i18n="waves"></span> <span class="val" id="vWave"></span></label><input type="range" id="wave" min="0" max="5" step="0.1" value="1.0"></div>
<div><label><span data-i18n="current"></span> <span class="val" id="vCurrent"></span></label><input type="range" id="current" min="0" max="5" step="0.1" value="0.6"></div>
<div><label><span data-i18n="visibility"></span> <span class="val" id="vVis"></span></label><input type="range" id="vis" min="0" max="20" step="0.5" value="8"></div>
<div><label><span data-i18n="waterTemp"></span> <span class="val" id="vTemp"></span></label><input type="range" id="temp" min="2" max="32" value="24"></div>
<div><label><span data-i18n="experience"></span> <span class="val" id="vExp"></span></label><input type="range" id="exp" min="0" max="20" value="3"></div>
</div></section>

<div class="cols">
<section class="card"><h2 data-i18n="verdict"></h2>
<p><span class="big" id="score"></span> <span class="big" id="verdictWord"></span></p>
<ul id="reasons"></ul></section>
<section class="card"><h2 data-i18n="checklist"></h2><ul id="checklist"></ul></section>
</div>
<p class="note" data-i18n="limits"></p>
</div>
<script>
const I18N = {
"en":{"title":"Ocean Guide","subtitle":"A decision trail for the sea: fishing, diving, conservation or coastal navigation — go, caution or no-go, with reasons.","trail":"Decision trail — pick your activity","conditions":"Sea conditions","wind":"Wind (km/h)","waves":"Waves (m)","current":"Current (knots)","visibility":"Visibility (km)","waterTemp":"Water temperature (°C)","experience":"Experience (years)","verdict":"Verdict","checklist":"Checklist","fishing":"Fishing","diving":"Diving","conservation":"Conservation","navigation":"Coastal navigation","go":"GO","caution":"CAUTION","no-go":"NO-GO","strongWind":"Wind above the comfortable limit for this activity","freshWind":"Fresh wind — near the limit","highWaves":"Waves above the limit for this activity","moderateWaves":"Moderate waves — near the limit","strongCurrent":"Current stronger than advisable","lowVisibility":"Visibility below the safe minimum","coldWater":"Cold water — thermal protection matters","lowExperience":"Little experience — go with someone seasoned","conditionsFine":"Conditions within comfortable limits","checkForecast":"Check the official marine forecast and warnings","tellSomeone":"Tell someone ashore your plan and return time","lifeJacket":"Life jacket / flotation for everyone aboard","divePlan":"Dive plan: depth, time, gas, abort signals","buddyCheck":"Buddy check before entering the water","surfaceMarker":"Surface marker buoy and boat cover","licence":"Valid fishing licence for everyone fishing","sizeLimits":"Respect minimum sizes and closed seasons","noProtectedArea":"Confirm you are outside protected/no-take areas","permit":"Research/conservation permit in hand","noTouchWildlife":"Observe wildlife without touching or chasing","recordData":"Record data and photos with location/time","charts":"Updated charts and known hazards on the route","fuelReserve":"Fuel reserve of at least one third","radioCheck":"VHF radio check and emergency contacts","considerPostponing":"Seriously consider postponing or choosing a sheltered spot","limits":"Honest limits: this is a planning aid with simple penalty formulas, not a safety authority. It does not replace official marine forecasts and warnings, the coast guard / maritime authority, local rules, or your own judgement. If in doubt, do not go."},
"pt":{"title":"Guia de Oceanos","subtitle":"Uma trilha de decisão para o mar: pesca, mergulho, conservação ou navegação costeira — vai, cautela ou não vai, com motivos.","trail":"Trilha de decisão — escolha sua atividade","conditions":"Condições do mar","wind":"Vento (km/h)","waves":"Ondas (m)","current":"Corrente (nós)","visibility":"Visibilidade (km)","waterTemp":"Temperatura da água (°C)","experience":"Experiência (anos)","verdict":"Veredito","checklist":"Checklist","fishing":"Pesca","diving":"Mergulho","conservation":"Conservação","navigation":"Navegação costeira","go":"VAI","caution":"CAUTELA","no-go":"NÃO VAI","strongWind":"Vento acima do limite confortável para esta atividade","freshWind":"Vento fresco — perto do limite","highWaves":"Ondas acima do limite para esta atividade","moderateWaves":"Ondas moderadas — perto do limite","strongCurrent":"Corrente mais forte que o aconselhável","lowVisibility":"Visibilidade abaixo do mínimo seguro","coldWater":"Água fria — proteção térmica importa","lowExperience":"Pouca experiência — vá com alguém experiente","conditionsFine":"Condições dentro dos limites confortáveis","checkForecast":"Confira a previsão marítima oficial e os avisos","tellSomeone":"Avise alguém em terra do plano e do horário de volta","lifeJacket":"Colete salva-vidas / flutuação para todos a bordo","divePlan":"Plano de mergulho: profundidade, tempo, gás, sinais de aborto","buddyCheck":"Checagem de dupla antes de entrar na água","surfaceMarker":"Boia de sinalização e cobertura do barco","licence":"Licença de pesca válida para quem pesca","sizeLimits":"Respeite tamanhos mínimos e defesos","noProtectedArea":"Confirme que está fora de áreas protegidas/sem captura","permit":"Autorização de pesquisa/conservação em mãos","noTouchWildlife":"Observe a fauna sem tocar nem perseguir","recordData":"Registre dados e fotos com local/hora","charts":"Cartas atualizadas e perigos conhecidos da rota","fuelReserve":"Reserva de combustível de pelo menos um terço","radioCheck":"Checagem do rádio VHF e contatos de emergência","considerPostponing":"Considere seriamente adiar ou escolher um ponto abrigado","limits":"Limites honestos: isto é um auxílio de planejamento com fórmulas simples de penalidade, não uma autoridade de segurança. Não substitui previsões e avisos marítimos oficiais, a guarda costeira / autoridade marítima, regras locais nem o seu julgamento. Na dúvida, não vá."},
"es":{"title":"Guía de Océanos","subtitle":"Un sendero de decisión para el mar: pesca, buceo, conservación o navegación costera — ve, precaución o no vayas, con motivos.","trail":"Sendero de decisión: elige tu actividad","conditions":"Condiciones del mar","wind":"Viento (km/h)","waves":"Olas (m)","current":"Corriente (nudos)","visibility":"Visibilidad (km)","waterTemp":"Temperatura del agua (°C)","experience":"Experiencia (años)","verdict":"Veredicto","checklist":"Lista de verificación","fishing":"Pesca","diving":"Buceo","conservation":"Conservación","navigation":"Navegación costera","go":"VE","caution":"PRECAUCIÓN","no-go":"NO VAYAS","strongWind":"Viento por encima del límite cómodo para esta actividad","freshWind":"Viento fresco: cerca del límite","highWaves":"Olas por encima del límite para esta actividad","moderateWaves":"Olas moderadas: cerca del límite","strongCurrent":"Corriente más fuerte de lo aconsejable","lowVisibility":"Visibilidad por debajo del mínimo seguro","coldWater":"Agua fría: la protección térmica importa","lowExperience":"Poca experiencia: ve con alguien experimentado","conditionsFine":"Condiciones dentro de límites cómodos","checkForecast":"Consulta el pronóstico marino oficial y los avisos","tellSomeone":"Avisa a alguien en tierra tu plan y hora de regreso","lifeJacket":"Chaleco salvavidas / flotación para todos a bordo","divePlan":"Plan de buceo: profundidad, tiempo, gas, señales de aborto","buddyCheck":"Revisión en pareja antes de entrar al agua","surfaceMarker":"Boya de señalización y cobertura del barco","licence":"Licencia de pesca válida para quien pesca","sizeLimits":"Respeta tamaños mínimos y vedas","noProtectedArea":"Confirma que estás fuera de áreas protegidas/sin captura","permit":"Permiso de investigación/conservación en mano","noTouchWildlife":"Observa la fauna sin tocar ni perseguir","recordData":"Registra datos y fotos con lugar/hora","charts":"Cartas actualizadas y peligros conocidos de la ruta","fuelReserve":"Reserva de combustible de al menos un tercio","radioCheck":"Revisión de radio VHF y contactos de emergencia","considerPostponing":"Considera seriamente posponer o elegir un punto abrigado","limits":"Límites honestos: es una ayuda de planificación con fórmulas simples de penalización, no una autoridad de seguridad. No sustituye los pronósticos y avisos marinos oficiales, la guardia costera / autoridad marítima, las normas locales ni tu criterio. Ante la duda, no vayas."}
};
const ACTIVITIES=["fishing","diving","conservation","navigation"];
const TOL={diving:[25,1.2,1.0,0.05,16],fishing:[35,2.0,2.0,1.0,10],conservation:[30,1.6,1.5,0.5,12],navigation:[45,2.8,3.0,2.0,8]};
let lang = localStorage.getItem("ara1011-lang") || "en";
let selected = "diving";
function guide(c){
 const [windMax,waveMax,currentMax,visMin,tempMin]=TOL[c.activity];
 let score=100;const reasons=[];
 if(c.windKmh>windMax){score-=(c.windKmh-windMax)*1.6;reasons.push("strongWind");}
 else if(c.windKmh>windMax*0.75){score-=8;reasons.push("freshWind");}
 if(c.waveM>waveMax){score-=(c.waveM-waveMax)*22;reasons.push("highWaves");}
 else if(c.waveM>waveMax*0.75){score-=8;reasons.push("moderateWaves");}
 if(c.currentKnots>currentMax){score-=(c.currentKnots-currentMax)*18;reasons.push("strongCurrent");}
 if(c.visibilityKm<visMin){score-=25;reasons.push("lowVisibility");}
 if(c.waterTempC<tempMin){score-=(tempMin-c.waterTempC)*3;reasons.push("coldWater");}
 if(c.experienceYears<1){score-=10;reasons.push("lowExperience");}
 else if(c.experienceYears>=5)score+=5;
 score=Math.max(0,Math.min(100,Math.round(score*10)/10));
 const verdict=score>=70?"go":score>=45?"caution":"no-go";
 if(!reasons.length)reasons.push("conditionsFine");
 const checklist=["checkForecast","tellSomeone","lifeJacket"];
 if(c.activity==="diving")checklist.push("divePlan","buddyCheck","surfaceMarker");
 if(c.activity==="fishing")checklist.push("licence","sizeLimits","noProtectedArea");
 if(c.activity==="conservation")checklist.push("permit","noTouchWildlife","recordData");
 if(c.activity==="navigation")checklist.push("charts","fuelReserve","radioCheck");
 if(verdict!=="go")checklist.push("considerPostponing");
 return {score,verdict,reasons,checklist};
}
function conditions(activity){
 return {activity,windKmh:+wind.value,waveM:+wave.value,currentKnots:+current.value,
  visibilityKm:+vis.value,waterTempC:+temp.value,experienceYears:+exp.value};
}
function render(){
 const t=I18N[lang];
 document.documentElement.lang = lang==="pt" ? "pt-BR" : lang;
 document.querySelectorAll("[data-i18n]").forEach(el=>el.textContent=t[el.dataset.i18n]);
 document.querySelectorAll(".langs button").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 vWind.textContent=wind.value+" km/h";vWave.textContent=(+wave.value).toFixed(1)+" m";
 vCurrent.textContent=(+current.value).toFixed(1)+" kn";vVis.textContent=vis.value+" km";
 vTemp.textContent=temp.value+" °C";vExp.textContent=exp.value;
 document.getElementById("trail").innerHTML=ACTIVITIES.map((a,i)=>{
  const g=guide(conditions(a));
  return '<button class="node'+(a===selected?" sel":"")+'" data-a="'+a+'"><div class="n">'+(i+1)+'</div>'
   +'<div>'+t[a]+'</div><div class="score '+g.verdict+'">'+Math.round(g.score)+'</div>'
   +'<div>'+t[g.verdict]+'</div></button>';
 }).join("");
 document.querySelectorAll(".node").forEach(el=>el.onclick=()=>{selected=el.dataset.a;render();});
 const g=guide(conditions(selected));
 score.textContent=g.score.toFixed(1);score.className="big "+g.verdict;
 verdictWord.textContent=t[g.verdict];verdictWord.className="big "+g.verdict;
 document.getElementById("reasons").innerHTML=g.reasons.map(c=>"<li>"+t[c]+"</li>").join("");
 document.getElementById("checklist").innerHTML=g.checklist.map(c=>"<li>"+t[c]+"</li>").join("");
}
document.querySelectorAll(".langs button").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1011-lang",lang);render();});
[wind,wave,current,vis,temp,exp].forEach(el=>el.oninput=render);
render();
</script></body></html>
"##;
