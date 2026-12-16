
    // Trunk's rust loader initializes the wasm module asynchronously and
    // then exposes the exports as `window.wasmBindings`, dispatching
    // `TrunkApplicationStarted` once ready. Wait for that before touching
    // anything wasm-bound.
    const wasmReady = new Promise((resolve) => {
      if (window.wasmBindings) resolve();
      else addEventListener("TrunkApplicationStarted", () => resolve(), { once: true });
    });

    const $ = (id) => document.getElementById(id);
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

    function setSubtext(message) { $("subtext").textContent = message; }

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
    // reveal frontier fades in; the whole sweep takes
    // clamp(charCount * 28ms, 700ms, 3200ms).
    function renderInscription(tokens) {
      const { text, segments } = inscriptionFromTokens(tokens);
      const total = text.length;
      const band = 6;
      const duration = Math.min(Math.max(total * 28, 700), 3200);
      const step = (band / (total + band)) * duration;

      const emphasizedAt = new Array(total).fill(false);
      for (const segment of segments) {
        if (!segment.emphasized) continue;
        for (let i = segment.start; i < segment.end; i++) emphasizedAt[i] = true;
      }

      const host = $("inscription");
      host.replaceChildren();
      host.style.fontSize = `${textSizeFor(text)}px`;

      let wordSpan = null;
      let charSpan = null;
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
        charSpan.textContent = ch;
        charSpan.style.setProperty("--reveal-delay", `${(position / (total + band)) * duration}ms`);
        charSpan.style.setProperty("--reveal-step", `${step}ms`);
      }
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
      // ceiling, sway on a sine, fade in over 15%, out over 30%.
      const clamp = (v, lo, hi) => Math.min(Math.max(v, lo), hi);
      function frame(now) {
        for (const { el, spec } of embers) {
          const t = ((now / 1000) / spec.durationSecs + spec.phase) % 1;
          const y = 1.06 - 1.12 * t;
          const x = spec.xBase + spec.sway * Math.sin(2 * Math.PI * t);
          const alpha = Math.min(t / 0.15, (1 - t) / 0.30, 1);
          el.style.left = `${clamp(x, -0.1, 1.1) * 100}%`;
          el.style.top = `${clamp(y, -0.1, 1.1) * 100}%`;
          el.style.opacity = clamp(alpha, 0, 1);
        }
        requestAnimationFrame(frame);
      }
      requestAnimationFrame(frame);
    }

    function buildSigilMarks() {
      const sigil = $("sigil");
      const count = 12;
      const radius = (360 - 24) / 2;
      const center = 360 / 2;
      for (let index = 0; index < count; index++) {
        const angle = (2 * Math.PI * index) / count - Math.PI / 2;
        const dx = radius * Math.cos(angle);
        const dy = radius * Math.sin(angle);
        const mark = document.createElement("div");
        mark.className = "sigil-mark";
        mark.style.left = `${center + dx - 1.5}px`;
        mark.style.top = `${center + dy - 1.5}px`;
        sigil.appendChild(mark);
      }
    }

    // ---------------------------------------------------------- sliders

    // Mirrors `fate_slider`: label and percent above a four-pixel track
    // with a crimson fill, stepped by the flanking − / + buttons or the
    // scroll wheel, five hundredths at a time.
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
      const plus = document.createElement("button");
      plus.className = "step-btn";
      plus.textContent = "+";
      const track = document.createElement("div");
      track.className = "track";
      const fill = document.createElement("div");
      fill.className = "fill";
      track.appendChild(fill);

      const render = () => {
        const value = Math.min(Math.max(get(), 0), 1);
        fill.style.width = `${value * 100}%`;
        pct.textContent = `${Math.round(value * 100)}%`;
      };
      const step = (delta) => { set(get() + delta); render(); };

      minus.addEventListener("click", () => step(-0.05));
      plus.addEventListener("click", () => step(0.05));
      track.addEventListener("wheel", (event) => {
        event.preventDefault();
        step(event.deltaY > 0 ? 0.05 : -0.05);
      }, { passive: false });

      row.append(minus, track, plus);
      wrap.append(head, row);
      host.appendChild(wrap);
      render();
      return render;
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
          },
        ),
      );
    }

    let dialRenders = [];
    function buildDialSliders() {
      const host = $("dial-row");
      host.replaceChildren();
      dialRenders = [
        ["Literary Complexity", "literaryComplexity"],
        ["Randomness", "randomness"],
        ["Metaphor Appetite", "metaphoricalIntensity"],
      ].map(([label, key]) =>
        makeSlider(
          label,
          host,
          () => settings[key],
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
      $("btn-style-any").classList.toggle("selected", currentStyle === null);
      for (const button of $("panel-pills").children) {
        button.classList.toggle("selected", button.dataset.panel === activePanel);
      }
      $("btn-favorite").classList.toggle("selected", currentFavorite);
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
        });
        host.appendChild(button);
      }
    }

    // ------------------------------------------------------------ panels

    function setPanel(panel) {
      activePanel = activePanel === panel ? null : panel;
      for (const id of ["dials", "panel-history", "panel-lexicon", "panel-settings"]) {
        $(id).classList.toggle("hidden", id !== (activePanel === null ? "dials" : `panel-${activePanel}`));
      }
      refreshPills();
      if (activePanel === "history") renderHistory();
      if (activePanel === "lexicon") renderLexicon();
      if (activePanel === "settings") renderSettings();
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

    async function generate() {
      const response = await oracle.generate({
        style: currentStyle,
        intensity,
        ...settings,
        sentenceLength: settings?.sentenceLength,
      });
      generation += 1;
      renderInscription(response.tokens);
      setSubtext(`${response.templateName} · ${response.style} · ${response.characterization}`);
      recordGeneration(response);
    }

    // ------------------------------------------------------ persistence

    // Mirrors `save_preferences`: the standing wishes survive the session.
    function savePrefs() {
      save(PREFS_KEY, { intensity, currentStyle, settings });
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

      // Words banished in past sessions return to their exile.
      for (const word of load(EXCLUDED_KEY, [])) {
        excluded.add(word);
        oracle.toggle_excluded(word);
      }
      // Words the oracle once admitted rejoin the living lexicon.
      for (const word of load(ENRICHED_KEY, [])) {
        oracle.admit_word(word.word, word.pos, word.definition, word.example);
      }

      buildSigilMarks();
      buildEmbers();
      buildDimensionSliders();
      buildStylePills();
      buildPresetPills();
      renderWordOfTheDay();
      buildCategoryPills();
      renderSettings();

      $("inscription").style.fontSize = "30px";
      $("inscription").textContent =
        "I am not the master of fate. I am merely a fragment of its inevitable design.";

      $("btn-generate").addEventListener("click", generate);
      $("btn-copy").addEventListener("click", async () => {
        const text = $("inscription").textContent;
        await navigator.clipboard.writeText(text);
        setSubtext("The sentence has been carried to the ledger of the clipboard.");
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
    }

    boot();
  