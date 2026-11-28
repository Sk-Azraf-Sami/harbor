import { mount } from 'svelte';

import '@fontsource-variable/inter';
import '@fontsource-variable/jetbrains-mono';
import '@harbor/tokens/tokens.css';
import './styles/reset.css';
import App from './app/App.svelte';

export default mount(App, { target: document.getElementById('app')! });
