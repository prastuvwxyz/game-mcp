// How it ended, and the way to begin again. In the frame of the look, as the settings are; it needs kit/web/hud.css.
//
//     ending(document.body, { title: 'You are out', text: 'Rain. Nobody counts the doors.', again: 'Play again', act: () => location.reload() });

export function ending(into, { title, text = '', again = 'Play again', act = () => location.reload() }) {
  const root = into.appendChild(document.createElement('div')), page = root.appendChild(document.createElement('div')), [name, words, button] = ['h2', 'p', 'button'].map(it => page.appendChild(document.createElement(it)));
  root.className = 'menu ending'; root.setAttribute('role', 'dialog'); root.setAttribute('aria-modal', 'true'); root.setAttribute('aria-label', title); page.className = 'page'; root.style.justifyContent = 'center'; page.style.cssText = 'text-align:center;padding:1.2em;width:min(100%,24em)'; button.style.marginTop = '.6em'; button.style.paddingInline = '1.4em';
  name.textContent = title; words.textContent = text; button.textContent = again; button.onclick = act; button.focus({ preventScroll: true }); return root;
}
