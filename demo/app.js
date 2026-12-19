import init, { parse_recording, render_map_png, version } from './pkg/mgx_wasm.js';

const $ = (id) => document.getElementById(id);
const MAX_BYTES = 64 * 1024 * 1024;

const wasmReady = init();
let lastFile = null;
let mapUrl = null;

const fmtDuration = (ms) => {
  if (ms === null || ms === undefined || ms === 0) return '—';
  const total = Math.round(ms / 1000);
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  return `${h}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
};

const fmtBytes = (n) => {
  if (n < 1024) return `${n} B`;
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KiB`;
  return `${(n / 1024 / 1024).toFixed(2)} MiB`;
};

const text = (value, fallback = '—') =>
  value === null || value === undefined || value === '' ? fallback : String(value);

function card(label, value) {
  const div = document.createElement('div');
  div.className = 'card';
  div.innerHTML = `<span class="card-label"></span><span class="card-value"></span>`;
  div.querySelector('.card-label').textContent = label;
  div.querySelector('.card-value').textContent = value;
  return div;
}

function showError(message) {
  const box = $('error');
  box.textContent = message;
  box.hidden = false;
  $('status').hidden = true;
}

function clearError() {
  $('error').hidden = true;
}

function setStatus(message) {
  const status = $('status');
  status.textContent = message;
  status.hidden = message === '';
}

function renderSummary(record, elapsedMs) {
  const cards = $('summary');
  cards.replaceChildren(
    card('Version', text(record.ver)),
    card('Duration', fmtDuration(record.duration)),
    card('Map', text(record.mapname ?? record.mapid)),
    card('Speed', text(record.speed)),
    card('Matchup', Array.isArray(record.matchup) ? record.matchup.join('v') : '—'),
    card('Difficulty', text(record.difficulty)),
    card('Population limit', text(record.poplimit)),
    card('File', `${text(record.filename)} · ${fmtBytes(record.filesize ?? 0)}`),
    card('Parsed in', `${elapsedMs.toFixed(0)} ms`),
  );
}

function renderPlayers(record) {
  const tbody = $('players').querySelector('tbody');
  tbody.replaceChildren();

  for (const player of record.players ?? []) {
    // Slot 0 is GAIA, the neutral "player" that owns animals and relics.
    if (player.slot === 0) continue;
    if (player.index === null && !player.name && !player.civ) continue;
    const row = document.createElement('tr');

    const win = player.winner === true ? '✔' : player.winner === false ? '✘' : '—';
    if (player.winner === true) row.classList.add('winner');

    const cells = [
      text(player.slot),
      text(player.name),
      text(player.civ),
      text(player.teamid),
      win,
      fmtDuration(player.resigned),
      fmtDuration(player.feudaltime),
      fmtDuration(player.castletime),
      fmtDuration(player.imperialtime),
    ];
    for (const value of cells) {
      const cell = document.createElement('td');
      cell.textContent = value;
      row.appendChild(cell);
    }
    tbody.appendChild(row);
  }
}

async function renderMap(fileName, bytes) {
  const img = $('map');
  const placeholder = $('map-placeholder');
  try {
    const png = render_map_png(fileName, bytes);
    if (mapUrl) URL.revokeObjectURL(mapUrl);
    mapUrl = URL.createObjectURL(new Blob([png], { type: 'image/png' }));
    img.src = mapUrl;
    img.hidden = false;
    placeholder.hidden = true;
  } catch (error) {
    img.hidden = true;
    placeholder.hidden = false;
    placeholder.textContent = `Minimap unavailable: ${error}`;
  }
}

async function handleFile(file) {
  if (!file) return;
  clearError();
  lastFile = file;

  if (file.size > MAX_BYTES) {
    showError(`File is ${fmtBytes(file.size)}; the demo limit is ${fmtBytes(MAX_BYTES)}.`);
    return;
  }

  setStatus(`Parsing ${file.name} (${fmtBytes(file.size)})…`);
  $('result').hidden = true;

  try {
    await wasmReady;
    const bytes = new Uint8Array(await file.arrayBuffer());

    const started = performance.now();
    const json = parse_recording(file.name, bytes, $('lang').value);
    const elapsed = performance.now() - started;
    const record = JSON.parse(json);

    renderSummary(record, elapsed);
    renderPlayers(record);
    $('json').textContent = JSON.stringify(record, null, 2);
    $('map').hidden = true;
    $('map-placeholder').hidden = false;
    $('map-placeholder').textContent = 'Rendering…';
    $('result').hidden = false;
    setStatus('');

    if ($('auto-map').checked) {
      await renderMap(file.name, bytes);
    } else {
      $('map-placeholder').textContent = 'Enable “Render minimap” and re-parse to see the map.';
    }
  } catch (error) {
    showError(String(error));
  }
}

function wireUp() {
  const input = $('file');
  input.addEventListener('change', () => handleFile(input.files?.[0]));

  const drop = $('drop');
  for (const type of ['dragenter', 'dragover']) {
    drop.addEventListener(type, (event) => {
      event.preventDefault();
      drop.classList.add('dragging');
    });
  }
  for (const type of ['dragleave', 'drop']) {
    drop.addEventListener(type, (event) => {
      event.preventDefault();
      drop.classList.remove('dragging');
    });
  }
  drop.addEventListener('drop', (event) => handleFile(event.dataTransfer?.files?.[0]));

  // Re-parse with the new translation without asking for the file again.
  $('lang').addEventListener('change', () => {
    if (lastFile) handleFile(lastFile);
  });

  wasmReady
    .then(() => {
      $('version').textContent = version();
    })
    .catch((error) => showError(`Failed to load WebAssembly: ${error}`));
}

wireUp();
