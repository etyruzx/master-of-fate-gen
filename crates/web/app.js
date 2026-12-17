
    // Trunk's rust loader initializes the wasm module asynchronously and
    // then exposes the exports as `window.wasmBindings`, dispatching
    // `TrunkApplicationStarted` once ready. Wait for that before touching
    // anything wasm-bound.
    const wasmReady = new Promise((resolve) => {
      if (window.wasmBindings) resolve();
      else addEventListener("TrunkApplicationStarted", () => resolve(), { once: true });
    });

    const $ = (id) => document.getElementById(id);
    // The hall is alive by default; the Motion button stills it.
    let motionChoice = null; // null = the default (alive); "alive" | "still"
    let still = false;
    let emberFrame = 0;
    let runEmbers = () => {};
    let meteorRand = null;

    function applyMotion() {
      still = motionChoice === "still";
      document.documentElement.classList.toggle("still", still);
      const button = $("btn-motion");
      button.textContent = still ? "Motion: Still" : "Motion: Alive";
      button.setAttribute("aria-pressed", String(!still));
      runEmbers();
      runStarfield();
      runClock();
      clearTimeout(meteorTimer);
      if (still) {
        // Stopped animations never fire `animationend`; clean up by hand.
        for (const meteor of document.querySelectorAll(".meteor")) meteor.remove();
        $("sigil").classList.remove("conjuring");
        document.body.classList.remove("hall-holding");
      } else if (meteorRand) {
        scheduleMeteor(meteorRand);
      }
    }
    const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
    const flash = (el, cls, ms) => {
      el.classList.add(cls);
      setTimeout(() => el.classList.remove(cls), ms);
    };
    const DIMENSIONS = [
      "fatalism", "defiance", "nihilism", "despair", "existentialism", "determinism",
    ];
    const DIMENSION_LABELS = {
      fatalism: "Fatalism", defiance: "Defiance", nihilism: "Nihilism",
      despair: "Despair", existentialism: "Existentialism", determinism: "Determinism",
    };
    const HISTORY_KEY = "mof-history";
    const PREFS_KEY = "mof-prefs";
    const EXCLUDED_KEY = "mof-excluded";
    const ENRICHED_KEY = "mof-enriched";
    const MAX_HISTORY = 60;

    let oracle = null;
    let intensity = {};
    let settings = null;
    let currentStyle = null;
    let activePanel = null;
    let currentRecord = null;
    let currentFavorite = false;
    let generation = 0;
    let categoryFilter = null;
    let excluded = new Set();

    // ------------------------------------------------------------ ledger

    const load = (key, fallback) => {
      try { return JSON.parse(localStorage.getItem(key)) ?? fallback; }
      catch { return fallback; }
    };
    const save = (key, value) => localStorage.setItem(key, JSON.stringify(value));

    let history = load(HISTORY_KEY, []);
    let nextId = history.reduce((max, r) => Math.max(max, r.id), 0) + 1;

    // --------------------------------------------------------- subtext

    // Each new message is set down, not swapped: a small settle from below.
    function setSubtext(message) {
      const el = $("subtext");
      if (el.textContent === message) return;
      el.textContent = message;
      el.classList.remove("subtext-change");
      void el.offsetWidth;
      el.classList.add("subtext-change");
    }

    // ------------------------------------------------------ inscription

    // Mirrors `Inscription::from_tokens`: single spaces between tokens,
    // none before punctuation, capitalized first letter, terminal period.
    function inscriptionFromTokens(tokens) {
      let text = "";
      const segments = [];
      for (const token of tokens) {
        if (text !== "" && !token.punctuation) text += " ";
        const start = text.length;
        text += token.text;
        segments.push({ start, end: text.length, emphasized: token.emphasized && !token.punctuation });
      }
      if (!/[.!?]$/.test(text)) text += ".";
      if (text) text = text.charAt(0).toUpperCase() + text.slice(1);
      return { text, segments };
    }

    // Mirrors `text_size_for`.
    function textSizeFor(text) {
      if (text.length < 90) return 30;
      if (text.length < 150) return 26;
      return 22;
    }

    // Mirrors the reveal animation: a soft band of six characters at the
    // reveal frontier takes to the page; the whole sweep takes
    // clamp(charCount * 28ms, 700ms, 3200ms). The first letter is gilded,
    // the terminal mark is pressed in crimson one beat after the sweep.
    // Returns the sweep's duration, so the rite can time its landing.
    function renderInscriptionText(text, emphasizedRanges) {
      const total = text.length;
      const band = 6;
      const duration = Math.min(Math.max(total * 28, 700), 3200);
      const step = (band / (total + band)) * duration;

      const emphasizedAt = new Array(total).fill(false);
      for (const [start, end] of emphasizedRanges) {
        for (let i = start; i < end; i++) emphasizedAt[i] = true;
      }

      const host = $("inscription");
      host.replaceChildren();
      host.style.fontSize = `${textSizeFor(text)}px`;

      let wordSpan = null;
      let charSpan = null;
      let lastSpan = null;
      for (let position = 0; position < total; position++) {
        const ch = text[position];
        if (emphasizedAt[position]) {
          if (!wordSpan || wordSpan.dataset.next !== String(position)) {
            wordSpan = document.createElement("span");
            wordSpan.className = "emphasized";
            wordSpan.dataset.next = String(position + 1);
            host.appendChild(wordSpan);
          }
          charSpan = document.createElement("span");
          wordSpan.appendChild(charSpan);
        } else {
          wordSpan = null;
          charSpan = document.createElement("span");
          host.appendChild(charSpan);
        }
        charSpan.className = "glyph";
        if (position === 0) charSpan.classList.add("initial");
        charSpan.textContent = ch;
        charSpan.style.setProperty("--reveal-delay", `${(position / (total + band)) * duration}ms`);
        charSpan.style.setProperty("--reveal-step", `${step}ms`);
        if (position === total - 1) lastSpan = charSpan;
      }
      if (lastSpan && /[.!?]/.test(text[total - 1] ?? "")) {
        lastSpan.classList.add("seal");
        lastSpan.style.setProperty("--reveal-delay", `${duration + 150}ms`);
        lastSpan.style.setProperty("--reveal-step", "420ms");
      }
      return duration;
    }

    function renderInscription(tokens) {
      const { text, segments } = inscriptionFromTokens(tokens);
      renderInscriptionText(text, segments.filter((s) => s.emphasized).map((s) => [s.start, s.end]));
    }

    // ------------------------------------------------------ atmosphere

    function buildEmbers() {
      const cast = oracle.ember_cast();
      const host = $("embers");
      const embers = cast.map((spec) => {
        const el = document.createElement("div");
        el.className = "ember";
        el.style.width = `${spec.size}px`;
        el.style.height = `${spec.size}px`;
        const color = spec.gold ? "168, 139, 88" : "143, 29, 50";
        el.style.background = `rgba(${color}, 0.55)`;
        el.style.boxShadow = `0 0 ${spec.size * 3}px rgba(${color}, 0.5)`;
        host.appendChild(el);
        return { el, spec };
      });

      // Mirrors `ember_state`: rise from below the floor to above the
      // ceiling, sway on a sine, fade in over 15%, out over 30%. While
      // the rite gathers, each ember leans a little toward the card —
      // drawn to the summons — and burns a touch brighter.
      const clamp = (v, lo, hi) => Math.min(Math.max(v, lo), hi);
      const place = (el, t, xBase, sway, gather) => {
        const y0 = 1.06 - 1.12 * t;
        const x0 = xBase + sway * Math.sin(2 * Math.PI * t);
        const x = x0 + (rite.cx - x0) * gather * 0.35;
        const y = y0 + (rite.cy - y0) * gather * 0.25;
        const alpha = clamp(Math.min(t / 0.15, (1 - t) / 0.30, 1) + gather * 0.15, 0, 1);
        // Viewport units: a percentage in translate() is relative to the
        // ember's own few pixels, not to the hall.
        el.style.transform = `translate(${clamp(x, -0.1, 1.1) * 100}vw, ${clamp(y, -0.1, 1.1) * 100}vh)`;
        el.style.opacity = clamp(alpha, 0, 1);
      };
      function frame(now) {
        const gather = rite.active ? Math.sin(Math.min((now - rite.t0) / 2400, 1) * Math.PI) : 0;
        for (const { el, spec } of embers) {
          const t = ((now / 1000) / spec.durationSecs + spec.phase) % 1;
          place(el, t, spec.xBase, spec.sway, gather);
        }
        emberFrame = requestAnimationFrame(frame);
      }
      runEmbers = () => {
        cancelAnimationFrame(emberFrame);
        if (still) {
          // A single frozen cast of the embers, mid-air.
          for (const { el, spec } of embers) place(el, spec.phase % 1, spec.xBase, spec.sway, 0);
          return;
        }
        emberFrame = requestAnimationFrame(frame);
      };
      runEmbers();
    }

    // Sigil state
    let wheelRest = 0;

    function buildSigil() {
      const center = 180;

      // Build 60 chapter ring minor ticks (handled in CSS mostly, but add 5-min marks)
      const chapterRing = document.getElementById("chapter-ring");
      if (chapterRing) {
        for (let i = 0; i < 60; i++) {
          if (i % 5 === 0) continue; // Major ticks already done
          const angle = (2 * Math.PI * i) / 60 - Math.PI / 2;
          const tick = document.createElementNS("http://www.w3.org/2000/svg", "line");
          tick.setAttribute("x1", (center + 158 * Math.cos(angle)).toFixed(1));
          tick.setAttribute("y1", (center + 158 * Math.sin(angle)).toFixed(1));
          tick.setAttribute("x2", (center + 162 * Math.cos(angle)).toFixed(1));
          tick.setAttribute("y2", (center + 162 * Math.sin(angle)).toFixed(1));
          tick.setAttribute("stroke", "rgba(168,139,88,0.1)");
          tick.setAttribute("stroke-width", "0.5");
          tick.setAttribute("stroke-linecap", "round");
          chapterRing.appendChild(tick);
        }
      }

      // The hours: twelve Roman numerals in the band between the fate
      // ticks and the chapter ring. They are drawn fixed — never riding
      // the turning wheel — so the hands can be read against them.
      const numeralsGroup = document.getElementById("hour-numerals");
      if (numeralsGroup) {
        const NUMERALS = ["XII", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI"];
        NUMERALS.forEach((numeral, index) => {
          const angle = (2 * Math.PI * index) / 12;
          const text = document.createElementNS("http://www.w3.org/2000/svg", "text");
          text.setAttribute("x", (center + 151 * Math.sin(angle)).toFixed(1));
          text.setAttribute("y", (center - 151 * Math.cos(angle) + 3).toFixed(1));
          text.setAttribute("text-anchor", "middle");
          text.textContent = numeral;
          numeralsGroup.appendChild(text);
        });
      }

      // Initialize wheel rest from history
      wheelRest = (history.length % 12) * 30;
      document.documentElement.style.setProperty("--wheel-rest", `${wheelRest}deg`);
    }

    // Advance the fate wheel by 30° (one decree)
    function advanceWheel() {
      if (still) return;
      const sigil = $("sigil");
      if (sigil.classList.contains("conjuring")) return;

      sigil.classList.add("conjuring");

      const onTurnEnd = (event) => {
        if (event.propertyName !== "transform") return;
        sigil.classList.remove("conjuring");

        // Update wheel rest position
        wheelRest = (wheelRest + 30) % 360;
        document.documentElement.style.setProperty("--wheel-rest", `${wheelRest}deg`);
      };

      // Listen for the chapter ring transition end
      const chapterRing = document.querySelector(".chapter-ring");
      if (chapterRing) {
        chapterRing.addEventListener("transitionend", onTurnEnd, { once: true });
      }
    }

    function tollNow() { tollDecree(); }

    // -------------------------------------------------------- the clock

    // The sigil keeps real time. The hands are driven by script — a
    // smooth sweep while the hall is alive, a step each second when
    // stilled — and the hour they keep is the visitor's to choose.
    // The reading is inscribed between the stars, zone and all.
    const ZONES = [
      { id: null, label: "Local" },
      { id: "UTC", label: "UTC" },
      { id: "America/New_York", label: "New York" },
      { id: "America/Chicago", label: "Chicago" },
      { id: "America/Los_Angeles", label: "Los Angeles" },
      { id: "Europe/London", label: "London" },
      { id: "Europe/Paris", label: "Paris" },
      { id: "Asia/Dubai", label: "Dubai" },
      { id: "Asia/Tokyo", label: "Tokyo" },
      { id: "Asia/Shanghai", label: "Shanghai" },
      { id: "Australia/Sydney", label: "Sydney" },
    ];

    let clockZoneIndex = 0;
    let clockFrame = 0;
    let clockTimer = 0;
    let lastReadout = "";

    const formatterCache = new Map();
    function zoneFormatter(zoneId) {
      const key = zoneId ?? "local";
      if (!formatterCache.has(key)) {
        let formatter = null;
        try {
          formatter = new Intl.DateTimeFormat("en-GB", {
            timeZone: zoneId ?? undefined,
            hour: "numeric", minute: "numeric", second: "numeric", hour12: false,
          });
        } catch { /* an unknown zone falls back to local reading */ }
        formatterCache.set(key, formatter);
      }
      return formatterCache.get(key);
    }

    // Parts are recomputed only when the second turns; the sweep is
    // interpolated from the milliseconds between.
    let cachedParts = null;
    let cachedSecondKey = -1;
    function zoneTimeParts(epochMs) {
      const key = Math.floor(epochMs / 1000);
      if (key !== cachedSecondKey || !cachedParts) {
        const date = new Date(epochMs);
        const formatter = zoneFormatter(ZONES[clockZoneIndex].id);
        if (formatter) {
          const parts = Object.fromEntries(
            formatter.formatToParts(date).map((p) => [p.type, p.value]),
          );
          cachedParts = {
            h: Number(parts.hour) % 24,
            m: Number(parts.minute),
            s: Number(parts.second),
          };
        } else {
          cachedParts = { h: date.getHours(), m: date.getMinutes(), s: date.getSeconds() };
        }
        cachedSecondKey = key;
      }
      return cachedParts;
    }

    function setHands(epochMs) {
      const fate = $("fate-hand");
      const minute = $("minute-hand");
      const second = $("second-hand");
      if (!fate || !minute || !second) return;
      const { h, m, s } = zoneTimeParts(epochMs);
      const smooth = still ? 0 : (epochMs % 1000);
      const hourDeg = ((h % 12) + m / 60 + s / 3600) * 30;
      const minuteDeg = (m + s / 60 + smooth / 60000) * 6;
      const secondDeg = (s + smooth / 1000) * 6;
      fate.style.transform = `rotate(${hourDeg}deg)`;
      minute.style.transform = `rotate(${minuteDeg}deg)`;
      second.style.transform = `rotate(${secondDeg}deg)`;
    }

    function updateClockReadout(epochMs = Date.now()) {
      const { h, m } = zoneTimeParts(epochMs);
      const text = `${ZONES[clockZoneIndex].label} · ${String(h).padStart(2, "0")}:${String(m).padStart(2, "0")}`;
      if (text !== lastReadout) {
        lastReadout = text;
        const el = $("clock-readout");
        if (el) el.textContent = text;
      }
    }

    function tickClockFrame(ts) {
      const now = Date.now();
      setHands(now);
      updateClockReadout(now);
      turnRunes(ts ?? now);
      clockFrame = requestAnimationFrame(tickClockFrame);
    }

    function runClock() {
      cancelAnimationFrame(clockFrame);
      clearInterval(clockTimer);
      if (still) {
        // The hall is stilled: the clock still keeps time, but steps
        // once a second instead of sweeping.
        setHands(Date.now());
        updateClockReadout();
        clockTimer = setInterval(() => {
          setHands(Date.now());
          updateClockReadout();
        }, 1000);
      } else {
        clockFrame = requestAnimationFrame(tickClockFrame);
      }
    }

    // --------------------------------------------- the turning incantation
    // The rune ring keeps a velocity rather than a CSS keyframe, so its
    // speed can ease: a slow drift while the hall rests, quickening while
    // a fate is woven (#sigil.conjuring), settling back when the decree
    // lands. Stilled halls freeze the ring where it stands.
    const RUNE_SLOW = 360 / 140; // deg/s — the drift of a resting hall
    const RUNE_FAST = 30;        // deg/s — a full turn each 12s while conjuring
    let runeAngle = 0;
    let runeVel = RUNE_SLOW;
    let runeLastTs = 0;

    function turnRunes(ts) {
      const ring = $("rune-ring");
      if (!ring) return;
      const dt = Math.min((ts - runeLastTs) / 1000, 0.1); // tab switches jump
      runeLastTs = ts;
      const conjuring = $("sigil").classList.contains("conjuring");
      const target = conjuring ? RUNE_FAST : RUNE_SLOW;
      // The incantation gathers quickly, and lets go slowly.
      const tau = target > runeVel ? 250 : 1200;
      runeVel += (target - runeVel) * (1 - Math.exp(-(dt * 1000) / tau));
      runeAngle = (runeAngle + runeVel * dt) % 360;
      ring.style.transform = `rotate(${runeAngle}deg)`;
    }

    function updateClockButton() {
      const button = $("btn-timezone");
      if (button) button.textContent = `Timezone: ${ZONES[clockZoneIndex].label}`;
    }

    function cycleTimezone() {
      clockZoneIndex = (clockZoneIndex + 1) % ZONES.length;
      cachedSecondKey = -1; // the cached reading belongs to the old zone
      savePrefs();
      updateClockButton();
      const now = Date.now();
      setHands(now);
      updateClockReadout(now);
      tick(660, 0.018, 0.12);
    }

    // The vault of heaven: a starfield generated from a fixed seed, in
    // the same spirit as the engine's deterministic ember cast. Three
    // depths — far parchment dust, mid gold, near burning points with a
    // rare crimson omen — plus one thread of fate crossing the sky
    // every so often. Stilled for those who prefer reduced motion.
    const COSMOS_SEED = 0x5eedc05;
    // Colors as rgb triples: fill styles are baked into strings once at
    // build time (never per frame), and the glow sprites are tinted
    // from the same triples.
    const STAR_COLORS = {
      parchment: "216, 208, 203",
      gold: "168, 139, 88",
      crimson: "143, 29, 50",
    };

    function seededRandom(seed) {
      let state = seed >>> 0;
      return () => {
        state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
        return state / 4294967296;
      };
    }

    // Starfield layers — matches the original DOM starfield exactly.
    // Each star: { x, y, size, alpha, baseAlpha, twinkleSpeed, twinklePhase, color, layer, glow }
    const STAR_LAYERS = [
      { count: 110, size: [0.8, 1.4], alpha: [0.12, 0.40], twinkle: [3.0, 7.0], color: { parchment: 0.72, gold: 0.28, crimson: 0.0 }, speed: 5400, reverse: false },
      { count: 48,  size: [1.2, 2.0], alpha: [0.20, 0.55], twinkle: [2.5, 6.0], color: { parchment: 0.45, gold: 0.55, crimson: 0.0 }, speed: 9000, reverse: true },
      { count: 16,  size: [2.0, 3.2], alpha: [0.35, 0.85], twinkle: [2.0, 4.5], color: { parchment: 0.20, gold: 0.65, crimson: 0.15 }, speed: 0, reverse: false },
    ];

    let stars = [];
    let starfieldCanvas = null;
    let starfieldCtx = null;
    let starfieldFrame = 0;
    // Pre-rendered radial-gradient glows (one tint per star color). The
    // near layer's halo used to be canvas shadowBlur — the slowest op in
    // the 2D arsenal — redrawn sixteen times a frame; a sprite blit is
    // near-free by comparison.
    const glowSprites = {};

    function buildGlowSprites() {
      for (const [name, rgb] of Object.entries(STAR_COLORS)) {
        const sprite = document.createElement("canvas");
        sprite.width = sprite.height = 64;
        const g = sprite.getContext("2d");
        const grad = g.createRadialGradient(32, 32, 0, 32, 32, 32);
        grad.addColorStop(0, `rgba(${rgb}, 0.85)`);
        grad.addColorStop(0.35, `rgba(${rgb}, 0.28)`);
        grad.addColorStop(1, `rgba(${rgb}, 0)`);
        g.fillStyle = grad;
        g.fillRect(0, 0, 64, 64);
        glowSprites[name] = sprite;
      }
    }

    function buildCosmos() {
      const rand = seededRandom(COSMOS_SEED);
      const lerp = (lo, hi) => lo + rand() * (hi - lo);
      const pickColor = (weights) => {
        let roll = rand();
        for (const [name, weight] of Object.entries(weights)) {
          roll -= weight;
          if (roll < 0) return name;
        }
        return "parchment";
      };

      stars = [];
      STAR_LAYERS.forEach((layer, layerIndex) => {
        for (let index = 0; index < layer.count; index++) {
          const size = lerp(...layer.size);
          const alpha = lerp(...layer.alpha);
          const colorName = pickColor(layer.color);
          stars.push({
            x: rand() * 100,
            y: rand() * 100,
            size,
            baseAlpha: alpha,
            twinkleSpeed: lerp(...layer.twinkle),
            twinklePhase: rand() * 6,
            fill: `rgba(${STAR_COLORS[colorName]}, 1)`,
            colorName,
            layer: layerIndex,
            glow: layerIndex === STAR_LAYERS.length - 1, // near layer only
          });
        }
      });

      buildGlowSprites();
      starfieldCanvas = $("starfield");
      starfieldCtx = starfieldCanvas.getContext("2d");

      meteorRand = rand;
      if (!still) {
        scheduleMeteor(rand);
        runStarfield();
      }
    }

    function runStarfield() {
      cancelAnimationFrame(starfieldFrame);
      if (still) {
        // Draw a single frozen frame
        drawStarfield(performance.now());
        return;
      }
      function frame(now) {
        drawStarfield(now);
        starfieldFrame = requestAnimationFrame(frame);
      }
      starfieldFrame = requestAnimationFrame(frame);
    }

    function drawStarfield(now) {
      if (!starfieldCtx || !starfieldCanvas) return;

      const w = innerWidth;
      const h = innerHeight;
      const dpr = devicePixelRatio || 1;

      // Resize canvas if needed (handles resize/orientation change)
      if (starfieldCanvas.width !== w * dpr || starfieldCanvas.height !== h * dpr) {
        starfieldCanvas.width = w * dpr;
        starfieldCanvas.height = h * dpr;
        starfieldCanvas.style.width = w + "px";
        starfieldCanvas.style.height = h + "px";
        starfieldCtx.scale(dpr, dpr);
      }

      starfieldCtx.clearRect(0, 0, w, h);

      const t = now / 1000;
      const tau = Math.PI * 2;

      // Every star in a layer turns by the same angle, so the rotation
      // trig is computed once per layer — stars are stored layer-ordered,
      // and a new layer announces itself.
      let cos = 1;
      let sin = 0;
      let currentLayer = -1;

      for (const star of stars) {
        if (star.layer !== currentLayer) {
          currentLayer = star.layer;
          const layer = STAR_LAYERS[currentLayer];
          if (layer.speed > 0) {
            const angle = (t / layer.speed) * tau * (layer.reverse ? -1 : 1);
            cos = Math.cos(angle);
            sin = Math.sin(angle);
          } else {
            cos = 1;
            sin = 0;
          }
        }

        // Firmament rotation (no-op for the still near layer)
        const dx = star.x - 50;
        const dy = star.y - 50;
        const sx = (50 + dx * cos - dy * sin) / 100 * w;
        const sy = (50 + dx * sin + dy * cos) / 100 * h;

        // Twinkle
        const twinkle = Math.sin((t + star.twinklePhase) * tau / star.twinkleSpeed);
        const opacity = star.baseAlpha * (0.65 + 0.35 * twinkle); // 0.3 to 1.0 of baseAlpha

        // Glow for near layer — a sprite blit beneath the point.
        if (star.glow) {
          starfieldCtx.globalAlpha = Math.max(0, Math.min(1, opacity * 0.6));
          const d = star.size * 8;
          starfieldCtx.drawImage(glowSprites[star.colorName], sx - d / 2, sy - d / 2, d, d);
        }

        // Draw star
        starfieldCtx.globalAlpha = Math.max(0, Math.min(1, opacity));
        starfieldCtx.fillStyle = star.fill;
        starfieldCtx.beginPath();
        starfieldCtx.arc(sx, sy, star.size, 0, tau);
        starfieldCtx.fill();
      }
    }

    function scheduleMeteor(rand) {
      meteorTimer = setTimeout(() => {
        spawnMeteor(rand);
        scheduleMeteor(rand);
      }, 18000 + rand() * 22000);
    }

    function spawnMeteor(rand) {
      const meteor = document.createElement("div");
      meteor.className = "meteor";
      meteor.style.left = `${15 + rand() * 70}%`;
      meteor.style.top = `${2 + rand() * 28}%`;
      meteor.style.setProperty("--meteor-angle", `${20 + rand() * 35}deg`);
      meteor.style.setProperty("--meteor-dist", `${500 + rand() * 500}px`);
      meteor.style.animation = `meteor-flight ${900 + rand() * 600}ms ease-out forwards`;
      meteor.addEventListener("animationend", () => meteor.remove());
      $("atmosphere").appendChild(meteor);
    }

    // --------------------------------------------------------- the rite

    // One orchestrated ceremony per decree: the hall dims and holds its
    // breath, light gathers behind the card, the wheel turns thirty
    // degrees, the embers lean toward the summons, and the old
    // inscription yields to the new one. `riteToken` guards every
    // deferred step against a newer rite.
    let riteInMotion = false;
    let riteToken = 0;
    let holdTimer = 0;
    let meteorTimer = 0;
    const rite = { active: false, t0: 0, cx: 0.5, cy: 0.42 };

    // -------------------------------------------------------- the bell

    // Sound is a gesture, never a fixture: the hall is silent until the
    // visitor lights the bell, and even a remembered wish waits for the
    // first touch before the audio context is created. The decree tolls
    // once — a low bell struck at the moment the inscription lands.
    let soundOn = false;
    let audioCtx = null;
    // The recorded bell (assets/bell.mp3), decoded once. Null = not yet
    // fetched; false = fetch/decode failed, fall back to the struck
    // synthesis below.
    let bellBuffer = null;

    function ensureAudio() {
      if (!soundOn) return null;
      try {
        if (!audioCtx) audioCtx = new (window.AudioContext || window.webkitAudioContext)();
        if (audioCtx.state === "suspended") audioCtx.resume();
        return audioCtx;
      } catch {
        return null;
      }
    }

    function loadBell(ctx) {
      if (bellBuffer !== null) return Promise.resolve(bellBuffer);
      return fetch("assets/bell.mp3")
        .then((res) => {
          if (!res.ok) throw new Error(`bell fetch ${res.status}`);
          return res.arrayBuffer();
        })
        .then((bytes) => ctx.decodeAudioData(bytes))
        .then((buffer) => { bellBuffer = buffer; return buffer; })
        .catch(() => { bellBuffer = false; return false; });
    }

    function tollDecree() {
      const ctx = ensureAudio();
      if (!ctx || ctx.state !== "running") return;
      loadBell(ctx).then((buffer) => {
        if (buffer) {
          // The recorded bell, struck once.
          const src = ctx.createBufferSource();
          src.buffer = buffer;
          const gain = ctx.createGain();
          gain.gain.value = 0.55;
          src.connect(gain);
          gain.connect(ctx.destination);
          src.start();
        } else {
          tollSynth(ctx);
        }
      });
    }

    function tollSynth(ctx) {
      const t0 = ctx.currentTime;
      const master = ctx.createGain();
      master.gain.setValueAtTime(0.0001, t0);
      master.gain.exponentialRampToValueAtTime(0.06, t0 + 0.02);
      master.gain.exponentialRampToValueAtTime(0.0001, t0 + 2.8);
      const lowpass = ctx.createBiquadFilter();
      lowpass.type = "lowpass";
      lowpass.frequency.value = 1000;
      lowpass.Q.value = 0.7;
      lowpass.connect(master);
      master.connect(ctx.destination);
      // A struck bell: inharmonic partials, each dying at its own rate.
      for (const [ratio, gain, decay] of [
        [0.5, 0.6, 3.4], [1, 1.0, 2.6], [1.2, 0.28, 2.0],
        [1.5, 0.2, 1.5], [2, 0.3, 1.1], [2.74, 0.1, 0.6],
      ]) {
        const osc = ctx.createOscillator();
        osc.type = "sine";
        osc.frequency.value = 82 * ratio;
        const partial = ctx.createGain();
        partial.gain.setValueAtTime(gain, t0);
        partial.gain.exponentialRampToValueAtTime(0.0001, t0 + decay);
        osc.connect(partial);
        partial.connect(lowpass);
        osc.start(t0);
        osc.stop(t0 + decay + 0.1);
      }
    }

    function tick(freq, gainValue, secs) {
      const ctx = ensureAudio();
      if (!ctx || ctx.state !== "running") return;
      const t0 = ctx.currentTime;
      const osc = ctx.createOscillator();
      osc.type = "sine";
      osc.frequency.value = freq;
      const gain = ctx.createGain();
      gain.gain.setValueAtTime(0.0001, t0);
      gain.gain.exponentialRampToValueAtTime(gainValue, t0 + 0.008);
      gain.gain.exponentialRampToValueAtTime(0.0001, t0 + secs);
      osc.connect(gain);
      gain.connect(ctx.destination);
      osc.start(t0);
      osc.stop(t0 + secs + 0.05);
    }

    function wireBell() {
      const button = $("btn-sound");
      button.textContent = soundOn ? "The Bell: Tolled" : "The Bell: Silent";
      button.setAttribute("aria-pressed", String(soundOn));
      button.addEventListener("click", () => {
        soundOn = !soundOn;
        savePrefs();
        button.textContent = soundOn ? "The Bell: Tolled" : "The Bell: Silent";
        button.setAttribute("aria-pressed", String(soundOn));
        if (soundOn) {
          const ctx = ensureAudio();
          if (ctx) {
            tick(880, 0.02, 0.25);
            // Fetch and decode the recorded bell now, so the first
            // decree tolls without waiting on the network.
            loadBell(ctx);
          }
        }
      });
      // A remembered wish for sound is honored at the first touch — the
      // context is never created at boot, so autoplay is never fought.
      document.addEventListener("pointerdown", () => { if (soundOn) ensureAudio(); }, { once: true });
      document.addEventListener("keydown", () => { if (soundOn) ensureAudio(); }, { once: true });
    }

    // Cleanup on page unload: clear the meteor timeout chain.
    addEventListener("beforeunload", () => {
      if (meteorTimer) clearTimeout(meteorTimer);
    });

    // --------------------------------------------------- dust motes

    // Dust hanging in the candlelight: sixteen motes drifting on the
    // same warm updraft as the embers, cast from a fixed seed so the
    // hall is always the same hall. Stilled for those who still it.
    const MOTES_SEED = 0xd057e11;

    function buildMotes() {
      const rand = seededRandom(MOTES_SEED);
      const host = $("motes");
      for (let index = 0; index < 16; index++) {
        const mote = document.createElement("div");
        mote.className = "mote";
        const size = 1 + rand() * 1.4;
        const duration = 24 + rand() * 40;
        mote.style.setProperty("--mote-size", `${size.toFixed(2)}px`);
        mote.style.left = `${rand() * 100}%`;
        mote.style.top = `${rand() * 100}%`;
        mote.style.setProperty("--mote-color", rand() < 1 / 6 ? "rgb(168 139 88)" : "rgb(216 208 203)");
        mote.style.setProperty("--mote-alpha", (0.12 + rand() * 0.22).toFixed(3));
        mote.style.setProperty("--mote-dur", `${duration.toFixed(1)}s`);
        mote.style.setProperty("--mote-dx", `${((rand() - 0.5) * 140).toFixed(0)}px`);
        mote.style.setProperty("--mote-dy", `${(-90 + rand() * 130).toFixed(0)}px`);
        mote.style.setProperty("--mote-delay", `${(-rand() * duration).toFixed(1)}s`);
        host.appendChild(mote);
      }
    }

    // ---------------------------------------------------------- sliders

    // Mirrors `fate_slider`: label and percent above a four-pixel track
    // with a crimson fill, stepped by the flanking − / + buttons, the
    // scroll wheel, or keyboard (arrow keys, Home/End, PageUp/Down).
    function makeSlider(label, host, get, set) {
      const wrap = document.createElement("div");
      wrap.className = "slider";
      const head = document.createElement("div");
      head.className = "slider-head";
      const name = document.createElement("span");
      name.textContent = label;
      const pct = document.createElement("span");
      pct.className = "pct";
      head.append(name, pct);

      const row = document.createElement("div");
      row.className = "slider-row";
      const minus = document.createElement("button");
      minus.className = "step-btn";
      minus.textContent = "−";
      minus.setAttribute("aria-label", `Decrease ${label}`);
      const plus = document.createElement("button");
      plus.className = "step-btn";
      plus.textContent = "+";
      plus.setAttribute("aria-label", `Increase ${label}`);
      const track = document.createElement("div");
      track.className = "track";
      track.setAttribute("role", "slider");
      track.setAttribute("aria-label", label);
      track.setAttribute("aria-valuemin", "0");
      track.setAttribute("aria-valuemax", "100");
      track.setAttribute("aria-valuenow", "50");
      track.setAttribute("tabindex", "0");
      const fill = document.createElement("div");
      fill.className = "fill";
      track.appendChild(fill);

      const render = () => {
        const value = Math.min(Math.max(get(), 0), 1);
        fill.style.width = `${value * 100}%`;
        fill.style.setProperty("--fill-v", value.toFixed(3));
        const pctValue = Math.round(value * 100);
        pct.textContent = `${pctValue}%`;
        track.setAttribute("aria-valuenow", String(pctValue));
      };
      const step = (delta) => { set(get() + delta); render(); };

      minus.addEventListener("click", () => step(-0.05));
      plus.addEventListener("click", () => step(0.05));
      track.addEventListener("wheel", (event) => {
        event.preventDefault();
        step(event.deltaY > 0 ? 0.05 : -0.05);
      }, { passive: false });
      track.addEventListener("keydown", (event) => {
        let delta = 0;
        switch (event.key) {
          case "ArrowRight": case "ArrowUp": delta = 0.05; break;
          case "ArrowLeft": case "ArrowDown": delta = -0.05; break;
          case "PageUp": delta = 0.1; break;
          case "PageDown": delta = -0.1; break;
          case "Home": set(0); render(); return;
          case "End": set(1); render(); return;
          default: return;
        }
        event.preventDefault();
        step(delta);
      });

      row.append(minus, track, plus);
      wrap.append(head, row);
      host.appendChild(wrap);
      render();
      return render;
    }

    // The six dials feed the hall: their mean intensity is cast as light —
    // the floor's glow, the sigil's heart, the card's candle halo. Written
    // only on user input; the registered property eases the change.
    // Debounced to avoid multiple style flushes per frame during rapid slider drag.
    let hallLightFrame = 0;
    function renderHallLight() {
      if (hallLightFrame) return;
      hallLightFrame = requestAnimationFrame(() => {
        hallLightFrame = 0;
        const mean = DIMENSIONS.reduce((sum, name) => sum + (intensity[name] ?? 0.5), 0) / DIMENSIONS.length;
        document.documentElement.style.setProperty("--hall-intensity", mean.toFixed(3));
      });
    }

    let dimRenders = [];
    function buildDimensionSliders() {
      const rows = [$("dim-row-1"), $("dim-row-2")];
      dimRenders = DIMENSIONS.map((name, index) =>
        makeSlider(
          DIMENSION_LABELS[name],
          rows[index < 3 ? 0 : 1],
          () => intensity[name] ?? 0.5,
          (v) => {
            intensity[name] = Math.min(Math.max(v, 0), 1);
            savePrefs();
            renderHallLight();
          },
        ),
      );
      renderHallLight();
    }

    let dialRenders = [];
    function buildDialSliders() {
      const host = $("dial-row");
      host.replaceChildren();
      dialRenders = [
        ["Literary Complexity", "literaryComplexity", 0.5],
        ["Randomness", "randomness", 0.35],
        ["Metaphor Appetite", "metaphoricalIntensity", 0.5],
      ].map(([label, key, fallback]) =>
        makeSlider(
          label,
          host,
          () => settings[key] ?? fallback,
          (v) => {
            settings[key] = Math.min(Math.max(v, 0), 1);
            savePrefs();
          },
        ),
      );
    }

    // ------------------------------------------------------------ pills

    function buildStylePills() {
      const host = $("style-pills");
      host.replaceChildren();
      for (const name of oracle.styles()) {
        const button = document.createElement("button");
        button.className = "btn";
        button.textContent = name;
        button.addEventListener("click", () => {
          currentStyle = currentStyle === name ? null : name;
          savePrefs();
          refreshPills();
        });
        button.dataset.style = name;
        host.appendChild(button);
      }
      refreshPills();
    }

    function refreshPills() {
      for (const button of $("style-pills").children) {
        button.classList.toggle("selected", button.dataset.style === currentStyle);
      }
      const anyBtn = $("btn-style-any");
      anyBtn.classList.toggle("selected", currentStyle === null);
      anyBtn.setAttribute("aria-pressed", currentStyle === null);
      for (const button of $("panel-pills").children) {
        const isActive = button.dataset.panel === activePanel;
        button.classList.toggle("selected", isActive);
        button.setAttribute("aria-expanded", isActive);
      }
      const favBtn = $("btn-favorite");
      favBtn.classList.toggle("selected", currentFavorite);
      favBtn.setAttribute("aria-pressed", currentFavorite);
    }

    function buildPresetPills() {
      const host = $("preset-pills");
      host.replaceChildren();
      for (const preset of oracle.presets()) {
        const button = document.createElement("button");
        button.className = "btn";
        button.textContent = preset.name;
        button.addEventListener("click", () => {
          intensity = { ...preset.intensity };
          dimRenders.forEach((render) => render());
          savePrefs();
          renderHallLight();
        });
        host.appendChild(button);
      }
    }

    // ------------------------------------------------------------ panels

    function setPanel(panel) {
      const previousPanel = activePanel;
      activePanel = activePanel === panel ? null : panel;
      for (const id of ["dials", "panel-history", "panel-lexicon", "panel-settings"]) {
        $(id).classList.toggle("hidden", id !== (activePanel === null ? "dials" : `panel-${activePanel}`));
      }
      refreshPills();
      if (activePanel === "history") renderHistory();
      if (activePanel === "lexicon") renderLexicon();
      if (activePanel === "settings") renderSettings();
      // Move focus to the first focusable element in the opened panel,
      // or back to the panel toggle if closing.
      if (activePanel !== previousPanel) {
        const target = activePanel
          ? $(`panel-${activePanel}`).querySelector("button, [href], input, select, textarea, [tabindex]:not([tabindex='-1'])")
          : $(`[data-panel="${previousPanel}"]`);
        if (target) target.focus({ preventScroll: true });
      }
    }

    // -------------------------------------------------------- the ledger

    function recordGeneration(response) {
      const record = {
        id: nextId++,
        text: response.text,
        style: response.style,
        template: response.templateName,
        created_at: new Date().toISOString(),
        favorite: false,
      };
      history = [record, ...history].slice(0, MAX_HISTORY);
      save(HISTORY_KEY, history);
      currentRecord = record.id;
      currentFavorite = false;
      refreshPills();
    }

    function renderHistory() {
      const host = $("history-list");
      host.replaceChildren();
      for (const record of history) {
        const row = document.createElement("div");
        row.className = `history-row${record.favorite ? " favorite" : ""}`;

        const sentence = document.createElement("div");
        sentence.className = "sentence";
        sentence.textContent = record.text;
        row.appendChild(sentence);

        const foot = document.createElement("div");
        foot.className = "row-foot";
        const provenance = document.createElement("div");
        provenance.className = "provenance";
        provenance.textContent =
          `${record.style} · ${record.template} · ${String(record.created_at).slice(0, 16).replace("T", " · ")}`;
        const actions = document.createElement("div");
        actions.className = "btn-row";
        const favorite = document.createElement("button");
        favorite.className = `btn${record.favorite ? " selected" : ""}`;
        favorite.textContent = "†";
        favorite.addEventListener("click", () => {
          record.favorite = !record.favorite;
          if (record.favorite) {
            flash(favorite, "bound", 950);
            tick(392, 0.03, 0.35);
            setTimeout(() => tick(587.3, 0.02, 0.3), 60);
          }
          if (record.id === currentRecord) currentFavorite = record.favorite;
          save(HISTORY_KEY, history);
          renderHistory();
          refreshPills();
        });
        const copy = document.createElement("button");
        copy.className = "btn";
        copy.textContent = "Copy";
        copy.addEventListener("click", async () => {
          await navigator.clipboard.writeText(record.text);
          setSubtext("The remembered sentence has been carried to the clipboard.");
          flash(copy, "sealed", 750);
          tick(1320, 0.018, 0.07);
        });
        actions.append(favorite, copy);
        foot.append(provenance, actions);
        row.appendChild(foot);
        host.appendChild(row);
      }
      $("history-footnote").textContent = history.length === 0
        ? "the ledger is empty — nothing has been uttered"
        : "† marks the sentences held dear; exports rest beside the ledger";
    }

    // Mirrors `export_filename`: ledger-20261216-143005.txt.
    function exportFilename(kind, extension) {
      const now = new Date();
      const pad = (n) => String(n).padStart(2, "0");
      const stamp = `${now.getFullYear()}${pad(now.getMonth() + 1)}${pad(now.getDate())}-${pad(now.getHours())}${pad(now.getMinutes())}${pad(now.getSeconds())}`;
      return `${kind}-${stamp}.${extension}`;
    }

    function download(name, content) {
      const url = URL.createObjectURL(new Blob([content], { type: "text/plain" }));
      const anchor = document.createElement("a");
      anchor.href = url;
      anchor.download = name;
      anchor.click();
      URL.revokeObjectURL(url);
    }

    // Mirrors `export_text`: one sentence per line, oldest last.
    function exportText() {
      download(exportFilename("ledger", "txt"), [...history].reverse().map((r) => r.text).join("\n") + "\n");
      setSubtext(`${history.length} sentences carried to the ledger.`);
    }

    // Mirrors `export_markdown`: header, favorites, the chronicle.
    function exportGrimoire() {
      let out = "# Master of Fate — the Ledger\n\n";
      out += `*${history.length} sentences, exported ${new Date().toISOString()}.*\n\n`;
      const favorites = history.filter((r) => r.favorite);
      if (favorites.length > 0) {
        out += "## Held Dear\n\n";
        for (const record of [...favorites].reverse()) out += `> ${record.text}\n\n`;
      }
      out += "## The Chronicle\n\n";
      for (const record of [...history].reverse()) {
        const mark = record.favorite ? "† " : "";
        out += `- ${mark}${record.text}\n  *${record.style} · ${record.template} · ${record.created_at}*\n`;
      }
      download(exportFilename("grimoire", "md"), out);
      setSubtext(`${history.length} sentences carried to the grimoire.`);
    }

    // -------------------------------------------------------- the lexicon

    async function renderLexicon() {
      const lexicon = oracle.lexicon(categoryFilter);
      $("lexicon-footnote").textContent =
        `${lexicon.wordCount} words under the seal of the curated database · ${lexicon.banished} banished from the forge`;

      const host = $("lexicon-list");
      host.replaceChildren();
      for (const entry of lexicon.entries) {
        const row = document.createElement("div");
        row.className = `lexicon-row${entry.excluded ? " excluded" : ""}`;

        const head = document.createElement("div");
        head.className = "row-head";
        const word = document.createElement("div");
        word.className = "word";
        word.textContent = entry.word;
        const meta = document.createElement("div");
        meta.className = "word-meta";
        const grammar = document.createElement("span");
        grammar.textContent = `${entry.partOfSpeech} · ${entry.complexity} · ${entry.connotation}`;
        const toggle = document.createElement("button");
        toggle.className = "btn";
        toggle.textContent = entry.excluded ? "Restore" : "Exclude";
        toggle.addEventListener("click", () => {
          oracle.toggle_excluded(entry.word);
          if (entry.excluded) excluded.delete(entry.word);
          else excluded.add(entry.word);
          save(EXCLUDED_KEY, [...excluded]);
          renderLexicon();
        });
        meta.append(grammar, toggle);
        head.append(word, meta);
        row.appendChild(head);

        const definition = document.createElement("div");
        definition.className = "definition";
        definition.textContent = entry.definition;
        row.appendChild(definition);

        if (entry.synonyms.length > 0) {
          const kin = document.createElement("div");
          kin.className = "kin";
          kin.textContent = `kin: ${entry.synonyms.join(", ")}`;
          row.appendChild(kin);
        }
        host.appendChild(row);
      }
    }

    function renderWordOfTheDay() {
      // Mirrors `word_of_the_day`: the day of the year picks the word.
      const now = new Date();
      const newYear = new Date(now.getFullYear(), 0, 0);
      const ordinal = Math.floor((now - newYear) / 86400000);
      const word = oracle.word_of_the_day(ordinal);
      const host = $("wotd");
      host.replaceChildren();

      const head = document.createElement("div");
      head.className = "wotd-head";
      const label = document.createElement("span");
      label.className = "wotd-label";
      label.textContent = "WORD OF THE DAY";
      const name = document.createElement("span");
      name.className = "wotd-word";
      name.textContent = word.word;
      const pos = document.createElement("span");
      pos.className = "wotd-pos";
      pos.textContent = word.partOfSpeech;
      head.append(label, name, pos);

      const definition = document.createElement("div");
      definition.className = "wotd-definition";
      definition.textContent = word.definition;
      host.append(head, definition);

      if (word.exampleUsage) {
        const example = document.createElement("div");
        example.className = "wotd-example";
        example.textContent = word.exampleUsage;
        host.appendChild(example);
      }
    }

    function buildCategoryPills() {
      const host = $("category-pills");
      host.replaceChildren();
      for (const name of [null, ...oracle.categories()]) {
        const button = document.createElement("button");
        button.className = "btn";
        button.textContent = name ?? "All";
        button.addEventListener("click", () => {
          categoryFilter = name;
          for (const other of host.children) other.classList.remove("selected");
          button.classList.add("selected");
          renderLexicon();
        });
        if (name === null) button.classList.add("selected");
        host.appendChild(button);
      }
    }

    // Mirrors `consult_oracle`: the page asks the dictionary oracle about
    // the word of the day; whatever returns is admitted to the lexicon.
    async function consultOracle() {
      const button = $("btn-consult");
      const word = document.querySelector(".wotd-word");
      if (!word) return;
      button.textContent = "The oracle is listening…";
      button.classList.add("selected");
      const term = word.textContent;
      try {
        let answer;
        try {
          answer = await fetch(`https://api.dictionaryapi.dev/api/v2/entries/en/${encodeURIComponent(term)}`);
        } catch {
          showOracleLine("the oracle is beyond reach — the hall stands alone (offline).");
          return;
        }
        if (!answer.ok) {
          showOracleLine("the oracle knows this word not.");
          return;
        }
        const data = await answer.json();
        const entry = Array.isArray(data) ? data[0] : null;
        const meaning = entry?.meanings?.[0];
        const definition = meaning?.definitions?.[0]?.definition;
        if (!definition) {
          showOracleLine("the oracle knows this word not.");
          return;
        }
        const example = meaning?.definitions?.[0]?.example ?? null;
        oracle.admit_word(entry.word ?? term, meaning.partOfSpeech, definition, example);
        const enriched = load(ENRICHED_KEY, []).filter((w) => w.word !== (entry.word ?? term));
        enriched.push({ word: entry.word ?? term, pos: meaning.partOfSpeech, definition, example });
        save(ENRICHED_KEY, enriched);
        showOracleLine(`the oracle: ${entry.word ?? term} — ${definition} — it joins the forge.`);
      } finally {
        button.textContent = "Consult the Oracle";
        button.classList.remove("selected");
        if (activePanel === "lexicon") renderLexicon();
      }
    }

    function showOracleLine(line) {
      const host = $("oracle-line");
      host.textContent = line;
      host.classList.remove("hidden");
    }

    // ------------------------------------------------------- the dials

    function renderSettings() {
      settings = oracle.settings();
      buildDialSliders();
      $("btn-vocabulary").textContent = `Vocabulary: ${settings.vocabularyComplexity}`;
      $("btn-sentence").textContent = `Sentence: ${settings.sentenceLength}`;
    }

    function cycleVocabulary() {
      const order = ["Simple", "Moderate", "Sophisticated", "Arcane"];
      const next = order[(order.indexOf(settings.vocabularyComplexity) + 1) % order.length];
      oracle.generate({ vocabularyComplexity: next });
      savePrefs();
      renderSettings();
    }

    function cycleSentence() {
      const order = ["Short", "Medium", "Long"];
      const next = order[(order.indexOf(settings.sentenceLength) + 1) % order.length];
      oracle.generate({ sentenceLength: next });
      savePrefs();
      renderSettings();
    }

    function resetSettings() {
      oracle.generate({
        vocabularyComplexity: "Arcane",
        sentenceLength: "Medium",
        literaryComplexity: 0.5,
        randomness: 0.35,
        metaphoricalIntensity: 0.5,
      });
      savePrefs();
      renderSettings();
    }

    // ------------------------------------------------------ generation

    // The rite of generation: strike the seal, let the hall dim and hold
    // its breath while light gathers and the old inscription yields, then
    // land the decree — heart flare, bell, and the reveal sweeping out —
    // and finally let the vault brighten again on its own slow clock.
    async function generate() {
      if (riteInMotion) return;
      riteInMotion = true;
      const token = ++riteToken;
      ensureAudio();
      const responsePromise = oracle.generate({
        style: currentStyle,
        intensity,
        ...settings,
        sentenceLength: settings?.sentenceLength,
      });
      if (still) {
        // A quiet rite: no staging, only the decree.
        const response = await responsePromise;
        generation += 1;
        renderInscription(response.tokens);
        setSubtext(`${response.templateName} · ${response.style} · ${response.characterization}`);
        recordGeneration(response);
        flash($("btn-generate"), "struck", 520);
        riteInMotion = false;
        return;
      }
      // Read card geometry BEFORE any DOM mutations that trigger style flush.
      const card = $("inscription-card");
      const rect = card.getBoundingClientRect();
      rite.cx = (rect.left + rect.width / 2) / innerWidth;
      rite.cy = (rect.top + rect.height / 2) / innerHeight;
      flash($("btn-generate"), "struck", 520);
      rite.active = true;
      rite.t0 = performance.now();
      document.body.classList.add("hall-holding");
      card.classList.add("conjuring", "lit");
      advanceWheel();
      const response = await Promise.all([responsePromise, wait(240)]).then(([r]) => r);
      // The decree lands: cancel the yield and write the new glyphs in
      // the same synchronous block, so nothing half-drawn is ever seen.
      card.classList.remove("conjuring");
      generation += 1;
      const duration = renderInscription(response.tokens);
      setSubtext(`${response.templateName} · ${response.style} · ${response.characterization}`);
      recordGeneration(response);
      riteInMotion = false;
      setTimeout(() => { if (riteToken === token) tollNow(); }, 560);
      clearTimeout(holdTimer);
      holdTimer = setTimeout(() => {
        if (riteToken === token) document.body.classList.remove("hall-holding");
      }, duration + 700);
      setTimeout(() => { if (riteToken === token) card.classList.remove("lit"); }, 2600);
    }

    // ------------------------------------------------------ persistence

    // Mirrors `save_preferences`: the standing wishes survive the session.
    function savePrefs() {
      save(PREFS_KEY, { intensity, currentStyle, settings, sound: soundOn, motion: motionChoice, timezone: clockZoneIndex });
    }

    // ------------------------------------------------------------ boot

    async function boot() {
      await wasmReady;
      oracle = new window.wasmBindings.Oracle();

      const prefs = load(PREFS_KEY, null);
      if (prefs) {
        intensity = prefs.intensity ?? {};
        currentStyle = prefs.currentStyle ?? null;
        settings = prefs.settings ?? null;
      }
      if (!settings) settings = oracle.settings();
      // The remembered timezone is restored, and the hands sweep from
      // midnight to the hour on first paint.
      clockZoneIndex = Number.isInteger(prefs?.timezone) && prefs.timezone >= 0 && prefs.timezone < ZONES.length
        ? prefs.timezone
        : 0;
      updateClockButton();
      for (const id of ["fate-hand", "minute-hand", "second-hand"]) {
        $(id)?.classList.add("clock-settling");
      }
      setTimeout(() => {
        for (const id of ["fate-hand", "minute-hand", "second-hand"]) {
          $(id)?.classList.remove("clock-settling");
        }
      }, 1400);
      // The bell's wish is remembered, but only honored at first touch.
      soundOn = prefs?.sound === true;
      wireBell();
      motionChoice = prefs?.motion ?? null;
      applyMotion();
      $("btn-motion").addEventListener("click", () => {
        motionChoice = still ? "alive" : "still";
        applyMotion();
        savePrefs();
      });

      // Words banished in past sessions return to their exile.
      for (const word of load(EXCLUDED_KEY, [])) {
        excluded.add(word);
        oracle.toggle_excluded(word);
      }
      // Words the oracle once admitted rejoin the living lexicon.
      for (const word of load(ENRICHED_KEY, [])) {
        oracle.admit_word(word.word, word.pos, word.definition, word.example);
      }

      buildCosmos();
      // Canvas resize handler — redraw starfield on viewport change.
      addEventListener("resize", () => { if (starfieldCanvas) drawStarfield(performance.now()); }, { passive: true });
      buildSigil();
      buildEmbers();
      buildMotes();
      buildDimensionSliders();
      buildStylePills();
      buildPresetPills();
      renderWordOfTheDay();
      buildCategoryPills();
      renderSettings();

      // The opening decree, written a beat after the hall assembles.
      const bootGeneration = generation;
      setTimeout(() => {
        if (generation === bootGeneration) {
          renderInscriptionText(
            "I am not the master of fate. I am merely a fragment of its inevitable design.",
            [[13, 27]],
          );
        }
      }, 400);

      $("btn-generate").addEventListener("click", generate);
      $("btn-copy").addEventListener("click", async () => {
        const text = $("inscription").textContent;
        await navigator.clipboard.writeText(text);
        setSubtext("The sentence has been carried to the ledger of the clipboard.");
        flash($("btn-copy"), "sealed", 750);
        tick(1320, 0.018, 0.07);
      });
      $("btn-favorite").addEventListener("click", () => {
        currentFavorite = !currentFavorite;
        if (currentRecord !== null) {
          const record = history.find((r) => r.id === currentRecord);
          if (record) {
            record.favorite = currentFavorite;
            save(HISTORY_KEY, history);
          }
        }
        if (currentFavorite) {
          flash($("btn-favorite"), "bound", 950);
          heartEcho();
          tick(392, 0.03, 0.35);
          setTimeout(() => tick(587.3, 0.02, 0.3), 60);
        }
        setSubtext(currentFavorite
          ? "The sentence has been bound into the grimoire."
          : "The sentence has been released.");
        refreshPills();
      });
      $("btn-style-any").addEventListener("click", () => {
        currentStyle = null;
        savePrefs();
        refreshPills();
      });
      for (const button of $("panel-pills").children) {
        button.addEventListener("click", () => setPanel(button.dataset.panel));
      }
      for (const button of document.querySelectorAll(".panel-close")) {
        button.addEventListener("click", () => setPanel(null));
      }
      $("btn-export-txt").addEventListener("click", exportText);
      $("btn-export-md").addEventListener("click", exportGrimoire);
      $("btn-forget-all").addEventListener("click", () => {
        const count = history.length;
        history = [];
        save(HISTORY_KEY, history);
        currentRecord = null;
        currentFavorite = false;
        renderHistory();
        refreshPills();
        setSubtext(`${count} sentences returned to the void.`);
      });
      $("btn-consult").addEventListener("click", consultOracle);
      $("btn-vocabulary").addEventListener("click", cycleVocabulary);
      $("btn-sentence").addEventListener("click", cycleSentence);
      $("btn-reset-settings").addEventListener("click", resetSettings);
      $("btn-timezone").addEventListener("click", cycleTimezone);
    }

    boot();
