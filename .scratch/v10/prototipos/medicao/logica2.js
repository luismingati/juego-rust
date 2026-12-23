const Plantas = (() => {
  const PIECES = {
    quartel: { name: "Quartel", build: true, hp: 120, dmg: 12, every: 1, squad: [3, 5, 7] },
    lancaria: { name: "Lançaria", build: true, hp: 100, dmg: 20, every: 1.5, squad: [3, 5, 7] },
    arquearia: { name: "Arquearia", build: true, hp: 60, dmg: 8, every: 1.2, squad: [3, 5, 7] },
    monasterio: { name: "Monastério", build: true, hp: 70, dmg: 0, every: 1.5, squad: [1, 2, 3], heal: 9 },
    torre: { name: "Torre", build: true, tower: true, dmg: 10, every: 1.1 },
    alojamento: { name: "Alojamento", build: true, passive: true, area: "Cruz", gives: "+1 tropa" },
    mercado: { name: "Mercado", build: true, passive: true, gives: "+15 de renda" },
    forja: { name: "Forja", area: "Cruz", gives: "+25% de dano", sum: { dmg: 0.25 } },
    oficina: { name: "Oficina", area: "Cruz", gives: "+25% de cadência", sum: { rate: 0.25 } },
    muralha: { name: "Muralha", area: "Coluna", gives: "+40% de vida", sum: { hp: 0.4 } },
    arsenal: { name: "Arsenal", area: "Cruz", gives: "×1,5 de dano", times: 1.5 },
  };
  const LEVELS = { troop: [1, 1.15, 1.3], tower: [1, 1.4, 1.8], paid: 1.25 };
  const HEAL_SECONDS = 15;
  const RULES = { on: true, vertical: false, stack: false, mixed: false, fileira: 0.2, praca: 0.2, guarnicao: 2 };
  const key = (x, y) => x + "," + y;
  const cross = (x, y) => [[x + 1, y], [x - 1, y], [x, y + 1], [x, y - 1]];
  const at = (b, x, y) => (x < 0 || y < 0 || x >= b.w || y >= b.h ? null : b.lots[key(x, y)] || null);
  const isBuild = (p) => !!p && !!PIECES[p.id].build;

  function area(b, x, y) {
    const shape = PIECES[at(b, x, y).id].area;
    if (shape === "Cruz") return cross(x, y).filter(([a, c]) => a >= 0 && c >= 0 && a < b.w && c < b.h);
    if (shape === "Coluna") return [...Array(b.h).keys()].filter((c) => c !== y).map((c) => [x, c]);
    return [];
  }

  function runs(b, vertical) {
    const found = [];
    const [outer, inner] = vertical ? [b.w, b.h] : [b.h, b.w];
    for (let o = 0; o < outer; o++) {
      let run = [];
      for (let i = 0; i <= inner; i++) {
        const [x, y] = vertical ? [o, i] : [i, o];
        const p = i < inner ? at(b, x, y) : null;
        if (run.length && isBuild(p) && at(b, ...run[0]).id === p.id) run.push([x, y]);
        else {
          if (run.length >= 3) found.push({ kind: "Fileira", lots: run, gains: run });
          run = isBuild(p) ? [[x, y]] : [];
        }
      }
    }
    return found;
  }

  function plants(b, r) {
    if (!r.on) return [];
    const found = runs(b, false).concat(r.vertical ? runs(b, true) : []);
    for (let y = 0; y < b.h - 1; y++)
      for (let x = 0; x < b.w - 1; x++) {
        const lots = [[x, y], [x + 1, y], [x, y + 1], [x + 1, y + 1]];
        const ps = lots.map(([a, c]) => at(b, a, c));
        if (ps.every(isBuild) && new Set(ps.map((p) => p.id)).size === 4) found.push({ kind: "Praça", lots, gains: lots });
      }
    for (let y = 1; y < b.h - 1; y++)
      for (let x = 1; x < b.w - 1; x++) {
        const around = cross(x, y);
        const ps = around.map(([a, c]) => at(b, a, c));
        if (isBuild(at(b, x, y)) && ps.every(isBuild) && new Set(ps.map((p) => p.id)).size === 1 && !(r.mixed && ps[0].id === at(b, x, y).id))
          found.push({ kind: "Guarnição", lots: [[x, y], ...around], gains: [[x, y]] });
      }
    if (r.patio) for (let y = 1; y < b.h - 1; y++) for (let x = 1; x < b.w - 1; x++) {
      const around = cross(x, y), ps = around.map(([a, c]) => at(b, a, c)), c0 = at(b, x, y);
      if (c0 && !isBuild(c0) && ps.every(isBuild) && new Set(ps.map((p) => p.id)).size === 4) found.push({ kind: "Pátio", lots: [[x, y], ...around], gains: [], center: [x, y] });
    }
    return found;
  }

  function read(b, r) {
    const rows = {};
    for (const k in b.lots) {
      const p = b.lots[k];
      if (PIECES[p.id].build) rows[k] = { id: p.id, level: p.level, extra: 0, dmg: 0, hp: 0, rate: 0, times: 1, troops: 0, from: [], plants: [] };
    }
    const pat = new Set(plants(b, r).filter((f) => f.center).map((f) => key(...f.center)));
    for (const k in b.lots) for (let rep = pat.has(k) ? 2 : 1; rep > 0; rep--) {
      const p = PIECES[b.lots[k].id];
      if (!p.area) continue;
      const [x, y] = k.split(",").map(Number);
      for (const [a, c] of area(b, x, y)) {
        const row = rows[key(a, c)];
        if (!row) continue;
        if (p.passive) { if (PIECES[row.id].squad) { row.troops += 1; row.from.push(p.name + " " + p.gives); } continue; }
        if (PIECES[row.id].passive) continue;
        for (const s in p.sum || {}) row[s] += p.sum[s];
        if (p.times) row.times *= p.times;
        row.from.push(p.name + " " + p.gives);
      }
    }
    const found = plants(b, r);
    for (const f of found)
      for (const [x, y] of f.gains) {
        const row = rows[key(x, y)];
        if (!r.stack && row.plants.includes(f.kind)) continue;
        row.plants.push(f.kind);
        if (f.kind === "Fileira") row.dmg += r.fileira;
        if (f.kind === "Praça") row.hp += r.praca;
        if (f.kind === "Guarnição") row.extra += r.guarnicao;
      }
    let dps = 0, life = 0;
    for (const k in rows) {
      const row = rows[k], p = PIECES[row.id];
      const level = row.level + row.extra, i = Math.min(level, 3) - 1, paid = LEVELS.paid ** Math.max(0, level - 3);
      row.n = p.squad ? p.squad[i] + row.troops : 0;
      const hits = p.dmg ? (p.dmg * (1 + row.dmg) * row.times * (1 + row.rate)) / p.every : 0;
      row.dps = p.tower ? hits * LEVELS.tower[i] * paid : row.n * hits * LEVELS.troop[i] * paid;
      row.life = p.squad ? row.n * (p.hp * (1 + row.hp) * LEVELS.troop[i] * paid + (p.heal ? (p.heal * paid * (1 + row.rate) * HEAL_SECONDS) / p.every : 0)) : 0;
      dps += row.dps;
      life += row.life;
    }
    return { rows, plants: found, dps, life, force: Math.sqrt(dps * life) };
  }
  return { PIECES, RULES, key, at, area, isBuild, plants, read };
})();
if (typeof module !== "undefined") module.exports = Plantas;
