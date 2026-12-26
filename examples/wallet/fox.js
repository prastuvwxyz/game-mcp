// The fox in the wood, and what he can wear.
const fur = '#e8703a', dark = '#a8431f', cream = '#fff0d9', ink = '#2b1b2e';
const PARTS = {
  wings: `<g fill="#bfe8ff" stroke="#7fb8e0" stroke-width="3" opacity=".92"><path d="M172 250C96 150 40 170 34 214c40 0 26 30 58 34-18 22 20 40 80 40z"/><path d="M268 250c76-100 132-80 138-36-40 0-26 30-58 34 18 22-20 40-80 40z"/></g>`,
  scarf: `<path d="M160 262q60 40 120 0l6 26q-66 42-132 0z" fill="#2f8f8a"/><path d="M246 288l34 66-30 10-26-68z" fill="#26766f"/><path d="M252 340l26-10M256 352l26-9" stroke="#ffd27a" stroke-width="5"/>`,
  hat: `<path d="M136 128q84-34 168 0-84 30-168 0z" fill="#3b2f63"/><path d="M168 122q8-86 74-104 22 18 10 38 24 26 20 66-52 18-104 0z" fill="#51418a"/><path d="M167 112q53 20 106 0l1 14q-54 18-108 0z" fill="#ffd27a"/>`,
  lantern: `<path d="M330 300v34" stroke="#4a3a2c" stroke-width="6"/><circle cx="330" cy="366" r="92" fill="url(#glow)"/><rect x="310" y="334" width="40" height="54" rx="9" fill="#ffd96b" stroke="#6b4a2c" stroke-width="6"/><path d="M330 348q10 14 0 28-10-14 0-28z" fill="#ff8a3a"/>`,
};
export const picture = thing => `<svg viewBox="${{ wings: '20 150 400 160', scarf: '145 250 150 125', hat: '125 5 190 145', lantern: '270 290 120 120' }[thing]}" aria-hidden="true">${PARTS[thing]}</svg>`;
export function fox(owned) {
  const has = it => (owned.includes(it) ? PARTS[it] : '');
  return `<svg viewBox="0 0 440 460" role="img" aria-label="The fox${owned.length ? ` with ${owned.join(', ')}` : ''}">
    <defs><radialGradient id="glow"><stop stop-color="#ffe9a6" stop-opacity=".9"/><stop offset="1" stop-color="#ffb84d" stop-opacity="0"/></radialGradient></defs>
    <ellipse cx="220" cy="432" rx="140" ry="18" fill="#0a1026" opacity=".45"/>${has('wings')}
    <path d="M286 392c92 10 116-60 78-112 6 46-34 62-84 60z" fill="${fur}"/><path d="M364 280c18 24 20 50 8 72-14-10-20-40-8-72z" fill="${cream}"/>
    <path d="M150 290q70-46 140 0 26 70 4 138H146q-22-68 4-138z" fill="${fur}"/><path d="M182 300q38-20 76 0 12 66-6 120h-64q-18-54-6-120z" fill="${cream}"/>
    <path d="M150 420q24-16 48 0v12h-48zM242 420q24-16 48 0v12h-48z" fill="${dark}"/>
    <path d="M128 196L118 78q48 14 74 56zM312 196l10-118q-48 14-74 56z" fill="${fur}"/><path d="M138 160l-6-54q24 10 40 32zM302 160l6-54q-24 10-40 32z" fill="${dark}"/>
    <path d="M118 186q30-70 102-70t102 70q-8 46-52 66-30 26-50 26t-50-26q-44-20-52-66z" fill="${fur}"/><path d="M118 186q50-6 82 34l20 58q-20 0-50-26-44-20-52-66zM322 186q-50-6-82 34l-20 58q20 0 50-26 44-20 52-66z" fill="${cream}"/>
    <g fill="${ink}"><ellipse cx="180" cy="196" rx="10" ry="13"/><ellipse cx="260" cy="196" rx="10" ry="13"/><path d="M206 252q14-9 28 0-4 16-14 17-10-1-14-17z"/></g><circle cx="184" cy="191" r="3.5" fill="#fff"/><circle cx="264" cy="191" r="3.5" fill="#fff"/>
    ${has('scarf')}<path d="M280 306q34 4 50-10l6 16q-22 20-58 12z" fill="${dark}"/>${has('lantern')}${has('hat')}</svg>`;
}
export const wood = `<svg viewBox="0 0 800 900" preserveAspectRatio="xMidYMax slice" aria-hidden="true"><defs><linearGradient id="s" x2="0" y2="1"><stop stop-color="#141c3f"/><stop offset=".7" stop-color="#2f4a72"/><stop offset="1" stop-color="#5b7f8f"/></linearGradient></defs><rect width="800" height="900" fill="url(#s)"/><circle cx="610" cy="170" r="62" fill="#fdf3cf"/><circle cx="586" cy="156" r="56" fill="#1d2850"/>${Array.from({ length: 40 }, (_, i) => `<circle cx="${i * 197 % 800}" cy="${i * 83 % 420}" r="${1 + i % 3 * 0.6}" fill="#fff" opacity="${0.3 + i % 4 * 0.15}"/>`).join('')}${[['#24395f', 520, 1], ['#1b2c4c', 600, 0.8], ['#13203a', 700, 1.15]].map(([color, y, size], row) => `<g fill="${color}">${Array.from({ length: 13 }, (_, i) => { const x = i * 70 - 30 + row * 26, h = (150 + i * 53 % 90) * size; return `<path d="M${x} ${y}l${-46 * size} ${h * 0.55}h${22 * size}l${-34 * size} ${h * 0.45}h${116 * size}l${-34 * size} ${-h * 0.45}h${22 * size}z"/>`; }).join('')}<rect y="${y + 130 * size}" width="800" height="400"/></g>`).join('')}<ellipse cx="400" cy="900" rx="560" ry="120" fill="#2c4a3f"/></svg>`;
