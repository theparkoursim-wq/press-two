const T = {
  en: {
    title: "How many agents is one bilingual agent worth?",
    f1: "Every hour we get", f2: "calls in English and", f3: "in Spanish. They last",
    f4: "seconds in English and", f5: "in Spanish. Callers hang up after about",
    f6: "seconds on hold, and we accept losing", f7: "% of them.",
    lEn: "English calls per hour", lEs: "Spanish calls per hour", lAhtEn: "English handle time in seconds",
    lAhtEs: "Spanish handle time in seconds", lPat: "Average patience in seconds", lTar: "Accepted hang-ups, percent",
    teams: "The smallest team that works", kEn: "English only", kEs: "Spanish only", kBi: "Bilingual",
    cBi: "Bilingual agents", cTeam: "Team", cTotal: "People", cLost: "Hang-ups EN / ES", cWorth: "Each one replaces",
    floor: "Same callers, two floors",
    floorText: "Both floors get the same calls at the same moment, sped up 300 times. A faded agent is free. A dot is someone on hold.",
    run: "Start the calls", stop: "Pause", again: "Resume",
    how: "How it is worked out",
    how1: "The floor is modeled as a Markov chain that counts busy agents and waiting callers, and its long-run behavior is solved directly. Bilingual agents only get a call when no single-language agent is free. When one finishes, they take from the longer line.",
    how2: "The model assumes steady call volume, random arrivals, exponentially distributed call lengths and patience, and that a bilingual agent is as quick as anyone else. It leaves out breaks, absences and callbacks, so add your own margin for those. Teams are whole people, so the result moves in steps.",
    how3: "The question is old and so is the math:",
    waiting: "Working it out", bad: "Every box needs a number inside its range.", none: "This one is too large to solve in the browser.",
    all: b => `Two separate teams need ${b} people.`,
    ans: (n, t, b, r) => `With ${n} bilingual ${n === 1 ? "agent" : "agents"}, ${t} people do the work of ${b}. ${n === 1 ? "That agent replaces" : "Each one replaces"} ${r} single-language agents.`,
    same: (n, t) => `With ${n} bilingual ${n === 1 ? "agent" : "agents"} you still need ${t} people. At this volume the second language saves nobody.`,
    pay: r => `On staffing alone, a bilingual agent breaks even at up to ${r} times a single-language wage.`,
    pick: "Pick a row below to add bilingual agents.",
    sep: "Separate teams", mix: n => `With ${n} bilingual`, hEn: "English line", hEs: "Spanish line",
    lost: (l, c) => `${l} of ${c} callers hung up`, radio: n => `${n} bilingual`,
  },
  es: {
    title: "¿Cuántos agentes vale un agente bilingüe?",
    f1: "Cada hora recibimos", f2: "llamadas en inglés y", f3: "en español. Duran",
    f4: "segundos en inglés y", f5: "en español. La gente cuelga tras unos",
    f6: "segundos en espera, y aceptamos perder el", f7: "%.",
    lEn: "Llamadas en inglés por hora", lEs: "Llamadas en español por hora", lAhtEn: "Duración en inglés, en segundos",
    lAhtEs: "Duración en español, en segundos", lPat: "Paciencia media en segundos", lTar: "Abandono aceptado, por ciento",
    teams: "El equipo más pequeño que cumple", kEn: "Solo inglés", kEs: "Solo español", kBi: "Bilingüe",
    cBi: "Agentes bilingües", cTeam: "Equipo", cTotal: "Personas", cLost: "Abandono EN / ES", cWorth: "Cada uno reemplaza",
    floor: "Las mismas llamadas, dos salas",
    floorText: "Las dos salas reciben las mismas llamadas a la vez, 300 veces más rápido. Un agente atenuado está libre. Un punto es alguien en espera.",
    run: "Iniciar llamadas", stop: "Pausar", again: "Continuar",
    how: "Cómo se calcula",
    how1: "La sala se modela como una cadena de Markov que cuenta agentes ocupados y personas en espera, y su comportamiento a largo plazo se resuelve directamente. Un bilingüe solo recibe una llamada si no hay un monolingüe libre. Al terminar, atiende la fila más larga.",
    how2: "El modelo supone un volumen estable, llegadas al azar, duraciones y paciencia con distribución exponencial, y que un bilingüe es tan rápido como los demás. No incluye pausas, ausencias ni rellamadas, así que suma tu propio margen. Los equipos son personas enteras, por eso el resultado avanza a saltos.",
    how3: "La pregunta es antigua y las matemáticas también:",
    waiting: "Calculando", bad: "Cada casilla necesita un número dentro de su rango.", none: "Este caso es demasiado grande para resolverlo en el navegador.",
    all: b => `Dos equipos separados necesitan ${b} personas.`,
    ans: (n, t, b, r) => `Con ${n} ${n === 1 ? "agente bilingüe" : "agentes bilingües"}, ${t} personas hacen el trabajo de ${b}. ${n === 1 ? "Ese agente reemplaza a" : "Cada uno reemplaza a"} ${r} monolingües.`,
    same: (n, t) => `Con ${n} ${n === 1 ? "agente bilingüe" : "agentes bilingües"} sigues necesitando ${t} personas. Con este volumen, el segundo idioma no ahorra a nadie.`,
    pay: r => `Solo por plantilla, un agente bilingüe sale a cuenta hasta con ${r} veces el sueldo de un monolingüe.`,
    pick: "Elige una fila abajo para sumar agentes bilingües.",
    sep: "Equipos separados", mix: n => `Con ${n} ${n === 1 ? "bilingüe" : "bilingües"}`, hEn: "Fila inglés", hEs: "Fila español",
    lost: (l, c) => `${l} de ${c} personas colgaron`, radio: n => `${n} ${n === 1 ? "bilingüe" : "bilingües"}`,
  },
};
const $ = s => document.querySelector(s);
const form = $("#form");
let lang = (navigator.language || "en").startsWith("es") ? "es" : "en";
let rows = [], chosen = 1, inputs = null, state = "start";
const num = (x, d) => x.toLocaleString(lang, { minimumFractionDigits: d, maximumFractionDigits: d });

function setLang(l) {
  lang = l;
  document.documentElement.lang = l;
  for (const e of document.querySelectorAll("[data-t]")) e.textContent = T[l][e.dataset.t];
  for (const e of document.querySelectorAll("[data-label]")) e.setAttribute("aria-label", T[l][e.dataset.label]);
  for (const b of document.querySelectorAll("[data-lang]")) b.setAttribute("aria-pressed", b.dataset.lang === l);
  render();
}

function ask() {
  if (state === "wait") dropWorker();
  rows = []; stopFloor();
  if (!form.checkValidity()) { state = "bad"; return render(); }
  inputs = Object.fromEntries([...new FormData(form)].map(([k, v]) => [k, +v]));
  state = "wait"; render();
  if (!worker) startWorker();
  worker.postMessage(inputs);
  deadline = setTimeout(giveUp, 30000);
}
// The solver cannot be interrupted, so a changed question replaces the whole worker.
let worker = null, deadline = 0;
function startWorker() {
  worker = new Worker("worker.js");
  worker.onerror = giveUp;
  worker.onmessage = ({ data }) => {
    clearTimeout(deadline);
    rows = data.rows;
    state = rows.length ? "ok" : "none";
    // Open on the smallest team, using the fewest bilingual agents that reach it.
    chosen = Math.max(0, rows.findIndex(r => r.total === Math.min(...rows.map(x => x.total))));
    render(); resetFloor();
  };
}
function dropWorker() { clearTimeout(deadline); worker?.terminate(); worker = null; }
function giveUp() { dropWorker(); state = "none"; render(); }

const agents = p => ["en", "es", "bi"].flatMap((k, i) => Array([p.english, p.spanish, p.bilingual][i]).fill(k));

function render() {
  const t = T[lang], ok = state === "ok";
  document.body.classList.toggle("wait", !ok);
  $("#run").disabled = !ok;
  $("#run").textContent = timer ? t.stop : floors && floors[0].calls ? t.again : t.run;
  if (!ok) {
    $("#answer").textContent = t[{ start: "waiting", wait: "waiting", bad: "bad", none: "none" }[state]];
    $("#pay").textContent = "";
    $("#rows").replaceChildren();
    return;
  }
  const base = rows[0], p = rows[chosen], single = r => r.english + r.spanish;
  const rate = r => (single(base) - single(r)) / r.bilingual;
  $("#answer").textContent = !chosen ? t.all(base.total)
    : p.total >= base.total ? t.same(chosen, p.total) : t.ans(chosen, p.total, base.total, num(rate(p), 1));
  $("#pay").textContent = !chosen ? t.pick : p.total < base.total ? t.pay(num(rate(p), 1)) : "";
  $("#rows").replaceChildren(...rows.map((r, i) => {
    const tr = document.createElement("tr");
    tr.className = i === chosen ? "on" : "";
    tr.innerHTML = `<td><label><input type="radio" name="row" value="${i}" ${i === chosen ? "checked" : ""} aria-label="${t.radio(i)}">${i}</label></td>
      <td><div class="team" role="img" aria-label="${r.english} ${t.kEn}, ${r.spanish} ${t.kEs}, ${r.bilingual} ${t.kBi}">${agents(r).map(k => `<i class="a ${k}"></i>`).join("")}</div></td>
      <td class="n">${r.total}</td><td class="n">${num(r.lostEn * 100, 1)}% / ${num(r.lostEs * 100, 1)}%</td><td class="n">${i ? num(rate(r), 1) : ""}</td>`;
    tr.onclick = () => choose(i);
    return tr;
  }));
  drawFloor();
}
function choose(i) {
  if (i === chosen) return;
  chosen = i;
  render(); resetFloor();
  $(`#rows input[value="${i}"]`).focus({ preventScroll: true });
}
$("#rows").addEventListener("change", e => choose(+e.target.value));

// The two floors. Each caller carries their own patience and call length, so both
// floors face exactly the same people.
let floors = null, clock = 0, nextCall = [0, 0], timer = 0, last = 0;
const exp = mean => -Math.log(1 - Math.random()) * mean;

function resetFloor() {
  stopFloor();
  if (state !== "ok") return;
  clock = 0;
  nextCall = [exp(3600 / inputs.en), exp(3600 / inputs.es)];
  floors = [rows[0], rows[chosen]].map(p => ({
    desks: agents(p).map(kind => ({ kind, until: 0 })), lines: [[], []], calls: 0, lost: 0, bilingual: p.bilingual,
  }));
  render();
}
function stopFloor() { cancelAnimationFrame(timer); timer = 0; }

function step(f, now) {
  // Callers who give up.
  for (const line of f.lines) for (let i = line.length; i--;) if (line[i].gives <= now) { line.splice(i, 1); f.lost++; }
  // Free agents take the next caller. Single-language agents go first.
  for (const d of f.desks) {
    if (d.until > now) continue;
    const [a, b] = f.lines.map(l => l.length);
    const c = d.kind === "en" ? 0 : d.kind === "es" ? 1 : a === b ? +(Math.random() < .5) : +(b > a);
    const caller = f.lines[c].shift();
    if (caller) d.until = now + caller.lasts;
  }
}
function frame(at) {
  const gap = Math.min(at - last, 250) / 1000 * 300; // 300 times real speed
  last = at;
  for (let left = gap; left > 0; left -= .5) {
    clock += Math.min(left, .5);
    for (const c of [0, 1]) while (nextCall[c] <= clock) {
      const lasts = exp(c ? inputs.ahtEs : inputs.ahtEn), gives = nextCall[c] + exp(inputs.patience);
      for (const f of floors) { f.lines[c].push({ lasts, gives: Math.max(gives, clock + 1e-9) }); f.calls++; }
      nextCall[c] += exp(3600 / (c ? inputs.es : inputs.en));
    }
    for (const f of floors) step(f, clock);
  }
  drawFloor();
  timer = requestAnimationFrame(frame);
}
function drawFloor() {
  if (!floors || state !== "ok") return;
  const t = T[lang];
  floors.forEach((f, i) => {
    const dots = (c, k) => `<div class="line"><span>${c ? t.hEs : t.hEn}</span><span class="dots">${`<i class="${k}"></i>`.repeat(Math.min(f.lines[c].length, 40))}</span></div>`;
    $(i ? "#floor-b" : "#floor-a").innerHTML = `<h3>${i && f.bilingual ? t.mix(f.bilingual) : t.sep} <small>(${f.desks.length})</small></h3>
      <div class="desks" aria-hidden="true">${f.desks.map(d => `<i class="a ${d.kind}${d.until > clock ? "" : " idle"}"></i>`).join("")}</div>
      <div class="lines" aria-hidden="true">${dots(0, "en")}${dots(1, "es")}</div>
      <p class="lost">${f.calls ? num(f.lost / f.calls * 100, 1) : num(0, 1)}%</p><small>${t.lost(f.lost, f.calls)}</small>`;
  });
}
$("#run").onclick = () => {
  if (timer) stopFloor(); else { last = performance.now(); timer = requestAnimationFrame(frame); }
  $("#run").textContent = timer ? T[lang].stop : T[lang].again;
};

let wait;
form.addEventListener("input", () => { clearTimeout(wait); wait = setTimeout(ask, 250); });
form.addEventListener("submit", e => e.preventDefault());
for (const b of document.querySelectorAll("[data-lang]")) b.onclick = () => setLang(b.dataset.lang);
addEventListener("keydown", e => {
  if (e.target.matches("input[type=number]") || e.ctrlKey || e.metaKey || e.altKey) return;
  if (e.key === "1") setLang("en");
  if (e.key === "2") setLang("es");
});
setLang(lang);
ask();
