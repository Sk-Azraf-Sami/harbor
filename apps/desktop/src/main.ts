import { mount } from 'svelte';

import '@fontsource-variable/inter';
import '@fontsource-variable/jetbrains-mono';
import '@harbor/tokens/tokens.css';
import './styles/reset.css';
import { restore } from './lib/stores/persist';

// The stores read saved state the moment they are imported, so the app is loaded only after it is back.
await restore();
const { default: App } = await import('./app/App.svelte');

export default mount(App, { target: document.getElementById('app')! });

// Development only: `?click=More actions` presses the control with that label or text once the page is up,
// so documentation screenshots can show an open menu or dialog.
if (import.meta.env.DEV) {
  const label = new URLSearchParams(location.search).get('click');
  if (label) {
    const timer = setInterval(() => {
      const named = document.querySelector<HTMLElement>(`[aria-label="${CSS.escape(label)}"]`);
      const target = named ?? [...document.querySelectorAll<HTMLElement>('button')].find((b) => b.textContent?.trim() === label);
      if (!target) return;
      clearInterval(timer);
      target.click();
    }, 300);
  }
}
