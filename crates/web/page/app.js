// The DABoxide web page. No dependencies, no build step.

const $ = (id) => document.getElementById(id);
const audio = $('audio');
let texts = {}, language = 'en';
let radio = null, stations = [];
let listening = false, dragging = 0, passwordNeeded = false;

function tr(key, values = {}) {
  return (texts[key] ?? key).replace(/\{ \$(\w+) \}/g, (_, name) => values[name] ?? '');
}

/** Creates an element. Text always goes through textContent, never through HTML. */
function make(tag, properties = {}, ...children) {
  const element = document.createElement(tag);
  for (const [name, value] of Object.entries(properties)) {
    if (name in element) element[name] = value;
    else element.setAttribute(name, value);
  }
  element.append(...children);
  return element;
}

function icon(name) {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  const use = document.createElementNS('http://www.w3.org/2000/svg', 'use');
  use.setAttribute('href', `#i-${name}`);
  svg.append(use);
  return svg;
}

function label(element, text) {
  if (element.title !== text) {
    element.title = text;
    element.setAttribute('aria-label', text);
  }
}

const pressed = (element, on) => element.setAttribute('aria-pressed', String(on));
const number = (value, digits) =>
  value.toLocaleString(language, { minimumFractionDigits: digits, maximumFractionDigits: digits });

async function post(path, body) {
  return fetch(path, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify(body),
  });
}

const send = (command) => post('/api/command', command).catch(() => {});

// --- Languages ---

function saved(name) {
  try { return localStorage.getItem(name) ?? ''; } catch { return ''; }
}

function save(name, value) {
  try { localStorage.setItem(name, value); } catch { /* Private browsing. */ }
}

async function loadTexts() {
  const wanted = saved('language');
  const query = wanted ? `?language=${encodeURIComponent(wanted)}` : '';
  const reply = await (await fetch(`/api/texts${query}`)).json();
  ({ texts, language } = reply);
  document.documentElement.lang = language;
  document.documentElement.dir = reply.rtl ? 'rtl' : 'ltr';
  for (const e of document.querySelectorAll('[data-text]')) e.textContent = tr(e.dataset.text);
  for (const e of document.querySelectorAll('[data-label]')) label(e, tr(e.dataset.label));
  for (const e of document.querySelectorAll('[data-placeholder]')) e.placeholder = tr(e.dataset.placeholder);
  $('language').replaceChildren(
    make('option', { value: '', textContent: tr('automatic') }),
    ...reply.languages.map(([value, name]) => make('option', { value, textContent: name, lang: value })),
  );
  $('language').value = wanted;
  drawStations();
  draw();
}

$('language').onchange = (event) => {
  save('language', event.target.value);
  loadTexts();
};

// --- Drawing ---

function tile(station) {
  if (station.logo) {
    return make('img', { className: 'tile', src: `/api/logo/${station.id}/${station.logo}`, alt: '' });
  }
  const box = make('span', { className: 'tile', textContent: station.initials });
  box.setAttribute('aria-hidden', 'true');
  box.style.background = station.colour;
  return box;
}

function row(station) {
  const favourite = radio.favourites.includes(station.id);
  const choose = make('button', { className: 'choose' },
    tile(station),
    make('span', {}, make('b', { textContent: station.name, dir: 'auto' }), make('small', { textContent: station.ensemble })));
  choose.onclick = () => play(station.id);
  const heart = make('button', { className: 'round heart' }, icon('heart'));
  pressed(heart, favourite);
  label(heart, tr(favourite ? 'favourite-remove' : 'favourite-add'));
  heart.onclick = () => send({ favourite: [station.id, !favourite] });
  const current = station.id === radio.station;
  if (current) choose.setAttribute('aria-current', 'true');
  return make('li', { className: current ? 'station current' : 'station' }, choose, heart);
}

function drawStations() {
  if (!radio) return;
  const wanted = $('search').value.trim().toLowerCase();
  const list = (items) => make('ul', {}, ...items.map(row));
  const groups = [];
  if (wanted) {
    const found = stations.filter((s) => `${s.name} ${s.ensemble} ${s.channel}`.toLowerCase().includes(wanted));
    groups.push(found.length ? list(found) : make('p', { textContent: tr('search-empty') }));
  } else {
    const favourites = radio.favourites.map((id) => stations.find((s) => s.id === id)).filter(Boolean);
    groups.push(make('h2', { textContent: tr('your-stations') }),
      favourites.length ? list(favourites) : make('p', { textContent: tr('your-stations-empty') }),
      make('h2', { textContent: tr('nav-stations') }), list(stations));
  }
  const box = $('groups'), scroll = box.scrollTop;
  const focus = [...box.querySelectorAll('button')].indexOf(document.activeElement);
  box.replaceChildren(...groups);
  box.scrollTop = scroll;
  if (focus >= 0) box.querySelectorAll('button')[focus]?.focus({ preventScroll: true });
}

function notice() {
  const { scan, problem, phase } = radio;
  if (scan) {
    return [tr('scan-channel', scan), `${tr('nav-stations')}: ${scan.found}`, tr('scan-cancel'), () => send('cancel-scan')];
  }
  if (problem) {
    const again = problem === 'nothing-found';
    return [tr(`problem-${problem}`), tr(`problem-${problem}-text`), tr(again ? 'scan-again' : 'retry'),
      () => send(again ? 'scan' : 'retry')];
  }
  if (!stations.length) return [tr('welcome-title'), tr('welcome-text'), tr('scan-start'), () => send('scan')];
  if (phase === 'no-signal') return [tr('problem-no-signal'), tr('problem-no-signal-text')];
  return null;
}

let artwork;
function drawArtwork(station) {
  const key = radio.image ? `image ${radio.image}` : `${station?.id} ${station?.logo} ${station?.initials}`;
  if (key === artwork) return;
  artwork = key;
  if (radio.image) {
    const alt = tr('station-artwork', { station: station?.name });
    $('artwork').replaceChildren(make('img', { src: `/api/image/${radio.image}`, alt }));
  } else if (station) {
    $('artwork').replaceChildren(tile(station));
  } else {
    $('artwork').replaceChildren(make('img', { src: '/logo.svg', alt: '' }));
  }
}

function draw() {
  if (!radio) return;
  const station = stations.find((s) => s.id === radio.station);
  const on = ['connecting', 'playing', 'no-signal'].includes(radio.phase);

  const news = notice();
  $('notice').hidden = !news;
  document.body.classList.toggle('welcome', !stations.length);
  if (news) {
    const [title, text, button, action] = news;
    const [h, p, progress, b] = $('notice').children;
    progress.hidden = !radio.scan;
    if (radio.scan) progress.value = (100 * radio.scan.done) / radio.scan.total;
    if (h.textContent !== title) h.textContent = title;
    if (p.textContent !== text) p.textContent = text;
    b.hidden = !button;
    b.textContent = button ?? '';
    b.onclick = action;
  }

  drawArtwork(station);
  $('name').textContent = station?.name ?? tr('no-station');
  const status = radio.phase === 'connecting' ? tr('connecting') : radio.phase === 'no-signal' ? tr('no-signal') : '';
  $('title').textContent = radio.title ?? (radio.text || status);
  $('artist').textContent = radio.title ? radio.artist ?? '' : '';

  $('toggle').firstElementChild.firstElementChild.setAttribute('href', on ? '#i-stop' : '#i-play');
  label($('toggle'), tr(on ? 'stop' : 'play'));
  for (const id of ['toggle', 'previous', 'next', 'favourite']) $(id).disabled = !station;
  const favourite = radio.favourites.includes(radio.station);
  pressed($('favourite'), favourite);
  label($('favourite'), tr(favourite ? 'favourite-remove' : 'favourite-add'));

  const local = listening || !radio.speakers;
  const muted = local ? audio.muted : radio.muted;
  pressed($('mute'), muted);
  label($('mute'), tr(muted ? 'unmute' : 'mute'));
  if (Date.now() > dragging) $('volume').value = local ? Math.round(audio.volume * 100) : radio.volume;
  $('here').hidden = !radio.speakers || !station;
  $('here').lastElementChild.textContent = tr(listening ? 'web-stop-here' : 'web-play-here');
  pressed($('here'), listening);

  const details = station ? [
    ['channel', station.channel],
    ['frequency', `${number(station.frequency / 1e6, 3)} MHz`],
    ['bitrate', `${station.bitrate} kbit/s`],
    ['format', station.format],
  ] : [];
  const key = JSON.stringify([language, details]);
  if ($('details').dataset.key !== key) {
    $('details').dataset.key = key;
    $('details').replaceChildren(...details.map(([name, value]) =>
      make('div', {}, make('dt', { textContent: tr(name) }), make('dd', { textContent: value, dir: 'ltr' }))));
  }

  const { signal } = radio;
  $('signal').hidden = !on;
  $('signal').dataset.quality = signal.quality;
  $('signal-text').textContent = tr(`signal-${signal.quality}`);
  document.querySelectorAll('.bars i').forEach((bar, n) => bar.classList.toggle('on', signal.meter > n * 0.22));

  $('scan').hidden = !stations.length || Boolean(radio.scan);
  $('scan').textContent = tr('scan-again');
  document.title = on && station ? `${station.name} · DABoxide` : 'DABoxide';
  mediaSession(station, on);
}

function mediaSession(station, on) {
  if (!('mediaSession' in navigator) || !listening) return;
  const picture = radio.image ? `/api/image/${radio.image}` : station?.logo ? `/api/logo/${station.id}/${station.logo}` : '/icon.png';
  const title = radio.title ?? station?.name ?? 'DABoxide';
  const artist = radio.title ? [radio.artist, station?.name].filter(Boolean).join(' · ') : '';
  const current = navigator.mediaSession.metadata;
  if (current?.title !== title || current?.artist !== artist || current?.artwork[0]?.src !== new URL(picture, location).href) {
    navigator.mediaSession.metadata = new MediaMetadata({ title, artist, artwork: [{ src: picture }] });
  }
  navigator.mediaSession.playbackState = on ? 'playing' : 'paused';
}

// --- Controls ---

function listen(on) {
  listening = on;
  if (on) {
    audio.src = `/api/listen.aac?${Date.now()}`;
    audio.play().catch(() => listen(false));
  } else {
    audio.pause();
    audio.removeAttribute('src');
    audio.load();
  }
  draw();
}

function play(station) {
  send({ play: station });
  // Without speakers, this browser is the only place to hear anything.
  if (!radio.speakers && !listening) listen(true);
}

function stop() {
  send('stop');
  if (!radio.speakers) listen(false);
}

const isOn = () => ['connecting', 'playing', 'no-signal'].includes(radio.phase);
$('toggle').onclick = () => (isOn() ? stop() : play(radio.station));
$('next').onclick = () => { send('next'); if (!radio.speakers && !listening) listen(true); };
$('previous').onclick = () => { send('previous'); if (!radio.speakers && !listening) listen(true); };
$('favourite').onclick = () => send({ favourite: [radio.station, !radio.favourites.includes(radio.station)] });
$('here').onclick = () => {
  if (!listening && !isOn()) send({ play: radio.station });
  listen(!listening);
};
$('scan').onclick = () => send('scan');
$('search').oninput = drawStations;
$('mute').onclick = () => {
  if (listening || !radio.speakers) { audio.muted = !audio.muted; draw(); }
  else send({ mute: !radio.muted });
};
let volumeTimer;
$('volume').oninput = ({ target }) => {
  dragging = Date.now() + 800;
  if (listening || !radio.speakers) {
    audio.volume = target.value / 100;
    audio.muted = false;
    save('volume', target.value);
    draw();
    return;
  }
  clearTimeout(volumeTimer);
  volumeTimer = setTimeout(() => send({ volume: Number(target.value) }), 40);
};
audio.volume = Number(saved('volume') || 100) / 100;

// The connection can break, for example when the phone changes networks.
let retry;
for (const event of ['ended', 'error']) {
  audio.addEventListener(event, () => {
    if (!listening) return;
    clearTimeout(retry);
    retry = setTimeout(() => listening && listen(true), 1500);
  });
}
if ('mediaSession' in navigator) {
  const actions = { play: () => play(radio.station), pause: stop, stop, nexttrack: () => send('next'), previoustrack: () => send('previous') };
  for (const [name, action] of Object.entries(actions)) {
    try { navigator.mediaSession.setActionHandler(name, action); } catch { /* Not supported here. */ }
  }
}

// --- Connection ---

let last = '';
function connect() {
  const events = new EventSource('/api/events');
  events.addEventListener('stations', ({ data }) => {
    stations = JSON.parse(data);
    drawStations();
  });
  events.addEventListener('state', ({ data }) => {
    radio = JSON.parse(data);
    $('radio').hidden = false;
    $('sign-in').hidden = true;
    $('offline').hidden = true;
    const key = JSON.stringify([radio.station, radio.favourites]);
    if (key !== last) {
      last = key;
      drawStations();
    }
    draw();
  });
  events.onerror = async () => {
    events.close();
    const reply = await fetch('/api/events', { method: 'HEAD' }).catch(() => null);
    if (reply?.status === 401) {
      $('radio').hidden = true;
      $('offline').hidden = true;
      $('sign-in').hidden = false;
      if (!passwordNeeded) $('password').focus();
      passwordNeeded = true;
      return;
    }
    $('offline').hidden = !radio;
    setTimeout(connect, 1500);
  };
}

$('sign-in').onsubmit = async (event) => {
  event.preventDefault();
  $('wrong').hidden = true;
  const reply = await post('/api/sign-in', { password: $('password').value }).catch(() => null);
  if (reply?.ok) {
    $('password').value = '';
    passwordNeeded = false;
    connect();
  } else {
    $('wrong').hidden = false;
    $('password').select();
  }
};

await loadTexts();
connect();
