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
